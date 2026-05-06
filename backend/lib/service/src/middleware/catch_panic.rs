use axum::{
    body::Body,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use tower_http::catch_panic::ResponseForPanic;

use crate::error::ErrorResponse;

#[derive(Clone)]
pub struct CatchPanicHandler;

impl ResponseForPanic for CatchPanicHandler {
    type ResponseBody = Body;

    fn response_for_panic(
        &mut self,
        err: Box<dyn std::any::Any + Send + 'static>,
    ) -> Response<Self::ResponseBody> {
        if let Some(message) = err.downcast_ref::<&'static str>() {
            message.to_string()
        } else if let Some(message) = err.downcast_ref::<String>() {
            message.to_owned()
        } else {
            format!("{err:?}")
        };

        ErrorResponse::builder()
            .status_code(StatusCode::INTERNAL_SERVER_ERROR)
            .error_code("CatchPanic")
            .into_response()
    }
}
