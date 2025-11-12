//! Device message types
//!
//! Core messages for device discovery, power control, and metadata

use crate::error::{Error, Result};

/// Message type identifiers
pub mod msg_types {
    // Device messages
    pub const GET_SERVICE: u16 = 2;
    pub const STATE_SERVICE: u16 = 3;
    pub const GET_HOST_INFO: u16 = 12;
    pub const STATE_HOST_INFO: u16 = 13;
    pub const GET_HOST_FIRMWARE: u16 = 14;
    pub const STATE_HOST_FIRMWARE: u16 = 15;
    pub const GET_WIFI_INFO: u16 = 16;
    pub const STATE_WIFI_INFO: u16 = 17;
    pub const GET_WIFI_FIRMWARE: u16 = 18;
    pub const STATE_WIFI_FIRMWARE: u16 = 19;
    pub const GET_POWER: u16 = 20;
    pub const SET_POWER: u16 = 21;
    pub const STATE_POWER: u16 = 22;
    pub const GET_LABEL: u16 = 23;
    pub const SET_LABEL: u16 = 24;
    pub const STATE_LABEL: u16 = 25;
    pub const GET_VERSION: u16 = 32;
    pub const STATE_VERSION: u16 = 33;
    pub const GET_INFO: u16 = 34;
    pub const STATE_INFO: u16 = 35;
    pub const ACKNOWLEDGEMENT: u16 = 45;
    pub const GET_LOCATION: u16 = 48;
    pub const STATE_LOCATION: u16 = 50;
    pub const GET_GROUP: u16 = 51;
    pub const STATE_GROUP: u16 = 53;
    pub const ECHO_REQUEST: u16 = 58;
    pub const ECHO_RESPONSE: u16 = 59;
}

/// GetService message (type 2) - no payload
pub struct GetService;

impl GetService {
    pub fn msg_type() -> u16 {
        msg_types::GET_SERVICE
    }
    
    pub fn payload() -> Vec<u8> {
        Vec::new()
    }
}

/// StateService message (type 3)
#[derive(Debug, Clone)]
pub struct StateService {
    pub service: u8,
    pub port: u32,
}

impl StateService {
    pub fn msg_type() -> u16 {
        msg_types::STATE_SERVICE
    }
    
    pub fn from_payload(payload: &[u8]) -> Result<Self> {
        if payload.len() < 5 {
            return Err(Error::MessageTooShort {
                expected: 5,
                actual: payload.len(),
            });
        }
        
        let service = payload[0];
        let port = u32::from_le_bytes([payload[1], payload[2], payload[3], payload[4]]);
        
        Ok(Self { service, port })
    }
    
    pub fn to_payload(&self) -> Vec<u8> {
        let mut payload = Vec::with_capacity(5);
        payload.push(self.service);
        payload.extend_from_slice(&self.port.to_le_bytes());
        payload
    }
}

/// GetPower message (type 20) - no payload
pub struct GetPower;

impl GetPower {
    pub fn msg_type() -> u16 {
        msg_types::GET_POWER
    }
    
    pub fn payload() -> Vec<u8> {
        Vec::new()
    }
}

/// SetPower message (type 21)
#[derive(Debug, Clone)]
pub struct SetPower {
    pub level: u16, // 0 = off, 65535 = on
}

impl SetPower {
    pub fn msg_type() -> u16 {
        msg_types::SET_POWER
    }
    
    pub fn new(on: bool) -> Self {
        Self {
            level: if on { 65535 } else { 0 },
        }
    }
    
    pub fn to_payload(&self) -> Vec<u8> {
        self.level.to_le_bytes().to_vec()
    }
}

/// StatePower message (type 22)
#[derive(Debug, Clone)]
pub struct StatePower {
    pub level: u16,
}

