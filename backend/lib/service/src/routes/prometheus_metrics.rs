// use prometheus::{Encoder, TextEncoder};
//
// pub async fn prometheus_metrics() -> impl IntoResponse {
//     let encoder = TextEncoder::new();
//     let mut buffer = Vec::new();
//     if let Err(error) = encoder.encode(&prometheus::gather(), &mut buffer) {
//         tracing::error!("Could not encode prometheus metrics: {error:?}");
//         return (StatusCode::INTERNAL_SERVER_ERROR, "".to_string());
//     };
//     match String::from_utf8(buffer) {
//         Ok(metrics) => (StatusCode::OK, metrics),
//         Err(error) => {
//             tracing::error!("Could not convert prometheus buffer: {error:?}");
//             (StatusCode::INTERNAL_SERVER_ERROR, "".to_string())
//         }
//     }
// }
