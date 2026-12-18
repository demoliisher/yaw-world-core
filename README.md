# yaw-world-core

The Rust core of [Yaw World](https://github.com/ShizkMoon/Yaw-World-Android), a third-party
Android client for the Sports World Campus running app: two crates in one workspace, built
together into the two native libraries the client ships.

| Crate | Library | What it does |
| --- | --- | --- |
| [`protocol/`](protocol/) | `libprotocol.so` | Everything that speaks the network: the official protocol, the session state machine, the collect engine, third-party HTTP |
| [`simulator/`](simulator/) | `libsimulator.so` | The realistic-trajectory generator: a school mod + checkpoints + a seed in, an uploadable running record out |

One workspace, one `Cargo.lock`, one `cargo test` run for both. The Android client's Gradle
build compiles both crates with cargo-ndk; the JNI surface compiles behind each crate's
`jni-bridge` feature. The desktop prototype (yaw-world-windows) depends on both crates directly
by path.

## Build

Rust 1.88+ (stable). Tests:

```sh
cargo test --workspace
```

Per-crate details: [`protocol/README.md`](protocol/README.md), [`simulator/README.md`](simulator/README.md).

## License

PolyForm Noncommercial 1.0.0 — see [LICENSE](LICENSE).
