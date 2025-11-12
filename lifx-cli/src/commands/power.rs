//! Power command implementation

use anyhow::{Result, bail};
use lifx_protocol::network::{discover_devices, Transport};
use lifx_protocol::device::Device;

pub fn run(state: &str, device_filter: Option<&str>, _duration: u32) -> Result<()> {
    let on = match state.to_lowercase().as_str() {
        "on" => true,
        "off" => false,
        _ => bail!("Invalid power state: {}. Use 'on' or 'off'", state),
    };
    
    let devices = discover_devices(2)?;
    
    if devices.is_empty() {
        bail!("No devices found");
    }
    
    let transport = Transport::new()?;
    
    // Filter devices if specified
    let targets: Vec<_> = if let Some(filter) = device_filter {
        devices.into_iter()
            .filter(|d| d.mac_addr.contains(filter) || d.ip_addr.contains(filter))
            .collect()
    } else {
        devices
    };
    
    if targets.is_empty() {
        bail!("No matching devices found");
    }
    
    for discovered in targets {
        let mut device = Device::new(
            discovered.mac_addr.clone(),
            discovered.ip_addr.clone(),
            discovered.service,
            discovered.port,
        );
        
        match device.set_power(&transport, on) {
            Ok(_) => {
                println!("✓ {} ({}) → {}", 
                    discovered.mac_addr,
                    discovered.ip_addr,
                    if on { "ON" } else { "OFF" }
                );
            }
            Err(e) => {
                eprintln!("✗ {} ({}) → Error: {}", 
                    discovered.mac_addr,
                    discovered.ip_addr,
                    e
                );
            }
        }
    }
    
    Ok(())
}
