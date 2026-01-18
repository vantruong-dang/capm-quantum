//! Integration tests for three-pillar stability criteria

use capm_quantum::stability::{spectral, scf, protocol};
use ndarray::array;

#[test]
fn test_three_pillars_integration() {
    // Test that all three pillars work together
    let h_pp = array![[1.0, 0.5], [0.5, 2.0]];
    let h_pq = array![[0.1, 0.0], [0.0, 0.1]];
    let h_qq = array![[3.0, 0.0], [0.0, 4.0]];
    
    // Pillar 1: SCF convergence
    let scf_result = scf::scf_iteration(
        &h_pp,
        &h_pq,
        &h_qq,
        0.0,
        1e-8,
        100,
        1e-6,
    ).expect("SCF iteration failed");
    
    // Pillar 2: Spectral gap
    let delta_bare = spectral::compute_bare_gap(&h_pp)
        .expect("Bare gap computation failed");
    assert!(delta_bare > 0.0, "Bare gap should be positive");
    
    // Pillar 3: Full protocol
    let params = protocol::DetectionParams {
        gamma_max: 1.0,
        delta_gamma: 0.1,
        epsilon_l: 0.1,
        epsilon_e: 1e-8,
        n_max: 100,
    };
    let stability_result = protocol::critical_coupling_detection(
        &h_pp,
        &h_pq,
        &h_qq,
        params,
    ).expect("Critical coupling detection failed");
    
    // All three should complete without error
    assert!(scf_result.iterations > 0, "SCF should have performed iterations");
    assert!(stability_result.gamma_c >= 0.0, "Critical coupling should be non-negative");
}
