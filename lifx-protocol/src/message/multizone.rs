//! MultiZone message types
//!
//! Messages for controlling zone-based LED strips (LIFX Z, Beam)

use crate::color::Color;
use crate::error::{Error, Result};

/// Message type identifiers
pub mod msg_types {
    pub const MULTIZONE_SET_COLOR_ZONES: u16 = 501;
    pub const MULTIZONE_GET_COLOR_ZONES: u16 = 502;
    pub const MULTIZONE_STATE_ZONE: u16 = 503;
    pub const MULTIZONE_STATE_MULTI_ZONE: u16 = 506;
    pub const GET_MULTIZONE_EFFECT: u16 = 507;
    pub const SET_MULTIZONE_EFFECT: u16 = 508;
    pub const STATE_MULTIZONE_EFFECT: u16 = 509;
    pub const MULTIZONE_SET_EXTENDED_COLOR_ZONES: u16 = 510;
}

/// MultiZoneSetColorZones message (type 501)
#[derive(Debug, Clone)]
pub struct MultiZoneSetColorZones {
    pub start_index: u8,
    pub end_index: u8,
    pub color: Color,
    pub duration: u32,
    pub apply: u8, // 0 = queue, 1 = apply
}

impl MultiZoneSetColorZones {
    pub fn msg_type() -> u16 {
        msg_types::MULTIZONE_SET_COLOR_ZONES
    }
    
    pub fn to_payload(&self) -> Vec<u8> {
        let mut payload = Vec::with_capacity(15);
        payload.push(self.start_index);
        payload.push(self.end_index);
        payload.extend_from_slice(&self.color.to_bytes());
        payload.extend_from_slice(&self.duration.to_le_bytes());
        payload.push(self.apply);
        payload
    }
}

/// MultiZoneGetColorZones message (type 502)
#[derive(Debug, Clone)]
pub struct MultiZoneGetColorZones {
    pub start_index: u8,
    pub end_index: u8,
}

impl MultiZoneGetColorZones {
    pub fn msg_type() -> u16 {
        msg_types::MULTIZONE_GET_COLOR_ZONES
    }
    
    pub fn to_payload(&self) -> Vec<u8> {
        vec![self.start_index, self.end_index]
    }
}

/// MultiZoneStateZone message (type 503)
#[derive(Debug, Clone)]
pub struct MultiZoneStateZone {
    pub count: u8,
    pub index: u8,
    pub color: Color,
}

impl MultiZoneStateZone {
    pub fn msg_type() -> u16 {
        msg_types::MULTIZONE_STATE_ZONE
    }
    
    pub fn from_payload(payload: &[u8]) -> Result<Self> {
        if payload.len() < 10 {
            return Err(Error::MessageTooShort {
                expected: 10,
                actual: payload.len(),
            });
        }
        
        let count = payload[0];
        let index = payload[1];
        let color = Color::from_bytes(&payload[2..10])?;
        
        Ok(Self { count, index, color })
    }
}

/// MultiZoneStateMultiZone message (type 506)
#[derive(Debug, Clone)]
pub struct MultiZoneStateMultiZone {
    pub count: u8,
    pub index: u8,
    pub colors: Vec<Color>,
}

impl MultiZoneStateMultiZone {
    pub fn msg_type() -> u16 {
        msg_types::MULTIZONE_STATE_MULTI_ZONE
    }
    
    pub fn from_payload(payload: &[u8]) -> Result<Self> {
        if payload.len() < 2 {
            return Err(Error::MessageTooShort {
                expected: 2,
                actual: payload.len(),
            });
        }
        
        let count = payload[0];
        let index = payload[1];
        
        let mut colors = Vec::new();
        let mut offset = 2;
        
        while offset + 8 <= payload.len() {
            let color = Color::from_bytes(&payload[offset..offset + 8])?;
            colors.push(color);
            offset += 8;
        }
        
        Ok(Self { count, index, colors })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_multizone_set_color_zones() {
        let msg = MultiZoneSetColorZones {
            start_index: 0,
            end_index: 5,
            color: Color::RED,
            duration: 1000,
            apply: 1,
        };
        
        let payload = msg.to_payload();
        assert_eq!(payload.len(), 15);
        assert_eq!(payload[0], 0);
        assert_eq!(payload[1], 5);
    }
}
