use vercel_runtime::{Body, Error, Request, Response, StatusCode};

pub async fn handler(_req: Request) -> Result<Response<Body>, Error> {
    tracing::info!("Foo Request {}", _req.uri());
    println!("Foo Request {}", _req.uri());
    Ok(Response::builder()
        .status(StatusCode::OK)
        .header("Content-Type", "text/plain")
        .body(Body::Text("Route is /foo".into()))?)
}
