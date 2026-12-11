use axum::http::StatusCode;

pub enum AppError {
    PoolError(String),
    AbstractError(String)
}

impl AppError{
    pub fn msg(&self) -> String{ 
        match self {
            AppError::PoolError(msg) => format!("Pool error: {}", msg),
            AppError::AbstractError(msg) => format!("Abstract error: {}", msg),
        }
    }
}

impl axum::response::IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        (StatusCode::INTERNAL_SERVER_ERROR, self.msg()).into_response()
    }
}