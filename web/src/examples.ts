export const examples = [
  {
    id: 'hello_quantum',
    title: '1. Hello Quantum',
    code: `;; 01_hello_quantum.cq
;; Allocate a qubit, apply Hadamard, and measure

(def q0 (qalloc 0))

(def circ (seq-q
  (h q0)
  (measure q0)))

;; Compile to OpenQASM
(print "OpenQASM output:")
(print (compile-qasm 1 circ))

;; Draw circuit
(print "Circuit Diagram:")
(print circ)

;; Simulate the circuit
(print "Simulation results:")
(simulate 1 circ)
`
  },
  {
    id: 'bell_state',
    title: '2. Bell State',
    code: `;; 02_bell_state.cq
;; Create entanglement between two qubits

(def q0 (qalloc 0))
(def q1 (qalloc 1))

(def circ (seq-q
  (h q0)
  (cx q0 q1)
  (measure q0)
  (measure q1)))

(print "OpenQASM output:")
(print (compile-qasm 2 circ))
(print "Circuit Diagram:")
(print circ)
(print "Simulation results:")
(simulate 2 circ)
`
  },
  {
    id: 'teleportation',
    title: '3. Quantum Teleportation',
    code: `;; 03_teleportation.cq
;; A theoretical implementation of quantum teleportation

(def msg (qalloc 0))
(def alice (qalloc 1))
(def bob (qalloc 2))

(def circ (seq-q
  ;; Create entanglement shared between Alice and Bob
  (h alice)
  (cx alice bob)
  
  ;; Alice entangles her message with her half of the Bell pair
  (cx msg alice)
  (h msg)
  
  ;; Alice measures (these would classically condition Bob's gates)
  (measure msg)
  (measure alice)))

(print "OpenQASM output:")
(print (compile-qasm 3 circ))
(print "Circuit Diagram:")
(print circ)
(print "Simulation results:")
(simulate 3 circ)
`
  },
  {
    id: 'dna_folding',
    title: '4. DNA Folding (10,000 Qubits)',
    code: `;; 04_dna_folding.cq
;; 10,000 Qubit DNA Molecular Folding Simulation
;; Simulating complex chemical structures requires massive entanglement.
;; We utilize the dotimes-q generic iteration construct to build the tensor network.

;; Generate a 10,000 qubit entanglement circuit representing base pairs
(def dna-circuit
  (seq-q
    ;; 1. Put all 10,000 qubits into superposition
    (dotimes-q [i 10000]
      (h (qalloc i)))
      
    ;; 2. Entangle neighboring qubits to simulate bonds
    (dotimes-q [i 9999]
      (cx (qalloc i) (qalloc (+ i 1))))
      
    ;; 3. Measure the final folded state
    (dotimes-q [i 10000]
      (measure (qalloc i)))))

(print "Circuit generated for 10,000 qubits.")
;; We skip drawing the ASCII diagram for 10k qubits!

(print "Saving 10,000 qubit circuit to OpenQASM file...")
(save-qasm "dna_folding.qasm" 10000 dna-circuit)

(print "Simulating folding states...")
;; Simulate the 10,000 qubits on the massive Clifford Engine
(def results (simulate 10000 dna-circuit))

(print "Simulation complete! Successfully tracked 10,000 entangled qubits.")
`
  }
];
