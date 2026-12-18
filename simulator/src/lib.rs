//! yaw-world-running-simulator: realistic campus scoring-run simulation library.
//!
//! The library consumes a school mod (roads / fence / rules, fetched by
//! the caller) plus simulation parameters (built-in defaults, overridable
//! per call) and one seed, and returns one frozen [`RunRecord`] — the
//! upload-facing series and everything charts need. No network, no config
//! files: the client owns all of those.
//!
//! The Python implementation (the repo's earlier form) is the reference;
//! module docs, constant names, and behaviour match it one for one so the
//! two can be diffed against each other.
//!
//! Android reaches the library through its own `.so`: `ffi.rs` is the JSON
//! door (`simRun`'s request and answer documents) and `jni.rs` the JNI
//! export over it, compiled only with the `jni-bridge` feature.

//! Android reaches the library through its own `.so`: `ffi.rs` is the JSON
//! door (`simRun`'s request and answer documents) and `jni.rs` the JNI
//! export over it, compiled only with the `jni-bridge` feature.
//!
//! The modules follow the data flow: `models` / `moddata` / `params` are the
//! input contracts (graph and run types, the mod document, the parameter
//! table); `route/` builds the road network and the walk lines
//! (`campus_map`, `dijkstra`, `stroll`); `motion/` is the kinematics
//! (`pacing`, `altitude`); `run/` carries a scoring run from plan to product
//! (`immersive`, `pipeline`, `device`, `record`). `geo/` is the shared base.

pub mod ffi;
pub mod geo;
pub mod models;
pub mod moddata;
pub mod motion;
pub mod params;
pub mod route;
pub mod run;
#[cfg(feature = "jni-bridge")]
mod jni;

pub use moddata::SchoolMod;
pub use models::{DEFAULT_CHECKPOINT_RADIUS_M, SimCheckpoint};
pub use params::SimParams;
pub use route::campus_map::CampusMap;
pub use run::device::{blend_row_shape, ReceiverCols};
pub use run::immersive::ImmersiveSession;
pub use run::pipeline::{simulate, simulate_full, simulate_with_points};
pub use run::record::RunRecord;
