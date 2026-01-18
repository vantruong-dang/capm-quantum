//! Stability analysis demonstration

use capm_quantum::stability::protocol;
use ndarray::array;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("CAPM Quantum - Stability Analysis Demo");
    println!("======================================\n");
    
    // Setup Hamiltonian
    let h_pp = array![[1.0, 0.5], [0.5, 2.0]];
    let h_pq = array![[0.1, 0.2], [0.2, 0.1]];
    let h_qq = array![[3.0, 0.0], [0.0, 4.0]];
    
    println!("P-space Hamiltonian:");
    println!("{:?}\n", h_pp);
    
    println!("Running critical coupling detection...");
    
    let stability_result = protocol::critical_coupling_detection(
        &h_pp,
        &h_pq,
        &h_qq,
        protocol::DetectionParams {
            gamma_max: 2.0,
            delta_gamma: 0.1,
            epsilon_l: 0.1,
            epsilon_e: 1e-8,
            n_max: 100,
        }
    )?;
    
    println!("Critical coupling: {:.4}", stability_result.gamma_c);
    println!("Failure type: {:?}", stability_result.failure_type);
    if let Some(diagnostics) = &stability_result.diagnostics {
        println!("Diagnostics: {}", diagnostics);
    }
    
    Ok(())
}