use crate::monad::{QuantumGate, Qubit};

pub struct Compiler;

impl Compiler {
    /// Compiles a sequence of `QuantumGate` operations into an OpenQASM 3.0 string.
    pub fn compile_to_qasm(num_qubits: usize, operations: &[QuantumGate]) -> String {
        let mut qasm = String::new();
        qasm.push_str("OPENQASM 3.0;\n");
        qasm.push_str("include \"stdgates.inc\";\n");
        
        if num_qubits > 0 {
            qasm.push_str(&format!("qubit[{}] q;\n", num_qubits));
            // Pre-allocate a classical register for measurements equal to the number of qubits for simplicity
            qasm.push_str(&format!("bit[{}] c;\n", num_qubits));
        }

        for op in operations {
            match op {
                QuantumGate::H(Qubit::Id(q)) => {
                    qasm.push_str(&format!("h q[{}];\n", q));
                }
                QuantumGate::X(Qubit::Id(q)) => {
                    qasm.push_str(&format!("x q[{}];\n", q));
                }
                QuantumGate::Y(Qubit::Id(q)) => {
                    qasm.push_str(&format!("y q[{}];\n", q));
                }
                QuantumGate::Z(Qubit::Id(q)) => {
                    qasm.push_str(&format!("z q[{}];\n", q));
                }
                QuantumGate::T(Qubit::Id(q)) => {
                    qasm.push_str(&format!("t q[{}];\n", q));
                }
                QuantumGate::S(Qubit::Id(q)) => {
                    qasm.push_str(&format!("s q[{}];\n", q));
                }
                QuantumGate::RX(theta, Qubit::Id(q)) => {
                    qasm.push_str(&format!("rx({}) q[{}];\n", theta, q));
                }
                QuantumGate::RY(theta, Qubit::Id(q)) => {
                    qasm.push_str(&format!("ry({}) q[{}];\n", theta, q));
                }
                QuantumGate::RZ(theta, Qubit::Id(q)) => {
                    qasm.push_str(&format!("rz({}) q[{}];\n", theta, q));
                }
                QuantumGate::P(theta, Qubit::Id(q)) => {
                    qasm.push_str(&format!("p({}) q[{}];\n", theta, q));
                }
                QuantumGate::CNOT(Qubit::Id(c), Qubit::Id(t)) => {
                    qasm.push_str(&format!("cx q[{}], q[{}];\n", c, t));
                }
                QuantumGate::CZ(Qubit::Id(c), Qubit::Id(t)) => {
                    qasm.push_str(&format!("cz q[{}], q[{}];\n", c, t));
                }
                QuantumGate::SWAP(Qubit::Id(q1), Qubit::Id(q2)) => {
                    qasm.push_str(&format!("swap q[{}], q[{}];\n", q1, q2));
                }
                QuantumGate::CCX(Qubit::Id(c1), Qubit::Id(c2), Qubit::Id(t)) => {
                    qasm.push_str(&format!("ccx q[{}], q[{}], q[{}];\n", c1, c2, t));
                }
                QuantumGate::Measure(Qubit::Id(q)) => {
                    qasm.push_str(&format!("c[{}] = measure q[{}];\n", q, q));
                }
            }
        }

        qasm
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::monad::{apply_h, apply_cnot, measure, Qubit};

    #[test]
    fn test_compile_empty_circuit() {
        let qasm = Compiler::compile_to_qasm(0, &[]);
        assert_eq!(qasm, "OPENQASM 3.0;\ninclude \"stdgates.inc\";\n");
    }

    #[test]
    fn test_compile_bell_state() {
        let q0 = Qubit::Id(0);
        let q1 = Qubit::Id(1);
        
        let circuit = apply_h(q0.clone())
            .bind(|_| apply_cnot(q0.clone(), q1.clone()))
            .bind(|_| measure(q0.clone()))
            .bind(|_| measure(q1.clone()));

        let qasm = Compiler::compile_to_qasm(2, &circuit.operations);
        
        let expected = "OPENQASM 3.0;\n\
                        include \"stdgates.inc\";\n\
                        qubit[2] q;\n\
                        bit[2] c;\n\
                        h q[0];\n\
                        cx q[0], q[1];\n\
                        c[0] = measure q[0];\n\
                        c[1] = measure q[1];\n";
        
        assert_eq!(qasm, expected);
    }
}
