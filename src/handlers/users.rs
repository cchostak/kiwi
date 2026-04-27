use axum::{extract::{Path, State}, Json, http::StatusCode};
use crate::models::users::{User, CreateUserRequest};
use crate::AppState;
use uuid::Uuid;

/// Get a user by ID
#[utoipa::path(
    get,
    path = "/api/v1/users/{id}",
    params(
        ("id" = String, Path, description = "User ID")
    ),
    responses(
        (status = 200, description = "User found", body = User)
    )
)]
pub async fn get_user(
    State(mut state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<User>, StatusCode> {
    let key = format!("user:{}", id);
    let resp = state.etcd.get(key, None).await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    if let Some(kv) = resp.kvs().first() {
        let user: User = serde_json::from_slice(kv.value()).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
        Ok(Json(user))
    } else {
        Err(StatusCode::NOT_FOUND)
    }
}

/// Create a new user
#[utoipa::path(
    post,
    path = "/api/v1/users",
    request_body = CreateUserRequest,
    responses(
        (status = 201, description = "User created successfully", body = User)
    )
)]
pub async fn create_user(
    State(mut state): State<AppState>,
    Json(payload): Json<CreateUserRequest>,
) -> Result<(StatusCode, Json<User>), StatusCode> {
    let id = Uuid::new_v4().to_string();
    
    let user = User {
        id: id.clone(),
        username: payload.username,
        email: payload.email,
    };
    
    let value = serde_json::to_string(&user).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let key = format!("user:{}", id);
    
    state.etcd.put(key, value, None).await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    Ok((StatusCode::CREATED, Json(user)))
}
