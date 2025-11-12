# LIFX-Synthetic Implementation Plan

## Phase 1: Foundation (Core Protocol)

### Step 1: Project Setup
**Goal**: Create Cargo workspace with proper structure

**Tasks**:
- [ ] Create workspace `Cargo.toml` with `lifx-protocol` and `lifx-cli` members
- [ ] Initialize `lifx-protocol` library crate
- [ ] Initialize `lifx-cli` binary crate
- [ ] Add core dependencies to both crates
- [ ] Set up `.gitignore` for Rust projects
- [ ] Configure `rust-toolchain.toml` for stable Rust

**Files to create**:
- `/Cargo.toml` (workspace)
- `/lifx-protocol/Cargo.toml`
- `/lifx-protocol/src/lib.rs`
- `/lifx-cli/Cargo.toml`
- `/lifx-cli/src/main.rs`

**Success criteria**: `cargo build` succeeds for both crates

---

### Step 2: Protocol Message Structures
**Goal**: Implement LIFX packet header structures with serialization

**Reference**: 
- Python: `lifxlan/message.py`
- Spec: https://lan.developer.lifx.com/docs/packet-contents

**Tasks**:
- [ ] Create `message/frame.rs` with Frame header struct (8 bytes)
  - Fields: size (u16), protocol (12 bits), addressable (1 bit), tagged (1 bit), origin (2 bits), source (u32)
  - Implement bit-packing for protocol/addressable/tagged/origin
- [ ] Create FrameAddress struct (16 bytes)
  - Fields: target (u64), reserved (48 bits), res_required (1 bit), ack_required (1 bit), sequence (u8)
- [ ] Create ProtocolHeader struct (12 bytes)
  - Fields: reserved (u64), msg_type (u16), reserved (u16)
- [ ] Implement `Message` trait with:
  - `fn pack(&self) -> Vec<u8>` - serialize to bytes
  - `fn unpack(data: &[u8]) -> Result<Self>` - deserialize from bytes
  - `fn message_type() -> u16` - return message type ID
- [ ] Add helper functions:
  - `mac_str_to_u64(mac: &str) -> Result<u64>` - convert "AA:BB:CC:DD:EE:FF" to u64
  - `u64_to_mac_str(mac: u64) -> String` - reverse conversion
  - `little_endian_pack()` - ensure little-endian byte order

**Files to create**:
- `/lifx-protocol/src/message/mod.rs`
- `/lifx-protocol/src/message/frame.rs`
- `/lifx-protocol/src/error.rs`

**Tests**:
```rust
#[test]
fn test_frame_packing() {
    let frame = Frame {
        size: 36,
        protocol: 1024,
        addressable: true,
        tagged: false,
        origin: 0,
        source: 12345,
    };
    let bytes = frame.pack();
    assert_eq!(bytes.len(), 8);
    let unpacked = Frame::unpack(&bytes).unwrap();
    assert_eq!(frame, unpacked);
}
```

**Success criteria**: All header structures serialize/deserialize correctly with unit tests

---

### Step 3: Device Message Types
**Goal**: Implement core device message types

**Reference**: Python `lifxlan/msgtypes.py` lines 14-336

**Tasks**:
- [ ] Create `message/device.rs`
- [ ] Implement message structs with payloads:
  - `GetService` (type 2) - no payload
  - `StateService` (type 3) - service (u8), port (u32)
  - `GetPower` (type 20) - no payload
  - `SetPower` (type 21) - power_level (u16)
  - `StatePower` (type 22) - power_level (u16)
  - `GetLabel` (type 23) - no payload
  - `SetLabel` (type 24) - label (32 bytes UTF-8)
  - `StateLabel` (type 25) - label (32 bytes UTF-8)
  - `GetVersion` (type 32) - no payload
  - `StateVersion` (type 33) - vendor (u32), product (u32), version (u32)
  - `GetInfo` (type 34) - no payload
  - `StateInfo` (type 35) - time (u64), uptime (u64), downtime (u64)
  - `GetLocation` (type 48) - no payload
  - `StateLocation` (type 50) - location ([u8; 16]), label (32 bytes), updated_at (u64)
  - `GetGroup` (type 51) - no payload
  - `StateGroup` (type 53) - group ([u8; 16]), label (32 bytes), updated_at (u64)
  - `Acknowledgement` (type 45) - no payload
- [ ] Implement `Message` trait for each type
- [ ] Create message type enum and dispatch

**Files to create**:
- `/lifx-protocol/src/message/device.rs`

**Tests**: Unit tests for each message type's pack/unpack

**Success criteria**: All device messages serialize/deserialize correctly

---

### Step 4: Light Message Types
**Goal**: Implement light-specific message types

