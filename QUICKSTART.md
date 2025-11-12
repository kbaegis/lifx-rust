# LIFX-Synthetic Quick Start Guide

## Installation

```bash
cd /Users/poseidon/source/nulllabs/lifx-synthetic
cargo build --release
```

Binary location: `target/release/lifx`

## Basic Commands

### 1. Discover Devices

```bash
./target/release/lifx discover
```

### 2. Turn Lights On/Off

```bash
# All lights
./target/release/lifx power on
./target/release/lifx power off

# Specific device
./target/release/lifx power on --device D0:73:D5:12:34:56
```

### 3. Set Color

```bash
# Red (Hue 0°, Saturation 100%, Brightness 100%)
./target/release/lifx color 0 100 100

# Blue
./target/release/lifx color 240 100 100

# Green with fade
./target/release/lifx color 120 100 100 --duration 2000
```

### 4. Set Brightness

```bash
# 50% brightness
./target/release/lifx brightness 50

# Dim to 10% over 3 seconds
./target/release/lifx brightness 10 --duration 3000
```

### 5. Get Device Info

```bash
./target/release/lifx info
```

## Common Use Cases

### Morning Routine
```bash
# Gradually turn on lights to warm white
./target/release/lifx color 0 0 100 --kelvin 2500 --duration 5000
./target/release/lifx power on --duration 5000
```

### Evening Routine
```bash
# Dim lights to warm white
./target/release/lifx color 0 0 30 --kelvin 2500 --duration 3000
```

### Party Mode
```bash
# Cycle through colors
./target/release/lifx color 0 100 100    # Red
sleep 2
./target/release/lifx color 120 100 100  # Green
sleep 2
./target/release/lifx color 240 100 100  # Blue
```

### Focus Mode
```bash
# Bright cool white
./target/release/lifx color 0 0 100 --kelvin 6500
```

## Troubleshooting

### No devices found?
1. Check devices are powered on
2. Verify network connection
3. Increase timeout: `lifx discover --timeout 5`

### Permission denied?
On Linux, you may need sudo for UDP broadcast:
```bash
sudo ./target/release/lifx discover
```

### Device not responding?
1. Check device is reachable: `ping <device-ip>`
2. Try targeting by IP: `lifx power on --device 192.168.1.100`
3. Enable verbose logging: `lifx -v info`

## Next Steps

- Read the full [README.md](README.md) for detailed documentation
- Check [ARCHITECTURE.md](ARCHITECTURE.md) for implementation details
- Review [IMPLEMENTATION_PLAN.md](IMPLEMENTATION_PLAN.md) for development roadmap

## Color Reference

| Color | Hue | Saturation | Brightness |
|-------|-----|------------|------------|
| Red | 0 | 100 | 100 |
| Orange | 30 | 100 | 100 |
| Yellow | 60 | 100 | 100 |
| Green | 120 | 100 | 100 |
| Cyan | 180 | 100 | 100 |
| Blue | 240 | 100 | 100 |
| Purple | 270 | 100 | 100 |
| Pink | 300 | 100 | 100 |
| White | 0 | 0 | 100 |

## Kelvin Reference

| Temperature | Kelvin | Description |
|-------------|--------|-------------|
| Warm White | 2500 | Candlelight |
| Soft White | 3000 | Incandescent |
| Neutral | 3500 | Default |
| Cool White | 5000 | Daylight |
| Bright White | 6500 | Overcast |
| Very Cool | 9000 | Maximum |
