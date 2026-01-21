use axum::{
    extract::{Path, State},
    response::{Html, IntoResponse, Response},
    routing::get,
    Router,
    Json,
};
use axum::http::StatusCode;
use std::sync::Arc;
use rand::seq::SliceRandom;
use tower_http::trace::TraceLayer;

mod github;
mod process;

use github::GithubClient;

struct AppState {
    client: GithubClient,
}

#[tokio::main]
async fn main() {
    // Load .env
    dotenvy::dotenv().ok();

    // Initialize tracing
    tracing_subscriber::fmt::init();

    let client = GithubClient::new().expect("Failed to create GitHub client");
    let state = Arc::new(AppState { client });

    let app = Router::new()
        .route("/", get(index))
        .route("/:owner/:repo/*path", get(handle_repo_request))
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    let port = std::env::var("PORT").unwrap_or_else(|_| "8080".to_string());
    let addr = format!("0.0.0.0:{}", port);

    tracing::info!("Listening on {}", addr);
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn index() -> Html<&'static str> {
    Html(include_str!("../templates/index.html"))
}

async fn handle_repo_request(
    State(state): State<Arc<AppState>>,
    Path((owner, repo, path)): Path<(String, String, String)>,
) -> Response {
    if path.ends_with("/list") {
        // Handle list request
        // Remove "/list" suffix.
        let real_path = path.strip_suffix("/list").unwrap_or(&path).trim_end_matches('/');
        return list_images_logic(state, owner, repo, real_path.to_string()).await;
    }

    // Handle image request
    get_random_image_logic(state, owner, repo, path).await
}

async fn list_images_logic(
    state: Arc<AppState>,
    owner: String,
    repo: String,
    path: String,
) -> Response {
    match state.client.get_repo_images(&owner, &repo, &path).await {
        Ok(images) => Json(images).into_response(),
        Err(e) => {
            tracing::error!("Error fetching images: {:?}", e);
            (StatusCode::NOT_FOUND, "Cannot get images from github api!").into_response()
        }
    }
}

async fn get_random_image_logic(
    state: Arc<AppState>,
    owner: String,
    repo: String,
    path: String,
) -> Response {
    let images = match state.client.get_repo_images(&owner, &repo, &path).await {
        Ok(imgs) => imgs,
        Err(e) => {
             tracing::error!("Error fetching images: {:?}", e);
             return (StatusCode::NOT_FOUND, "not found").into_response();
        }
    };

    if images.is_empty() {
        return (StatusCode::TEMPORARY_REDIRECT, "/").into_response();
    }

    let random_url = images.choose(&mut rand::thread_rng()).unwrap();

    match state.client.download_image(random_url).await {
        Ok(bytes) => {
            // Offload CPU-intensive task
            let res = tokio::task::spawn_blocking(move || {
                process::process_image(&bytes)
            }).await;

            match res {
                Ok(Ok(processed)) => {
                    ([
                        (axum::http::header::CONTENT_TYPE, "image/jpeg"),
                        (axum::http::header::CACHE_CONTROL, "no-cache, no-store, must-revalidate"),
                        (axum::http::header::PRAGMA, "no-cache"),
                        (axum::http::header::EXPIRES, "0"),
                    ], processed).into_response()
                },
                Ok(Err(e)) => {
                    tracing::error!("Error processing image: {:?}", e);
                    (StatusCode::INTERNAL_SERVER_ERROR, "Error processing image").into_response()
                },
                Err(e) => {
                    tracing::error!("Task join error: {:?}", e);
                    (StatusCode::INTERNAL_SERVER_ERROR, "Internal server error").into_response()
                }
            }
        },
        Err(e) => {
            tracing::error!("Error downloading image: {:?}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, "Error downloading image").into_response()
        }
    }
}
