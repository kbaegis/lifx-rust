//! LIFX protocol frame structures
//!
//! The LIFX protocol uses a 36-byte header consisting of:
//! - Frame (8 bytes)
//! - Frame Address (16 bytes)
//! - Protocol Header (12 bytes)

use crate::error::{Error, Result};

/// Total header size in bytes
pub const HEADER_SIZE: usize = 36;

/// Frame header (8 bytes)
///
/// Contains size, protocol version, and source identifier
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    /// Size of entire message in bytes (including header)
    pub size: u16,
    /// Protocol number (must be 1024)
    pub protocol: u16,
    /// Message includes target address (must be 1)
    pub addressable: bool,
    /// Determines usage of target field (1 for broadcast)
    pub tagged: bool,
    /// Message origin indicator (must be 0)
    pub origin: u8,
    /// Source identifier (unique per client)
    pub source: u32,
}

impl Frame {
    /// Create a new Frame with default values
    pub fn new(source: u32, tagged: bool) -> Self {
        Self {
            size: 0, // Will be set when message is packed
            protocol: 1024,
            addressable: true,
            tagged,
            origin: 0,
            source,
        }
    }
    
    /// Serialize frame to bytes (little-endian)
    pub fn to_bytes(&self) -> [u8; 8] {
        let mut bytes = [0u8; 8];
        
        // Bytes 0-1: size
        bytes[0..2].copy_from_slice(&self.size.to_le_bytes());
        
        // Bytes 2-3: protocol (12 bits), addressable (1 bit), tagged (1 bit), origin (2 bits)
        let mut flags: u16 = self.protocol & 0x0FFF; // 12 bits for protocol
        if self.addressable {
            flags |= 1 << 12;
        }
        if self.tagged {
            flags |= 1 << 13;
        }
        flags |= (self.origin as u16 & 0x03) << 14;
        bytes[2..4].copy_from_slice(&flags.to_le_bytes());
        
        // Bytes 4-7: source
        bytes[4..8].copy_from_slice(&self.source.to_le_bytes());
        
        bytes
    }
    
    /// Deserialize frame from bytes
    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        if bytes.len() < 8 {
            return Err(Error::MessageTooShort {
                expected: 8,
                actual: bytes.len(),
            });
        }
        
        let size = u16::from_le_bytes([bytes[0], bytes[1]]);
        let flags = u16::from_le_bytes([bytes[2], bytes[3]]);
        let source = u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]);
        
        let protocol = flags & 0x0FFF;
        let addressable = (flags & (1 << 12)) != 0;
        let tagged = (flags & (1 << 13)) != 0;
        let origin = ((flags >> 14) & 0x03) as u8;
        
        Ok(Self {
            size,
            protocol,
            addressable,
            tagged,
            origin,
            source,
        })
    }
}

/// Frame Address (16 bytes)
///
/// Contains target MAC address and message flags
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FrameAddress {
    /// Target device MAC address (6 bytes + 2 reserved)
    pub target: u64,
    /// Response message required
    pub res_required: bool,
    /// Acknowledgement message required
    pub ack_required: bool,
    /// Message sequence number (wraps at 255)
    pub sequence: u8,
}

impl FrameAddress {
    /// Create a new FrameAddress
    pub fn new(target: u64, ack_required: bool, res_required: bool, sequence: u8) -> Self {
        Self {
            target,
            res_required,
            ack_required,
            sequence,
        }
    }
    
    /// Serialize to bytes (little-endian)
    pub fn to_bytes(&self) -> [u8; 16] {
        let mut bytes = [0u8; 16];
        
        // Bytes 0-7: target MAC address
        bytes[0..8].copy_from_slice(&self.target.to_le_bytes());
        
        // Bytes 8-13: reserved (all zeros)
        
        // Byte 14: res_required (bit 0), ack_required (bit 1), reserved (bits 2-7)
        let mut flags: u8 = 0;
        if self.res_required {
            flags |= 1 << 0;
        }
        if self.ack_required {
            flags |= 1 << 1;
        }
        bytes[14] = flags;
        
        // Byte 15: sequence
        bytes[15] = self.sequence;
        
        bytes
    }
    
    /// Deserialize from bytes
    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        if bytes.len() < 16 {
            return Err(Error::MessageTooShort {
                expected: 16,
                actual: bytes.len(),
            });
        }
        
        let target = u64::from_le_bytes([
            bytes[0], bytes[1], bytes[2], bytes[3],
            bytes[4], bytes[5], bytes[6], bytes[7],
        ]);
        
        let flags = bytes[14];
        let res_required = (flags & (1 << 0)) != 0;
        let ack_required = (flags & (1 << 1)) != 0;
        let sequence = bytes[15];
        
        Ok(Self {
            target,
            res_required,
            ack_required,
            sequence,
        })
    }
}

