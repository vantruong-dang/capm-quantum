//! Stability protocol implementation
//! 
//! Implements the three-pillar operational stability criteria

pub mod spectral;
pub mod scf;
pub mod dynamical;
pub mod protocol;

pub use spectral::{compute_bare_gap, compute_effective_gap, SpectralError};
pub use scf::{scf_iteration, ScfResult};
pub use dynamical::{time_evolution, compute_leakage};
pub use protocol::{critical_coupling_detection, DetectionParams, StabilityResult};
