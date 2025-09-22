use serde_json::json;
use vercel_runtime::{Body, Error, Request, Response, StatusCode};

pub async fn handler(_req: Request) -> Result<Response<Body>, Error> {
    tracing::info!("Hello Request {}", _req.uri());
    println!("Hello Request {}", _req.uri());
    Ok(Response::builder()
        .status(StatusCode::OK)
        .header("Content-Type", "application/json")
        .body(json!({ "message": "Hello from Rust on Vercel" }).to_string().into())?)
}
