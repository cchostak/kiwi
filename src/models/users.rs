use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Serialize, Deserialize, ToSchema, Clone)]
pub struct User {
    pub id: String,
    pub username: String,
    pub email: String,
}

#[derive(Serialize, Deserialize, ToSchema, Clone)]
pub struct CreateUserRequest {
    pub username: String,
    pub email: String,
}
