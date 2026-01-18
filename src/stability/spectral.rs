//! Spectral gap calculations for Pillar 2 (Spectral Integrity)
//! Implements bare and effective gap computations for 2×2 matrices.

use ndarray::Array2;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SpectralError {
    #[error("Matrix must be 2x2, got {0}x{1}")]
    InvalidDimensions(usize, usize),
    #[error("Matrix must be symmetric/Hermitian")]
    NonSymmetricMatrix,
    #[error("Underlying SCF procedure failed: {0}")]
    ScfFailure(String),
}

/// Compute the spectral gap of a 2×2 matrix (bare gap Δ_bare)
/// 
/// # Arguments
/// * `h` - 2×2 Hermitian matrix (real symmetric for now)
/// 
/// # Returns
/// * Spectral gap Δ = |λ₂ - λ₁| where λ₁ ≤ λ₂
/// 
/// # Errors
/// Returns `SpectralError` if matrix is not 2×2
pub fn compute_bare_gap(h: &Array2<f64>) -> Result<f64, SpectralError> {
    // Validate dimensions
    if h.shape() != [2, 2] {
        return Err(SpectralError::InvalidDimensions(h.shape()[0], h.shape()[1]));
    }
    
    // For 2×2 symmetric matrix: [[a, b], [b, d]]
    let a = h[[0, 0]];
    let b = h[[0, 1]];
    let d = h[[1, 1]];
    
    // Check symmetry (simplified for real matrices)
    if (h[[1, 0]] - b).abs() > 1e-12 {
        return Err(SpectralError::NonSymmetricMatrix);
    }
    
    // Eigenvalues of 2×2 symmetric matrix:
    // λ = (a+d ± √((a-d)² + 4b²))/2
    let trace = a + d;
    let discriminant = (a - d).powi(2) + 4.0 * b.powi(2);
    
    // Safety check: discriminant should be non-negative for real eigenvalues
    if discriminant < 0.0 {
        // In theory shouldn't happen for symmetric real matrix
        // But numerically it might, so we take absolute value
        let lambda1 = (trace - discriminant.abs().sqrt()) / 2.0;
        let lambda2 = (trace + discriminant.abs().sqrt()) / 2.0;
        Ok((lambda2 - lambda1).abs())
    } else {
        let lambda1 = (trace - discriminant.sqrt()) / 2.0;
        let lambda2 = (trace + discriminant.sqrt()) / 2.0;
        Ok((lambda2 - lambda1).abs())
    }
}

/// Compute effective spectral gap Δ_eff(E) from H_eff = H_PP + Σ(E)
/// 
/// # Arguments
/// * `h_pp` - 2×2 P-space Hamiltonian
/// * `sigma` - 2×2 self-energy matrix Σ(E)
/// 
/// # Returns
/// * Effective spectral gap Δ_eff
pub fn compute_effective_gap(h_pp: &Array2<f64>, sigma: &Array2<f64>) -> Result<f64, SpectralError> {
    // H_eff = H_PP + Σ
    let h_eff = h_pp + sigma;
    
    // Compute gap of effective Hamiltonian
    compute_bare_gap(&h_eff)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ndarray::array;
    use approx::assert_relative_eq;
    
    #[test]
    fn test_compute_bare_gap_diagonal() {
        let h = array![[1.0, 0.0], [0.0, 2.0]];
        let gap = compute_bare_gap(&h).unwrap();
        assert_relative_eq!(gap, 1.0, epsilon = 1e-12);
    }
    
    #[test]
    fn test_compute_bare_gap_off_diagonal() {
        let h = array![[1.0, 0.5], [0.5, 2.0]];
        let gap = compute_bare_gap(&h).unwrap();
        let expected = 2.0_f64.sqrt();
        assert_relative_eq!(gap, expected, epsilon = 1e-12);
    }
    
    #[test]
    fn test_compute_effective_gap_zero_sigma() {
        let h_pp = array![[1.0, 0.5], [0.5, 2.0]];
        let sigma = array![[0.0, 0.0], [0.0, 0.0]];
        
        let effective_gap = compute_effective_gap(&h_pp, &sigma).unwrap();
        let bare_gap = compute_bare_gap(&h_pp).unwrap();
        
        assert_relative_eq!(effective_gap, bare_gap, epsilon = 1e-12);
    }
    
    #[test]
    fn test_error_non_2x2() {
        let h = array![[1.0, 0.0, 0.0], [0.0, 2.0, 0.0], [0.0, 0.0, 3.0]];
        let result = compute_bare_gap(&h);
        assert!(matches!(result, Err(SpectralError::InvalidDimensions(3, 3))));
    }
}