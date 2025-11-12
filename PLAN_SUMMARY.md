# LIFX-Synthetic Rust Implementation - Plan Summary

## Project Overview

**Goal**: Reimplement the Python `lifxlan` library as a Rust-based CLI utility for controlling LIFX devices over LAN.

**Source Reference**: `/Users/poseidon/source/nulllabs/lifx-synthetic/lifxlan` (Python implementation)

**Specification**: https://lan.developer.lifx.com/docs/introduction

## Key Findings from Python Analysis

### Architecture
- **Core Components**:
  - `message.py`: Binary packet structure (36-byte header + payload)
  - `msgtypes.py`: 50+ message types for device/light/multizone/tilechain control
  - `device.py`: Base device abstraction with UDP networking
  - `light.py`: Light-specific functionality (color, effects)
  - `multizonelight.py`: Zone-based LED strips (LIFX Z, Beam)
  - `tilechain.py`: Matrix-based LED tiles
  - `lifxlan.py`: Discovery and broadcast operations
  - `unpack.py`: Message deserialization

### Protocol Details
- **Transport**: UDP on port 56700
- **Discovery**: Broadcast GetService (type 2) messages
- **Addressing**: MAC address in little-endian format
- **Header**: 36 bytes (Frame 8B + FrameAddress 16B + ProtocolHeader 12B)
- **Byte Order**: Little-endian for all numeric fields
- **Message Types**: ~50 types covering device, light, multizone, tilechain operations

### Key Features to Implement
1. Device discovery via UDP broadcast
2. Power control (on/off with duration)
3. Color control (HSBK: Hue, Saturation, Brightness, Kelvin)
4. Waveform effects (Saw, Sine, Triangle, Pulse)
5. MultiZone support (zone-based color control)
6. TileChain support (matrix LED control)
7. Infrared brightness control
8. Device metadata (label, version, firmware, location, group)

## Rust Implementation Strategy

### Project Structure
```
lifx-synthetic/
├── Cargo.toml              # Workspace
├── lifx-protocol/          # Core library
│   ├── src/
│   │   ├── message/        # Protocol messages
│   │   ├── network/        # UDP transport
│   │   ├── device/         # Device abstractions
│   │   ├── color.rs
│   │   ├── error.rs
│   │   └── products.rs
└── lifx-cli/               # CLI binary
    └── src/
        ├── commands/       # Command handlers
        └── main.rs
```

### Technology Stack
- **Language**: Rust (stable)
- **CLI Framework**: clap v4 (derive macros)
- **Error Handling**: thiserror + anyhow
- **Serialization**: byteorder (little-endian)
- **Testing**: proptest (property-based), standard unit/integration tests
- **Logging**: log + env_logger

### Design Principles
1. **Type Safety**: Leverage Rust's type system for protocol correctness
2. **Error Handling**: No panics, all errors as Result<T>
3. **Zero-Copy**: Minimize allocations in hot paths
4. **Testability**: Mock UDP layer for testing
5. **12-Factor**: Configuration via environment, stateless design
6. **TDD**: Write tests before implementation

## Implementation Phases

### Phase 1: Foundation (3-4 days)
- Cargo workspace setup
- Protocol message structures (Frame, FrameAddress, ProtocolHeader)
- Device message types (GetService, SetPower, GetLabel, etc.)
- Light message types (LightSetColor, LightSetPower, etc.)
- Specialized messages (MultiZone, TileChain)

### Phase 2: Network Layer (2-3 days)
- UDP transport implementation
- Broadcast address calculation
- Device discovery mechanism
- Response correlation and timeout handling

### Phase 3: Device Abstraction (3-4 days)
- Device trait and base implementation
- Light device with color control
- MultiZoneLight implementation
- TileChain implementation
- Product/feature mappings

### Phase 4: CLI Interface (2-3 days)
- Command structure with clap
- Command implementations (discover, power, color, info, effects)
- Output formatting
- Error reporting

### Phase 5: Testing & Documentation (2-3 days)
- Unit tests (>80% coverage)
- Integration tests with mock UDP
- Property-based tests
- README and API documentation
- Migration guide for Python users

**Total Estimate**: 12-17 days

## Key Differences from Python

### Advantages
1. **Performance**: Compiled binary, faster execution
2. **Type Safety**: Compile-time error detection
3. **Memory Safety**: No runtime errors from memory issues
4. **Concurrency**: Safe concurrent device control (future enhancement)
5. **Binary Size**: Single executable, no Python runtime needed

### Challenges
1. **No Dynamic Typing**: More explicit type conversions
2. **Lifetime Management**: Careful ownership design needed
3. **Error Handling**: More verbose than Python exceptions
4. **Learning Curve**: Rust-specific concepts (ownership, borrowing)

### API Differences
- Python: `light.set_power("on")` → Rust: `light.set_power(true, 0)?`
- Python: `light.set_color([h,s,b,k])` → Rust: `light.set_color(Color::hsbk(h,s,b,k))?`
- Python: Auto-discovery → Rust: Explicit `discover()` call
- Python: Cached state access → Rust: Explicit `refresh_*()` methods

## Testing Strategy

### Unit Tests
- Message serialization/deserialization round-trips
- Color validation and conversion
- MAC address parsing
- Sequence number wrapping
- State caching behavior

### Integration Tests
- Mock UDP server for device simulation
- Discovery flow end-to-end
- Power/color control flows
- Error handling (timeouts, invalid responses)

### Property-Based Tests
- Message pack/unpack invariants
- Color value ranges
- Sequence number properties

## Success Criteria

1. ✅ All Python examples can be replicated in Rust
2. ✅ Discovery completes in <2 seconds for 10 devices
3. ✅ No panics, all errors handled gracefully
4. ✅ Passes `cargo clippy` with no warnings
5. ✅ >80% code coverage
6. ✅ All public APIs documented
7. ✅ Binary size <5MB in release mode
8. ✅ `cargo build` succeeds with zero warnings

## Documentation Deliverables

1. **README.md**: Installation, usage examples, troubleshooting
2. **ARCHITECTURE.md**: System design and component overview (✅ Created)
3. **IMPLEMENTATION_PLAN.md**: Detailed step-by-step plan (✅ Created)
4. **MIGRATION_GUIDE.md**: Guide for Python users
5. **API Documentation**: Generated via `cargo doc`
6. **Examples**: Sample programs demonstrating key features

## Next Steps

1. Review and approve this plan
2. Begin Phase 1: Project setup and protocol foundation
3. Implement incrementally with tests at each step
4. Regular checkpoints after each phase
5. Final integration testing with real LIFX devices (if available)

## References

- **LIFX LAN Protocol**: https://lan.developer.lifx.com/
- **Python Implementation**: `/Users/poseidon/source/nulllabs/lifx-synthetic/lifxlan`
- **Rust Book**: https://doc.rust-lang.org/book/
- **Clap Documentation**: https://docs.rs/clap/
- **12-Factor App**: https://12factor.net/

## Questions to Resolve

1. Do you have physical LIFX devices for testing?
2. Should we prioritize async implementation or start with sync?
3. Any specific CLI commands beyond the basics?
4. Target platforms: Linux, macOS, Windows, or all?
5. Should we support configuration files or environment variables?

---

**Status**: Plan complete, ready for implementation
**Created**: 2025-11-12
**Estimated Completion**: 12-17 days from start
