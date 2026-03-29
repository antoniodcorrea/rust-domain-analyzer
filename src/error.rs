use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
  #[error("io: {0}")]
  Io(#[from] std::io::Error),
  #[error("database: {0}")]
  Database(#[from] tokio_postgres::Error),
  #[error("config: missing env var {0}")]
  Config(String),
}

pub type Result<T> = std::result::Result<T, AppError>;
