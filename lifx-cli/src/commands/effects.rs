//! Firmware effects for LIFX matrix devices
//!
//! Supports SKY, MORPH, and FLAME effects on compatible devices

use lifx_protocol::{Color, Result};
use lifx_protocol::device::{Device, LightDevice};
use lifx_protocol::network::Transport;
use lifx_protocol::message::mac_to_u64;

const SET_TILE_EFFECT: u16 = 719; // TileSetTileEffect

/// Effect types
#[derive(Debug, Clone, Copy)]
pub enum EffectType {
    Off = 0,
    Morph = 2,
    Flame = 3,
    Sky = 5,
}

/// Sky effect types
#[derive(Debug, Clone, Copy)]
#[allow(dead_code)]
pub enum SkyType {
    Sunrise = 0,
    Sunset = 1,
    Clouds = 2,
}

/// Apply SKY firmware effect
pub fn apply_sky_effect(
    mac: &str,
    ip: &str,
    speed_seconds: u32,
    sky_type: SkyType,
    cloud_sat_min: u8,
    cloud_sat_max: u8,
    palette: &[Color],
    brightness: f32,
) -> Result<()> {
    let transport = Transport::new()?;
    let device = Device::new(mac.to_string(), ip.to_string(), 1, 56700);
    let mac_u64 = mac_to_u64(mac)?;
    
    // Power on and set brightness (UDP fire-and-forget, no sleep needed)
    let mut light = LightDevice::new(device);
    light.set_power(&transport, true, 0)?;
    
    // Set brightness (effects don't respect palette brightness, need to set device brightness)
    let brightness_u16 = (brightness / 100.0 * 65535.0) as u16;
    light.set_brightness(&transport, brightness_u16, 0)?;
    
    // Build payload
    let mut payload = Vec::new();
    payload.extend_from_slice(&[0u8; 2]); // reserved
    payload.extend_from_slice(&1u32.to_le_bytes()); // instanceid
    payload.push(EffectType::Sky as u8);
    payload.extend_from_slice(&(speed_seconds * 1000).to_le_bytes()); // speed in ms
    payload.extend_from_slice(&0u64.to_le_bytes()); // duration (infinite)
    payload.extend_from_slice(&[0u8; 8]); // reserved
    payload.push(sky_type as u8);
    payload.extend_from_slice(&[0u8; 3]); // reserved
    payload.push(cloud_sat_min);
    payload.extend_from_slice(&[0u8; 3]); // reserved
    payload.push(cloud_sat_max);
    payload.extend_from_slice(&[0u8; 23]); // reserved
    
    // Palette
    payload.push(palette.len() as u8);
    for color in palette {
        payload.extend_from_slice(&color.to_bytes());
    }
    
    transport.send_message(mac_u64, ip, SET_TILE_EFFECT, payload, true, false)?;
    Ok(())
}

/// Apply MORPH firmware effect
pub fn apply_morph_effect(
    mac: &str,
    ip: &str,
    speed_seconds: u32,
    palette: &[Color],
    brightness: f32,
) -> Result<()> {
    let transport = Transport::new()?;
    let device = Device::new(mac.to_string(), ip.to_string(), 1, 56700);
    let mac_u64 = mac_to_u64(mac)?;
    
    // Power on and set brightness (UDP fire-and-forget, no sleep needed)
    let mut light = LightDevice::new(device);
    light.set_power(&transport, true, 0)?;
    
    // Set brightness (effects don't respect palette brightness, need to set device brightness)
    let brightness_u16 = (brightness / 100.0 * 65535.0) as u16;
    light.set_brightness(&transport, brightness_u16, 0)?;
    
    // Build payload
    let mut payload = Vec::new();
    payload.extend_from_slice(&[0u8; 2]); // reserved
    payload.extend_from_slice(&1u32.to_le_bytes()); // instanceid
    payload.push(EffectType::Morph as u8);
    payload.extend_from_slice(&(speed_seconds * 1000).to_le_bytes()); // speed in ms
    payload.extend_from_slice(&0u64.to_le_bytes()); // duration (infinite)
    payload.extend_from_slice(&[0u8; 8]); // reserved
    payload.push(0); // sky_type (unused)
    payload.extend_from_slice(&[0u8; 3]); // reserved
    payload.push(0); // cloud_sat_min (unused)
    payload.extend_from_slice(&[0u8; 3]); // reserved
    payload.push(0); // cloud_sat_max (unused)
    payload.extend_from_slice(&[0u8; 23]); // reserved
    
    // Palette
    payload.push(palette.len() as u8);
    for color in palette {
        payload.extend_from_slice(&color.to_bytes());
    }
    
    transport.send_message(mac_u64, ip, SET_TILE_EFFECT, payload, true, false)?;
    Ok(())
}

