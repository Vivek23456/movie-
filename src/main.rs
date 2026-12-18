
use axum::{
    extract::Json,
    http::StatusCode,
    routing::get,
    Router,
};
use serde::Serialize;
use std::path::Path;
use tokio::fs;
use tower_http::services::ServeDir;

#[derive(Serialize)]
struct Movie {
    name: String,
}

async fn list_movies()
    -> Result<Json<Vec<Movie>>, (StatusCode, String)>
{
    let mut directory = fs::read_dir("movies")
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let mut movies = Vec::new();

    while let Some(entry) = directory.next_entry()
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
    {
        let path = entry.path();

        if !path.is_file() {
            continue;
        }

        let is_video = path
            .extension()
            .and_then(|ext| ext.to_str())
            .is_some_and(|ext| {
                matches!(
                    ext.to_ascii_lowercase().as_str(),
                    "mp4" | "mkv" | "webm" | "avi" | "mov"
                )
            });

        if is_video {
            movies.push(Movie {
                name: entry.file_name().to_string_lossy().into_owned(),
            });
        }
    }

    movies.sort_by(|a, b| a.name.cmp(&b.name));

    Ok(Json(movies))
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/api/movies", get(list_movies))
        .nest_service("/movies", ServeDir::new("movies"))
        .fallback_service(ServeDir::new("static"));

    let listener = tokio::net::TcpListener::bind(
        "0.0.0.0:3000"
    )
    .await
    .unwrap();

    println!("Movie server running on port 3000");

    axum::serve(listener, app)
        .await
        .unwrap();
}