impl StatePower {
    pub fn msg_type() -> u16 {
        msg_types::STATE_POWER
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

/// GetLabel message (type 23) - no payload
pub struct GetLabel;

impl GetLabel {
    pub fn msg_type() -> u16 {
        msg_types::GET_LABEL
    }
    
    pub fn payload() -> Vec<u8> {
        Vec::new()
    }
}

/// SetLabel message (type 24)
#[derive(Debug, Clone)]
pub struct SetLabel {
    pub label: String,
}

impl SetLabel {
    pub fn msg_type() -> u16 {
        msg_types::SET_LABEL
    }
    
    pub fn new(label: String) -> Self {
        Self { label }
    }
    
    pub fn to_payload(&self) -> Vec<u8> {
        let mut payload = vec![0u8; 32];
        let bytes = self.label.as_bytes();
        let len = bytes.len().min(32);
        payload[..len].copy_from_slice(&bytes[..len]);
        payload
    }
}

/// StateLabel message (type 25)
#[derive(Debug, Clone)]
pub struct StateLabel {
    pub label: String,
}

impl StateLabel {
    pub fn msg_type() -> u16 {
        msg_types::STATE_LABEL
    }
    
    pub fn from_payload(payload: &[u8]) -> Result<Self> {
        if payload.len() < 32 {
            return Err(Error::MessageTooShort {
                expected: 32,
                actual: payload.len(),
            });
        }
        
        // Find null terminator
        let end = payload.iter().position(|&b| b == 0).unwrap_or(32);
        let label = String::from_utf8_lossy(&payload[..end]).to_string();
        
        Ok(Self { label })
    }
}

/// GetVersion message (type 32) - no payload
pub struct GetVersion;

impl GetVersion {
    pub fn msg_type() -> u16 {
        msg_types::GET_VERSION
    }
    
    pub fn payload() -> Vec<u8> {
        Vec::new()
    }
}

/// StateVersion message (type 33)
#[derive(Debug, Clone)]
pub struct StateVersion {
    pub vendor: u32,
    pub product: u32,
    pub version: u32,
}

impl StateVersion {
    pub fn msg_type() -> u16 {
        msg_types::STATE_VERSION
    }
    
    pub fn from_payload(payload: &[u8]) -> Result<Self> {
        if payload.len() < 12 {
            return Err(Error::MessageTooShort {
                expected: 12,
                actual: payload.len(),
            });
        }
        
        let vendor = u32::from_le_bytes([payload[0], payload[1], payload[2], payload[3]]);
        let product = u32::from_le_bytes([payload[4], payload[5], payload[6], payload[7]]);
        let version = u32::from_le_bytes([payload[8], payload[9], payload[10], payload[11]]);
        
        Ok(Self { vendor, product, version })
    }
}

/// GetInfo message (type 34) - no payload
pub struct GetInfo;

impl GetInfo {
    pub fn msg_type() -> u16 {
        msg_types::GET_INFO
    }
    
    pub fn payload() -> Vec<u8> {
        Vec::new()
    }
}

/// StateInfo message (type 35)
#[derive(Debug, Clone)]
pub struct StateInfo {
    pub time: u64,      // Current time in nanoseconds
    pub uptime: u64,    // Uptime in nanoseconds
    pub downtime: u64,  // Last downtime duration in nanoseconds
}

impl StateInfo {
    pub fn msg_type() -> u16 {
        msg_types::STATE_INFO
    }
    
    pub fn from_payload(payload: &[u8]) -> Result<Self> {
        if payload.len() < 24 {
            return Err(Error::MessageTooShort {
                expected: 24,
                actual: payload.len(),
            });
        }
        
        let time = u64::from_le_bytes([
            payload[0], payload[1], payload[2], payload[3],
            payload[4], payload[5], payload[6], payload[7],
        ]);
        let uptime = u64::from_le_bytes([
            payload[8], payload[9], payload[10], payload[11],
            payload[12], payload[13], payload[14], payload[15],
        ]);
        let downtime = u64::from_le_bytes([
            payload[16], payload[17], payload[18], payload[19],
            payload[20], payload[21], payload[22], payload[23],
        ]);
        
        Ok(Self { time, uptime, downtime })
    }
}

/// GetLocation message (type 48) - no payload
pub struct GetLocation;

impl GetLocation {
    pub fn msg_type() -> u16 {
        msg_types::GET_LOCATION
    }
    
    pub fn payload() -> Vec<u8> {
        Vec::new()
    }
}

/// StateLocation message (type 50)
#[derive(Debug, Clone)]
pub struct StateLocation {
    pub location: [u8; 16],
    pub label: String,
    pub updated_at: u64,
}

impl StateLocation {
    pub fn msg_type() -> u16 {
        msg_types::STATE_LOCATION
    }
    
    pub fn from_payload(payload: &[u8]) -> Result<Self> {
        if payload.len() < 56 {
            return Err(Error::MessageTooShort {
                expected: 56,
                actual: payload.len(),
            });
        }
        
        let mut location = [0u8; 16];
        location.copy_from_slice(&payload[0..16]);
        
        let end = payload[16..48].iter().position(|&b| b == 0).unwrap_or(32);
        let label = String::from_utf8_lossy(&payload[16..16 + end]).to_string();
        
        let updated_at = u64::from_le_bytes([
            payload[48], payload[49], payload[50], payload[51],
            payload[52], payload[53], payload[54], payload[55],
        ]);
        
        Ok(Self { location, label, updated_at })
    }
}

/// GetGroup message (type 51) - no payload
pub struct GetGroup;

impl GetGroup {
    pub fn msg_type() -> u16 {
        msg_types::GET_GROUP
    }
    
    pub fn payload() -> Vec<u8> {
        Vec::new()
    }
}

/// StateGroup message (type 53)
#[derive(Debug, Clone)]
pub struct StateGroup {
    pub group: [u8; 16],
    pub label: String,
    pub updated_at: u64,
}

impl StateGroup {
    pub fn msg_type() -> u16 {
        msg_types::STATE_GROUP
    }
    
    pub fn from_payload(payload: &[u8]) -> Result<Self> {
        if payload.len() < 56 {
            return Err(Error::MessageTooShort {
                expected: 56,
                actual: payload.len(),
            });
        }
        
        let mut group = [0u8; 16];
        group.copy_from_slice(&payload[0..16]);
        
        let end = payload[16..48].iter().position(|&b| b == 0).unwrap_or(32);
        let label = String::from_utf8_lossy(&payload[16..16 + end]).to_string();
        
        let updated_at = u64::from_le_bytes([
            payload[48], payload[49], payload[50], payload[51],
            payload[52], payload[53], payload[54], payload[55],
        ]);
        
        Ok(Self { group, label, updated_at })
    }
}

/// Acknowledgement message (type 45) - no payload
pub struct Acknowledgement;

impl Acknowledgement {
    pub fn msg_type() -> u16 {
        msg_types::ACKNOWLEDGEMENT
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_set_power() {
        let on = SetPower::new(true);
        assert_eq!(on.level, 65535);
        
        let off = SetPower::new(false);
        assert_eq!(off.level, 0);
    }
    
    #[test]
    fn test_state_power() {
        let payload = vec![0xFF, 0xFF];
        let state = StatePower::from_payload(&payload).unwrap();
        assert!(state.is_on());
        
        let payload = vec![0x00, 0x00];
        let state = StatePower::from_payload(&payload).unwrap();
        assert!(!state.is_on());
    }
    
    #[test]
    fn test_set_label() {
        let label = SetLabel::new("Test Light".to_string());
        let payload = label.to_payload();
        assert_eq!(payload.len(), 32);
        assert_eq!(&payload[..10], b"Test Light");
    }
    
    #[test]
    fn test_state_label() {
        let mut payload = vec![0u8; 32];
        payload[..10].copy_from_slice(b"Test Light");
        
        let state = StateLabel::from_payload(&payload).unwrap();
        assert_eq!(state.label, "Test Light");
    }
}
