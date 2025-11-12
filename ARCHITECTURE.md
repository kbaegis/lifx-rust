# LIFX-Synthetic Architecture

## Overview
Rust-based CLI utility implementing the LIFX LAN protocol specification for local control of LIFX devices.

## Project Structure

```
lifx-synthetic/
├── Cargo.toml              # Workspace definition
├── lifx-protocol/          # Core protocol library
│   ├── Cargo.toml
│   └── src/
│       ├── lib.rs
│       ├── message/        # Protocol message structures
│       │   ├── mod.rs
│       │   ├── frame.rs    # Frame, FrameAddress, ProtocolHeader
│       │   ├── device.rs   # Device message types
│       │   ├── light.rs    # Light message types
│       │   ├── multizone.rs
│       │   ├── tilechain.rs
│       │   └── infrared.rs
│       ├── network/        # UDP networking layer
│       │   ├── mod.rs
│       │   ├── transport.rs
│       │   └── discovery.rs
│       ├── device/         # Device abstractions
│       │   ├── mod.rs
│       │   ├── base.rs     # Base Device trait
│       │   ├── light.rs
│       │   ├── multizone.rs
│       │   └── tilechain.rs
│       ├── color.rs        # HSBK color representation
│       ├── error.rs        # Error types
│       └── products.rs     # Product/feature mappings
├── lifx-cli/               # CLI binary
│   ├── Cargo.toml
│   └── src/
│       ├── main.rs
│       ├── commands/       # CLI command handlers
│       │   ├── mod.rs
│       │   ├── discover.rs
│       │   ├── power.rs
│       │   ├── color.rs
│       │   ├── info.rs
│       │   └── effects.rs
│       └── output.rs       # Output formatting
└── tests/
    ├── integration/
    └── fixtures/
```

## Core Components

### 1. Protocol Layer (`lifx-protocol/src/message/`)

#### Frame Structure
- **Frame Header** (8 bytes): size, protocol, addressable, tagged, origin, source
- **Frame Address** (16 bytes): target MAC, reserved, ack_required, res_required, sequence
- **Protocol Header** (12 bytes): reserved, message type, reserved
- Total header: 36 bytes

#### Message Types
Based on Python implementation analysis:

**Device Messages:**
- GetService (2) / StateService (3)
- GetPower (20) / SetPower (21) / StatePower (22)
- GetLabel (23) / SetLabel (24) / StateLabel (25)
- GetVersion (32) / StateVersion (33)
- GetInfo (34) / StateInfo (35)
- GetLocation (48) / StateLocation (50)
- GetGroup (51) / StateGroup (53)
- GetHostFirmware (14) / StateHostFirmware (15)
- GetWifiFirmware (18) / StateWifiFirmware (19)
- Acknowledgement (45)
- EchoRequest (58) / EchoResponse (59)

**Light Messages:**
- LightGet (101) / LightState (107)
- LightSetColor (102)
- LightSetWaveform (103)
- LightGetPower (116) / LightSetPower (117) / LightStatePower (118)
- LightGetInfrared (120) / LightSetInfrared (122) / LightStateInfrared (121)

**MultiZone Messages:**
- MultiZoneGetColorZones (502) / MultiZoneStateZone (503) / MultiZoneStateMultiZone (506)
- MultiZoneSetColorZones (501)
- MultiZoneSetExtendedColorZones (510)
- GetMultiZoneEffect (507) / SetMultiZoneEffect (508) / StateMultiZoneEffect (509)

**TileChain Messages:**
- GetTileEffect / SetTileEffect / StateTileEffect
- GetDeviceChain / StateDeviceChain
- SetUserPosition / GetTileState64 / StateTileState64

### 2. Network Layer (`lifx-protocol/src/network/`)

#### Transport
- UDP socket management (port 56700)
- Broadcast address calculation per network interface
- Unicast message sending to specific devices
- Response collection with timeout handling
- Sequence number management per device

#### Discovery
- Broadcast GetService messages
- Collect StateService responses
- Build device list with MAC addresses and IP addresses
- Retry logic with configurable timeout

### 3. Device Layer (`lifx-protocol/src/device/`)

