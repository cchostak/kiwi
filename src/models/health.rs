use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Serialize, Deserialize, ToSchema, Clone)]
pub struct HealthResponse {
    /// The status of the API
    pub status: String,
    /// Detailed message
    pub message: String,
}
