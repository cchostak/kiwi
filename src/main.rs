mod handlers;
mod models;
mod routes;

use axum::Router;
use etcd_client::Client as EtcdClient;
use tokio::net::TcpListener;
use tracing::info;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;
use tower_http::cors::{Any, CorsLayer};

#[derive(OpenApi)]
#[openapi(
    paths(
        handlers::health::health_check,
        handlers::users::get_user,
        handlers::users::create_user,
    ),
    components(
        schemas(
            models::health::HealthResponse,
            models::users::User,
            models::users::CreateUserRequest
        )
    ),
    tags(
        (name = "kiwi", description = "Kiwi API framework example")
    )
)]
struct ApiDoc;

#[derive(Clone)]
pub struct AppState {
    pub etcd: EtcdClient,
}

#[tokio::main]
async fn main() {
    // Initialize tracing
    tracing_subscriber::fmt::init();

    // Connect to etcd
    let etcd_url = std::env::var("ETCD_URL").unwrap_or_else(|_| "http://localhost:2379".to_string());
    let etcd_client = EtcdClient::connect([etcd_url], None)
        .await
        .expect("Failed to connect to etcd");

    let state = AppState { etcd: etcd_client };

    // Generate OpenAPI schema
    let openapi = ApiDoc::openapi();

    // Configure CORS
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    // Build the application with routes and Swagger UI
    let app = Router::new()
        .merge(SwaggerUi::new("/docs").url("/api-docs/openapi.json", openapi))
        .merge(routes::app_router(state))
        .layer(cors);

    // Run the server
    let listener = TcpListener::bind("0.0.0.0:8000").await.unwrap();
    info!("Server listening on {}", listener.local_addr().unwrap());
    info!("Swagger UI available at http://localhost:8000/docs");
    
    axum::serve(listener, app).await.unwrap();
}
