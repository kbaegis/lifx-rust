//! Network layer for LIFX protocol
//!
//! Handles UDP transport and device discovery

pub mod transport;
pub mod discovery;

pub use transport::Transport;
pub use discovery::discover_devices;

/// LIFX UDP port
pub const LIFX_PORT: u16 = 56700;
