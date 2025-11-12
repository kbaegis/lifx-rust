//! Light message types
//!
//! Messages for controlling light color, brightness, and effects

use crate::color::Color;
use crate::error::{Error, Result};

/// Message type identifiers
pub mod msg_types {
    pub const LIGHT_GET: u16 = 101;
    pub const LIGHT_SET_COLOR: u16 = 102;
    pub const LIGHT_SET_WAVEFORM: u16 = 103;
    pub const LIGHT_STATE: u16 = 107;
    pub const LIGHT_GET_POWER: u16 = 116;
    pub const LIGHT_SET_POWER: u16 = 117;
    pub const LIGHT_STATE_POWER: u16 = 118;
    pub const LIGHT_GET_INFRARED: u16 = 120;
    pub const LIGHT_STATE_INFRARED: u16 = 121;
    pub const LIGHT_SET_INFRARED: u16 = 122;
}

/// Waveform types for effects
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Waveform {
    Saw = 0,
    Sine = 1,
    HalfSine = 2,
    Triangle = 3,
    Pulse = 4,
}

impl Waveform {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Waveform::Saw),
            1 => Some(Waveform::Sine),
            2 => Some(Waveform::HalfSine),
            3 => Some(Waveform::Triangle),
            4 => Some(Waveform::Pulse),
            _ => None,
        }
    }
}

/// LightGet message (type 101) - no payload
pub struct LightGet;

impl LightGet {
    pub fn msg_type() -> u16 {
        msg_types::LIGHT_GET
    }
    
    pub fn payload() -> Vec<u8> {
        Vec::new()
    }
}

/// LightSetColor message (type 102)
#[derive(Debug, Clone)]
pub struct LightSetColor {
    pub color: Color,
    pub duration: u32, // Transition time in milliseconds
}

impl LightSetColor {
    pub fn msg_type() -> u16 {
        msg_types::LIGHT_SET_COLOR
    }
    
    pub fn new(color: Color, duration: u32) -> Self {
        Self { color, duration }
    }
    
    pub fn to_payload(&self) -> Vec<u8> {
        let mut payload = Vec::with_capacity(13);
        payload.push(0); // Reserved byte
        payload.extend_from_slice(&self.color.to_bytes());
        payload.extend_from_slice(&self.duration.to_le_bytes());
        payload
    }
}

/// LightSetWaveform message (type 103)
#[derive(Debug, Clone)]
pub struct LightSetWaveform {
    pub transient: bool,     // Return to original color after cycles
    pub color: Color,
    pub period: u32,         // Period of one cycle in milliseconds
    pub cycles: f32,         // Number of cycles
    pub duty_cycle: i16,     // Skew ratio (-32768 to 32767)
    pub waveform: Waveform,
}

impl LightSetWaveform {
    pub fn msg_type() -> u16 {
        msg_types::LIGHT_SET_WAVEFORM
    }
    
    pub fn to_payload(&self) -> Vec<u8> {
        let mut payload = Vec::with_capacity(21);
        payload.push(0); // Reserved byte
        payload.push(if self.transient { 1 } else { 0 });
        payload.extend_from_slice(&self.color.to_bytes());
        payload.extend_from_slice(&self.period.to_le_bytes());
        payload.extend_from_slice(&self.cycles.to_le_bytes());
        payload.extend_from_slice(&self.duty_cycle.to_le_bytes());
        payload.push(self.waveform as u8);
        payload
    }
}

/// LightState message (type 107)
#[derive(Debug, Clone)]
pub struct LightState {
    pub color: Color,
    pub power: u16,
    pub label: String,
}

impl LightState {
    pub fn msg_type() -> u16 {
        msg_types::LIGHT_STATE
    }
    
    pub fn from_payload(payload: &[u8]) -> Result<Self> {
        if payload.len() < 52 {
            return Err(Error::MessageTooShort {
                expected: 52,
                actual: payload.len(),
            });
        }
        
        let color = Color::from_bytes(&payload[0..8])?;
        let power = u16::from_le_bytes([payload[10], payload[11]]);
        
        let end = payload[12..44].iter().position(|&b| b == 0).unwrap_or(32);
        let label = String::from_utf8_lossy(&payload[12..12 + end]).to_string();
        
        Ok(Self { color, power, label })
    }
    