/// Apply FLAME firmware effect
pub fn apply_flame_effect(
    mac: &str,
    ip: &str,
    speed_seconds: u32,
    brightness: f32,
) -> Result<()> {
    let transport = Transport::new()?;
    let device = Device::new(mac.to_string(), ip.to_string(), 1, 56700);
    let mac_u64 = mac_to_u64(mac)?;
    
    // Power on and set brightness (UDP fire-and-forget, no sleep needed)
    let mut light = LightDevice::new(device);
    light.set_power(&transport, true, 0)?;
    
    // Set brightness (effects don't respect palette brightness, need to set device brightness)
    let brightness_u16 = (brightness / 100.0 * 65535.0) as u16;
    light.set_brightness(&transport, brightness_u16, 0)?;
    
    // Build payload
    let mut payload = Vec::new();
    payload.extend_from_slice(&[0u8; 2]); // reserved
    payload.extend_from_slice(&1u32.to_le_bytes()); // instanceid
    payload.push(EffectType::Flame as u8);
    payload.extend_from_slice(&(speed_seconds * 1000).to_le_bytes()); // speed in ms
    payload.extend_from_slice(&0u64.to_le_bytes()); // duration (infinite)
    payload.extend_from_slice(&[0u8; 8]); // reserved
    payload.push(0); // sky_type (unused)
    payload.extend_from_slice(&[0u8; 3]); // reserved
    payload.push(0); // cloud_sat_min (unused)
    payload.extend_from_slice(&[0u8; 3]); // reserved
    payload.push(0); // cloud_sat_max (unused)
    payload.extend_from_slice(&[0u8; 23]); // reserved
    payload.push(0); // palette_count (FLAME uses built-in colors)
    
    transport.send_message(mac_u64, ip, SET_TILE_EFFECT, payload, true, false)?;
    Ok(())
}

/// Turn off all firmware effects
pub fn turn_off_effect(mac: &str, ip: &str) -> Result<()> {
    let transport = Transport::new()?;
    let mac_u64 = mac_to_u64(mac)?;
    
    // Build payload for OFF
    let mut payload = Vec::new();
    payload.extend_from_slice(&[0u8; 2]); // reserved
    payload.extend_from_slice(&1u32.to_le_bytes()); // instanceid
    payload.push(EffectType::Off as u8);
    payload.extend_from_slice(&0u32.to_le_bytes()); // speed
    payload.extend_from_slice(&0u64.to_le_bytes()); // duration
    payload.extend_from_slice(&[0u8; 8]); // reserved
    payload.push(0); // sky_type
    payload.extend_from_slice(&[0u8; 3]); // reserved
    payload.push(0); // cloud_sat_min
    payload.extend_from_slice(&[0u8; 3]); // reserved
    payload.push(0); // cloud_sat_max
    payload.extend_from_slice(&[0u8; 23]); // reserved
    payload.push(0); // palette_count
    
    transport.send_message(mac_u64, ip, SET_TILE_EFFECT, payload, true, false)?;
    Ok(())
}

