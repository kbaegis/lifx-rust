//! LIFX LAN Protocol Implementation
//!
//! This crate provides a complete implementation of the LIFX LAN protocol for
//! controlling LIFX devices over a local network.
//!
//! # Architecture
//!
//! - `message`: Protocol message structures and serialization
//! - `network`: UDP transport and device discovery
//! - `device`: Device abstractions (Device, Light, MultiZoneLight, TileChain)
//! - `color`: HSBK color representation
//! - `error`: Error types
//! - `products`: Product and feature mappings

pub mod color;
pub mod error;
pub mod message;
pub mod network;
pub mod device;
pub mod products;

pub use color::Color;
pub use error::{Error, Result};
