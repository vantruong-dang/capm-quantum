//! Stability protocol implementation
//!
//! Implements the three-pillar operational stability criteria

pub mod spectral;
pub mod scf;
pub mod dynamical;
pub mod protocol;

// Export the "executive" branch: the solver
pub use self::scf::SCFSolver;

// Export the "constitution": traits, errors, and data structures from the protocol
pub use self::protocol::{System, ScfError, SCFConfig, ScfResult, SCFConfigBuilder};

// Export other public APIs
pub use self::spectral::{compute_bare_gap, compute_effective_gap, SpectralError};
pub use self::dynamical::{time_evolution, compute_leakage};