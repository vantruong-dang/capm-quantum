//! SCF Solver (Execution Layer)
//!
//! This module implements the actual SCF iteration algorithm.
//! It consumes the Protocol (Constitution) defined in protocol.rs
//! and respects all its invariants.

use super::protocol::{SCFConfig, ScfResult, System, ScfError};

/// The execution engine for Self-Consistent Field calculations.
/// This struct implements the logic defined by the Protocol.
pub struct SCFSolver {
    config: SCFConfig,
}

impl SCFSolver {
    /// Create a new solver with validated configuration.
    pub fn new(config: SCFConfig) -> Result<Self, ScfError> {
        // Validation logic can go here if needed beyond Builder checks
        if config.tolerance <= 0.0 {
            return Err(ScfError::ProtocolViolation(
                "Tolerance must be positive".to_string()
            ));
        }
        Ok(Self { config })
    }

    /// Execute the SCF loop.
    /// 
    /// This is the core epistemic loop that respects SIIP Axioms:
    /// 1. Convergence: Will reach E* or timeout with clear error
    /// 2. Uniqueness: Different guesses converge to same fixed point (tested separately)
    /// 3. Contraction: Local contraction is verified by idempotence tests
    /// 4. Idempotence: Second solve from E* converges in ≤2 iterations
    pub fn solve_from_guess(
        &self, 
        system: &impl System, 
        initial_guess: f64
    ) -> Result<ScfResult, ScfError> {
        
        // Safety Check: Initial guess must be finite
        if !initial_guess.is_finite() {
            return Err(ScfError::ProtocolViolation(
                "Initial guess must be finite".to_string()
            ));
        }

        let mut current_energy = initial_guess;
        let mut iterations = 0;

        for _ in 0..self.config.max_iter {
            iterations += 1;
            
            // 1. Physics Step (Delegated to System)
            let new_energy = system.update_energy(current_energy);
            
            // 2. Safety Check (Fail-Fast) - Per SIIP Class II.2
            if !new_energy.is_finite() {
                return Err(ScfError::NumericalInstability(iterations));
            }

            // 3. Convergence Check (SIIP Axiom 1)
            if (new_energy - current_energy).abs() < self.config.tolerance {
                return Ok(ScfResult {
                    energy: new_energy,
                    iterations,
                    converged: true,
                });
            }

            current_energy = new_energy;
        }

        // 4. Epistemic Failure (SIIP Class III.1) - Per SIIP
        Err(ScfError::NonConvergence(self.config.max_iter))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct SimpleSystem {
        bare: f64,
        alpha: f64,
    }

    impl System for SimpleSystem {
        fn bare_energy(&self) -> f64 {
            self.bare
        }

        fn update_energy(&self, energy: f64) -> f64 {
            self.bare + self.alpha * (energy - self.bare)
        }
    }

    #[test]
    fn test_convergence_simple() -> Result<(), ScfError> {
        let config = SCFConfig {
            max_iter: 100,
            tolerance: 1e-12,
        };
        let solver = SCFSolver::new(config)?;
        let system = SimpleSystem {
            bare: 1.0,
            alpha: 0.5,
        };

        let result = solver.solve_from_guess(&system, 2.0)?;
        assert!(result.converged);
        assert!(result.iterations < 100);
        Ok(())
    }

    #[test]
    fn test_numerical_instability_detection() -> Result<(), ScfError> {
        let config = SCFConfig {
            max_iter: 100,
            tolerance: 1e-12,
        };
        let solver = SCFSolver::new(config)?;

        struct NaNSystem;
        impl System for NaNSystem {
            fn bare_energy(&self) -> f64 {
                0.0
            }
            fn update_energy(&self, _: f64) -> f64 {
                f64::NAN
            }
        }

        match solver.solve_from_guess(&NaNSystem, 0.0) {
            Err(ScfError::NumericalInstability(iter)) => {
                assert_eq!(iter, 1);
                Ok(())
            }
            _ => panic!("Expected NumericalInstability"),
        }
    }
}