export const tutorialSteps = [
  {
    id: 1,
    title: 'Welcome to ClojureQ',
    content: `Welcome to the **ClojureQ** Interactive Tutorial!

ClojureQ is a purely functional quantum programming dialect designed for 10,000+ qubit systems. 
It merges the mathematical elegance of Lisp with the power of Quantum Computing.

### The Basics
In ClojureQ, everything is an S-expression: \`(function arg1 arg2)\`.
To begin, let's look at basic classical math. Try running the code in the editor!`,
    code: `;; Standard arithmetic works as expected
(print (+ 10 20))
(print (* 2 4))
`
  },
  {
    id: 2,
    title: 'The Quantum Monad',
    content: `### Purely Functional Quantum State

Unlike Python libraries (like Cirq) where you mutate a global circuit object, ClojureQ uses a **Quantum Monad**. 

Quantum gates (like \`h\` and \`cx\`) return deferred operations instead of mutating state immediately.

You can allocate a qubit using \`(qalloc id)\`.
Click Run to see what the \`h\` gate returns!`,
    code: `(def my-qubit (qalloc 0))

;; Notice that applying a Hadamard gate returns a deferred quantum operation
(print (h my-qubit))
`
  },
  {
    id: 3,
    title: 'Building a Circuit',
    content: `### Sequencing Operations

To build a full circuit, you string multiple quantum operations together using the \`(seq-q ...)\` function.

This combines all the deferred operations into a single Quantum AST node, which can then be compiled or executed.`,
    code: `(def q0 (qalloc 0))
(def q1 (qalloc 1))

;; Create a sequence of quantum gates
(def my-circuit
  (seq-q
    (h q0)
    (cx q0 q1)
    (measure q0)))

(print my-circuit)
`
  },
  {
    id: 4,
    title: 'Compiling and Simulating',
    content: `### Executing the Circuit

Once you have a deferred quantum sequence, you can compile it down to **OpenQASM 3.0** using \`(compile-qasm num_qubits circuit)\`!
This is the standard language for sending circuits to real quantum hardware.

You can also simulate the circuit locally on our massive mock Clifford emulator using \`(simulate num_qubits circuit)\`!`,
    code: `(def q0 (qalloc 0))
(def q1 (qalloc 1))

(def entanglement
  (seq-q
    (h q0)
    (cx q0 q1)
    (measure q0)
    (measure q1)))

;; Compile our 2-qubit circuit to OpenQASM 3.0
(print "OpenQASM:")
(print (compile-qasm 2 entanglement))

;; Draw the circuit
(print "Circuit Diagram:")
(print entanglement)

;; Simulate it locally
(print "Simulation results:")
(simulate 2 entanglement)
`
  },
  {
    id: 5,
    title: 'Universal Gate Set',
    content: `### Advanced Quantum Gates & Visualization

ClojureQ supports a complete **Universal Gate Set**, allowing you to implement any quantum algorithm!

- **Pauli & Clifford:** \`x\`, \`y\`, \`z\`, \`h\`, \`s\`
- **Phase & T:** \`t\`
- **Parameterized:** \`rx theta\`, \`ry theta\`, \`rz theta\`, \`p theta\`
- **Multi-Qubit:** \`cx\`, \`cz\`, \`swap\`, \`ccx\` (Toffoli)

Run the code to see how these advanced gates are drawn in our ASCII visualizer!`,
    code: `(def q0 (qalloc 0))
(def q1 (qalloc 1))
(def q2 (qalloc 2))

(def advanced-circuit
  (seq-q
    ;; Single Qubit Gates
    (x q0) (y q1) (z q2)
    (s q0) (t q1)
    
    ;; Parameterized Rotations (theta = 3.14)
    (rx 3.14 q0)
    (ry 3.14 q1)
    (rz 3.14 q2)
    (p 1.57 q0)

    ;; Multi-Qubit Entanglements
    (cx q0 q1)
    (cz q1 q2)
    (swap q0 q2)
    
    ;; Toffoli Gate (CCX)
    (ccx q0 q1 q2)
    
    ;; Measurements
    (measure q0) (measure q1) (measure q2)))

(print "ASCII Circuit Visualization:")
(print advanced-circuit)
`
  }
];
