# yaw-world-core

The Rust core of [Yaw World](https://github.com/ShizkMoon/Yaw-World-Android), a third-party
Android client for the Sports World Campus running app: one crate, `core/`, built into the one
native library the client ships.

| Library | What it does |
| --- | --- |
| `libcore.so` | Everything that speaks the network (the official protocol, the session state machine, the collect engine, third-party HTTP) and the run generator: a school mod + checkpoints + a seed in, an uploadable running record out |

One crate, one `Cargo.lock`, one `cargo test` run. The Android client's Gradle build compiles
the crate with cargo-ndk; the JNI surface compiles behind the `jni-bridge` feature. The run
generator lives as the `core::sim` module tree — it is Sports-World-specific, so it was never a
cross-platform crate of its own (merged in 2026-12-18 from the former `simulator` crate).

## Build

Rust 1.88+ (stable). Tests:

```sh
cargo test --workspace
```

Per-topic details: [`core/README.md`](core/README.md).
