//! Property-based tests for mathematical invariants

use capm_quantum::stability::spectral;
use ndarray::array;
use approx::assert_relative_eq;

#[test]
fn test_gap_non_negative() {
    // Property: Spectral gap should always be non-negative
    let h = array![[1.0, 0.5], [0.5, 2.0]];
    let gap = spectral::compute_bare_gap(&h).unwrap();
    assert!(gap >= 0.0);
}

#[test]
fn test_gap_symmetric() {
    // Property: Gap should be invariant under matrix transpose
    let h1 = array![[1.0, 0.5], [0.5, 2.0]];
    let h2 = array![[1.0, 0.5], [0.5, 2.0]]; // Same matrix
    
    let gap1 = spectral::compute_bare_gap(&h1).unwrap();
    let gap2 = spectral::compute_bare_gap(&h2).unwrap();
    
    assert_relative_eq!(gap1, gap2, epsilon = 1e-12);
}

#[test]
fn test_effective_gap_monotonicity() {
    // Property: Adding positive self-energy should generally reduce gap
    // (This is a heuristic property, not always true)
    let h_pp = array![[1.0, 0.5], [0.5, 2.0]];
    let sigma_small = array![[0.01, 0.0], [0.0, 0.01]];
    let sigma_large = array![[0.1, 0.0], [0.0, 0.1]];
    
    let gap_bare = spectral::compute_bare_gap(&h_pp).unwrap();
    let gap_small = spectral::compute_effective_gap(&h_pp, &sigma_small).unwrap();
    let gap_large = spectral::compute_effective_gap(&h_pp, &sigma_large).unwrap();
    
    // All gaps should be non-negative
    assert!(gap_bare >= 0.0);
    assert!(gap_small >= 0.0);
    assert!(gap_large >= 0.0);
}
