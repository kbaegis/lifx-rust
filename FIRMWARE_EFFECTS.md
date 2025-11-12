# LIFX Firmware Effects

This document describes how to use firmware effects (SKY, MORPH, FLAME) on LIFX matrix devices.

## Prerequisites

Build the project:
```bash
cargo build --release
```

The binary will be located at `./target/release/lifx`

## Supported Effects

### SKY Effect (LIFX Ceiling only)
Animated cloud effect with customizable colors and speed.

### MORPH Effect
Smoothly morphs between colors in a palette.

### FLAME Effect  
Flickering flame animation (uses built-in colors).

## Usage Examples

### Apply to All Discovered Devices
```bash
# Apply MORPH effect to all devices
./target/release/lifx effect morph --all --speed 3 --brightness 100

# Apply SKY effect to all devices
./target/release/lifx effect sky --all --speed 5 --brightness 100

# Turn off effects on all devices
./target/release/lifx effect off --all
```

### Apply SKY Effect (Clouds) to Specific Device
```bash
./target/release/lifx effect sky \
  --mac <MAC_ADDRESS> \
  --ip <IP_ADDRESS> \
  --speed 5 \
  --brightness 100
```

**Parameters:**
- `--mac` / `-m`: Device MAC address (required, e.g., D0:73:D5:12:34:56)
- `--ip` / `-i`: Device IP address (required)
- `--speed` / `-s`: Animation speed in seconds (default: 5)
- `--brightness` / `-b`: Brightness 0-100% (default: 100)

### Apply MORPH Effect
```bash
./target/release/lifx effect morph \
  --mac <MAC_ADDRESS> \
  --ip <IP_ADDRESS> \
  --speed 3 \
  --brightness 100
```

The MORPH effect cycles through a rainbow palette:
- Red → Green → Blue → Yellow → Magenta → Cyan

### Apply FLAME Effect
```bash
./target/release/lifx effect flame \
  --mac <MAC_ADDRESS> \
  --ip <IP_ADDRESS> \
  --speed 3
```

### Turn Off Effects
```bash
./target/release/lifx effect off \
  --mac <MAC_ADDRESS> \
  --ip <IP_ADDRESS>
```

### Reset to Full Brightness (White)
```bash
./target/release/lifx color 0 0 100 \
  --kelvin 3500 \
  --device <MAC_ADDRESS>
```

Or using the brightness command:
```bash
./target/release/lifx brightness 100 \
  --device <MAC_ADDRESS>
```

## Quick Reference

### Example Usage with Variables
```bash
# Set your device info
MAC=D0:73:D5:12:34:56
IP=192.168.1.100

# SKY effect at 17% brightness
./target/release/lifx effect sky -m $MAC -i $IP -s 5 -b 17

# MORPH effect at full brightness
./target/release/lifx effect morph -m $MAC -i $IP -s 3 -b 100

# FLAME effect
./target/release/lifx effect flame -m $MAC -i $IP -s 3

# Turn off all effects
./target/release/lifx effect off -m $MAC -i $IP

# Reset to bright white
./target/release/lifx color 0 0 100 --kelvin 3500 -d $MAC
```

## Implementation Details

### Message Structure
Firmware effects use the `TileSetTileEffect` message (type 719) with the following payload structure:

```
Offset | Size | Field
-------|------|------
0      | 2    | Reserved
2      | 4    | Instance ID
6      | 1    | Effect Type (0=OFF, 2=MORPH, 3=FLAME, 5=SKY)
7      | 4    | Speed (milliseconds)
11     | 8    | Duration (0 = infinite)
19     | 8    | Reserved
27     | 1    | Sky Type (0=SUNRISE, 1=SUNSET, 2=CLOUDS)
28     | 3    | Reserved
31     | 1    | Cloud Saturation Min (0-255)
32     | 3    | Reserved
35     | 1    | Cloud Saturation Max (0-255)
36     | 23   | Reserved
59     | 1    | Palette Count
60+    | N×8  | Palette Colors (HSBK, 4×u16 little-endian)
```

### Color Format
Colors are encoded as HSBK (4× u16 little-endian):
- Hue: 0-65535 (maps to 0-360°)
- Saturation: 0-65535 (maps to 0-100%)
- Brightness: 0-65535 (maps to 0-100%)
- Kelvin: 2500-9000

### Default Palettes

**SKY Effect:**
- Sky blue (200°, 100%, brightness%, 3500K)
- Night sky (241°, 100%, brightness%×0.01, 3500K)
- Dawn sky (189°, 100%, brightness%×0.08, 3500K)
- Dawn sun (40°, 100%, brightness%, 3500K)
- Full sun (40°, 50%, brightness%, 3500K)
- Final sun (40°, 0%, brightness%, 6500K)

**MORPH Effect:**
- Red (0°, 100%, brightness%, 3500K)
- Green (120°, 100%, brightness%, 3500K)
- Blue (240°, 100%, brightness%, 3500K)
- Yellow (60°, 100%, brightness%, 3500K)
- Magenta (300°, 100%, brightness%, 3500K)
- Cyan (180°, 100%, brightness%, 3500K)

## Troubleshooting

### Effect Not Activating
1. Verify device supports matrix effects (LIFX Ceiling, Candle, Tile)
2. Ensure device is powered on
3. Check MAC and IP addresses are correct
4. Try turning off existing effects first

### Devices Stay Dim/White
- Wrong message type (must be 719, not 718)
- Incorrect payload structure
- Device doesn't support the specific effect

### Finding Device Info
```bash
# Discover devices on network
./target/release/lifx discover

# Get device details
./target/release/lifx info --device <MAC_ADDRESS>
```

## References

- [LIFX LAN Protocol](https://lan.developer.lifx.com/)
- [aiolifx Library](https://github.com/Djelibeybi/aiolifx)
- [Home Assistant LIFX Integration](https://github.com/home-assistant/core/tree/dev/homeassistant/components/lifx)
