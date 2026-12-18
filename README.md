# core

The Rust core of [Yaw World](https://github.com/ShizkMoon/Yaw-World-Android), a third-party
Android client for the Sports World Campus running app: everything that speaks the network —
the official protocol plus third-party HTTP — plus the run generator, in one crate. The Kotlin
app is the front end only, and consumes this crate as a prebuilt `libcore.so`. This is the
repository's root and only crate.

## The one artifact

| Library | What it does |
| --- | --- |
| `libcore.so` | Everything that speaks the network (the official protocol, the session state machine, the collect engine, third-party HTTP) and the run generator: a school mod + checkpoints + a seed in, an uploadable running record out |

## What it does

- **Official protocol layer** (`src/api/`): the 23 public headers, `tokenSign` / `headerSign`
  signatures, the `{d,h,k,p,t}` request envelope (NetSecKit-style AES + RSA), response
  decryption, the run upload packet (45-key body + 31-field signature), and OBS track
  read-back.
- **Session layer** (`src/session/`): the record-submission chain — admission by the mod's
  `validTime` window, the start-time stamp, the four wire steps — plus the checkpoint progress
  rules.
- **School mod** (`src/school.rs`): the per-school mod document (manifest / download / parse
  over jsDelivr).
- **Collect engine** (`src/collect/`): the checkpoint and step judging the official client
  implements natively, re-ported.
- **Data semantics** (`src/data/`): school-name normalization, the road-network parse, the
  credited-mileage and verdict tables, the keyed file cache.
- **Third-party sources** (`src/source/`): jsDelivr document fetches — one request per call,
  orchestration stays in the app.
- **Run generator** (`src/sim/`): a school mod + the server's checkpoints + one seed in, one
  frozen uploadable running record out — the plan (routing, kinematics) and the per-fix facts a
  real device writes. A former standalone crate, merged in 2026-12-18: the generator is
  Sports-World-specific, so it was never a cross-platform crate of its own.

The crate targets Android first (JNI, feature `jni-bridge`) but every layer but the JNI door
itself is plain library code tested with `cargo test`.

## Build

Rust 1.88+ (stable). Tests:

```sh
cargo test
```

The JNI surface compiles behind the `jni-bridge` feature; the Android client's Gradle build
compiles it with cargo-ndk whenever it packages an APK (see the app repository's docs for the
full flow).

## Data sources

The school road network comes from
[demoliisher/yaw-world-school-modules](https://github.com/demoliisher/yaw-world-school-modules)
(CC-BY-SA-4.0), published through jsDelivr as per-school mod documents.

## License

the [PolyForm Noncommercial 1.0.0](LICENSE) — use, modification and redistribution for
noncommercial purposes; commercial distribution requires separate permission.
