#![recursion_limit = "256"]
//! Yaw World client core.
//!
//! Signs requests in the same way the official client does, encrypts the {d,h,k,p,t} envelope,
//! builds the run upload packet, judges a run, answers the data/document exports, and — `sim/`,
//! merged in from the former simulator crate — generates a whole scoring run from a school mod
//! plus one seed. Designed for FFI — the `.so` surface is JSON-string in, JSON-string out.
//!
//! Layout, top to bottom: `api/` is the official-protocol layer (endpoints, signatures, envelopes,
//! packet, track read forms, OBS read-back); `source/` is third-party HTTP; `data/` is pure data
//! semantics; `collect/` is the checkpoint/step judging engine; `session/` is the session state
//! and the submission chain; `school.rs` is the school mod's download and parse; `sim/` is the
//! run generator (its own layout is documented at `sim/`'s top). `http.rs`
//! (transport), `geo.rs` (geometry, the shared `GeoPoint` and the coordinate transforms) and
//! `crypto.rs` (hash/AES/RSA primitives) are the shared bases both the protocol and the
//! third-party layers stand on. `jni.rs` is the JNI door for Android and `ffi/` the JSON helpers
//! under it, one file per layer (see `ffi/mod.rs` for the Kotlin↔Rust table); both compile only
//! with the `jni-bridge` feature.

pub mod api;
pub mod collect;
pub mod crypto;
pub mod data;
#[cfg(feature = "jni-bridge")]
mod ffi;
mod geo;
pub mod http;
#[cfg(feature = "jni-bridge")]
mod jni;
pub mod school;
pub mod session;
pub mod sim;
pub mod source;
