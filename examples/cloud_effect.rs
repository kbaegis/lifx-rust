//! Cloud effect example
//!
//! Applies a cloud-like waveform effect to specified LIFX devices

use lifx_protocol::{Color, Result};
use lifx_protocol::device::{Device, LightDevice};
use lifx_protocol::message::light::Waveform;
use lifx_protocol::network::Transport;

fn main() -> Result<()> {
    env_logger::init();
    
    // Target devices - replace with your device MAC addresses and IPs
    let devices = vec![
        ("D0:73:D5:12:34:56", "192.168.1.100"),
        ("D0:73:D5:12:34:57", "192.168.1.101"),
    ];
    
    // Cloud effect colors (HSBK values from Home Assistant)
    // These will be cycled through using a waveform effect
    let colors = vec![
        Color::from_degrees(200.0, 100.0, 100.0, 3500)?,  // Cyan-blue
        Color::from_degrees(241.0, 100.0, 1.0, 3500)?,    // Deep blue (very dim)
        Color::from_degrees(189.0, 100.0, 8.0, 3500)?,    // Blue-cyan (dim)
        Color::from_degrees(40.0, 100.0, 100.0, 3500)?,   // Yellow-orange
        Color::from_degrees(40.0, 50.0, 100.0, 3500)?,    // Pale yellow
        Color::from_degrees(40.0, 0.0, 100.0, 6500)?,     // Cool white
    ];
    
    println!("Applying cloud effect to {} devices...", devices.len());
    println!("Colors in sequence:");
    for (i, color) in colors.iter().enumerate() {
        let (h, s, b, k) = color.to_degrees();
        println!("  {}. H:{:.0}° S:{:.0}% B:{:.0}% K:{}", i + 1, h, s, b, k);
    }
    println!();
    
    let transport = Transport::new()?;
    
    // Apply effect to each device
    for (mac, ip) in devices {
        println!("Setting up device {} ({})...", mac, ip);
        
        let device = Device::new(
            mac.to_string(),
            ip.to_string(),
            1,
            56700,
        );
        
        let mut light = LightDevice::new(device);
        
        // First, ensure the light is on
        match light.set_power(&transport, true, 0) {
            Ok(_) => println!("  ✓ Power on"),
            Err(e) => {
                eprintln!("  ✗ Failed to power on: {}", e);
                continue;
            }
        }
        
        // For a cloud effect, we'll cycle through the colors using a sine wave
        // This creates a smooth, cloud-like transition
        
        // Start with the first color
        match light.set_color(&transport, colors[0], 2000) {
            Ok(_) => println!("  ✓ Set initial color"),
            Err(e) => eprintln!("  ✗ Failed to set color: {}", e),
        }
        
        // Apply a sine waveform effect that cycles through the color range
        // Using the middle color (blue-cyan dim) as the base
        let base_color = colors[2]; // Blue-cyan dim
        
        match light.set_waveform(
            &transport,
            false,           // transient: false = stay at final color
            base_color,      // target color
            8000,            // period: 8 seconds per cycle
            10.0,            // cycles: 10 cycles (80 seconds total)
            0,               // duty_cycle: 0 = equal time on each color
            Waveform::Sine,  // sine wave for smooth transitions
        ) {
            Ok(_) => println!("  ✓ Applied waveform effect (80 seconds, 10 cycles)"),
            Err(e) => eprintln!("  ✗ Failed to apply waveform: {}", e),
        }
        
        println!();
    }
    
    println!("Cloud effect applied!");
    println!("The lights should now cycle through the colors smoothly.");
    println!("Effect duration: 80 seconds (10 cycles × 8 seconds)");
    
    Ok(())
}
