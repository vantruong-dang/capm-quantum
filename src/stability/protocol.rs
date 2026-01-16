//! Main stability protocol implementation (Algorithm 1)
//! Critical coupling detection with three-pillar criteria

use ndarray::Array2;
use crate::stability::spectral::{compute_bare_gap, compute_effective_gap, SpectralError};
use crate::stability::scf::scf_iteration;

/// Failure type for stability analysis
#[derive(Debug, Clone, PartialEq)]
pub enum FailureType {
    /// SCF divergence (Pillar 1 failure)
    ScfDivergence,
    /// Spectral breakdown (Pillar 2 failure)
    SpectralBreakdown,
    /// Dynamical breakdown (Pillar 3 failure)
    DynamicalBreakdown,
    /// System stable up to maximum coupling
    StableUpTo,
}

/// Stability analysis result
#[derive(Debug, Clone)]
pub struct StabilityResult {
    /// Critical coupling value
    pub gamma_c: f64,
    /// Type of failure (or stable)
    pub failure_type: FailureType,
    /// Diagnostic information
    pub diagnostics: Option<String>,
}

/// Parameters for critical coupling detection
#[derive(Debug, Clone)]
pub struct DetectionParams {
    /// Maximum coupling to test
    pub gamma_max: f64,
    /// Coupling step size
    pub delta_gamma: f64,
    /// Leakage threshold (default: 0.1)
    pub epsilon_l: f64,
    /// Energy convergence tolerance (default: 1e-8)
    pub epsilon_e: f64,
    /// Maximum SCF iterations (default: 100)
    pub n_max: usize,
}

impl Default for DetectionParams {
    fn default() -> Self {
        Self {
            gamma_max: 2.0,
            delta_gamma: 0.1,
            epsilon_l: 0.1,
            epsilon_e: 1e-8,
            n_max: 100,
        }
    }
}

/// Critical coupling detection (Algorithm 1)
/// 
/// # Arguments
/// * `h_pp` - P-space Hamiltonian
/// * `h_pq` - P-Q coupling matrix (scaled by γ)
/// * `h_qq` - Q-space Hamiltonian
/// * `params` - Detection parameters
/// 
/// # Returns
/// Stability result with critical coupling
pub fn critical_coupling_detection(
    h_pp: &Array2<f64>,
    h_pq: &Array2<f64>,
    h_qq: &Array2<f64>,
    params: DetectionParams,
) -> Result<StabilityResult, SpectralError> {
    let mut gamma = 0.0;
    let delta_bare = compute_bare_gap(h_pp)?;
    
    while gamma <= params.gamma_max {
        // Scale coupling by gamma
        let h_pq_scaled = h_pq * gamma;
        
        // Step 3: Run self-consistent Schur loop
        let scf_result = scf_iteration(
            h_pp,
            &h_pq_scaled,
            h_qq,
            0.0, // E_guess
            params.epsilon_e,
            params.n_max,
            1e-6, // eta
        )?;
        
        // Step 4: Check SCF convergence (Pillar 1)
        if !scf_result.converged {
            return Ok(StabilityResult {
                gamma_c: gamma,
                failure_type: FailureType::ScfDivergence,
                diagnostics: Some(format!("SCF did not converge after {} iterations", params.n_max)),
            });
        }
        
        // Step 5: Compute effective gap (Pillar 2)
        // TODO: Compute actual self-energy from SCF
        let sigma = Array2::zeros((2, 2)); // Placeholder
        let delta_eff = compute_effective_gap(h_pp, &sigma)?;
        
        // Step 6: Check spectral integrity
        if delta_eff < 0.1 * delta_bare {
            return Ok(StabilityResult {
                gamma_c: gamma,
                failure_type: FailureType::SpectralBreakdown,
                diagnostics: Some(format!("Δ_eff/Δ_bare = {}", delta_eff / delta_bare)),
            });
        }
        
        // Step 7-10: Time evolution and leakage check (Pillar 3)
        // TODO: Implement full time evolution
        // For now, skip dynamical check
        
        gamma += params.delta_gamma;
    }
    
    Ok(StabilityResult {
        gamma_c: params.gamma_max,
        failure_type: FailureType::StableUpTo,
        diagnostics: None,
    })
}
