//! Device discovery

use std::time::Duration;
use std::collections::HashMap;

use crate::error::Result;
use crate::message::device::{GetService, StateService};
use crate::message::u64_to_mac;

use super::transport::Transport;

/// Discovered device information
#[derive(Debug, Clone)]
pub struct DiscoveredDevice {
    pub mac_addr: String,
    pub ip_addr: String,
    pub service: u8,
    pub port: u32,
}

/// Discover LIFX devices on the network
///
/// Broadcasts GetService messages and collects StateService responses
pub fn discover_devices(timeout_secs: u64) -> Result<Vec<DiscoveredDevice>> {
    let transport = Transport::new()?;
    let timeout = Duration::from_secs(timeout_secs);
    
    log::info!("Starting device discovery (timeout: {}s)", timeout_secs);
    
    // Broadcast GetService message
    transport.broadcast_message(
        GetService::msg_type(),
        GetService::payload(),
        false,
        false,
    )?;
    
    // Collect responses
    let messages = transport.receive_messages(timeout)?;
    
    // Parse StateService responses and deduplicate by MAC address
    let mut devices = HashMap::new();
    
    for (msg, ip) in messages {
        if msg.protocol_header.msg_type == StateService::msg_type() {
            if let Ok(state) = StateService::from_payload(&msg.payload) {
                let mac = msg.frame_address.target;
                let mac_str = u64_to_mac(mac);
                
                // Deduplicate: keep first occurrence
                devices.entry(mac).or_insert(DiscoveredDevice {
                    mac_addr: mac_str,
                    ip_addr: ip,
                    service: state.service,
                    port: state.port,
                });
            }
        }
    }
    
    let device_list: Vec<DiscoveredDevice> = devices.into_values().collect();
    log::info!("Discovered {} device(s)", device_list.len());
    
    Ok(device_list)
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_discovery() {
        // This test requires actual LIFX devices on the network
        // In a real scenario, you would mock the transport layer
        let result = discover_devices(1);
        assert!(result.is_ok());
    }
}
