use axum::http::{
    Method,
    header::{ACCEPT, CONTENT_TYPE},
};
use tower_http::cors::CorsLayer;

// TODO: Get cors from config
pub fn get_cors() -> CorsLayer {
    let origins = ["http://localhost:5173".parse().unwrap()];
    CorsLayer::new()
        .allow_origin(origins)
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([CONTENT_TYPE, ACCEPT])
        .allow_credentials(true)
}
