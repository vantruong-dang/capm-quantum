//! Integration tests for Algorithm 1 (Critical Coupling Detection)

use capm_quantum::stability::protocol;
use ndarray::array;

#[test]
fn test_algorithm_1_full_protocol() {
    // Test full Algorithm 1 with realistic parameters
    let h_pp = array![[1.0, 0.5], [0.5, 2.0]];
    let h_pq = array![[0.1, 0.2], [0.2, 0.1]];
    let h_qq = array![[3.0, 0.0], [0.0, 4.0]];
    
    let params = protocol::DetectionParams {
        gamma_max: 2.0,
        delta_gamma: 0.1,
        epsilon_l: 0.1,
        epsilon_e: 1e-8,
        n_max: 100,
    };
    let result = protocol::critical_coupling_detection(
        &h_pp,
        &h_pq,
        &h_qq,
        params,
    );
    
    assert!(result.is_ok(), "Algorithm 1 should not fail");
    let stability_result = result.unwrap();
    
    // Should return some result (either stable or failure)
    assert!(stability_result.gamma_c >= 0.0, "gamma_c should be non-negative");
}
