use ndarray::{array, Array1, Array2};
use num_complex::Complex64;

pub type QState = Array1<Complex64>;
pub type QMatrix = Array2<Complex64>;

pub struct TensorNetwork {
    pub num_qubits: usize,
    pub state: QState,
}

impl TensorNetwork {
    pub fn new(num_qubits: usize) -> Self {
        // Initialize to |0...0>
        let size = 1 << num_qubits;
        let mut state = Array1::<Complex64>::zeros(size);
        state[0] = Complex64::new(1.0, 0.0);
        TensorNetwork { num_qubits, state }
    }

    pub fn hadamard_matrix() -> QMatrix {
        let inv_sqrt2 = 1.0 / 2.0_f64.sqrt();
        let c = Complex64::new(inv_sqrt2, 0.0);
        array![
            [c, c],
            [c, -c]
        ]
    }

    pub fn pauli_x_matrix() -> QMatrix {
        let zero = Complex64::new(0.0, 0.0);
        let one = Complex64::new(1.0, 0.0);
        array![
            [zero, one],
            [one, zero]
        ]
    }

    pub fn apply_gate(&mut self, target: usize, gate_matrix: &QMatrix) {
        let size = 1 << self.num_qubits;
        let mut new_state = Array1::<Complex64>::zeros(size);

        for i in 0..size {
            // Check if the target qubit is 0 or 1 in the basis state |i>
            let bit = (i >> target) & 1;
            
            // Calculate the other basis state that this matrix connects to
            let flipped_i = i ^ (1 << target);

            // Apply matrix multiplication for this 2D subspace
            new_state[i] = gate_matrix[[bit, bit]] * self.state[i] 
                         + gate_matrix[[bit, 1 - bit]] * self.state[flipped_i];
        }

        self.state = new_state;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tensor_initialization() {
        let tn = TensorNetwork::new(2);
        assert_eq!(tn.state.len(), 4);
        assert_eq!(tn.state[0], Complex64::new(1.0, 0.0));
        assert_eq!(tn.state[1], Complex64::new(0.0, 0.0));
    }

    #[test]
    fn test_apply_hadamard() {
        let mut tn = TensorNetwork::new(1);
        tn.apply_gate(0, &TensorNetwork::hadamard_matrix());
        
        let inv_sqrt2 = 1.0 / 2.0_f64.sqrt();
        assert_eq!(tn.state[0], Complex64::new(inv_sqrt2, 0.0));
        assert_eq!(tn.state[1], Complex64::new(inv_sqrt2, 0.0));
    }

    #[test]
    fn test_apply_pauli_x() {
        let mut tn = TensorNetwork::new(1);
        tn.apply_gate(0, &TensorNetwork::pauli_x_matrix());
        
        assert_eq!(tn.state[0], Complex64::new(0.0, 0.0));
        assert_eq!(tn.state[1], Complex64::new(1.0, 0.0));
    }
}
