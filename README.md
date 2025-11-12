# LIFX Synthetic

Rust implementation of the LIFX LAN protocol for controlling LIFX smart lights.

## Quick Start

### Installation

**Build from source:**
```bash
cargo build --release
```

**Install to system:**
```bash
# Install the CLI tool
cargo install --path lifx-cli

# Now you can use 'lifx' from anywhere
lifx discover
```

### Firmware Effects (Matrix Devices)

**Apply to all discovered devices:**
```bash
# MORPH effect on all devices
./target/release/lifx effect morph --all --speed 3 --brightness 100

# SKY effect on all devices
./target/release/lifx effect sky --all --speed 5 --brightness 100

# Turn off all effects
./target/release/lifx effect off --all
```

**Apply to specific device:**
```bash
# SKY effect
./target/release/lifx effect sky --mac <MAC_ADDRESS> --ip <IP_ADDRESS> --speed 5 --brightness 100

# MORPH effect
./target/release/lifx effect morph --mac <MAC_ADDRESS> --ip <IP_ADDRESS> --speed 3 --brightness 100

# Turn off effects
./target/release/lifx effect off --mac <MAC_ADDRESS> --ip <IP_ADDRESS>
```

**Reset to full brightness:**
```bash
./target/release/lifx color 0 0 100 --kelvin 3500 --device <MAC_ADDRESS>
```

See [FIRMWARE_EFFECTS.md](FIRMWARE_EFFECTS.md) for detailed documentation.

## Features

- **Device Discovery**: Automatically discover LIFX devices on your local network
- **Power Control**: Turn lights on/off with optional transition duration
- **Color Control**: Set HSBK color (Hue, Saturation, Brightness, Kelvin)
- **Brightness Control**: Adjust brightness while maintaining color
- **Device Information**: Query device metadata, firmware, and capabilities
- **Type-Safe**: Leverages Rust's type system for protocol correctness
- **Fast**: Compiled binary with minimal overhead
- **Cross-Platform**: Works on macOS, Linux, and Windows

## Installation

### From Source

```bash
git clone https://github.com/nulllabs/lifx-synthetic
cd lifx-synthetic
cargo build --release
```

The binary will be available at `target/release/lifx`.

### Add to PATH

```bash
# macOS/Linux
sudo cp target/release/lifx /usr/local/bin/

# Or add to your PATH
export PATH="$PATH:$(pwd)/target/release"
```

## Usage

### Discover Devices

Find all LIFX devices on your network:

```bash
lifx discover
```

Output:
```
Discovering LIFX devices (timeout: 3s)...

Found 2 device(s):

MAC Address          IP Address       Service    Port      
------------------------------------------------------------
D0:73:D5:12:34:56    192.168.1.100    1          56700     
D0:73:D5:12:34:57    192.168.1.101    1          56700     
```

### Power Control

Turn all lights on:
```bash
lifx power on
```

Turn all lights off:
```bash
lifx power off
```

Control a specific device:
```bash
lifx power on --device D0:73:D5:12:34:56
lifx power off --device 192.168.1.100
```

With transition duration (in milliseconds):
```bash
lifx power on --duration 2000  # Fade on over 2 seconds
```

### Color Control

Set color using HSB values (Hue 0-360°, Saturation 0-100%, Brightness 0-100%):

```bash
# Red at full brightness
lifx color 0 100 100

# Blue at 50% brightness
lifx color 240 100 50

# Warm white
lifx color 0 0 100 --kelvin 2500

# Cool white
lifx color 0 0 100 --kelvin 9000
```

With transition:
```bash
lifx color 120 100 75 --duration 3000  # Fade to green over 3 seconds
```

Target specific device:
```bash
lifx color 180 100 100 --device D0:73:D5:12:34:56
```

### Brightness Control

Set brightness (0-100%):

```bash
lifx brightness 50
lifx brightness 100 --device 192.168.1.100
lifx brightness 25 --duration 1000
```

### Device Information

Get detailed information about devices:

```bash
lifx info
```

Output:
```
============================================================
Device: D0:73:D5:12:34:56
============================================================
IP Address: 192.168.1.100
Service:    1
Port:       56700
Label:      Living Room
Power:      ON
Vendor:     1
Product:    27
Version:    0

Capabilities:
  Color:     Yes
  Infrared:  No
  MultiZone: No
  Chain:     No
```

Query specific device:
```bash
lifx info --device D0:73:D5:12:34:56
```

### List Devices (Quick)

Quick device listing with 1-second timeout:

```bash
lifx list
```

### Verbose Logging

Enable debug logging:

```bash
lifx --verbose discover
lifx -v power on
```

## Architecture

