<p align="center">
  <img src="web/public/favicon.svg" alt="ClojureQ Logo" width="150" />
</p>

# ClojureQ

ClojureQ is a purely functional Lisp dialect designed from the ground up to orchestrate massive 10,000+ qubit quantum systems using modern classical compilation and tensor network emulation.

It merges the mathematical elegance of Lisp with the power of Quantum Computing.

## Features

- **Purely Functional**: Quantum operations return deferred Monads instead of immediately mutating global state.
- **Universal Gate Set**: Full support for Pauli, Clifford, Parameterized, and Multi-Qubit entanglement gates.
- **Web IDE**: Comes with an integrated React-based Web IDE, including code hints, execution, and an ASCII visualizer.
- **OpenQASM 3.0 Compiler**: Natively compiles Lisp AST circuits down to OpenQASM 3.0.
- **10k Qubit Mock Emulator**: Includes a Clifford-based Tensor Network emulator allowing rapid mock simulation.

## Quick Start

```clojure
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
```

## Running the Web IDE

1. Ensure you have Rust and Node.js installed.
2. Build the frontend:
   ```bash
   cd web
   npm install
   npm run build
   cd ..
   ```
3. Run the Rust server:
   ```bash
   cargo run -- web
   ```
4. Open your browser to `http://localhost:3000`.

---

## ClojureQ Language Reference

Welcome to the official documentation for ClojureQ!

### 1. The Basics: Lisp & S-Expressions
ClojureQ relies entirely on S-expressions. Everything is evaluated inside parentheses: `(function arg1 arg2)`.

```clojure
;; Classical math
(+ 10 20)
(- 5 3)
(* 2 8)
```

### 2. Variables and Control Flow
You can bind variables using `def`, sequence operations using `do`, and branch using `if`.

```clojure
;; Define a variable
(def my-var 42)

;; Basic branching
(if (= my-var 42)
  (print "It is 42!")
  (print "It is not 42!"))
```

### 3. The Quantum Monad & Gates
Quantum operations do not immediately execute. Instead, they return a **deferred quantum monad**. To combine multiple gates into a circuit, you use the `seq-q` function.

ClojureQ supports a universal gate set:
- **Pauli & Clifford:** `x`, `y`, `z`, `h`, `s`
- **Phase & T:** `t`
- **Parameterized:** `rx theta q`, `ry theta q`, `rz theta q`, `p theta q`
- **Multi-Qubit:** `cx ctrl target`, `cz ctrl target`, `swap q1 q2`, `ccx ctrl1 ctrl2 target`

```clojure
;; Allocate two qubits by ID
(def q0 (qalloc 0))
(def q1 (qalloc 1))

;; Combine gates into a single circuit AST
(def my-circuit
  (seq-q
    (h q0)
    (cx q0 q1)
    (rx 3.14 q0)
    (measure q0)))
```

### 4. Generic Iteration (dotimes-q)
When working with thousands of qubits (like simulating DNA folding or molecular structures), manually writing gates is impossible. ClojureQ provides `dotimes-q` to iterate and safely construct massive quantum sequences.

```clojure
;; Put 10,000 qubits into superposition
(def massive-circuit
  (dotimes-q [i 10000]
    (h (qalloc i))))
```

### 5. Compilation & Emulation
Once your circuit is built, you have two options. You can compile it into standard **OpenQASM 3.0** syntax for execution on physical IBM or Google quantum processors, or you can simulate it locally on our massive Clifford Tensor-Network emulator.

For massive circuits (like 10,000 qubits), directly printing the compiled string will freeze the browser/console. Instead, use `save-qasm` to securely download the file from the backend.

```clojure
;; Compile and download OpenQASM for massive circuits
(save-qasm "massive.qasm" 10000 massive-circuit)

;; Simulate classical results using the Mock Engine
(simulate 10000 massive-circuit)
```
