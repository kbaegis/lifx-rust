//! LIFX protocol message structures and serialization

pub mod frame;
pub mod device;
pub mod light;
pub mod multizone;

pub use frame::{Frame, FrameAddress, ProtocolHeader, Message, HEADER_SIZE};

/// Broadcast MAC address (all zeros)
pub const BROADCAST_MAC: &str = "00:00:00:00:00:00";

/// Convert MAC address string to u64
///
/// Format: "AA:BB:CC:DD:EE:FF" -> u64 (little-endian)
/// The MAC is stored in the lower 6 bytes, with the upper 2 bytes as zeros
pub fn mac_to_u64(mac: &str) -> crate::Result<u64> {
    let parts: Vec<&str> = mac.split(':').collect();
    if parts.len() != 6 {
        return Err(crate::Error::InvalidMacAddress(mac.to_string()));
    }
    
    let mut bytes = [0u8; 8];
    // Parse MAC bytes in order (bytes 0-5), leave bytes 6-7 as zero
    for (i, part) in parts.iter().enumerate() {
        bytes[i] = u8::from_str_radix(part, 16)
            .map_err(|_| crate::Error::InvalidMacAddress(mac.to_string()))?;
    }
    
    // Convert to u64 in little-endian
    Ok(u64::from_le_bytes(bytes))
}

/// Convert u64 to MAC address string
///
/// u64 (little-endian) -> "AA:BB:CC:DD:EE:FF"
/// Extracts the lower 6 bytes as the MAC address
pub fn u64_to_mac(mac: u64) -> String {
    let bytes = mac.to_le_bytes();
    format!(
        "{:02X}:{:02X}:{:02X}:{:02X}:{:02X}:{:02X}",
        bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5]
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_mac_conversion() {
        let mac_str = "D0:73:D5:12:34:56";
        let mac_u64 = mac_to_u64(mac_str).unwrap();
        let mac_back = u64_to_mac(mac_u64);
        
        assert_eq!(mac_str, mac_back);
    }
    
    #[test]
    fn test_broadcast_mac() {
        let mac_u64 = mac_to_u64(BROADCAST_MAC).unwrap();
        assert_eq!(mac_u64, 0);
    }
    
    #[test]
    fn test_invalid_mac() {
        assert!(mac_to_u64("invalid").is_err());
        assert!(mac_to_u64("AA:BB:CC:DD").is_err());
        assert!(mac_to_u64("ZZ:BB:CC:DD:EE:FF").is_err());
    }
}
