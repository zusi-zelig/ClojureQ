#[derive(Clone, Debug, PartialEq)]
pub enum Qubit {
    Id(usize),
}

#[derive(Clone, Debug, PartialEq)]
pub enum QuantumGate {
    H(Qubit),
    X(Qubit),
    Y(Qubit),
    Z(Qubit),
    T(Qubit),
    S(Qubit),
    RX(f64, Qubit),
    RY(f64, Qubit),
    RZ(f64, Qubit),
    P(f64, Qubit),
    CNOT(Qubit, Qubit),
    CZ(Qubit, Qubit),
    SWAP(Qubit, Qubit),
    CCX(Qubit, Qubit, Qubit),
    Measure(Qubit),
}

#[derive(Clone, Debug, PartialEq)]
pub enum QuantumValue {
    Unit,
    Bit(bool),
    BitString(Vec<bool>),
}

/// Represents a deferred quantum computation (Monad)
#[derive(Clone, Debug)]
pub struct Quantum<T> {
    pub operations: Vec<QuantumGate>,
    pub value: T,
}

impl<T> Quantum<T> {
    /// Pure: wraps a classical value into the Quantum Monad with no operations
    pub fn pure(value: T) -> Self {
        Quantum {
            operations: vec![],
            value,
        }
    }

    /// Bind: chains a quantum computation, accumulating operations
    pub fn bind<U, F>(self, f: F) -> Quantum<U>
    where
        F: FnOnce(T) -> Quantum<U>,
    {
        let mut next = f(self.value);
        let mut ops = self.operations;
        ops.append(&mut next.operations);
        Quantum {
            operations: ops,
            value: next.value,
        }
    }
}

/// Helper functions for quantum operations that return the Monad
pub fn apply_h(q: Qubit) -> Quantum<QuantumValue> {
    Quantum {
        operations: vec![QuantumGate::H(q)],
        value: QuantumValue::Unit,
    }
}

pub fn apply_cnot(ctrl: Qubit, target: Qubit) -> Quantum<QuantumValue> {
    Quantum {
        operations: vec![QuantumGate::CNOT(ctrl, target)],
        value: QuantumValue::Unit,
    }
}

pub fn measure(q: Qubit) -> Quantum<QuantumValue> {
    // In a purely functional deferred context, the actual bit isn't known until execution.
    // However, the type system tracks it. For now, we return a placeholder `Unit`
    // because execution happens in the emulator.
    Quantum {
        operations: vec![QuantumGate::Measure(q)],
        value: QuantumValue::Unit, // Deferred evaluation means we can't yield the bool yet
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_quantum_monad_pure() {
        let q = Quantum::pure(QuantumValue::Unit);
        assert_eq!(q.operations.len(), 0);
    }

    #[test]
    fn test_quantum_monad_bind() {
        let q1 = Qubit::Id(0);
        let q2 = Qubit::Id(1);
        
        // Entanglement circuit: H(q1) -> CNOT(q1, q2)
        let circuit = apply_h(q1.clone()).bind(|_| apply_cnot(q1.clone(), q2.clone()));

        assert_eq!(circuit.operations.len(), 2);
        assert_eq!(circuit.operations[0], QuantumGate::H(Qubit::Id(0)));
        assert_eq!(circuit.operations[1], QuantumGate::CNOT(Qubit::Id(0), Qubit::Id(1)));
    }
}
