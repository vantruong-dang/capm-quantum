//! Unit tests for SCF iteration (Pillar 1)

use capm_quantum::stability::scf;
use ndarray::array;

#[test]
fn test_scf_basic_convergence() {
    // Simple test case: diagonal matrices should converge quickly
    let h_pp = array![[1.0, 0.0], [0.0, 2.0]];
    let h_pq = array![[0.0, 0.0], [0.0, 0.0]]; // No coupling
    let h_qq = array![[3.0, 0.0], [0.0, 4.0]];
    
    let result = scf::scf_iteration(
        &h_pp,
        &h_pq,
        &h_qq,
        0.0, // E_guess
        1e-8, // epsilon_e
        100, // n_max
        1e-6, // eta
    );
    
    assert!(result.is_ok(), "SCF iteration failed");
    let scf_result = result.unwrap();
    // With zero coupling, should converge quickly
    assert!(scf_result.iterations <= 10, "SCF took too many iterations");
}

#[test]
fn test_scf_invalid_dimensions() {
    // Test with invalid matrix dimensions
    let h_pp = array![[1.0, 0.0, 0.0], [0.0, 2.0, 0.0], [0.0, 0.0, 3.0]]; // 3x3
    let h_pq = array![[0.0, 0.0], [0.0, 0.0]];
    let h_qq = array![[3.0, 0.0], [0.0, 4.0]];
    
    let result = scf::scf_iteration(&h_pp, &h_pq, &h_qq, 0.0, 1e-8, 100, 1e-6);
    
    assert!(result.is_err(), "Expected error for invalid dimensions");
}

#[test]
fn test_scf_invalid_parameters() {
    // Test with invalid epsilon_e
    let h_pp = array![[1.0, 0.0], [0.0, 2.0]];
    let h_pq = array![[0.0, 0.0], [0.0, 0.0]];
    let h_qq = array![[3.0, 0.0], [0.0, 4.0]];
    
    let result = scf::scf_iteration(&h_pp, &h_pq, &h_qq, 0.0, -1e-8, 100, 1e-6);
    
    assert!(result.is_err(), "Expected error for negative epsilon_e");
}
