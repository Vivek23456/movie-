# CineHome

A lightweight, self-hosted movie streaming server built with **Rust, Axum, and Tokio**. Stream your locally stored video files through a web browser on your laptop or other devices connected to the same Wi-Fi network.

## Features

- List available movies automatically.
- Stream videos directly from local storage.
- HTML5 video player.
- Resume playback from the previous position on the same browser.
- Access the server from other devices on your local network.
- Lightweight backend powered by Rust and Axum.

## Tech Stack

- **Backend:** Rust
- **Web Framework:** Axum
- **Async Runtime:** Tokio
- **Static File Serving:** tower-http
- **Frontend:** HTML, CSS, JavaScript
- **Serialization:** Serde

## Project Structure

```text
local-movie-server/
├── movies/
│   └── .gitkeep
├── src/
│   └── main.rs
├── static/
│   └── index.html
├── Cargo.toml
├── Cargo.lock
└── .gitignore
```

## Getting Started

### 1. Prerequisites

Install Rust and Cargo:

https://rustup.rs/

### 2. Clone the repository

```bash
git clone https://github.com/Vivek23456/movie-.git
cd movie-
```

### 3. Add your video files

Place your legally obtained video files inside the `movies/` directory.

Supported extensions:

- MP4
- MKV
- WebM
- AVI
- MOV

*Note: Browser support varies by video format and codec. MP4 with H.264 video and AAC audio offers broad compatibility.*

### 4. Run the server

```bash
cargo run
```

The server starts on port `3000`.

### 5. Open CineHome

Visit:

```text
http://localhost:3000
```

To access it from another device on the same Wi-Fi network, find your laptop's IP address:

```bash
hostname -I
```

Then open:

```text
http://YOUR-LAPTOP-IP:3000
```

## API

### List Movies

```http
GET /api/movies
```

Returns a JSON list of available video files.

### Stream a Movie

```http
GET /movies/{filename}
```

Serves the requested video file.

## Running in Release Mode

Build an optimized executable:

```bash
cargo build --release
```

Run it:

```bash
./target/release/local-movie-server
```

## Security

CineHome is currently designed for use on a trusted local network.

- No user authentication is implemented.
- Do not expose the server directly to the public internet.
- Keep your video files out of GitHub; they are excluded through `.gitignore`.

## License

Choose a license before allowing others to reuse or distribute this project.