    pub fn is_on(&self) -> bool {
        self.power > 0
    }
}

/// LightGetPower message (type 116) - no payload
pub struct LightGetPower;

impl LightGetPower {
    pub fn msg_type() -> u16 {
        msg_types::LIGHT_GET_POWER
    }
    
    pub fn payload() -> Vec<u8> {
        Vec::new()
    }
}

/// LightSetPower message (type 117)
#[derive(Debug, Clone)]
pub struct LightSetPower {
    pub level: u16,
    pub duration: u32,
}

impl LightSetPower {
    pub fn msg_type() -> u16 {
        msg_types::LIGHT_SET_POWER
    }
    
    pub fn new(on: bool, duration: u32) -> Self {
        Self {
            level: if on { 65535 } else { 0 },
            duration,
        }
    }
    
    pub fn to_payload(&self) -> Vec<u8> {
        let mut payload = Vec::with_capacity(6);
        payload.extend_from_slice(&self.level.to_le_bytes());
        payload.extend_from_slice(&self.duration.to_le_bytes());
        payload
    }
}

/// LightStatePower message (type 118)
#[derive(Debug, Clone)]
pub struct LightStatePower {
    pub level: u16,
}

impl LightStatePower {
    pub fn msg_type() -> u16 {
        msg_types::LIGHT_STATE_POWER
    }
    
    pub fn from_payload(payload: &[u8]) -> Result<Self> {
        if payload.len() < 2 {
            return Err(Error::MessageTooShort {
                expected: 2,
                actual: payload.len(),
            });
        }
        
        let level = u16::from_le_bytes([payload[0], payload[1]]);
        Ok(Self { level })
    }
    
    pub fn is_on(&self) -> bool {
        self.level > 0
    }
}

/// LightGetInfrared message (type 120) - no payload
pub struct LightGetInfrared;

impl LightGetInfrared {
    pub fn msg_type() -> u16 {
        msg_types::LIGHT_GET_INFRARED
    }
    
    pub fn payload() -> Vec<u8> {
        Vec::new()
    }
}

/// LightStateInfrared message (type 121)
#[derive(Debug, Clone)]
pub struct LightStateInfrared {
    pub brightness: u16,
}

impl LightStateInfrared {
    pub fn msg_type() -> u16 {
        msg_types::LIGHT_STATE_INFRARED
    }
    
    pub fn from_payload(payload: &[u8]) -> Result<Self> {
        if payload.len() < 2 {
            return Err(Error::MessageTooShort {
                expected: 2,
                actual: payload.len(),
            });
        }
        
        let brightness = u16::from_le_bytes([payload[0], payload[1]]);
        Ok(Self { brightness })
    }
}

/// LightSetInfrared message (type 122)
#[derive(Debug, Clone)]
pub struct LightSetInfrared {
    pub brightness: u16,
}

impl LightSetInfrared {
    pub fn msg_type() -> u16 {
        msg_types::LIGHT_SET_INFRARED
    }
    
    pub fn new(brightness: u16) -> Self {
        Self { brightness }
    }
    
    pub fn to_payload(&self) -> Vec<u8> {
        self.brightness.to_le_bytes().to_vec()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_light_set_color() {
        let color = Color::RED;
        let msg = LightSetColor::new(color, 1000);
        let payload = msg.to_payload();
        
        assert_eq!(payload.len(), 13);
        assert_eq!(payload[0], 0); // Reserved
    }
    
    #[test]
    fn test_light_set_power() {
        let on = LightSetPower::new(true, 500);
        assert_eq!(on.level, 65535);
        assert_eq!(on.duration, 500);
        
        let off = LightSetPower::new(false, 0);
        assert_eq!(off.level, 0);
    }
    
    #[test]
    fn test_waveform() {
        assert_eq!(Waveform::from_u8(0), Some(Waveform::Saw));
        assert_eq!(Waveform::from_u8(4), Some(Waveform::Pulse));
        assert_eq!(Waveform::from_u8(99), None);
    }
}
