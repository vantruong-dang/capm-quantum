//! Graph-based quantum models

use ndarray::Array2;
use crate::core::Hamiltonian;

/// Graph model implementation
pub struct GraphModel {
    matrix: Array2<f64>,
}

impl GraphModel {
    pub fn new(matrix: Array2<f64>) -> Self {
        Self { matrix }
    }
}

impl Hamiltonian for GraphModel {
    fn matrix(&self) -> Array2<f64> {
        self.matrix.clone()
    }
    
    fn dimension(&self) -> usize {
        self.matrix.shape()[0]
    }
}