**Reference**: Python `lifxlan/msgtypes.py` lines 337-476

**Tasks**:
- [ ] Create `message/light.rs`
- [ ] Implement HSBK color struct in `color.rs`:
  - Fields: hue (u16), saturation (u16), brightness (u16), kelvin (u16)
  - Validation: kelvin range 2500-9000
- [ ] Implement light message structs:
  - `LightGet` (type 101) - no payload
  - `LightSetColor` (type 102) - reserved (u8), color (HSBK), duration (u32)
  - `LightSetWaveform` (type 103) - transient (u8), color (HSBK), period (u32), cycles (f32), duty_cycle (i16), waveform (u8)
  - `LightState` (type 107) - color (HSBK), reserved (u16), power (u16), label (32 bytes), reserved (u64)
  - `LightGetPower` (type 116) - no payload
  - `LightSetPower` (type 117) - power (u16), duration (u32)
  - `LightStatePower` (type 118) - power (u16)
  - `LightGetInfrared` (type 120) - no payload
  - `LightSetInfrared` (type 122) - brightness (u16)
  - `LightStateInfrared` (type 121) - brightness (u16)
- [ ] Implement `Message` trait for each type

**Files to create**:
- `/lifx-protocol/src/message/light.rs`
- `/lifx-protocol/src/color.rs`

**Tests**: Unit tests for color validation and light message serialization

**Success criteria**: All light messages work correctly, color validation enforced

---

### Step 5: Specialized Message Types
**Goal**: Implement MultiZone and TileChain messages

**Reference**: Python `lifxlan/msgtypes.py` lines 477-end

**Tasks**:
- [ ] Create `message/multizone.rs`:
  - `MultiZoneGetColorZones` (type 502)
  - `MultiZoneStateZone` (type 503)
  - `MultiZoneSetColorZones` (type 501)
  - `MultiZoneStateMultiZone` (type 506)
  - `MultiZoneSetExtendedColorZones` (type 510)
  - `GetMultiZoneEffect` (type 507)
  - `SetMultiZoneEffect` (type 508)
  - `StateMultiZoneEffect` (type 509)
- [ ] Create `message/tilechain.rs`:
  - TileChain-specific messages (reference Python `tilechain.py`)
- [ ] Create `message/infrared.rs` (if not already in light.rs)

**Files to create**:
- `/lifx-protocol/src/message/multizone.rs`
- `/lifx-protocol/src/message/tilechain.rs`

**Success criteria**: All specialized messages implemented with tests

---

## Phase 2: Network Layer

### Step 6: UDP Transport
**Goal**: Implement UDP socket communication

**Reference**: Python `lifxlan/device.py` and `lifxlan/lifxlan.py`

**Tasks**:
- [ ] Create `network/transport.rs`
- [ ] Implement `UdpTransport` struct:
  - Socket creation and binding
  - Broadcast address calculation (per network interface)
  - Send message to broadcast address
  - Send message to specific IP address
  - Receive messages with timeout
  - Response correlation by (source, sequence, target)
- [ ] Implement sequence number management:
  - Per-device sequence counter (wraps at 255)
  - Thread-safe counter using `Arc<Mutex<HashMap<String, u8>>>`
- [ ] Add retry logic with exponential backoff
- [ ] Handle socket errors gracefully

**Files to create**:
- `/lifx-protocol/src/network/mod.rs`
- `/lifx-protocol/src/network/transport.rs`

**Tests**: Mock UDP server for testing send/receive

**Success criteria**: Can send and receive UDP packets on port 56700

---

### Step 7: Device Discovery
**Goal**: Implement device discovery mechanism

**Reference**: Python `lifxlan/lifxlan.py` `discover_devices()` method

**Tasks**:
- [ ] Create `network/discovery.rs`
- [ ] Implement `discover()` function:
  - Broadcast `GetService` message
  - Collect `StateService` responses with timeout
  - Extract MAC address and IP from responses
  - Return list of discovered devices
- [ ] Add configurable timeout (default 1 second)
- [ ] Support multiple network interfaces
- [ ] Deduplicate devices by MAC address

**Files to create**:
- `/lifx-protocol/src/network/discovery.rs`

**Tests**: Integration test with mock devices

**Success criteria**: Discovery finds all devices on local network

---

## Phase 3: Device Abstraction

### Step 8: Base Device Implementation
**Goal**: Create Device trait and base implementation

**Reference**: Python `lifxlan/device.py`

