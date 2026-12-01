use crate::client::BybitClient;
use crate::error::Result;
use crate::models::ins::QueryConnectionLimitResponse;

impl BybitClient {
    pub async fn query_connection_limit(&self) -> Result<QueryConnectionLimitResponse> {
        self.get("/v5/ins/connection-limit", &[]).await
    }
}
