export default function FullTutorial() {
  return (
    <div style={{ padding: '2rem 4rem', backgroundColor: '#fff', color: '#333', flex: 1, overflowY: 'auto', fontFamily: 'system-ui, sans-serif' }}>
      <div style={{ maxWidth: '800px', margin: '0 auto' }}>
        <h1 style={{ fontSize: '2.5rem', borderBottom: '2px solid #eee', paddingBottom: '0.5rem', color: '#333' }}>ClojureQ Language Reference</h1>
        <p style={{ fontSize: '1.2rem', lineHeight: '1.6', color: '#555' }}>
          Welcome to the official documentation for ClojureQ, a purely functional Lisp dialect designed from the ground up to orchestrate massive 10,000+ qubit quantum systems using modern classical compilation and tensor network emulation.
        </p>

        <h2 style={{ marginTop: '2rem', color: '#333' }}>1. The Basics: Lisp & S-Expressions</h2>
        <p>ClojureQ relies entirely on S-expressions. Everything is evaluated inside parentheses: <code>(function arg1 arg2)</code>.</p>
        <pre style={{ backgroundColor: '#f4f4f4', padding: '1rem', borderRadius: '4px', border: '1px solid #ccc' }}>
{`;; Classical math
(+ 10 20)
(- 5 3)
(* 2 8)`}
        </pre>

        <h2 style={{ marginTop: '2rem', color: '#333' }}>2. Variables and Control Flow</h2>
        <p>You can bind variables using <code>def</code>, sequence operations using <code>do</code>, and branch using <code>if</code>.</p>
        <pre style={{ backgroundColor: '#f4f4f4', padding: '1rem', borderRadius: '4px', border: '1px solid #ccc' }}>
{`;; Define a variable
(def my-var 42)

;; Basic branching
(if (= my-var 42)
  (print "It is 42!")
  (print "It is not 42!"))`}
        </pre>

        <h2 style={{ marginTop: '2rem', color: '#333' }}>3. The Quantum Monad & Gates</h2>
        <p>Quantum operations do not immediately execute. Instead, they return a <strong>deferred quantum monad</strong>. To combine multiple gates into a circuit, you use the <code>seq-q</code> function.</p>
        <p>ClojureQ supports a universal gate set:</p>
        <ul style={{ lineHeight: '1.6' }}>
          <li><strong>Pauli & Clifford:</strong> <code>x</code>, <code>y</code>, <code>z</code>, <code>h</code>, <code>s</code></li>
          <li><strong>Phase & T:</strong> <code>t</code></li>
          <li><strong>Parameterized:</strong> <code>rx theta q</code>, <code>ry theta q</code>, <code>rz theta q</code>, <code>p theta q</code></li>
          <li><strong>Multi-Qubit:</strong> <code>cx ctrl target</code>, <code>cz ctrl target</code>, <code>swap q1 q2</code>, <code>ccx ctrl1 ctrl2 target</code></li>
        </ul>
        <pre style={{ backgroundColor: '#f4f4f4', padding: '1rem', borderRadius: '4px', border: '1px solid #ccc' }}>
{`;; Allocate two qubits by ID
(def q0 (qalloc 0))
(def q1 (qalloc 1))

;; Combine gates into a single circuit AST
(def my-circuit
  (seq-q
    (h q0)
    (cx q0 q1)
    (rx 3.14 q0)
    (measure q0)))`}
        </pre>

        <h2 style={{ marginTop: '2rem', color: '#333' }}>4. Generic Iteration (dotimes-q)</h2>
        <p>When working with thousands of qubits (like simulating DNA folding or molecular structures), manually writing gates is impossible. ClojureQ provides <code>dotimes-q</code> to iterate and safely construct massive quantum sequences.</p>
        <pre style={{ backgroundColor: '#f4f4f4', padding: '1rem', borderRadius: '4px', border: '1px solid #ccc' }}>
{`;; Put 10,000 qubits into superposition
(def massive-circuit
  (dotimes-q [i 10000]
    (h (qalloc i))))`}
        </pre>

        <h2 style={{ marginTop: '2rem', color: '#333' }}>5. Compilation & Emulation</h2>
        <p>Once your circuit is built, you have two options. You can compile it into standard <strong>OpenQASM 3.0</strong> syntax for execution on physical IBM or Google quantum processors, or you can simulate it locally on our massive Clifford Tensor-Network emulator.</p>
        <p style={{ marginTop: '0.5rem' }}>For massive circuits (like 10,000 qubits), directly printing the compiled string will freeze the browser. Instead, use <code>save-qasm</code> to securely download the file from the backend.</p>
        <pre style={{ backgroundColor: '#f4f4f4', padding: '1rem', borderRadius: '4px', border: '1px solid #ccc' }}>
{`;; Compile and download OpenQASM for massive circuits
(save-qasm "massive.qasm" 10000 massive-circuit)

;; Simulate classical results using the Mock Engine
(simulate 10000 massive-circuit)`}
        </pre>
      </div>
    </div>
  );
}
