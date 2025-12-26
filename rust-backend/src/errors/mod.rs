use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("Erreur d'authentification: {0}")]
    AuthError(String),

    #[error("Non autorisé")]
    Unauthorized,

    #[error("Accès refusé")]
    Forbidden,

    #[error("Ressource non trouvée: {0}")]
    NotFound(String),

    #[error("Conflit: {0}")]
    Conflict(String),

    #[error("Données invalides: {0}")]
    ValidationError(String),

    #[error("Erreur de base de données: {0}")]
    DatabaseError(String),

    #[error("Erreur interne du serveur")]
    InternalServerError,

    #[error("Erreur Stripe: {0}")]
    StripeError(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, error_message) = match &self {
            AppError::AuthError(msg) => (StatusCode::UNAUTHORIZED, msg.clone()),
            AppError::Unauthorized => (StatusCode::UNAUTHORIZED, "Non autorisé".to_string()),
            AppError::Forbidden => (StatusCode::FORBIDDEN, "Accès refusé".to_string()),
            AppError::NotFound(msg) => (StatusCode::NOT_FOUND, msg.clone()),
            AppError::Conflict(msg) => (StatusCode::CONFLICT, msg.clone()),
            AppError::ValidationError(msg) => (StatusCode::BAD_REQUEST, msg.clone()),
            AppError::DatabaseError(msg) => (StatusCode::INTERNAL_SERVER_ERROR, msg.clone()),
            AppError::InternalServerError => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Erreur interne du serveur".to_string(),
            ),
            AppError::StripeError(msg) => (StatusCode::BAD_REQUEST, msg.clone()),
        };

        let body = Json(json!({
            "error": true,
            "message": error_message,
            "code": status.as_u16()
        }));

        (status, body).into_response()
    }
}

impl From<diesel::result::Error> for AppError {
    fn from(err: diesel::result::Error) -> Self {
        match err {
            diesel::result::Error::NotFound => {
                AppError::NotFound("Ressource non trouvée".to_string())
            }
            diesel::result::Error::DatabaseError(
                diesel::result::DatabaseErrorKind::UniqueViolation,
                info,
            ) => AppError::Conflict(format!("Entrée dupliquée: {}", info.message())),
            _ => AppError::DatabaseError(err.to_string()),
        }
    }
}

impl From<r2d2::Error> for AppError {
    fn from(err: r2d2::Error) -> Self {
        AppError::DatabaseError(format!("Erreur de connexion: {}", err))
    }
}

impl From<jsonwebtoken::errors::Error> for AppError {
    fn from(err: jsonwebtoken::errors::Error) -> Self {
        AppError::AuthError(format!("Erreur JWT: {}", err))
    }
}

impl From<argon2::password_hash::Error> for AppError {
    fn from(_err: argon2::password_hash::Error) -> Self {
        AppError::AuthError("Erreur de hachage du mot de passe".to_string())
    }
}

pub type AppResult<T> = Result<T, AppError>;
