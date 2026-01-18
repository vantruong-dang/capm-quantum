//! Integration tests for Algorithm 2 (SCF Loop)

use capm_quantum::stability::scf;
use ndarray::array;

#[test]
fn test_algorithm_2_scf_convergence() {
    // Test SCF loop convergence
    let h_pp = array![[1.0, 0.5], [0.5, 2.0]];
    let h_pq = array![[0.1, 0.0], [0.0, 0.1]];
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
    
    assert!(result.is_ok(), "SCF iteration should succeed");
    let scf_result = result.unwrap();
    
    // Should have some history
    assert!(!scf_result.history.is_empty(), "History should not be empty");
}
