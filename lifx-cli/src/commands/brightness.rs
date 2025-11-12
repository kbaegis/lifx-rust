//! Brightness command implementation

use anyhow::{Result, bail};
use lifx_protocol::network::{discover_devices, Transport};
use lifx_protocol::device::{Device, LightDevice};

pub fn run(level: f32, device_filter: Option<&str>, duration: u32) -> Result<()> {
    if level < 0.0 || level > 100.0 {
        bail!("Brightness must be between 0 and 100");
    }
    
    // Convert percentage to 0-65535 range
    let brightness = (level / 100.0 * 65535.0) as u16;
    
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
        let device = Device::new(
            discovered.mac_addr.clone(),
            discovered.ip_addr.clone(),
            discovered.service,
            discovered.port,
        );
        
        let mut light = LightDevice::new(device);
        
        match light.set_brightness(&transport, brightness, duration) {
            Ok(_) => {
                println!("✓ {} ({}) → Brightness: {:.0}%",
                    discovered.mac_addr,
                    discovered.ip_addr,
                    level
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
