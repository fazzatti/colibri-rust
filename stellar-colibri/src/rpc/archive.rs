use super::*;
use crate::http;
struct Archive(RpcClient);

/// Return a client that retries only `getLedgers` and `getEvents` on HTTP 429,
/// 502, 503 and 504 after one and two seconds. It never retries application
/// callbacks, decoding failures, or transaction submission.
pub fn with_archive_read_retries(client: RpcClient) -> RpcClient {
    RpcClient::with_transport(Archive(client))
}

#[async_trait]
impl RpcTransport for Archive {
    async fn request(&self, method: &str, params: Value) -> Result<Value> {
        if matches!(method, "getEvents" | "getLedgers") {
            for seconds in [1, 2] {
                match self.0.request(method, params.clone()).await {
                    Err(e) if transient(&e) => {
                        tokio::time::sleep(Duration::from_secs(seconds)).await
                    }
                    result => return result,
                }
            }
        }
        self.0.request(method, params).await
    }
}
fn transient(error: &crate::ColibriError) -> bool {
    error.is(http::STATUS)
        && matches!(
            error.data().and_then(|data| data["status"].as_u64()),
            Some(429 | 502 | 503 | 504)
        )
}
