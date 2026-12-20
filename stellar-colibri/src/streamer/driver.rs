use super::*;
use ingest::successor;
use state::Run;
struct Window {
    oldest: u32,
    latest: u32,
}
async fn window(rpc: &RpcClient) -> Result<Window> {
    let status = rpc.health().await?;
    if status.status != "healthy" {
        return Err(RPC_013.failure());
    }
    match (status.oldest_ledger, status.latest_ledger) {
        (Some(oldest), Some(latest)) if oldest <= latest => Ok(Window {
            oldest: oldest.saturating_add(2),
            latest,
        }),
        _ => Err(RPC_003.error("RPC health did not supply a valid ledger range")),
    }
}

pub(super) async fn drive<T>(
    stream: &RpcStreamer<T>,
    mode: Mode,
    options: StartOptions,
    data: &mut dyn DataHandler<T>,
) -> Result<()> {
    let run = stream.state.begin(&options)?;
    if options.on_checkpoint.is_some() && options.checkpoint_interval == 0 {
        return Err(RPC_001.error("A checkpoint interval must be positive"));
    }
    let mut driver = Driver {
        stream,
        mode,
        options,
        run,
        data,
    };
    match mode {
        Mode::Live | Mode::Auto => driver.follow().await,
        Mode::Archive => driver.historical().await,
    }
}
struct Driver<'a, T> {
    stream: &'a RpcStreamer<T>,
    mode: Mode,
    options: StartOptions,
    run: Run,
    data: &'a mut dyn DataHandler<T>,
}

impl<T> Driver<'_, T> {
    async fn historical(&mut self) -> Result<()> {
        if self.stream.history.is_none() {
            return Err(RPC_018.failure());
        }
        if self.stream.archive.is_none() {
            return Err(RPC_016.failure());
        }
        let (start, stop) = match (self.options.start_ledger, self.options.stop_ledger) {
            (Some(start), Some(stop)) if start <= stop => (start, stop),
            _ => return Err(RPC_007.failure()),
        };
        self.run.resume(start);
        if self.run.running() {
            let next = self.archive(start, stop).await?;
            self.run.resume(next)
        }
        Ok(())
    }
    async fn follow(&mut self) -> Result<()> {
        if self.mode == Mode::Live && self.stream.live.is_none() {
            return Err(RPC_017.failure());
        }
        if !self.run.running() {
            return Ok(());
        }
        let initial = window(&self.stream.rpc).await?;
        let mut seq = self.options.start_ledger.unwrap_or(initial.latest);
        self.run.resume(seq);
        if seq > initial.latest {
            return Err(RPC_015.data(json!({"ledger":seq,"latest":initial.latest})));
        }
        if self.mode == Mode::Live && seq < initial.oldest {
            return Err(too_old(seq, initial.oldest));
        }
        while self.run.running() && !self.options.past_end(seq) {
            seq = self.step(seq).await?;
            self.run.resume(seq)
        }
        Ok(())
    }
    async fn step(&mut self, seq: u32) -> Result<u32> {
        let boundary = window(&self.stream.rpc).await?;
        if !self.run.running() {
            return Ok(seq);
        }
        if seq > boundary.latest {
            self.run
                .wait(self.stream.settings.wait_ledger_interval)
                .await;
            return Ok(seq);
        }
        if seq < boundary.oldest {
            if self.mode == Mode::Live || self.stream.archive.is_none() {
                return Err(too_old(seq, boundary.oldest));
            }
            let stop = progress::archive_stop(boundary.oldest, self.options.stop_ledger);
            return self.archive(seq, stop).await;
        }
        self.live(seq).await
    }
    async fn archive(&mut self, seq: u32, stop: u32) -> Result<u32> {
        let rpc = self
            .stream
            .archive
            .as_ref()
            .expect("checked archive connection");
        let ingestor = self
            .stream
            .history
            .as_ref()
            .ok_or_else(|| RPC_018.failure())?;
        let mut context = self.context(rpc);
        let result = ingestor.ingest_archive(&mut context, seq, stop).await;
        let handled = context.error_handled;
        match result {
            Ok(next) if !progress::progressing(seq, next, self.run.running()) => {
                Err(RPC_007.error("Archive ingestor did not advance"))
            }
            Ok(next) => Ok(next),
            Err(e) if self.mode == Mode::Auto && !handled => {
                self.recover(e, self.run.position(seq))
            }
            Err(e) => Err(e),
        }
    }
    fn context<'b>(&'b mut self, rpc: &'b RpcClient) -> IngestContext<'b, T> {
        IngestContext {
            rpc,
            settings: &self.stream.settings,
            options: &self.options,
            passphrase: self.stream.identity.as_deref(),
            run: &self.run,
            data: self.data,
            error_handled: false,
        }
    }
    fn recover(&self, error: ColibriError, seq: u32) -> Result<u32> {
        if self.options.allows_skip(&error, seq) {
            successor(seq)
        } else {
            Err(error)
        }
    }
    async fn live(&mut self, seq: u32) -> Result<u32> {
        let ingestor = self.stream.live.as_ref().ok_or_else(|| RPC_017.failure())?;
        let stop = self.options.stop_ledger;
        let status = ingestor
            .ingest_live(&mut self.context(&self.stream.rpc), seq, stop)
            .await;
        let status = match status {
            Ok(status) => status,
            Err(e) => return self.recover(e, seq),
        };
        let next = status.next_ledger;
        use progress::Delivery;
        match progress::delivery(seq, next, status.hit_stop_ledger) {
            Delivery::Regressed => return Err(RPC_007.error("Live ingestor moved backwards")),
            Delivery::Stopped => {
                self.run.signal.cancel();
                return Ok(next);
            }
            Delivery::Completed => self.options.checkpoint(seq).await?,
            Delivery::Unchanged => {}
        }
        self.run.resume(next);
        if self.run.running() && status.should_wait && !self.options.past_end(next) {
            self.pace(next).await?
        }
        Ok(next)
    }
    async fn pace(&mut self, next: u32) -> Result<()> {
        if self.mode == Mode::Auto && self.stream.settings.skip_ledger_wait_if_behind {
            let tip = window(&self.stream.rpc).await?.latest;
            if next < tip.saturating_sub(1) {
                return Ok(());
            }
        }
        self.run
            .wait(self.stream.settings.wait_ledger_interval)
            .await;
        Ok(())
    }
}
fn too_old(seq: u32, oldest: u32) -> ColibriError {
    RPC_014
        .error("Configure an archive RPC to access historical data")
        .with_data(json!({"ledger":seq,"oldest":oldest}))
}
