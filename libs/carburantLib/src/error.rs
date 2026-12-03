use std::io;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum DataError {
    #[error("I/O error: {0}")]
    Io(#[from] io::Error),

    #[error("HTTP request failed: {0}")]
    Reqwest(#[from] reqwest::Error),

    #[error("invalid JSON data: {0}")]
    Serde(#[from] serde_json::Error),

    #[error("empty HTTP response")]
    EmptyResponse,
}

#[derive(Error, Debug)]
pub enum SearchError {
    #[error("Failed to search data : {0}")]
    DataError(#[from] DataError),
    #[error("Invalid data format: {0}")]
    InvalidData(String),
    #[error("Invalid search parameter: {0}")]
    InvalidParameter(String),
}