//! Light device implementation

use std::time::Duration;

use crate::color::Color;
use crate::error::Result;
use crate::message::light::*;
use crate::network::Transport;

use super::base::Device;

/// Light device with color control
#[derive(Debug)]
pub struct LightDevice {
    pub device: Device,
    color: Option<Color>,
}

impl LightDevice {
    /// Create a new light device
    pub fn new(device: Device) -> Self {
        Self {
            device,
            color: None,
        }
    }
    
    /// Get cached color or None
    pub fn color(&self) -> Option<Color> {
        self.color
    }
    
    /// Refresh color from device
    pub fn refresh_color(&mut self, transport: &Transport) -> Result<Color> {
        let mac = self.device.mac_u64()?;
        
        let response = transport.send_and_receive(
            mac,
            &self.device.ip_addr,
            LightGet::msg_type(),
            LightGet::payload(),
            LightState::msg_type(),
            Duration::from_secs(2),
        )?;
        
        let state = LightState::from_payload(&response.payload)?;
        self.color = Some(state.color);
        
        Ok(state.color)
    }
    
    /// Set color
    pub fn set_color(&mut self, transport: &Transport, color: Color, duration_ms: u32) -> Result<()> {
        let mac = self.device.mac_u64()?;
        let msg = LightSetColor::new(color, duration_ms);
        
        transport.send_message(
            mac,
            &self.device.ip_addr,
            LightSetColor::msg_type(),
            msg.to_payload(),
            true,
            false,
        )?;
        
        self.color = Some(color);
        Ok(())
    }
    
    /// Set power with duration
    pub fn set_power(&mut self, transport: &Transport, on: bool, duration_ms: u32) -> Result<()> {
        let mac = self.device.mac_u64()?;
        let msg = LightSetPower::new(on, duration_ms);
        
        transport.send_message(
            mac,
            &self.device.ip_addr,
            LightSetPower::msg_type(),
            msg.to_payload(),
            true,
            false,
        )?;
        
        self.device.power = Some(on);
        Ok(())
    }
    
    /// Set brightness (keeping other color values)
    pub fn set_brightness(&mut self, transport: &Transport, brightness: u16, duration_ms: u32) -> Result<()> {
        // Get current color or use default
        let mut color = self.color.unwrap_or(Color::WHITE);
        color.brightness = brightness;
        
        self.set_color(transport, color, duration_ms)
    }
    
    /// Set hue (keeping other color values)
    pub fn set_hue(&mut self, transport: &Transport, hue: u16, duration_ms: u32) -> Result<()> {
        let mut color = self.color.unwrap_or(Color::WHITE);
        color.hue = hue;
        
        self.set_color(transport, color, duration_ms)
    }
    
    /// Set saturation (keeping other color values)
    pub fn set_saturation(&mut self, transport: &Transport, saturation: u16, duration_ms: u32) -> Result<()> {
        let mut color = self.color.unwrap_or(Color::WHITE);
        color.saturation = saturation;
        
        self.set_color(transport, color, duration_ms)
    }
    
    /// Set kelvin (keeping other color values)
    pub fn set_kelvin(&mut self, transport: &Transport, kelvin: u16, duration_ms: u32) -> Result<()> {
        let mut color = self.color.unwrap_or(Color::WHITE);
        color.kelvin = kelvin;
        
        self.set_color(transport, color, duration_ms)
    }
    
    /// Set waveform effect
    pub fn set_waveform(
        &mut self,
        transport: &Transport,
        transient: bool,
        color: Color,
        period_ms: u32,
        cycles: f32,
        duty_cycle: i16,
        waveform: Waveform,
    ) -> Result<()> {
        let mac = self.device.mac_u64()?;
        let msg = LightSetWaveform {
            transient,
            color,
            period: period_ms,
            cycles,
            duty_cycle,
            waveform,
        };
        
        transport.send_message(
            mac,
            &self.device.ip_addr,
            LightSetWaveform::msg_type(),
            msg.to_payload(),
            true,
            false,
        )?;
        
        Ok(())
    }
}