**Tasks**:
- [ ] Create `device/mod.rs` with `Device` trait
- [ ] Define trait methods:
  - `mac_addr(&self) -> &str`
  - `ip_addr(&self) -> &str`
  - `label(&self) -> Option<&str>`
  - `refresh_label(&mut self) -> Result<String>`
  - `set_label(&mut self, label: &str) -> Result<()>`
  - `power(&self) -> Option<bool>`
  - `refresh_power(&mut self) -> Result<bool>`
  - `set_power(&mut self, on: bool, duration_ms: u32) -> Result<()>`
  - `version(&self) -> Option<(u32, u32, u32)>`
  - `refresh_version(&mut self) -> Result<(u32, u32, u32)>`
  - `supports_color(&self) -> bool`
  - `supports_multizone(&self) -> bool`
  - `supports_chain(&self) -> bool`
  - `supports_infrared(&self) -> bool`
- [ ] Create `BaseDevice` struct with state caching
- [ ] Implement products.rs with product/feature mappings (from Python `products.py`)

**Files to create**:
- `/lifx-protocol/src/device/mod.rs`
- `/lifx-protocol/src/device/base.rs`
- `/lifx-protocol/src/products.rs`

**Tests**: Unit tests for state caching behavior

**Success criteria**: Base device can query and cache state

---

### Step 9: Light Device Implementation
**Goal**: Implement Light device with color control

**Reference**: Python `lifxlan/light.py`

**Tasks**:
- [ ] Create `device/light.rs`
- [ ] Implement `Light` struct extending `BaseDevice`
- [ ] Add light-specific methods:
  - `color(&self) -> Option<Color>`
  - `refresh_color(&mut self) -> Result<Color>`
  - `set_color(&mut self, color: Color, duration_ms: u32) -> Result<()>`
  - `set_hue(&mut self, hue: u16, duration_ms: u32) -> Result<()>`
  - `set_saturation(&mut self, sat: u16, duration_ms: u32) -> Result<()>`
  - `set_brightness(&mut self, brightness: u16, duration_ms: u32) -> Result<()>`
  - `set_kelvin(&mut self, kelvin: u16, duration_ms: u32) -> Result<()>`
  - `set_waveform(&mut self, params: WaveformParams) -> Result<()>`
  - `infrared(&self) -> Option<u16>`
  - `set_infrared(&mut self, brightness: u16) -> Result<()>`
- [ ] Add color constants (RED, BLUE, GREEN, etc.)

**Files to create**:
- `/lifx-protocol/src/device/light.rs`

**Tests**: Unit tests for color manipulation

**Success criteria**: Light device can control color and effects

---

### Step 10: Specialized Device Types
**Goal**: Implement MultiZoneLight and TileChain

**Reference**: Python `lifxlan/multizonelight.py` and `lifxlan/tilechain.py`

**Tasks**:
- [ ] Create `device/multizone.rs`:
  - `MultiZoneLight` struct
  - `get_color_zones(start, end) -> Result<Vec<Color>>`
  - `set_zone_color(start, end, color, duration) -> Result<()>`
  - `set_zone_colors(colors, duration) -> Result<()>`
  - `get_multizone_effect() -> Result<Effect>`
  - `set_multizone_effect(effect) -> Result<()>`
- [ ] Create `device/tilechain.rs`:
  - `TileChain` struct
  - `Tile` struct for tile info
  - `get_tile_info() -> Result<Vec<Tile>>`
  - `get_tile_colors(start_index) -> Result<Vec<Color>>`
  - `set_tile_colors(start_index, colors) -> Result<()>`
  - `get_tilechain_colors() -> Result<Vec<Color>>`
  - `set_tilechain_colors(colors) -> Result<()>`
  - `project_matrix(matrix) -> Result<()>`
  - `get_canvas_dimensions() -> Result<(usize, usize)>`

**Files to create**:
- `/lifx-protocol/src/device/multizone.rs`
- `/lifx-protocol/src/device/tilechain.rs`

**Tests**: Unit tests for zone/tile manipulation

**Success criteria**: Specialized devices work correctly

---

## Phase 4: CLI Interface

### Step 11: CLI Structure
**Goal**: Build command-line interface with clap

**Tasks**:
- [ ] Create `lifx-cli/src/main.rs` with clap derive macros
- [ ] Define CLI structure:
  ```rust
  #[derive(Parser)]
  struct Cli {
      #[command(subcommand)]
      command: Commands,
  }
  
  #[derive(Subcommand)]
  enum Commands {
      Discover { timeout: Option<u64> },
      List,
      Power { state: PowerState, device: Option<String> },
      Color { hue: u16, sat: u16, brightness: u16, kelvin: Option<u16> },
      Brightness { level: u8 },
      Info { device: Option<String> },
      Effect { /* ... */ },
  }
  ```
