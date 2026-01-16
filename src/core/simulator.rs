//! Quantum simulator trait

use ndarray::Array1;

/// Trait for quantum simulators
pub trait Simulator {
    /// Run simulation and return final state
    fn simulate(&self, initial_state: &Array1<f64>, time: f64) -> Array1<f64>;
}
