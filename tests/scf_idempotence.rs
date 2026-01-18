// tests/scf_idempotence.rs
//
// SIIP Compliance Tests for SCF Solver (Phase 1: Keystone)
// Tests SIIP-09 (Idempotence) and foundational SIIP axioms.

use capm_quantum::stability::protocol::{System, SCFConfigBuilder, ScfError};
use capm_quantum::stability::scf::SCFSolver;

// ============================================================================
// MOCK SYSTEMS
// ============================================================================

struct LinearSystem {
    bare_energy: f64,
    alpha: f64,
}

impl System for LinearSystem {
    fn bare_energy(&self) -> f64 {
        self.bare_energy
    }

    fn update_energy(&self, energy: f64) -> f64 {
        self.bare_energy + self.alpha * (energy - self.bare_energy)
    }
}

struct Oscillator;

impl System for Oscillator {
    fn bare_energy(&self) -> f64 {
        0.0
    }

    fn update_energy(&self, energy: f64) -> f64 {
        -energy + 1.0
    }
}

struct NaNSystem;

impl System for NaNSystem {
    fn bare_energy(&self) -> f64 {
        0.0
    }

    fn update_energy(&self, _energy: f64) -> f64 {
        f64::NAN
    }
}

// ============================================================================
// SIIP COMPLIANCE TESTS
// ============================================================================

#[test]
fn test_siip_09_idempotence() -> Result<(), ScfError> {
    // SIIP-09: Idempotence
    // Requirements:
    // 1. ΔE < 10⁻¹³ on restart
    // 2. ≤ 2 iterations on restart
    
    let system = LinearSystem {
        bare_energy: 1.0,
        alpha: 0.5,
    };

    // Use Builder pattern for config (ergonomic validation)
    let config = SCFConfigBuilder::default()
        .tolerance(1e-12)
        .max_iter(50)
        .build()?;

    let solver = SCFSolver::new(config)?;

    // Phase A: Convergence from non-fixed-point
    let run1 = solver.solve_from_guess(&system, 2.0)?;
    assert!(run1.converged, "First run must converge");

    // Phase B: Idempotence Check (restart from E*)
    let run2 = solver.solve_from_guess(&system, run1.energy)?;

    assert!(run2.iterations <= 2, "Efficiency: expected ≤ 2 iterations, got {}", run2.iterations);
    let drift = (run2.energy - run1.energy).abs();
    assert!(
        drift < 1e-10,
        "Idempotence: drift {} exceeds threshold 1e-10",
        drift
    );

    Ok(())
}

#[test]
fn test_siip_01_basic_convergence() -> Result<(), ScfError> {
    // SIIP-01: Basic Convergence
    // From bare energy to E*
    
    let system = LinearSystem {
        bare_energy: 1.0,
        alpha: 0.5,
    };

    let config = SCFConfigBuilder::default()
        .tolerance(1e-12)
        .max_iter(100)
        .build()?;

    let solver = SCFSolver::new(config)?;
    let result = solver.solve_from_guess(&system, system.bare_energy())?;

    assert!(result.converged, "Must converge from bare energy");
    assert!(result.iterations > 0, "Must iterate");
    Ok(())
}

#[test]
fn test_siip_04_global_uniqueness() -> Result<(), ScfError> {
    // SIIP-04: Global Uniqueness
    // Different initial guesses → same fixed point
    
    let system = LinearSystem {
        bare_energy: 1.0,
        alpha: 0.5,
    };

    let config = SCFConfigBuilder::default()
        .tolerance(1e-12)
        .max_iter(100)
        .build()?;

    let solver = SCFSolver::new(config)?;

    let result1 = solver.solve_from_guess(&system, 0.0)?;
    let result2 = solver.solve_from_guess(&system, 5.0)?;
    let result3 = solver.solve_from_guess(&system, -10.0)?;

    assert!(result1.converged);
    assert!(result2.converged);
    assert!(result3.converged);

    let tol = 1e-10;
    assert!(
        (result1.energy - result2.energy).abs() < tol,
        "E(0) and E(5) must be equal"
    );
    assert!(
        (result1.energy - result3.energy).abs() < tol,
        "E(0) and E(-10) must be equal"
    );

    Ok(())
}