/// Handle effect command
pub fn handle_effect_command(
    effect: &str,
    device_mac: &str,
    device_ip: &str,
    speed: u32,
    brightness: f32,
    palette_colors: Option<Vec<(f32, f32, f32, u16)>>,
) -> Result<()> {
    match effect.to_lowercase().as_str() {
        "off" => {
            println!("Turning off effects on {} ({})", device_mac, device_ip);
            turn_off_effect(device_mac, device_ip)?;
            println!("✓ Effect turned off");
        }
        "sky" | "clouds" => {
            let palette = if let Some(colors) = palette_colors {
                colors.iter()
                    .map(|(h, s, b, k)| Color::from_degrees(*h, *s, *b, *k))
                    .collect::<Result<Vec<_>>>()?
            } else {
                // Default SKY palette
                vec![
                    Color::from_degrees(200.0, 100.0, brightness, 3500)?,
                    Color::from_degrees(241.0, 100.0, brightness * 0.01, 3500)?,
                    Color::from_degrees(189.0, 100.0, brightness * 0.08, 3500)?,
                    Color::from_degrees(40.0, 100.0, brightness, 3500)?,
                    Color::from_degrees(40.0, 50.0, brightness, 3500)?,
                    Color::from_degrees(40.0, 0.0, brightness, 6500)?,
                ]
            };
            
            println!("Applying SKY effect to {} ({})", device_mac, device_ip);
            println!("  Speed: {}s, Brightness: {}%, Palette: {} colors", speed, brightness, palette.len());
            apply_sky_effect(device_mac, device_ip, speed, SkyType::Clouds, 50, 180, &palette, brightness)?;
            println!("✓ SKY effect applied");
        }
        "morph" => {
            let palette = if let Some(colors) = palette_colors {
                colors.iter()
                    .map(|(h, s, b, k)| Color::from_degrees(*h, *s, *b, *k))
                    .collect::<Result<Vec<_>>>()?
            } else {
                // Default MORPH palette (exciting theme)
                vec![
                    Color::from_degrees(0.0, 100.0, brightness, 3500)?,
                    Color::from_degrees(120.0, 100.0, brightness, 3500)?,
                    Color::from_degrees(240.0, 100.0, brightness, 3500)?,
                    Color::from_degrees(60.0, 100.0, brightness, 3500)?,
                    Color::from_degrees(300.0, 100.0, brightness, 3500)?,
                    Color::from_degrees(180.0, 100.0, brightness, 3500)?,
                ]
            };
            
            println!("Applying MORPH effect to {} ({})", device_mac, device_ip);
            println!("  Speed: {}s, Brightness: {}%, Palette: {} colors", speed, brightness, palette.len());
            apply_morph_effect(device_mac, device_ip, speed, &palette, brightness)?;
            println!("✓ MORPH effect applied");
        }
        "flame" => {
            println!("Applying FLAME effect to {} ({})", device_mac, device_ip);
            println!("  Speed: {}s, Brightness: {}%", speed, brightness);
            apply_flame_effect(device_mac, device_ip, speed, brightness)?;
            println!("✓ FLAME effect applied");
        }
        _ => {
            return Err(lifx_protocol::Error::InvalidColor(
                format!("Unknown effect: {}. Valid effects: off, sky, morph, flame", effect)
            ));
        }
    }
    
    Ok(())
}

/// Apply effect to all discovered devices (parallel execution)
pub fn handle_effect_all(
    effect: &str,
    timeout: u64,
    speed: u32,
    brightness: f32,
) -> Result<()> {
    println!("Discovering LIFX devices (timeout: {}s)...", timeout);
    
    let devices = lifx_protocol::network::discover_devices(timeout)?;
    
    if devices.is_empty() {
        println!("No devices found");
        return Ok(());
    }
    
    println!("Found {} device(s)\n", devices.len());
    println!("Applying {} effect to all devices simultaneously...\n", effect);
    
    // Send commands to all devices in parallel (UDP is connectionless)
    let results: Vec<_> = devices.iter().map(|device| {
        let mac = device.mac_addr.clone();
        let ip = device.ip_addr.clone();
        let result = handle_effect_command(effect, &mac, &ip, speed, brightness, None);
        (mac, ip, result)
    }).collect();
    
    // Report results
    let mut success_count = 0;
    let mut error_count = 0;
    
    for (mac, ip, result) in results {
        match result {
            Ok(_) => {
                println!("✓ {} ({})", mac, ip);
                success_count += 1;
            }
            Err(e) => {
                println!("✗ {} ({}) - Error: {}", mac, ip, e);
                error_count += 1;
            }
        }
    }
    
    println!("\n=== Summary ===");
    println!("Success: {}", success_count);
    println!("Errors: {}", error_count);
    println!("Total: {}", devices.len());
    
    Ok(())
}
