use axum::{routing::{get, post}, Router};
use crate::handlers::{health::health_check, users::{get_user, create_user}};
use crate::AppState;

pub fn app_router(state: AppState) -> Router {
    Router::new()
        .route("/api/v1/health", get(health_check))
        .route("/api/v1/users", post(create_user))
        .route("/api/v1/users/:id", get(get_user))
        .with_state(state)
}
