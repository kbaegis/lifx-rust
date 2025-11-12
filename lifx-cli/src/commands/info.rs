//! Info command implementation

use anyhow::{Result, bail};
use lifx_protocol::network::{discover_devices, Transport};
use lifx_protocol::device::Device;

pub fn run(device_filter: Option<&str>) -> Result<()> {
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
        
        println!("\n{}", "=".repeat(60));
        println!("Device: {}", discovered.mac_addr);
        println!("{}", "=".repeat(60));
        println!("IP Address: {}", discovered.ip_addr);
        println!("Service:    {}", discovered.service);
        println!("Port:       {}", discovered.port);
        
        // Try to get label
        if let Ok(label) = device.refresh_label(&transport) {
            println!("Label:      {}", label);
        }
        
        // Try to get power state
        if let Ok(power) = device.refresh_power(&transport) {
            println!("Power:      {}", if power { "ON" } else { "OFF" });
        }
        
        // Try to get version
        if let Ok((vendor, product, version)) = device.refresh_version(&transport) {
            println!("Vendor:     {}", vendor);
            println!("Product:    {}", product);
            println!("Version:    {}", version);
            
            println!("\nCapabilities:");
            println!("  Color:     {}", if device.supports_color() { "Yes" } else { "No" });
            println!("  Infrared:  {}", if device.supports_infrared() { "Yes" } else { "No" });
            println!("  MultiZone: {}", if device.supports_multizone() { "Yes" } else { "No" });
            println!("  Chain:     {}", if device.supports_chain() { "Yes" } else { "No" });
        }
    }
    
    println!();
    
    Ok(())
}
