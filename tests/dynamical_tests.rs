//! Unit tests for dynamical confinement (Pillar 3)

use capm_quantum::stability::dynamical;

#[test]
fn test_compute_leakage() {
    // Test leakage computation
    let psi_q = vec![0.01, 0.05, 0.08, 0.03, 0.12, 0.02];
    let result = dynamical::compute_leakage(&psi_q);
    
    assert!(result.is_ok(), "Leakage computation failed");
    assert_eq!(result.unwrap(), 0.12);
}

#[test]
fn test_compute_leakage_zero() {
    // Test with zero leakage
    let psi_q = vec![0.0, 0.0, 0.0];
    let result = dynamical::compute_leakage(&psi_q);
    
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), 0.0);
}

#[test]
fn test_compute_leakage_empty() {
    // Test with empty array
    let psi_q: Vec<f64> = vec![];
    let result = dynamical::compute_leakage(&psi_q);
    
    assert!(result.is_err(), "Expected error for empty array");
}

#[test]
fn test_compute_leakage_out_of_bounds() {
    // Test with invalid population value (> 1)
    let psi_q = vec![0.5, 1.5, 0.3]; // 1.5 is invalid
    let result = dynamical::compute_leakage(&psi_q);
    
    assert!(result.is_err(), "Expected error for population > 1");
}

#[test]
fn test_time_evolution_invalid_time() {
    // Test with negative time
    let h = ndarray::array![[1.0, 0.0], [0.0, 2.0]];
    let psi = ndarray::array![1.0, 0.0];
    
    let result = dynamical::time_evolution(&h, &psi, -1.0, 0.1);
    
    assert!(result.is_err(), "Expected error for negative time");
}

#[test]
fn test_time_evolution_invalid_dt() {
    // Test with invalid time step
    let h = ndarray::array![[1.0, 0.0], [0.0, 2.0]];
    let psi = ndarray::array![1.0, 0.0];
    
    let result = dynamical::time_evolution(&h, &psi, 1.0, -0.1);
    
    assert!(result.is_err(), "Expected error for negative time step");
}
