


use std::process::Stdio;
use tokio::time::{sleep,Duration};
use axum::{
    extract::{Json, Path as AxumPath},
    http::StatusCode,
    routing::get,
    Router,
};
use serde::Serialize;
use serde_json::Value;
use std::path::Path;
use tokio::{fs, process::Command};
use tower_http::services::ServeDir;

#[derive(Serialize)]
struct Movie {
    name: String,
}

#[derive(Serialize)]

struct HlsResponse{
    playlist_url:String,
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

async fn probe_movie(
    AxumPath(name): AxumPath<String>,
) -> Result<Json<Value>, (StatusCode, String)> {

    // Prevent directory traversal.
    if Path::new(&name)
        .file_name()
        .and_then(|n| n.to_str()) != Some(name.as_str())
    {
        return Err((
            StatusCode::BAD_REQUEST,
            "Invalid movie filename".to_string(),
        ));
    }

    let path = Path::new("movies").join(&name);

    let metadata = fs::metadata(&path)
        .await
        .map_err(|e| (StatusCode::NOT_FOUND, e.to_string()))?;

    if !metadata.is_file() {
        return Err((
            StatusCode::NOT_FOUND,
            "Movie not found".to_string(),
        ));
    }

    let output = Command::new("ffprobe")
        .args([
            "-v", "error",
            "-show_entries",
            "format=format_name,duration:stream=index,codec_type,codec_name,profile:stream_disposition=attached_pic",
            "-of", "json",
        ])
        .arg(&path)
        .output()
        .await
        .map_err(|e| (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Could not start FFprobe: {e}"),
        ))?;

    if !output.status.success() {
        return Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            String::from_utf8_lossy(&output.stderr).into_owned(),
        ));
    }

    let result: Value = serde_json::from_slice(&output.stdout)
        .map_err(|e| (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Could not parse FFprobe output: {e}"),
        ))?;

    Ok(Json(result))
}



async fn start_hls(
    AxumPath(name): AxumPath<String>,
) -> Result<Json<HlsResponse>, (StatusCode, String)> {

    // Validate filename.
    if Path::new(&name)
        .file_name()
        .and_then(|n| n.to_str()) != Some(name.as_str())
    {
        return Err((
            StatusCode::BAD_REQUEST,
            "Invalid filename".to_string(),
        ));
    }

    let input = Path::new("movies").join(&name);

    let metadata = fs::metadata(&input)
        .await
        .map_err(|e| (StatusCode::NOT_FOUND, e.to_string()))?;

    if !metadata.is_file() {
        return Err((
            StatusCode::NOT_FOUND,
            "Movie not found".to_string(),
        ));
    }

    // Create a filesystem-safe ID from the filename.
    let id: String = name
        .as_bytes()
        .iter()
        .map(|b| format!("{:02x}", b))
        .collect();

    let output_dir = Path::new("hls").join(&id);

    fs::create_dir_all(&output_dir)
        .await
        .map_err(|e| (
            StatusCode::INTERNAL_SERVER_ERROR,
            e.to_string(),
        ))?;

    let playlist = output_dir.join("index.m3u8");

    // Don't start another transcode if the playlist already exists.
    if !playlist.exists() {

        let segment_pattern =
            output_dir.join("segment_%05d.ts");

        let mut child = Command::new("ffmpeg")
            .args([
                "-hide_banner",
                "-loglevel", "error",
                "-y",
                "-i",
            ])
            .arg(&input)
            .args([
                "-map", "0:v:0",
                "-map", "0:a:0?",
                "-c:v", "h264_nvenc",
                "-preset", "p4",
                "-c:a", "aac",
                "-b:a", "160k",
                "-ac", "2",
                "-f", "hls",
                "-hls_time", "6",
                "-hls_playlist_type", "event",
                "-hls_flags", "independent_segments",
                "-hls_segment_filename",
            ])
            .arg(&segment_pattern)
            .arg(&playlist)
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Could not start FFmpeg: {e}"),
            ))?;

        // Wait until FFmpeg creates the first playlist.
        let mut ready = false;

        for _ in 0..100 {
            if playlist.exists() {
                ready = true;
                break;
            }

            if let Some(result) = child.try_wait()
                .map_err(|e| (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    e.to_string(),
                ))?
            {
                if !result.success() {
                    return Err((
                        StatusCode::INTERNAL_SERVER_ERROR,
                        "FFmpeg failed to generate HLS".to_string(),
                    ));
                }
            }

            sleep(Duration::from_millis(100)).await;
        }

        if !ready {
            return Err((
                StatusCode::GATEWAY_TIMEOUT,
                "FFmpeg did not create the playlist in time".to_string(),
            ));
        }
    }

    Ok(Json(HlsResponse {
        playlist_url: format!("/hls/{}/index.m3u8", id),
    }))
}


#[tokio::main]
async fn main() {
    let app = Router::new()
    .route("/api/movies", get(list_movies))
    .route("/api/probe/{name}", get(probe_movie))
    .route("/api/hls/{name}", get(start_hls))
    .nest_service("/movies", ServeDir::new("movies"))
    .nest_service("/hls", ServeDir::new("hls"))
    .fallback_service(ServeDir::new("static"));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .unwrap();

    println!("CineHome running at http://localhost:3000");

    axum::serve(listener, app)
        .await
        .unwrap();
}
