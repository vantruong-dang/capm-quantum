//! SIIP Protocol Definition (Constitution)
//!
//! This module defines the epistemic protocol for Self-Consistent Field (SCF) solvers.
//! It establishes the **Constitution**, not the execution.
//! 
//! All types here are definitions: traits, error enums, and configuration schemas.
//! No algorithm, no solver loop, no physics.

use thiserror::Error;

// ============================================================================
// SECTION 1: EPISTEMIC PRIMITIVES
// ============================================================================

/// A physical system that can be solved via SCF.
/// 
/// This trait defines the minimal interface a system must provide to be
/// compatible with SCF solvers. It does NOT impose how the solver works,
/// only what interface it must respect.
pub trait System {
    /// Return the bare (initial) energy of the system.
    /// This is a constant property of the system, not a computed value.
    fn bare_energy(&self) -> f64;

    /// Given a trial energy, compute the next energy in the SCF cycle.
    /// 
    /// This is the fundamental operation that SCF solvers iterate.
    /// The system is responsible for physical correctness here;
    /// the solver is responsible for numerical stability.
    fn update_energy(&self, energy: f64) -> f64;
}

// ============================================================================
// SECTION 2: ERROR PROTOCOL (SIIP-Compliant Diagnostic)
// ============================================================================

/// Errors that represent **epistemic failures** in SCF calculations.
/// 
/// Per SIIP, errors are classified by type (not just "failed"):
/// - NonConvergence: The solver reached max iterations without achieving tolerance
/// - NumericalInstability: The physics produced non-finite values (NaN/Inf)
/// - ProtocolViolation: Configuration or interface violation
/// 
/// Each variant includes enough information for **root-cause diagnosis**.
#[derive(Error, Debug, Clone, PartialEq)]
pub enum ScfError {
    /// The solver did not converge within the configured iteration limit.
    /// Includes the number of iterations attempted (for reproducibility).
    #[error("SCF did not converge within {0} iterations")]
    NonConvergence(usize),

    /// The physical system produced a non-finite energy (NaN or Inf).
    /// Includes the iteration where this occurred (for diagnosis).
    /// Per SIIP: This is Class II.2 (Numerical Instability).
    #[error("Numerical instability at iteration {0}: non-finite energy")]
    NumericalInstability(usize),

    /// A protocol or configuration violation that prevents solver execution.
    /// This is a class of epistemic failures that should be caught early.
    /// Examples: negative tolerance, zero max_iter, invalid initial guess.
    #[error("Protocol violation: {0}")]
    ProtocolViolation(String),
}

// ============================================================================
// SECTION 3: CONFIGURATION PROTOCOL
// ============================================================================

/// Configuration for an SCF solver, as defined by the Protocol.
/// 
/// This struct embodies the parameters that control SIIP-compliant behavior.
/// Use the builder pattern for ergonomic validation.
#[derive(Clone, Debug)]
pub struct SCFConfig {
    /// Maximum number of iterations before timeout.
    /// Per SIIP Axiom 1: N_max must be specified and respected.
    pub max_iter: usize,

    /// Convergence tolerance (absolute).
    /// Per SIIP: ε = 10⁻¹² (but configurable for flexibility).
    pub tolerance: f64,
}

/// Builder for SCFConfig with validation.
pub struct SCFConfigBuilder {
    max_iter: Option<usize>,
    tolerance: Option<f64>,
}

impl Default for SCFConfigBuilder {
    fn default() -> Self {
        Self {
            max_iter: None,
            tolerance: None,
        }
    }
}

impl SCFConfigBuilder {
    /// Set max_iter
    pub fn max_iter(mut self, max_iter: usize) -> Self {
        self.max_iter = Some(max_iter);
        self
    }

    /// Set tolerance
    pub fn tolerance(mut self, tolerance: f64) -> Self {
        self.tolerance = Some(tolerance);
        self
    }

    /// Build and validate the config.
    pub fn build(self) -> Result<SCFConfig, ScfError> {
        let max_iter = self.max_iter.unwrap_or(100);
        let tolerance = self.tolerance.unwrap_or(1e-12);

        if max_iter == 0 {
            return Err(ScfError::ProtocolViolation(
                "max_iter must be at least 1".to_string()
            ));
        }

        if tolerance <= 0.0 {
            return Err(ScfError::ProtocolViolation(
                "tolerance must be positive".to_string()
            ));
        }

        Ok(SCFConfig { max_iter, tolerance })
    }
}

// ============================================================================
// SECTION 4: RESULT PROTOCOL
// ============================================================================

/// The result of an SCF solver run.
/// 
/// This struct encapsulates all information about a single SCF execution.
/// Per SIIP Axiom 4: convergence is confirmed by idempotence check,
/// so `converged` is explicitly included for clarity.
#[derive(Clone, Debug, PartialEq)]
pub struct ScfResult {
    /// The final energy after convergence (or last iterate if non-convergent).
    /// Only meaningful if `converged == true`.
    pub energy: f64,

    /// Number of iterations executed.
    /// Always ≤ max_iter from config.
    pub iterations: usize,

    /// Whether convergence was achieved within tolerance.
    /// Per SIIP Axiom 1: convergence is certified only if true.
    pub converged: bool,
}

// ============================================================================
// SECTION 5: PROTOCOL INVARIANTS (Documented Expectations)
// ============================================================================
//
// SIIP Protocol Invariants (Epistemic Commitments)
// 
// These are not enforced in code, but documented as expectations:
// 
// **Axiom 1 (Convergence):**
// If ScfResult.converged == true, then:
//   |system.update_energy(result.energy) - result.energy| < config.tolerance
// 
// **Axiom 2 (Uniqueness):**
// All trajectories from different initial guesses converge to the same fixed point
// (under the system's declared invariants).
// 
// **Axiom 3 (Local Contraction):**
// In a neighborhood U(E*) around the fixed point E*, the map is contractive.
// 
// **Axiom 4 (Idempotence):**
// A second solve from ScfResult.energy converges in ≤ 2 iterations (typically 1).
// 
// The executor (SCFSolver) is responsible for honoring these invariants.
// The protocol only defines them; enforcement is the solver's responsibility.

// End of protocol.rs