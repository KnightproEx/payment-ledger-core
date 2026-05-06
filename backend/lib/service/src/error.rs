use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Database connection is not writable")]
    NotWritableDatabase,

    #[error("Missing {0} config")]
    MissingConfig(&'static str),

    #[error(transparent)]
    ConfigError(#[from] config::ConfigError),

    // #[error(transparent)]
    // InternalError(#[from] stable_eyre::Report),
    #[error("Invalid argument: '{0}'")]
    InvalidArgument(String),

    #[error("Invalid scheduled job: '{0}'")]
    InvalidScheduledJob(String),

    #[error(transparent)]
    IoError(#[from] std::io::Error),

    #[error(transparent)]
    JoinTaskError(#[from] tokio::task::JoinError),
    // #[error(transparent)]
    // KafkaError(#[from] kafka::Error),
    //
    // #[error(transparent)]
    // OtelError(#[from] otel::Error),
    //
    // #[error(transparent)]
    // ScheduledJobError(#[from] scheduled_job::Error),
    //
    #[error(transparent)]
    SerdeYamlError(#[from] serde_yaml::Error),

    #[error(transparent)]
    SqlxError(#[from] sqlx::Error),
}

// impl Error {
//     pub fn invalid_scheduled_job(message: impl Into<String>) -> Self {
//         Self::InvalidScheduledJob(message.into())
//     }
//
//     pub fn invalid_argument(message: impl Into<String>) -> Self {
//         Self::InvalidArgument(message.into())
//     }
// }

#[derive(Debug)]
pub struct ErrorResponse {
    status_code: StatusCode,
    error_response: ErrorResponseBody,
}

impl Default for ErrorResponse {
    fn default() -> Self {
        Self {
            status_code: StatusCode::BAD_REQUEST,
            error_response: ErrorResponseBody {
                error_code: ErrorCode::Unknown,
                message: ErrorMessage::default(),
            },
        }
    }
}

impl ErrorResponse {
    pub fn builder() -> Self {
        Self::default()
    }

    pub fn status_code(mut self, status_code: StatusCode) -> Self {
        self.status_code = status_code;
        self
    }

    pub fn error_code(mut self, error_code: impl Into<ErrorCode>) -> Self {
        self.error_response.error_code = error_code.into();
        self
    }

    pub fn message(mut self, message: ErrorMessage) -> Self {
        self.error_response.message = message;
        self
    }
}

impl IntoResponse for ErrorResponse {
    fn into_response(self) -> Response {
        (self.status_code, Json(self.error_response)).into_response()
    }
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub enum ErrorCode {
    Internal,
    Unknown,
    #[serde(untagged)]
    Other(String),
}

impl<T: Into<String>> From<T> for ErrorCode {
    fn from(value: T) -> Self {
        Self::Other(value.into())
    }
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub enum ErrorMessage {
    #[serde(rename_all = "camelCase")]
    Generic {
        title: String,
        description: Option<String>,
    },
}

impl Default for ErrorMessage {
    fn default() -> Self {
        Self::Generic {
            title: "Something went wrong!".to_string(),
            description: Some(
                "Sorry, an internal error occured. Please try again later, or contact support if this issue persists.".to_string(),
            ),
        }
    }
}

impl std::fmt::Display for ErrorMessage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let message = match self {
            Self::Generic {
                title,
                description: Some(description),
            } => {
                format!("{title} - {description}")
            }
            Self::Generic { title, .. } => title.to_owned(),
        };
        write!(f, "{message}")
    }
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct ErrorResponseBody {
    pub error_code: ErrorCode,
    pub message: ErrorMessage,
}
