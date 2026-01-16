//! Unit tests for stability protocol (Algorithm 1)

use capm_quantum::stability::protocol;
use ndarray::array;

#[test]
fn test_critical_coupling_zero_coupling() {
    // Test with zero coupling - should be stable
    let h_pp = array![[1.0, 0.0], [0.0, 2.0]];
    let h_pq = array![[0.0, 0.0], [0.0, 0.0]];
    let h_qq = array![[3.0, 0.0], [0.0, 4.0]];
    
    let result = protocol::critical_coupling_detection(
        &h_pp,
        &h_pq,
        &h_qq,
        1.0, // gamma_max
        0.1, // delta_gamma
        0.1, // epsilon_l
        1e-8, // epsilon_e
        100, // n_max
    );
    
    assert!(result.is_ok());
}
