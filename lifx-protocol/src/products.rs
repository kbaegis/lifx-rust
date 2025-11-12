//! Product and feature mappings
//!
//! Maps vendor/product IDs to device capabilities

/// Product features
#[derive(Debug, Clone, Copy)]
pub struct ProductFeatures {
    pub color: bool,
    pub infrared: bool,
    pub multizone: bool,
    pub chain: bool,
    pub temperature_range: Option<(u16, u16)>,
}

impl ProductFeatures {
    pub const fn new(color: bool, infrared: bool, multizone: bool, chain: bool) -> Self {
        Self {
            color,
            infrared,
            multizone,
            chain,
            temperature_range: Some((2500, 9000)),
        }
    }
}

/// Product information
#[derive(Debug, Clone)]
pub struct ProductInfo {
    pub vendor_id: u32,
    pub product_id: u32,
    pub name: &'static str,
    pub features: ProductFeatures,
}

/// LIFX vendor ID
pub const LIFX_VENDOR_ID: u32 = 1;

/// Get product info by vendor and product ID
pub fn get_product_info(vendor: u32, product: u32) -> Option<ProductInfo> {
    if vendor != LIFX_VENDOR_ID {
        return None;
    }
    
    let (name, features) = match product {
        // Original 1000
        1 => ("Original 1000", ProductFeatures::new(true, false, false, false)),
        
        // Color 1000
        3 => ("Color 1000", ProductFeatures::new(true, false, false, false)),
        
        // White 800 (Low Voltage)
        10 => ("White 800 (Low Voltage)", ProductFeatures::new(false, false, false, false)),
        
        // White 800 (High Voltage)
        11 => ("White 800 (High Voltage)", ProductFeatures::new(false, false, false, false)),
        
        // White 900 BR30 (Low Voltage)
        18 => ("White 900 BR30 (Low Voltage)", ProductFeatures::new(false, false, false, false)),
        
        // White 900 BR30 (High Voltage)
        20 => ("White 900 BR30 (High Voltage)", ProductFeatures::new(false, false, false, false)),
        
        // Color 1000 BR30
        22 => ("Color 1000 BR30", ProductFeatures::new(true, false, false, false)),
        
        // Color 1000
        27 => ("Color 1000", ProductFeatures::new(true, false, false, false)),
        
        // LIFX A19
        29 => ("LIFX A19", ProductFeatures::new(true, false, false, false)),
        
        // LIFX BR30
        31 => ("LIFX BR30", ProductFeatures::new(true, false, false, false)),
        
        // LIFX+ A19
        32 => ("LIFX+ A19", ProductFeatures::new(true, true, false, false)),
        
        // LIFX Z
        33 => ("LIFX Z", ProductFeatures::new(true, false, true, false)),
        
        // LIFX+ BR30
        36 => ("LIFX+ BR30", ProductFeatures::new(true, true, false, false)),
        
        // LIFX Beam
        38 => ("LIFX Beam", ProductFeatures::new(true, false, true, false)),
        
        // LIFX Z 2
        85 => ("LIFX Z 2", ProductFeatures::new(true, false, true, false)),
        
        // LIFX Downlight
        43 | 44 | 45 | 46 => ("LIFX Downlight", ProductFeatures::new(true, false, false, false)),
        
        // LIFX A19
        49 | 52 => ("LIFX A19", ProductFeatures::new(true, false, false, false)),
        
        // LIFX BR30
        50 | 51 => ("LIFX BR30", ProductFeatures::new(true, false, false, false)),
        
        // LIFX Tile
        55 => ("LIFX Tile", ProductFeatures::new(true, false, false, true)),
        
        // LIFX Mini White
        56 | 58 | 60 => ("LIFX Mini White", ProductFeatures::new(false, false, false, false)),
        
        // LIFX Mini
        57 | 59 => ("LIFX Mini", ProductFeatures::new(true, false, false, false)),
        
        // LIFX GU10
        61 | 62 | 64 => ("LIFX GU10", ProductFeatures::new(true, false, false, false)),
        
        // LIFX Candle
        68 | 81 | 82 => ("LIFX Candle", ProductFeatures::new(true, false, false, false)),
        
        // Unknown product
        _ => return None,
    };
    
    Some(ProductInfo {
        vendor_id: vendor,
        product_id: product,
        name,
        features,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_product_lookup() {
        let info = get_product_info(LIFX_VENDOR_ID, 27).unwrap();
        assert_eq!(info.name, "Color 1000");
        assert!(info.features.color);
        assert!(!info.features.infrared);
    }
    
    #[test]
    fn test_unknown_product() {
        assert!(get_product_info(LIFX_VENDOR_ID, 9999).is_none());
        assert!(get_product_info(999, 1).is_none());
    }
}
