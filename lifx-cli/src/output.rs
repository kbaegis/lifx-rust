//! Output formatting utilities

use colored::*;
use lifx_protocol::network::discovery::DiscoveredDevice;

/// Print a table of discovered devices
pub fn print_device_table(devices: &[DiscoveredDevice]) {
    println!("{}", format!("Found {} device(s):", devices.len()).bold());
    println!();
    
    // Print header
    println!("{:<20} {:<16} {:<10} {:<10}",
        "MAC Address".bold(),
        "IP Address".bold(),
        "Service".bold(),
        "Port".bold()
    );
    println!("{}", "-".repeat(60));
    
    // Print devices
    for device in devices {
        println!("{:<20} {:<16} {:<10} {:<10}",
            device.mac_addr.cyan(),
            device.ip_addr.green(),
            device.service,
            device.port
        );
    }
}
