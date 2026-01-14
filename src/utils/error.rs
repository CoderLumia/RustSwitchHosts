use thiserror::Error;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("File operation error: {0}")]
    FileOperation(String),

    #[error("Parse error: {0}")]
    Parse(String),

    #[error("Permission error: {0}")]
    Permission(String),

    #[error("Data error: {0}")]
    Data(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
}

impl From<AppError> for String {
    fn from(error: AppError) -> Self {
        error.to_string()
    }
}