- [ ] Create command modules in `commands/`
- [ ] Implement output formatting with `colored` crate

**Files to create**:
- `/lifx-cli/src/commands/mod.rs`
- `/lifx-cli/src/commands/discover.rs`
- `/lifx-cli/src/commands/power.rs`
- `/lifx-cli/src/commands/color.rs`
- `/lifx-cli/src/commands/info.rs`
- `/lifx-cli/src/output.rs`

**Success criteria**: CLI parses all commands correctly

---

### Step 12: Command Implementations
**Goal**: Implement each CLI command

**Tasks**:
- [ ] Implement `discover` command:
  - Run device discovery
  - Display table of devices (MAC, IP, Label, Product)
- [ ] Implement `list` command:
  - Quick discovery with cached results
- [ ] Implement `power` command:
  - Target specific device or all devices
  - Support on/off/toggle
  - Optional duration parameter
- [ ] Implement `color` command:
  - Set HSBK color
  - Support named colors (red, blue, etc.)
  - Optional duration
- [ ] Implement `brightness` command:
  - Set brightness 0-100%
  - Convert to 0-65535 range
- [ ] Implement `info` command:
  - Display device information
  - Firmware versions, uptime, etc.
- [ ] Implement `effect` command:
  - Waveform effects
  - MultiZone effects
  - TileChain effects

**Success criteria**: All commands work end-to-end

---

## Phase 5: Testing & Documentation

### Step 13: Unit Tests
**Goal**: Comprehensive unit test coverage

**Tasks**:
- [ ] Test all message serialization/deserialization
- [ ] Test color validation and conversion
- [ ] Test MAC address parsing
- [ ] Test sequence number wrapping
- [ ] Test state caching logic
- [ ] Property-based tests with `proptest`:
  - Message round-trip (pack -> unpack -> pack)
  - Color value ranges
  - Sequence number wrapping

**Success criteria**: >80% code coverage, all tests pass

---

### Step 14: Integration Tests
**Goal**: Test real device communication

**Tasks**:
- [ ] Create mock UDP server for testing
- [ ] Test device discovery flow
- [ ] Test power control flow
- [ ] Test color control flow
- [ ] Test error handling (timeout, invalid response)
- [ ] Optional: Test with real LIFX devices if available

**Files to create**:
- `/tests/integration/discovery_test.rs`
- `/tests/integration/power_test.rs`
- `/tests/integration/color_test.rs`

**Success criteria**: All integration tests pass

---

### Step 15: Documentation
**Goal**: Complete user and developer documentation

**Tasks**:
- [ ] Write comprehensive README.md:
  - Installation instructions
  - Usage examples for each command
  - Comparison with Python library
  - Troubleshooting guide
- [ ] Add rustdoc comments to all public APIs
- [ ] Create MIGRATION_GUIDE.md for Python users
- [ ] Add examples/ directory with sample programs
- [ ] Generate API documentation with `cargo doc`

**Files to create**:
- `/README.md`
- `/MIGRATION_GUIDE.md`
- `/examples/hello_world.rs`
- `/examples/color_cycle.rs`

**Success criteria**: Documentation is clear and complete

---

## Timeline Estimate

- **Phase 1** (Foundation): 3-4 days
- **Phase 2** (Network): 2-3 days
- **Phase 3** (Devices): 3-4 days
- **Phase 4** (CLI): 2-3 days
- **Phase 5** (Testing & Docs): 2-3 days

**Total**: ~12-17 days for full implementation

## Dependencies Summary

### lifx-protocol/Cargo.toml
```toml
[dependencies]
byteorder = "1.5"
thiserror = "1.0"
log = "0.4"

[dev-dependencies]
proptest = "1.4"
env_logger = "0.11"
```

### lifx-cli/Cargo.toml
```toml
[dependencies]
lifx-protocol = { path = "../lifx-protocol" }
clap = { version = "4.5", features = ["derive"] }
anyhow = "1.0"
env_logger = "0.11"
colored = "2.1"
```

## Success Metrics

1. **Functionality**: All Python examples can be replicated in Rust
2. **Performance**: Discovery completes in <2 seconds for 10 devices
3. **Reliability**: No panics, all errors handled gracefully
4. **Code Quality**: Passes `cargo clippy` with no warnings
5. **Testing**: >80% code coverage with unit and integration tests
6. **Documentation**: All public APIs documented, README complete
7. **Build**: `cargo build --release` succeeds, binary <5MB

## Next Steps After Completion

1. Publish to crates.io
2. Add GitHub Actions CI/CD
3. Create Docker container for easy deployment
4. Add shell completion scripts
5. Consider async implementation for better performance
6. Add configuration file support
7. Implement device groups and scenes
