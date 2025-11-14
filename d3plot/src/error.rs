//! Error types for d3plot operations

use std::io;
use thiserror::Error;

/// Result type for d3plot operations
pub type Result<T> = std::result::Result<T, D3plotError>;

/// Errors that can occur when reading d3plot files
#[derive(Error, Debug)]
pub enum D3plotError {
    /// I/O error occurred while reading the file
    #[error("I/O error: {0}")]
    Io(#[from] io::Error),

    /// Invalid file format or corrupted data
    #[error("Invalid file format: {0}")]
    InvalidFormat(String),

    /// Unsupported file version
    #[error("Unsupported file version: {0}")]
    UnsupportedVersion(String),

    /// File not found
    #[error("File not found: {0}")]
    FileNotFound(String),

    /// Unexpected end of file
    #[error("Unexpected end of file")]
    UnexpectedEof,

    /// Invalid header data
    #[error("Invalid header: {0}")]
    InvalidHeader(String),

    /// Invalid geometry data
    #[error("Invalid geometry: {0}")]
    InvalidGeometry(String),

    /// Invalid state data
    #[error("Invalid state data: {0}")]
    InvalidState(String),

    /// Index out of bounds
    #[error("Index out of bounds: {0}")]
    IndexOutOfBounds(String),

    /// Invalid element type
    #[error("Invalid element type: {0}")]
    InvalidElementType(i32),

    /// Data size mismatch
    #[error("Data size mismatch: expected {expected}, got {actual}")]
    DataSizeMismatch { expected: usize, actual: usize },

    /// Parse error
    #[error("Parse error: {0}")]
    ParseError(String),
}

impl D3plotError {
    /// Create a new invalid format error
    pub fn invalid_format(msg: impl Into<String>) -> Self {
        D3plotError::InvalidFormat(msg.into())
    }

    /// Create a new unsupported version error
    pub fn unsupported_version(msg: impl Into<String>) -> Self {
        D3plotError::UnsupportedVersion(msg.into())
    }

    /// Create a new invalid header error
    pub fn invalid_header(msg: impl Into<String>) -> Self {
        D3plotError::InvalidHeader(msg.into())
    }

    /// Create a new invalid geometry error
    pub fn invalid_geometry(msg: impl Into<String>) -> Self {
        D3plotError::InvalidGeometry(msg.into())
    }

    /// Create a new invalid state error
    pub fn invalid_state(msg: impl Into<String>) -> Self {
        D3plotError::InvalidState(msg.into())
    }

    /// Create a new parse error
    pub fn parse_error(msg: impl Into<String>) -> Self {
        D3plotError::ParseError(msg.into())
    }
}