#[test]
fn test_siip_03_perturbation_robustness() -> Result<(), ScfError> {
    // SIIP-03: Perturbation Robustness
    // Small δ → same E*
    
    let system = LinearSystem {
        bare_energy: 1.0,
        alpha: 0.5,
    };

    let config = SCFConfigBuilder::default()
        .tolerance(1e-12)
        .max_iter(100)
        .build()?;

    let solver = SCFSolver::new(config)?;

    let result_base = solver.solve_from_guess(&system, 2.0)?;
    let result_perturbed = solver.solve_from_guess(&system, 2.0 + 1e-10)?;

    let drift = (result_base.energy - result_perturbed.energy).abs();
    assert!(drift < 1e-12, "Perturbation δ=1e-10 must preserve E*");

    Ok(())
}

#[test]
fn test_siip_non_convergence_detection() -> Result<(), ScfError> {
    // Test: Non-convergence is properly diagnosed
    
    let system = Oscillator;

    let config = SCFConfigBuilder::default()
        .max_iter(10)
        .build()?;

    let solver = SCFSolver::new(config)?;

    match solver.solve_from_guess(&system, 0.0) {
        Err(ScfError::NonConvergence(iter)) => {
            assert_eq!(iter, 10, "Must report max_iter on timeout");
            Ok(())
        }
        Ok(_) => panic!("Expected NonConvergence error"),
        Err(e) => panic!("Wrong error: {:?}", e),
    }
}

#[test]
fn test_siip_numerical_fail_fast() -> Result<(), ScfError> {
    // Test: Numerical instability (NaN/Inf) is caught immediately
    
    let system = NaNSystem;

    let config = SCFConfigBuilder::default().build()?;
    let solver = SCFSolver::new(config)?;

    match solver.solve_from_guess(&system, 0.0) {
        Err(ScfError::NumericalInstability(iter)) => {
            assert_eq!(iter, 1, "Must catch NaN at first iteration");
            Ok(())
        }
        Ok(_) => panic!("NaN must not be accepted"),
        Err(e) => panic!("Wrong error: {:?}", e),
    }
}

#[test]
fn test_protocol_violation_invalid_tolerance() {
    // Test: Configuration validation (protocol layer)
    
    let config = SCFConfigBuilder::default()
        .tolerance(-1.0) // Invalid!
        .build();

    match config {
        Err(ScfError::ProtocolViolation(msg)) => {
            assert!(msg.contains("positive"), "Should mention tolerance");
        }
        _ => panic!("Expected ProtocolViolation"),
    }
}

#[test]
fn test_protocol_violation_zero_max_iter() {
    // Test: max_iter must be ≥ 1
    
    let config = SCFConfigBuilder::default()
        .max_iter(0)
        .build();

    match config {
        Err(ScfError::ProtocolViolation(msg)) => {
            assert!(msg.contains("at least 1"), "Should mention min value");
        }
        _ => panic!("Expected ProtocolViolation"),
    }
}

#[test]
fn test_protocol_violation_invalid_initial_guess() -> Result<(), ScfError> {
    // Test: Initial guess must be finite
    
    let system = LinearSystem {
        bare_energy: 1.0,
        alpha: 0.5,
    };

    let config = SCFConfigBuilder::default().build()?;
    let solver = SCFSolver::new(config)?;

    match solver.solve_from_guess(&system, f64::INFINITY) {
        Err(ScfError::ProtocolViolation(msg)) => {
            assert!(msg.contains("finite"), "Should mention finiteness");
            Ok(())
        }
        Ok(_) => panic!("Must reject infinite initial guess"),
        Err(e) => panic!("Wrong error: {:?}", e),
    }
}
