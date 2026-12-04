//! Error unificado del backend. Se serializa como string para que el frontend
//! reciba mensajes legibles al usar `invoke`.

use serde::Serialize;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("error de base de datos: {0}")]
    Db(#[from] rusqlite::Error),

    #[error("error de conexión a la base de datos: {0}")]
    Pool(#[from] r2d2::Error),

    #[error("error de E/S: {0}")]
    Io(#[from] std::io::Error),

    #[error("error de serialización: {0}")]
    Json(#[from] serde_json::Error),

    #[error("no encontrado: {0}")]
    NotFound(String),

    #[error("validación: {0}")]
    Validation(String),

    #[error(
        "stock insuficiente para '{medicamento}': solicitado {solicitado}, disponible {disponible}"
    )]
    StockInsuficiente {
        medicamento: String,
        solicitado: i64,
        disponible: i64,
    },

    #[error("{0}")]
    Internal(String),
}

impl Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

pub type AppResult<T> = Result<T, AppError>;