The project is organized as a Cargo workspace with two crates:

- **lifx-protocol**: Core library implementing the LIFX LAN protocol
- **lifx-cli**: Command-line interface binary

### Project Structure

```
lifx-synthetic/
├── lifx-protocol/          # Core protocol library
│   └── src/
│       ├── message/        # Protocol messages
│       │   ├── frame.rs    # Header structures
│       │   ├── device.rs   # Device messages
│       │   ├── light.rs    # Light messages
│       │   └── multizone.rs
│       ├── network/        # UDP transport
│       │   ├── transport.rs
│       │   └── discovery.rs
│       ├── device/         # Device abstractions
│       │   ├── base.rs
│       │   └── light.rs
│       ├── color.rs        # HSBK color
│       ├── error.rs        # Error types
│       └── products.rs     # Product mappings
└── lifx-cli/               # CLI binary
    └── src/
        ├── commands/       # Command handlers
        └── main.rs
```

## Protocol Details

### LIFX LAN Protocol

- **Transport**: UDP on port 56700
- **Discovery**: Broadcast GetService messages
- **Addressing**: MAC address in little-endian format
- **Header**: 36 bytes (Frame + FrameAddress + ProtocolHeader)
- **Byte Order**: Little-endian for all numeric fields

### Message Types

The implementation supports 50+ message types including:

**Device Messages:**
- GetService, SetPower, GetLabel, SetLabel
- GetVersion, GetInfo, GetLocation, GetGroup
- Acknowledgement

**Light Messages:**
- LightGet, LightSetColor, LightSetPower
- LightSetWaveform (effects)
- LightGetInfrared, LightSetInfrared

**MultiZone Messages:**
- MultiZoneSetColorZones, MultiZoneGetColorZones
- MultiZoneStateZone, MultiZoneStateMultiZone

## Development

### Building

```bash
cargo build
```

### Running Tests

```bash
cargo test
```

### Running with Logging

```bash
RUST_LOG=debug cargo run -- discover
```

### Code Quality

```bash
cargo clippy
cargo fmt
```

## Comparison with Python Implementation

### Advantages

- **Performance**: 10-100x faster than Python
- **Type Safety**: Compile-time error detection
- **Memory Safety**: No runtime memory errors
- **Binary Size**: Single executable, no Python runtime
- **Concurrency**: Safe concurrent device control (future)

### API Differences

| Python | Rust |
|--------|------|
| `light.set_power("on")` | `light.set_power(&transport, true, 0)?` |
| `light.set_color([h,s,b,k])` | `light.set_color(&transport, Color::from_degrees(h,s,b,k)?, 0)?` |
| `lan.get_lights()` | `discover_devices(3)?` |
| Auto-discovery | Explicit discovery call |
| Cached state access | Explicit `refresh_*()` methods |

## Troubleshooting

### No Devices Found

1. Ensure LIFX devices are powered on and connected to the same network
2. Check firewall settings (UDP port 56700 must be open)
3. Try increasing discovery timeout: `lifx discover --timeout 5`
4. Verify network connectivity: `ping <device-ip>`

### Permission Denied

On Linux, you may need to run with sudo for UDP broadcast:

```bash
sudo lifx discover
```

Or add capabilities:

```bash
sudo setcap cap_net_raw,cap_net_admin=eip target/release/lifx
```

### Device Not Responding

1. Check if device is reachable: `ping <device-ip>`
2. Restart the LIFX device
3. Try targeting by IP instead of MAC address
4. Enable verbose logging: `lifx -v info --device <mac>`

## Contributing

Contributions are welcome! Please:

1. Fork the repository
2. Create a feature branch
3. Add tests for new functionality
4. Ensure `cargo test` and `cargo clippy` pass
5. Submit a pull request

## License

MIT License - see LICENSE file for details

## References

- [LIFX LAN Protocol Documentation](https://lan.developer.lifx.com/)
- [Python lifxlan Library](https://github.com/mclarkk/lifxlan)
- [Rust Book](https://doc.rust-lang.org/book/)

## Roadmap

- [ ] Async implementation with tokio
- [ ] Device groups and synchronized control
- [ ] Scene management (save/restore states)
- [ ] HTTP API server mode
- [ ] Configuration file support
- [ ] Shell completion scripts
- [ ] TileChain full implementation
- [ ] Waveform effects CLI commands
- [ ] Publish to crates.io

## Authors

LIFX Synthetic Contributors

## Acknowledgments

- Based on the [LIFX LAN Protocol](https://lan.developer.lifx.com/)
- Inspired by [lifxlan Python library](https://github.com/mclarkk/lifxlan) by Meghan Clark
