use super::*;
impl StellarEnv {
    pub(crate) fn route(&self, method: &str, url: &url::Url, body: &[u8]) -> (u16, Value) {
        match (method, url.path()) {
            ("POST", "/rpc") => self.post_rpc(url, body),
            ("GET" | "POST", "/friendbot") => {
                let address = url
                    .query_pairs()
                    .find(|(k, _)| k == "addr")
                    .and_then(|(_, v)| v.parse::<AccountId>().ok());
                match address.and_then(|a| self.fund(&a).ok()) {
                    Some(a) => (
                        200,
                        json!({"successful":true,"account_id":a.account_id.to_string()}),
                    ),
                    None => (400, json!({"detail":"invalid Friendbot address"})),
                }
            }
            (_, "/rpc" | "/friendbot") => (405, json!({"error":"method not allowed"})),
            _ => (404, json!({"error":"endpoint not found"})),
        }
    }
    fn post_rpc(&self, url: &url::Url, body: &[u8]) -> (u16, Value) {
        let Ok(request) = serde_json::from_slice::<Value>(body) else {
            return (
                200,
                json!({"jsonrpc":"2.0","id":null,"error":{"code":-32700,"message":"parse error"}}),
            );
        };
        let discovery = request["method"] == "getNetwork";
        let Ok(mut v) = self.json_rpc(request) else {
            return (503, json!({"error":"transport failure"}));
        };
        if discovery && v.get("result").is_some() {
            v["result"]["friendbotUrl"] =
                format!("{}/friendbot", url.origin().ascii_serialization()).into()
        }
        (200, v)
    }
}
