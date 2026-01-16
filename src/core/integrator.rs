//! Time evolution integrator trait

use ndarray::Array1;

/// Trait for time evolution integrators
pub trait Integrator {
    /// Evolve state |ψ(t)⟩ for time dt
    fn evolve(&self, state: &Array1<f64>, dt: f64) -> Array1<f64>;
}
