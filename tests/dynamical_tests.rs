//! Unit tests for dynamical confinement (Pillar 3)

use capm_quantum::stability::dynamical;

#[test]
fn test_compute_leakage() {
    // Test leakage computation
    let psi_q = vec![0.01, 0.05, 0.08, 0.03, 0.12, 0.02];
    let l_max = dynamical::compute_leakage(&psi_q);
    
    assert_eq!(l_max, 0.12);
}

#[test]
fn test_compute_leakage_zero() {
    // Test with zero leakage
    let psi_q = vec![0.0, 0.0, 0.0];
    let l_max = dynamical::compute_leakage(&psi_q);
    
    assert_eq!(l_max, 0.0);
}
