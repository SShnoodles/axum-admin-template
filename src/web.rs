use axum::{
    body::Bytes,
    http::{header, StatusCode, Uri},
    response::{IntoResponse, Response},
    Json,
};
use rust_embed::RustEmbed;
use serde_json::json;

#[derive(RustEmbed)]
#[folder = "web/dist/"]
struct Assets;

pub async fn serve_embedded(uri: Uri) -> Response {
    let path = uri.path().trim_start_matches('/');

    if path == "api" || path.starts_with("api/") {
        return (
            StatusCode::NOT_FOUND,
            Json(json!({
                "success": false,
                "message": "API endpoint not found",
            })),
        )
            .into_response();
    }

    if !path.is_empty() {
        if let Some(file) = Assets::get(path) {
            return build_file_response(path, file);
        }

        let last_segment = path.rsplit('/').next().unwrap_or("");
        if last_segment.contains('.') {
            return (StatusCode::NOT_FOUND, "Not Found").into_response();
        }
    }

    match Assets::get("index.html") {
        Some(index) => build_file_response("index.html", index),
        None => (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Embedded frontend is missing. Run `pnpm build` in web/ before compiling.",
        )
            .into_response(),
    }
}

fn build_file_response(path: &str, file: rust_embed::EmbeddedFile) -> Response {
    let mime = mime_guess::from_path(path).first_or_octet_stream();
    let cache_control = if path.starts_with("assets/") {
        "public, max-age=31536000, immutable"
    } else {
        "no-cache"
    };
    let body = match file.data {
        std::borrow::Cow::Borrowed(bytes) => Bytes::from_static(bytes),
        std::borrow::Cow::Owned(vec) => Bytes::from(vec),
    };

    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, mime.as_ref())
        .header(header::CACHE_CONTROL, cache_control)
        .body(body.into())
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}
