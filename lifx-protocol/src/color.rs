//! HSBK color representation for LIFX devices
//!
//! LIFX uses HSBK (Hue, Saturation, Brightness, Kelvin) color model:
//! - Hue: 0-65535 (maps to 0-360 degrees)
//! - Saturation: 0-65535 (0% to 100%)
//! - Brightness: 0-65535 (0% to 100%)
//! - Kelvin: 2500-9000 (color temperature)

use crate::error::{Error, Result};

/// HSBK color representation
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Color {
    /// Hue value (0-65535, maps to 0-360°)
    pub hue: u16,
    /// Saturation value (0-65535, maps to 0-100%)
    pub saturation: u16,
    /// Brightness value (0-65535, maps to 0-100%)
    pub brightness: u16,
    /// Color temperature in Kelvin (2500-9000)
    pub kelvin: u16,
}

impl Color {
    /// Minimum valid Kelvin value
    pub const MIN_KELVIN: u16 = 2500;
    /// Maximum valid Kelvin value
    pub const MAX_KELVIN: u16 = 9000;
    /// Default Kelvin value (warm white)
    pub const DEFAULT_KELVIN: u16 = 3500;
    
    /// Create a new HSBK color with validation
    pub fn new(hue: u16, saturation: u16, brightness: u16, kelvin: u16) -> Result<Self> {
        if kelvin < Self::MIN_KELVIN || kelvin > Self::MAX_KELVIN {
            return Err(Error::InvalidColor(format!(
                "Kelvin must be between {} and {}, got {}",
                Self::MIN_KELVIN,
                Self::MAX_KELVIN,
                kelvin
            )));
        }
        
        Ok(Self {
            hue,
            saturation,
            brightness,
            kelvin,
        })
    }
    
    /// Create color from degrees, percentages, and Kelvin
    ///
    /// # Arguments
    /// * `hue_degrees` - Hue in degrees (0-360)
    /// * `saturation_pct` - Saturation percentage (0-100)
    /// * `brightness_pct` - Brightness percentage (0-100)
    /// * `kelvin` - Color temperature (2500-9000)
    pub fn from_degrees(
        hue_degrees: f32,
        saturation_pct: f32,
        brightness_pct: f32,
        kelvin: u16,
    ) -> Result<Self> {
        let hue = ((hue_degrees % 360.0) / 360.0 * 65535.0) as u16;
        let saturation = (saturation_pct.clamp(0.0, 100.0) / 100.0 * 65535.0) as u16;
        let brightness = (brightness_pct.clamp(0.0, 100.0) / 100.0 * 65535.0) as u16;
        
        Self::new(hue, saturation, brightness, kelvin)
    }
    
    /// Convert to degrees and percentages
    ///
    /// Returns (hue_degrees, saturation_pct, brightness_pct, kelvin)
    pub fn to_degrees(&self) -> (f32, f32, f32, u16) {
        let hue_degrees = (self.hue as f32 / 65535.0) * 360.0;
        let saturation_pct = (self.saturation as f32 / 65535.0) * 100.0;
        let brightness_pct = (self.brightness as f32 / 65535.0) * 100.0;
        
        (hue_degrees, saturation_pct, brightness_pct, self.kelvin)
    }
    
    /// Create a white color at the specified Kelvin temperature
    pub fn white(kelvin: u16) -> Result<Self> {
        Self::new(0, 0, 65535, kelvin)
    }
    
    /// Serialize to bytes (little-endian)
    pub fn to_bytes(&self) -> [u8; 8] {
        let mut bytes = [0u8; 8];
        bytes[0..2].copy_from_slice(&self.hue.to_le_bytes());
        bytes[2..4].copy_from_slice(&self.saturation.to_le_bytes());
        bytes[4..6].copy_from_slice(&self.brightness.to_le_bytes());
        bytes[6..8].copy_from_slice(&self.kelvin.to_le_bytes());
        bytes
    }
    
    /// Deserialize from bytes (little-endian)
    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        if bytes.len() < 8 {
            return Err(Error::MessageTooShort {
                expected: 8,
                actual: bytes.len(),
            });
        }
        
        let hue = u16::from_le_bytes([bytes[0], bytes[1]]);
        let saturation = u16::from_le_bytes([bytes[2], bytes[3]]);
        let brightness = u16::from_le_bytes([bytes[4], bytes[5]]);
        let kelvin = u16::from_le_bytes([bytes[6], bytes[7]]);
        
        Self::new(hue, saturation, brightness, kelvin)
    }
}

// Color constants (matching Python implementation)
impl Color {
    /// Red color
    pub const RED: Color = Color { hue: 0, saturation: 65535, brightness: 65535, kelvin: 3500 };
    /// Orange color
    pub const ORANGE: Color = Color { hue: 5461, saturation: 65535, brightness: 65535, kelvin: 3500 };
    /// Yellow color
    pub const YELLOW: Color = Color { hue: 10922, saturation: 65535, brightness: 65535, kelvin: 3500 };
    /// Green color
    pub const GREEN: Color = Color { hue: 21845, saturation: 65535, brightness: 65535, kelvin: 3500 };
    /// Cyan color
    pub const CYAN: Color = Color { hue: 32768, saturation: 65535, brightness: 65535, kelvin: 3500 };
    /// Blue color
    pub const BLUE: Color = Color { hue: 43690, saturation: 65535, brightness: 65535, kelvin: 3500 };
    /// Purple color
    pub const PURPLE: Color = Color { hue: 54613, saturation: 65535, brightness: 65535, kelvin: 3500 };
    /// Pink color
    pub const PINK: Color = Color { hue: 58275, saturation: 65535, brightness: 65535, kelvin: 3500 };
    /// White color (warm)
    pub const WHITE: Color = Color { hue: 0, saturation: 0, brightness: 65535, kelvin: 3500 };
    /// Cold white
    pub const COLD_WHITE: Color = Color { hue: 0, saturation: 0, brightness: 65535, kelvin: 9000 };
    /// Warm white
    pub const WARM_WHITE: Color = Color { hue: 0, saturation: 0, brightness: 65535, kelvin: 2500 };
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_color_creation() {
        let color = Color::new(32768, 65535, 32768, 3500).unwrap();
        assert_eq!(color.hue, 32768);
        assert_eq!(color.saturation, 65535);
        assert_eq!(color.brightness, 32768);
        assert_eq!(color.kelvin, 3500);
    }
    
    #[test]
    fn test_invalid_kelvin() {
        assert!(Color::new(0, 0, 65535, 2000).is_err());
        assert!(Color::new(0, 0, 65535, 10000).is_err());
    }
    
    #[test]
    fn test_from_degrees() {
        let color = Color::from_degrees(180.0, 50.0, 75.0, 3500).unwrap();
        let (h, s, b, k) = color.to_degrees();
        
        assert!((h - 180.0).abs() < 1.0);
        assert!((s - 50.0).abs() < 1.0);
        assert!((b - 75.0).abs() < 1.0);
        assert_eq!(k, 3500);
    }
    
    #[test]
    fn test_serialization() {
        let color = Color::new(32768, 65535, 32768, 3500).unwrap();
        let bytes = color.to_bytes();
        let deserialized = Color::from_bytes(&bytes).unwrap();
        
        assert_eq!(color, deserialized);
    }
    
    #[test]
    fn test_color_constants() {
        assert_eq!(Color::RED.hue, 0);
        assert_eq!(Color::GREEN.hue, 21845);
        assert_eq!(Color::BLUE.hue, 43690);
    }
}
