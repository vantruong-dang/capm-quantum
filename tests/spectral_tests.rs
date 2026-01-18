//! Unit tests for spectral gap calculations (Pillar 2)
//! Tests the mathematical correctness of bare and effective gap computations.

use capm_quantum::stability::spectral;
use ndarray::array;
use approx::assert_relative_eq;

#[test]
fn test_bare_gap_2x2_analytic() {
    // Test case 1: Diagonal matrix
    // H = [[1, 0], [0, 2]] -> eigenvalues = 1, 2 -> gap = 1
    let h1 = array![[1.0, 0.0], [0.0, 2.0]];
    let gap1 = spectral::compute_bare_gap(&h1).expect("Failed to compute gap for diagonal matrix");
    assert_relative_eq!(gap1, 1.0, epsilon = 1e-12);
    
    // Test case 2: Off-diagonal matrix (known analytic solution)
    // H = [[1, 0.5], [0.5, 2]]
    // Characteristic: λ² - 3λ + (2-0.25) = 0
    // λ = (3 ± √(9-7))/2 = (3 ± √2)/2
    // Gap = √2 ≈ 1.4142135623730951
    let h2 = array![[1.0, 0.5], [0.5, 2.0]];
    let gap2 = spectral::compute_bare_gap(&h2).expect("Failed to compute gap for off-diagonal matrix");
    let expected_gap = 2.0_f64.sqrt();
    assert_relative_eq!(gap2, expected_gap, epsilon = 1e-12);
    
    // Test case 3: Degenerate case (gap = 0)
    let h3 = array![[1.0, 0.0], [0.0, 1.0]];
    let gap3 = spectral::compute_bare_gap(&h3).expect("Failed to compute gap for degenerate matrix");
    assert_relative_eq!(gap3, 0.0, epsilon = 1e-12);
}

#[test]
fn test_bare_gap_hermitian_preserved() {
    // Test symmetric matrix with known eigenvalues
    // H = [[3, 1.5], [1.5, 4]]
    // Tr = 7, Det = 3*4 - 1.5*1.5 = 12 - 2.25 = 9.75
    // Discriminant = 49 - 39 = 10
    // λ = (7 ± √10)/2
    // Gap = √10 ≈ 3.1622776601683795
    let h = array![[3.0, 1.5], [1.5, 4.0]];
    let gap = spectral::compute_bare_gap(&h).expect("Failed to compute gap for Hermitian matrix");
    let expected_gap = 10.0_f64.sqrt();
    assert_relative_eq!(gap, expected_gap, epsilon = 1e-12);
}

#[test]
fn test_effective_gap_basic() {
    // Test effective gap calculation with zero self-energy
    // H_eff = H_PP + Σ, with Σ = 0
    let h_pp = array![[1.0, 0.5], [0.5, 2.0]];
    let sigma = array![[0.0, 0.0], [0.0, 0.0]];
    
    let gap = spectral::compute_effective_gap(&h_pp, &sigma)
        .expect("Failed to compute effective gap");
    let bare_gap = spectral::compute_bare_gap(&h_pp)
        .expect("Failed to compute bare gap");
    
    // With zero self-energy, effective gap = bare gap
    assert_relative_eq!(gap, bare_gap, epsilon = 1e-12);
}

#[test]
fn test_non_2x2_matrix() {
    // Should return error for non-2x2 matrix
    let h = array![[1.0, 0.0, 0.0], [0.0, 2.0, 0.0], [0.0, 0.0, 3.0]];
    let result = spectral::compute_bare_gap(&h);
    
    assert!(result.is_err(), "Expected error for non-2x2 matrix");
    
    match result {
        Err(spectral::SpectralError::InvalidDimensions(rows, cols)) => {
            assert_eq!(rows, 3);
            assert_eq!(cols, 3);
        }
        _ => panic!("Expected InvalidDimensions error"),
    }
}
