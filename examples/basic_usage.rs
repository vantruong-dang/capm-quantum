//! Basic usage example for CAPM Quantum

use capm_quantum::stability::spectral;
use ndarray::array;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("CAPM Quantum - Basic Usage Example");
    println!("==================================\n");
    
    // Example 1: Compute bare gap
    let h = array![[1.0, 0.5], [0.5, 2.0]];
    let gap = spectral::compute_bare_gap(&h)?;
    
    println!("Example 1: Bare Spectral Gap");
    println!("Hamiltonian:");
    println!("{:?}", h);
    println!("Spectral gap: {:.6}\n", gap);
    
    // Example 2: Effective gap
    let h_pp = array![[1.0, 0.5], [0.5, 2.0]];
    let sigma = array![[0.1, 0.0], [0.0, 0.1]];
    let effective_gap = spectral::compute_effective_gap(&h_pp, &sigma)?;
    
    println!("Example 2: Effective Spectral Gap");
    println!("P-space Hamiltonian:");
    println!("{:?}", h_pp);
    println!("Self-energy:");
    println!("{:?}", sigma);
    println!("Effective gap: {:.6}", effective_gap);
    
    Ok(())
}
