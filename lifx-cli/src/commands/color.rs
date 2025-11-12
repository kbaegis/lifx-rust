//! Color command implementation

use anyhow::{Result, bail};
use lifx_protocol::network::{discover_devices, Transport};
use lifx_protocol::device::{Device, LightDevice};
use lifx_protocol::Color;

pub fn run(
    hue: f32,
    saturation: f32,
    brightness: f32,
    kelvin: Option<u16>,
    device_filter: Option<&str>,
    duration: u32,
) -> Result<()> {
    let kelvin = kelvin.unwrap_or(Color::DEFAULT_KELVIN);
    
    let color = Color::from_degrees(hue, saturation, brightness, kelvin)?;
    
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
        
        match light.set_color(&transport, color, duration) {
            Ok(_) => {
                println!("✓ {} ({}) → H:{:.0}° S:{:.0}% B:{:.0}% K:{}",
                    discovered.mac_addr,
                    discovered.ip_addr,
                    hue, saturation, brightness, kelvin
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
