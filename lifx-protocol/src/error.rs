//! Error types for LIFX protocol operations

use thiserror::Error;

/// Result type alias using our Error type
pub type Result<T> = std::result::Result<T, Error>;

/// Errors that can occur during LIFX protocol operations
#[derive(Error, Debug)]
pub enum Error {
    /// Network I/O error
    #[error("Network error: {0}")]
    Network(#[from] std::io::Error),
    
    /// Device discovery timeout
    #[error("Discovery timeout: no devices found")]
    DiscoveryTimeout,
    
    /// Device not found
    #[error("Device not found: {0}")]
    DeviceNotFound(String),
    
    /// Invalid MAC address format
    #[error("Invalid MAC address: {0}")]
    InvalidMacAddress(String),
    
    /// Invalid color value
    #[error("Invalid color value: {0}")]
    InvalidColor(String),
    
    /// Invalid message format
    #[error("Invalid message format: {0}")]
    InvalidMessage(String),
    
    /// Message too short
    #[error("Message too short: expected at least {expected} bytes, got {actual}")]
    MessageTooShort { expected: usize, actual: usize },
    
    /// Invalid message type
    #[error("Invalid message type: {0}")]
    InvalidMessageType(u16),
    
    /// Device communication timeout
    #[error("Device communication timeout")]
    Timeout,
    
    /// Invalid power state
    #[error("Invalid power state: {0}")]
    InvalidPowerState(String),
    
    /// Product not found
    #[error("Unknown product: vendor={vendor}, product={product}")]
    UnknownProduct { vendor: u32, product: u32 },
    
    /// UTF-8 conversion error
    #[error("UTF-8 conversion error: {0}")]
    Utf8Error(#[from] std::string::FromUtf8Error),
}