/// Protocol Header (12 bytes)
///
/// Contains message type identifier
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProtocolHeader {
    /// Message type identifier
    pub msg_type: u16,
}

impl ProtocolHeader {
    /// Create a new ProtocolHeader
    pub fn new(msg_type: u16) -> Self {
        Self { msg_type }
    }
    
    /// Serialize to bytes (little-endian)
    pub fn to_bytes(&self) -> [u8; 12] {
        let mut bytes = [0u8; 12];
        
        // Bytes 0-7: reserved (all zeros)
        
        // Bytes 8-9: message type
        bytes[8..10].copy_from_slice(&self.msg_type.to_le_bytes());
        
        // Bytes 10-11: reserved (all zeros)
        
        bytes
    }
    
    /// Deserialize from bytes
    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        if bytes.len() < 12 {
            return Err(Error::MessageTooShort {
                expected: 12,
                actual: bytes.len(),
            });
        }
        
        let msg_type = u16::from_le_bytes([bytes[8], bytes[9]]);
        
        Ok(Self { msg_type })
    }
}

/// Complete LIFX message
///
/// Combines Frame, FrameAddress, ProtocolHeader, and payload
#[derive(Debug, Clone)]
pub struct Message {
    pub frame: Frame,
    pub frame_address: FrameAddress,
    pub protocol_header: ProtocolHeader,
    pub payload: Vec<u8>,
}

impl Message {
    /// Create a new message
    pub fn new(
        source: u32,
        target: u64,
        msg_type: u16,
        sequence: u8,
        ack_required: bool,
        res_required: bool,
        payload: Vec<u8>,
    ) -> Self {
        let tagged = target == 0; // Broadcast if target is 0
        let size = (HEADER_SIZE + payload.len()) as u16;
        
        let frame = Frame {
            size,
            protocol: 1024,
            addressable: true,
            tagged,
            origin: 0,
            source,
        };
        
        let frame_address = FrameAddress::new(target, ack_required, res_required, sequence);
        let protocol_header = ProtocolHeader::new(msg_type);
        
        Self {
            frame,
            frame_address,
            protocol_header,
            payload,
        }
    }
    
    /// Serialize message to bytes
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(self.frame.size as usize);
        
        bytes.extend_from_slice(&self.frame.to_bytes());
        bytes.extend_from_slice(&self.frame_address.to_bytes());
        bytes.extend_from_slice(&self.protocol_header.to_bytes());
        bytes.extend_from_slice(&self.payload);
        
        bytes
    }
    
    /// Deserialize message from bytes
    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        if bytes.len() < HEADER_SIZE {
            return Err(Error::MessageTooShort {
                expected: HEADER_SIZE,
                actual: bytes.len(),
            });
        }
        
        let frame = Frame::from_bytes(&bytes[0..8])?;
        let frame_address = FrameAddress::from_bytes(&bytes[8..24])?;
        let protocol_header = ProtocolHeader::from_bytes(&bytes[24..36])?;
        
        let payload = if bytes.len() > HEADER_SIZE {
            bytes[HEADER_SIZE..].to_vec()
        } else {
            Vec::new()
        };
        
        Ok(Self {
            frame,
            frame_address,
            protocol_header,
            payload,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_frame_serialization() {
        let frame = Frame::new(12345, false);
        let bytes = frame.to_bytes();
        let deserialized = Frame::from_bytes(&bytes).unwrap();
        
        assert_eq!(frame.protocol, deserialized.protocol);
        assert_eq!(frame.addressable, deserialized.addressable);
        assert_eq!(frame.tagged, deserialized.tagged);
        assert_eq!(frame.origin, deserialized.origin);
        assert_eq!(frame.source, deserialized.source);
    }
    
    #[test]
    fn test_frame_address_serialization() {
        let addr = FrameAddress::new(0x123456789ABC, true, false, 42);
        let bytes = addr.to_bytes();
        let deserialized = FrameAddress::from_bytes(&bytes).unwrap();
        
        assert_eq!(addr, deserialized);
    }
    
    #[test]
    fn test_protocol_header_serialization() {
        let header = ProtocolHeader::new(101);
        let bytes = header.to_bytes();
        let deserialized = ProtocolHeader::from_bytes(&bytes).unwrap();
        
        assert_eq!(header, deserialized);
    }
    
    #[test]
    fn test_message_serialization() {
        let msg = Message::new(12345, 0x123456789ABC, 101, 42, true, false, vec![1, 2, 3, 4]);
        let bytes = msg.to_bytes();
        let deserialized = Message::from_bytes(&bytes).unwrap();
        
        assert_eq!(msg.frame.source, deserialized.frame.source);
        assert_eq!(msg.frame_address.target, deserialized.frame_address.target);
        assert_eq!(msg.protocol_header.msg_type, deserialized.protocol_header.msg_type);
        assert_eq!(msg.payload, deserialized.payload);
    }
}