#### Device Trait
```rust
pub trait Device {
    fn mac_addr(&self) -> &str;
    fn ip_addr(&self) -> &str;
    fn label(&self) -> Option<&str>;
    fn power(&self) -> Result<bool>;
    fn set_power(&mut self, on: bool, duration_ms: u32) -> Result<()>;
    fn get_version(&self) -> Result<(u32, u32, u32)>; // (vendor, product, version)
    fn supports_color(&self) -> bool;
    fn supports_multizone(&self) -> bool;
    fn supports_chain(&self) -> bool;
    fn supports_infrared(&self) -> bool;
}
```

#### Light Device
- Extends Device with color control
- HSBK color representation (Hue: 0-65535, Saturation: 0-65535, Brightness: 0-65535, Kelvin: 2500-9000)
- Waveform effects (Saw, Sine, HalfSine, Triangle, Pulse)
- State caching to minimize network calls

#### MultiZoneLight
- Zone-based color control
- Extended color zones support (up to 82 zones)
- Firmware effects (Move effect)

#### TileChain
- Tile-based LED matrix control
- Canvas projection
- Tile coordinate management
- Firmware effects (Morph, Flame)

### 4. CLI Interface (`lifx-cli/`)

#### Command Structure
```
lifx-synthetic discover [--timeout <seconds>]
lifx-synthetic power <on|off> [--device <name|mac>] [--duration <ms>]
lifx-synthetic color <hue> <saturation> <brightness> [kelvin] [--device <name|mac>] [--duration <ms>]
lifx-synthetic brightness <0-100> [--device <name|mac>] [--duration <ms>]
lifx-synthetic info [--device <name|mac>]
lifx-synthetic list
lifx-synthetic effect <waveform> [--device <name|mac>] [options]
```

## Key Design Decisions

### 1. Little-Endian Encoding
All numeric fields use little-endian byte order per LIFX spec. Use `byteorder` crate or native Rust `to_le_bytes()`.

### 2. Error Handling
- Custom error types using `thiserror`
- Network errors, timeout errors, protocol errors
- Graceful degradation for partial device responses

### 3. Async vs Sync
- **Initial implementation**: Synchronous for simplicity
- **Future enhancement**: Async with `tokio` for better performance with multiple devices

### 4. State Management
- Device state caching to reduce network traffic
- Explicit refresh methods when fresh data needed
- Stale state warnings after timeout period

### 5. Testing Strategy
- **Unit tests**: Protocol serialization/deserialization
- **Integration tests**: Mock UDP server for device simulation
- **Property tests**: Use `proptest` for message round-trip validation

## Dependencies

### Core Library
```toml
[dependencies]
byteorder = "1.5"
thiserror = "1.0"
log = "0.4"
```

### CLI
```toml
[dependencies]
lifx-protocol = { path = "../lifx-protocol" }
clap = { version = "4.5", features = ["derive"] }
env_logger = "0.11"
anyhow = "1.0"
colored = "2.1"
```

### Testing
```toml
[dev-dependencies]
proptest = "1.4"
mockall = "0.12"
```

## Migration from Python

### API Equivalence

| Python | Rust |
|--------|------|
| `LifxLAN()` | `LifxLan::new()` |
| `lan.get_lights()` | `lan.discover_lights()` |
| `light.set_color([h,s,b,k])` | `light.set_color(Color::hsbk(h,s,b,k))` |
| `light.set_power("on")` | `light.set_power(true, 0)` |
| `light.get_label()` | `light.label()` or `light.refresh_label()` |

### Breaking Changes
- Rust uses `Result<T>` for fallible operations
- No automatic type coercion (e.g., power must be bool, not string)
- Explicit duration parameters (no default arguments)
- State access requires explicit refresh or cached access

## Performance Considerations

1. **Discovery optimization**: Parallel device queries after initial discovery
2. **Batch operations**: Group commands for multiple devices
3. **Connection pooling**: Reuse UDP sockets
4. **Response correlation**: Match responses using (source, sequence, target) tuple

## Security Considerations

1. **Local network only**: No internet/cloud communication
2. **No authentication**: LIFX LAN protocol has no auth mechanism
3. **Input validation**: Validate all user inputs (MAC addresses, color values, etc.)
4. **Resource limits**: Timeout and retry limits to prevent DoS

## Future Enhancements

1. **Async runtime**: Migrate to tokio for better concurrency
2. **Device groups**: Synchronized multi-device control
3. **Scene management**: Save/restore device states
4. **HTTP API**: Optional REST API server
5. **Configuration file**: Persist device names and preferences
6. **Shell completion**: Generate completion scripts for bash/zsh/fish
