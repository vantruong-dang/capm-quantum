//! Simple toy model implementation

use ndarray::Array2;
use crate::core::Hamiltonian;

/// Simple 2x2 toy model
pub struct ToyModel {
    matrix: Array2<f64>,
}

impl ToyModel {
    pub fn new(matrix: Array2<f64>) -> Self {
        Self { matrix }
    }
}

impl Hamiltonian for ToyModel {
    fn matrix(&self) -> Array2<f64> {
        self.matrix.clone()
    }
    
    fn dimension(&self) -> usize {
        self.matrix.shape()[0]
    }
}
