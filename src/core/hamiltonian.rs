//! Hamiltonian trait definition

use ndarray::Array2;

/// Trait for quantum Hamiltonians
pub trait Hamiltonian {
    /// Get the full Hamiltonian matrix
    fn matrix(&self) -> Array2<f64>;
    
    /// Get the dimension of the Hilbert space
    fn dimension(&self) -> usize;
}
