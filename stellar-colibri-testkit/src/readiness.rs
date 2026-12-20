use crate::{
    Docker, NetworkDetails, QuickstartError, QuickstartError::Readiness, QuickstartOptions,
    QuickstartResult, docker::inspect,
};
use stellar_colibri::http::{HttpClient, Request, Response, Url};
use tokio::time::{Duration, Instant, sleep, timeout_at};

fn failure(e: impl ToString) -> QuickstartError {
    Readiness(e.to_string())
}
impl From<stellar_colibri::ColibriError> for QuickstartError {
    fn from(e: stellar_colibri::ColibriError) -> Self {
        failure(e)
    }
}
async fn request(http: &HttpClient, mut req: Request) -> QuickstartResult<Response> {
    req.timeout = Duration::from_secs(5);
    req.max_bytes = 1024 * 1024;
    http.send(req).await.map_err(failure)
}
async fn get(client: &HttpClient, url: &str, friendbot: bool) -> QuickstartResult<()> {
    let endpoint = Url::parse(url).map_err(failure)?;
    let status = request(client, Request::get(endpoint)).await?.status;
    if status == 200 || (friendbot && status == 400) {
        return Ok(());
    }
    Err(failure(format!("{url} returned HTTP {status}")))
}
async fn rpc(client: &HttpClient, url: &str) -> QuickstartResult<()> {
    let endpoint = Url::parse(url).map_err(failure)?;
    let req = Request::post_json(
        endpoint,
        &serde_json::json!({"jsonrpc":"2.0","id":1,"method":"getHealth"}),
    );
    let response = request(client, req).await?.require_success()?;
    let data = response.json()?;
    if data["result"]["status"] == "healthy" {
        Ok(())
    } else {
        Err(failure("RPC is not healthy"))
    }
}
impl NetworkDetails {
    /// Probe each advertised service once, in dependency order. This neither
    /// creates accounts nor requires any ledger transactions.
    pub async fn check_readiness(&self, client: &HttpClient) -> QuickstartResult<()> {
        if let Some(url) = &self.horizon_url {
            get(client, url, false).await?;
        }
        if let Some(url) = &self.rpc_url {
            rpc(client, url).await?;
        }
        if let Some(url) = &self.friendbot_url {
            get(client, url, true).await?;
        }
        if let Some(url) = &self.lab_url {
            get(client, url, false).await?;
        }
        if let Some(url) = &self.ledger_meta_url {
            get(client, &format!("{url}/.config.json"), false).await?;
        }
        Ok(())
    }
}
async fn probe(
    docker: &dyn Docker,
    info: &crate::docker::ContainerInspectInfo,
    options: &QuickstartOptions,
    http: &HttpClient,
) -> QuickstartResult<()> {
    if !options.wait_for_services {
        return Ok(());
    }
    let base = format!("http://{}:{}", docker.published_host(), info.port()?);
    options.network_details(&base).check_readiness(http).await
}
pub(crate) async fn wait(
    docker: &dyn Docker,
    id: &str,
    options: &QuickstartOptions,
    http: &HttpClient,
) -> QuickstartResult<()> {
    let deadline = Instant::now()
        .checked_add(options.timeout)
        .ok_or_else(|| failure("readiness timeout too large"))?;
    let mut last_error = "no response".to_owned();
    while Instant::now() < deadline {
        let result = timeout_at(deadline, inspect(docker, id))
            .await
            .map_err(failure)?;
        match result {
            Ok(info) if !info.state.running => {
                return Err(failure(format!("container {id} is {}", info.state.status)));
            }
            Ok(info) => match timeout_at(deadline, probe(docker, &info, options, http)).await {
                Ok(Ok(())) => return Ok(()),
                Ok(Err(e)) => last_error = e.to_string(),
                Err(_) => break,
            },
            Err(e) => last_error = e.to_string(),
        }
        sleep(Duration::from_secs(1).min(deadline.saturating_duration_since(Instant::now()))).await;
    }
    Err(failure(format!(
        "Quickstart {id} timed out after {:?}: {last_error}",
        options.timeout
    )))
}
