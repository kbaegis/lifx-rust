//! UDP transport for LIFX protocol

use std::net::{UdpSocket, SocketAddr};
use std::time::Duration;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use crate::error::{Error, Result};
use crate::message::{Message, u64_to_mac};

use super::LIFX_PORT;

/// UDP transport for sending and receiving LIFX messages
pub struct Transport {
    socket: UdpSocket,
    source_id: u32,
    sequences: Arc<Mutex<HashMap<u64, u8>>>, // Per-device sequence numbers
}

impl Transport {
    /// Create a new transport with a random source ID
    pub fn new() -> Result<Self> {
        let source_id = random_source_id();
        Self::with_source_id(source_id)
    }
    
    /// Create a new transport with a specific source ID
    pub fn with_source_id(source_id: u32) -> Result<Self> {
        let socket = UdpSocket::bind("0.0.0.0:0")?;
        socket.set_broadcast(true)?;
        socket.set_read_timeout(Some(Duration::from_secs(1)))?;
        
        Ok(Self {
            socket,
            source_id,
            sequences: Arc::new(Mutex::new(HashMap::new())),
        })
    }
    
    /// Get the next sequence number for a device
    fn next_sequence(&self, target: u64) -> u8 {
        let mut sequences = self.sequences.lock().unwrap();
        let seq = sequences.entry(target).or_insert(0);
        let current = *seq;
        *seq = seq.wrapping_add(1);
        current
    }
    
    /// Send a message to a specific IP address
    pub fn send_message(
        &self,
        target_mac: u64,
        target_ip: &str,
        msg_type: u16,
        payload: Vec<u8>,
        ack_required: bool,
        res_required: bool,
    ) -> Result<()> {
        let sequence = self.next_sequence(target_mac);
        
        let message = Message::new(
            self.source_id,
            target_mac,
            msg_type,
            sequence,
            ack_required,
            res_required,
            payload,
        );
        
        let bytes = message.to_bytes();
        let addr = format!("{}:{}", target_ip, LIFX_PORT);
        
        self.socket.send_to(&bytes, &addr)?;
        log::debug!("Sent message type {} to {} ({})", msg_type, target_ip, u64_to_mac(target_mac));
        
        Ok(())
    }
    
    /// Broadcast a message to all devices on the network
    pub fn broadcast_message(
        &self,
        msg_type: u16,
        payload: Vec<u8>,
        ack_required: bool,
        res_required: bool,
    ) -> Result<()> {
        let sequence = self.next_sequence(0);
        
        let message = Message::new(
            self.source_id,
            0, // Broadcast target
            msg_type,
            sequence,
            ack_required,
            res_required,
            payload,
        );
        
        let bytes = message.to_bytes();
        
        // Get broadcast addresses for all interfaces
        let broadcast_addrs = get_broadcast_addresses()?;
        
        for addr in broadcast_addrs {
            let dest = format!("{}:{}", addr, LIFX_PORT);
            self.socket.send_to(&bytes, &dest)?;
            log::debug!("Broadcast message type {} to {}", msg_type, dest);
        }
        
        Ok(())
    }
    
    /// Receive messages with timeout
    ///
    /// Returns list of (message, source_ip) tuples
    pub fn receive_messages(&self, timeout: Duration) -> Result<Vec<(Message, String)>> {
        self.socket.set_read_timeout(Some(timeout))?;
        
        let mut messages = Vec::new();
        let start = std::time::Instant::now();
        
        loop {
            if start.elapsed() >= timeout {
                break;
            }
            
            let mut buf = [0u8; 1024];
            match self.socket.recv_from(&mut buf) {
                Ok((size, addr)) => {
                    if let Ok(message) = Message::from_bytes(&buf[..size]) {
                        // Filter by source_id to only get responses to our messages
                        if message.frame.source == self.source_id {
                            let ip = match addr {
                                SocketAddr::V4(v4) => v4.ip().to_string(),
                                SocketAddr::V6(v6) => v6.ip().to_string(),
                            };
                            log::debug!(
                                "Received message type {} from {} ({})",
                                message.protocol_header.msg_type,
                                ip,
                                u64_to_mac(message.frame_address.target)
                            );
                            messages.push((message, ip));
                        }
                    }
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    // Timeout, continue
                    continue;
                }
                Err(e) => {
                    log::warn!("Error receiving message: {}", e);
                    break;
                }
            }
        }
        
        Ok(messages)
    }
    
    /// Send a message and wait for a specific response type
    pub fn send_and_receive(
        &self,
        target_mac: u64,
        target_ip: &str,
        msg_type: u16,
        payload: Vec<u8>,
        expected_response: u16,
        timeout: Duration,
    ) -> Result<Message> {
        self.send_message(target_mac, target_ip, msg_type, payload, false, true)?;
        
        let messages = self.receive_messages(timeout)?;
        
        for (msg, _) in messages {
            if msg.protocol_header.msg_type == expected_response
                && msg.frame_address.target == target_mac
            {
                return Ok(msg);
            }
        }
        
        Err(Error::Timeout)
    }
    
    /// Get source ID
    pub fn source_id(&self) -> u32 {
        self.source_id
    }
}

/// Get broadcast addresses for all network interfaces
fn get_broadcast_addresses() -> Result<Vec<String>> {
    use std::process::Command;
    
    let mut addrs = Vec::new();
    
    // Try to get broadcast addresses using ifconfig/ip command
    #[cfg(target_os = "macos")]
    {
        if let Ok(output) = Command::new("ifconfig").output() {
            if let Ok(text) = String::from_utf8(output.stdout) {
                for line in text.lines() {
                    if line.contains("broadcast") {
                        if let Some(addr) = line.split_whitespace()
                            .skip_while(|s| *s != "broadcast")
                            .nth(1)
                        {
                            addrs.push(addr.to_string());
                        }
                    }
                }
            }
        }
    }
    
    #[cfg(target_os = "linux")]
    {
        if let Ok(output) = Command::new("ip").args(&["addr", "show"]).output() {
            if let Ok(text) = String::from_utf8(output.stdout) {
                for line in text.lines() {
                    if line.contains("brd") {
                        if let Some(addr) = line.split_whitespace()
                            .skip_while(|s| *s != "brd")
                            .nth(1)
                        {
                            addrs.push(addr.to_string());
                        }
                    }
                }
            }
        }
    }
    
    // Fallback: use common broadcast address
    if addrs.is_empty() {
        addrs.push("255.255.255.255".to_string());
    }
    
    Ok(addrs)
}

/// Generate a pseudo-random u32 for source ID
fn random_source_id() -> u32 {
    use std::collections::hash_map::RandomState;
    use std::hash::{Hash, Hasher, BuildHasher};
    
    let hasher = RandomState::new();
    let mut h = hasher.build_hasher();
    std::time::SystemTime::now().hash(&mut h);
    (h.finish() as u32).max(2) // Ensure it's at least 2
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_transport_creation() {
        let transport = Transport::new().unwrap();
        assert!(transport.source_id() >= 2);
    }
    
    #[test]
    fn test_sequence_increment() {
        let transport = Transport::new().unwrap();
        let target = 0x123456789ABC;
        
        let seq1 = transport.next_sequence(target);
        let seq2 = transport.next_sequence(target);
        
        assert_eq!(seq2, seq1.wrapping_add(1));
    }
}
