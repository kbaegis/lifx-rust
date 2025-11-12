//! Device abstractions for LIFX devices

pub mod base;
pub mod light;

pub use base::Device;
pub use light::LightDevice;
