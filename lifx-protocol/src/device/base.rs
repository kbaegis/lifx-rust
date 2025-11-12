//! Base device implementation

use std::time::Duration;

use crate::error::Result;
use crate::message::mac_to_u64;
use crate::message::device::*;
use crate::network::Transport;
use crate::products::{get_product_info, ProductFeatures};

/// Base LIFX device
#[derive(Debug)]
pub struct Device {
    pub mac_addr: String,
    pub ip_addr: String,
    pub service: u8,
    pub port: u32,
    
    // Cached state
    label: Option<String>,
    pub(crate) power: Option<bool>,
    version: Option<(u32, u32, u32)>,
    features: Option<ProductFeatures>,
}

impl Device {
    /// Create a new device
    pub fn new(mac_addr: String, ip_addr: String, service: u8, port: u32) -> Self {
        Self {
            mac_addr,
            ip_addr,
            service,
            port,
            label: None,
            power: None,
            version: None,
            features: None,
        }
    }
    
    /// Get MAC address as u64
    pub fn mac_u64(&self) -> Result<u64> {
        mac_to_u64(&self.mac_addr)
    }
    
    /// Get cached label or None
    pub fn label(&self) -> Option<&str> {
        self.label.as_deref()
    }
    
    /// Refresh label from device
    pub fn refresh_label(&mut self, transport: &Transport) -> Result<String> {
        let mac = self.mac_u64()?;
        
        let response = transport.send_and_receive(
            mac,
            &self.ip_addr,
            GetLabel::msg_type(),
            GetLabel::payload(),
            StateLabel::msg_type(),
            Duration::from_secs(2),
        )?;
        
        let state = StateLabel::from_payload(&response.payload)?;
        self.label = Some(state.label.clone());
        
        Ok(state.label)
    }
    
    /// Set device label
    pub fn set_label(&mut self, transport: &Transport, label: String) -> Result<()> {
        let mac = self.mac_u64()?;
        let msg = SetLabel::new(label.clone());
        
        transport.send_message(
            mac,
            &self.ip_addr,
            SetLabel::msg_type(),
            msg.to_payload(),
            true,
            false,
        )?;
        
        self.label = Some(label);
        Ok(())
    }
    
    /// Get cached power state or None
    pub fn power(&self) -> Option<bool> {
        self.power
    }
    
    /// Refresh power state from device
    pub fn refresh_power(&mut self, transport: &Transport) -> Result<bool> {
        let mac = self.mac_u64()?;
        
        let response = transport.send_and_receive(
            mac,
            &self.ip_addr,
            GetPower::msg_type(),
            GetPower::payload(),
            StatePower::msg_type(),
            Duration::from_secs(2),
        )?;
        
        let state = StatePower::from_payload(&response.payload)?;
        let is_on = state.is_on();
        self.power = Some(is_on);
        
        Ok(is_on)
    }
    
    /// Set power state
    pub fn set_power(&mut self, transport: &Transport, on: bool) -> Result<()> {
        let mac = self.mac_u64()?;
        let msg = SetPower::new(on);
        
        transport.send_message(
            mac,
            &self.ip_addr,
            SetPower::msg_type(),
            msg.to_payload(),
            true,
            false,
        )?;
        
        self.power = Some(on);
        Ok(())
    }
    
    /// Get cached version or None
    pub fn version(&self) -> Option<(u32, u32, u32)> {
        self.version
    }
    
    /// Refresh version from device
    pub fn refresh_version(&mut self, transport: &Transport) -> Result<(u32, u32, u32)> {
        let mac = self.mac_u64()?;
        
        let response = transport.send_and_receive(
            mac,
            &self.ip_addr,
            GetVersion::msg_type(),
            GetVersion::payload(),
            StateVersion::msg_type(),
            Duration::from_secs(2),
        )?;
        
        let state = StateVersion::from_payload(&response.payload)?;
        let version = (state.vendor, state.product, state.version);
        self.version = Some(version);
        
        // Also update features based on product
        if let Some(info) = get_product_info(state.vendor, state.product) {
            self.features = Some(info.features);
        }
        
        Ok(version)
    }
    
    /// Check if device supports color
    pub fn supports_color(&self) -> bool {
        self.features.map(|f| f.color).unwrap_or(false)
    }
    
    /// Check if device supports multizone
    pub fn supports_multizone(&self) -> bool {
        self.features.map(|f| f.multizone).unwrap_or(false)
    }
    
    /// Check if device supports chain (tiles)
    pub fn supports_chain(&self) -> bool {
        self.features.map(|f| f.chain).unwrap_or(false)
    }
    
    /// Check if device supports infrared
    pub fn supports_infrared(&self) -> bool {
        self.features.map(|f| f.infrared).unwrap_or(false)
    }
}
