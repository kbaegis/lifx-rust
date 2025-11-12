//! List command implementation

use anyhow::Result;
use lifx_protocol::network::discover_devices;

use crate::output;

pub fn run() -> Result<()> {
    let devices = discover_devices(1)?;
    
    if devices.is_empty() {
        println!("No devices found.");
        return Ok(());
    }
    
    output::print_device_table(&devices);
    
    Ok(())
}
