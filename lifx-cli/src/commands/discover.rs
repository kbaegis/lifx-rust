//! Discover command implementation

use anyhow::Result;
use lifx_protocol::network::discover_devices;

use crate::output;

pub fn run(timeout: u64) -> Result<()> {
    println!("Discovering LIFX devices (timeout: {}s)...\n", timeout);
    
    let devices = discover_devices(timeout)?;
    
    if devices.is_empty() {
        println!("No devices found.");
        return Ok(());
    }
    
    output::print_device_table(&devices);
    
    Ok(())
}
