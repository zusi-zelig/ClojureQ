use crate::eval::{Env, Value};
use crate::monad::{QuantumGate, Qubit};
use crate::compiler::Compiler;
use crate::emulator::CliffordEmulator;

fn draw_circuit(gates: &[QuantumGate]) -> String {
    if gates.is_empty() {
        return "<empty circuit>".to_string();
    }

    let mut max_q = 0;
    for gate in gates {
        match gate {
            QuantumGate::H(Qubit::Id(q)) | QuantumGate::X(Qubit::Id(q)) | 
            QuantumGate::Y(Qubit::Id(q)) | QuantumGate::Z(Qubit::Id(q)) | 
            QuantumGate::T(Qubit::Id(q)) | QuantumGate::S(Qubit::Id(q)) |
            QuantumGate::RX(_, Qubit::Id(q)) | QuantumGate::RY(_, Qubit::Id(q)) |
            QuantumGate::RZ(_, Qubit::Id(q)) | QuantumGate::P(_, Qubit::Id(q)) |
            QuantumGate::Measure(Qubit::Id(q)) => {
                if *q > max_q { max_q = *q; }
            }
            QuantumGate::CNOT(Qubit::Id(c), Qubit::Id(t)) |
            QuantumGate::CZ(Qubit::Id(c), Qubit::Id(t)) |
            QuantumGate::SWAP(Qubit::Id(c), Qubit::Id(t)) => {
                if *c > max_q { max_q = *c; }
                if *t > max_q { max_q = *t; }
            }
            QuantumGate::CCX(Qubit::Id(c1), Qubit::Id(c2), Qubit::Id(t)) => {
                if *c1 > max_q { max_q = *c1; }
                if *c2 > max_q { max_q = *c2; }
                if *t > max_q { max_q = *t; }
            }
        }
    }

    let max_label_len = format!("q{}", max_q).len();
    let mut wires: Vec<String> = (0..=max_q).map(|i| {
        let label = format!("q{}", i);
        format!("{:width$}: ──", label, width=max_label_len)
    }).collect();

    for gate in gates {
        match gate {
            QuantumGate::H(Qubit::Id(q)) => {
                for i in 0..=max_q {
                    if i == *q { wires[i].push_str("H──"); }
                    else { wires[i].push_str("───"); }
                }
            }
            QuantumGate::X(Qubit::Id(q)) => {
                for i in 0..=max_q {
                    if i == *q { wires[i].push_str("X──"); }
                    else { wires[i].push_str("───"); }
                }
            }
            QuantumGate::Y(Qubit::Id(q)) => {
                for i in 0..=max_q {
                    if i == *q { wires[i].push_str("Y──"); }
                    else { wires[i].push_str("───"); }
                }
            }
            QuantumGate::Z(Qubit::Id(q)) => {
                for i in 0..=max_q {
                    if i == *q { wires[i].push_str("Z──"); }
                    else { wires[i].push_str("───"); }
                }
            }
            QuantumGate::T(Qubit::Id(q)) => {
                for i in 0..=max_q {
                    if i == *q { wires[i].push_str("T──"); }
                    else { wires[i].push_str("───"); }
                }
            }
            QuantumGate::S(Qubit::Id(q)) => {
                for i in 0..=max_q {
                    if i == *q { wires[i].push_str("S──"); }
                    else { wires[i].push_str("───"); }
                }
            }
            QuantumGate::RX(_, Qubit::Id(q)) => {
                for i in 0..=max_q {
                    if i == *q { wires[i].push_str("RX─"); }
                    else { wires[i].push_str("───"); }
                }
            }
            QuantumGate::RY(_, Qubit::Id(q)) => {
                for i in 0..=max_q {
                    if i == *q { wires[i].push_str("RY─"); }
                    else { wires[i].push_str("───"); }
                }
            }
            QuantumGate::RZ(_, Qubit::Id(q)) => {
                for i in 0..=max_q {
                    if i == *q { wires[i].push_str("RZ─"); }
                    else { wires[i].push_str("───"); }
                }
            }
            QuantumGate::P(_, Qubit::Id(q)) => {
                for i in 0..=max_q {
                    if i == *q { wires[i].push_str("P──"); }
                    else { wires[i].push_str("───"); }
                }
            }
            QuantumGate::Measure(Qubit::Id(q)) => {
                for i in 0..=max_q {
                    if i == *q { wires[i].push_str("M──"); }
                    else { wires[i].push_str("───"); }
                }
            }
            QuantumGate::CNOT(Qubit::Id(c), Qubit::Id(t)) => {
                let min = *c.min(t);
                let max = *c.max(t);
                for i in 0..=max_q {
                    if i == *c {
                        wires[i].push_str("@──");
                    } else if i == *t {
                        wires[i].push_str("X──");
                    } else if i > min && i < max {
                        wires[i].push_str("|──");
                    } else {
                        wires[i].push_str("───");
                    }
                }
            }
            QuantumGate::CZ(Qubit::Id(c), Qubit::Id(t)) => {
                let min = *c.min(t);
                let max = *c.max(t);
                for i in 0..=max_q {
                    if i == *c || i == *t {
                        wires[i].push_str("@──");
                    } else if i > min && i < max {
                        wires[i].push_str("|──");
                    } else {
                        wires[i].push_str("───");
                    }
                }
            }
            QuantumGate::SWAP(Qubit::Id(q1), Qubit::Id(q2)) => {
                let min = *q1.min(q2);
                let max = *q1.max(q2);
                for i in 0..=max_q {
                    if i == *q1 || i == *q2 {
                        wires[i].push_str("x──");
                    } else if i > min && i < max {
                        wires[i].push_str("|──");
                    } else {
                        wires[i].push_str("───");
                    }
                }
            }
            QuantumGate::CCX(Qubit::Id(c1), Qubit::Id(c2), Qubit::Id(t)) => {
                let min = *c1.min(c2).min(t);
                let max = *c1.max(c2).max(t);
                for i in 0..=max_q {
                    if i == *c1 || i == *c2 {
                        wires[i].push_str("@──");
                    } else if i == *t {
                        wires[i].push_str("X──");
                    } else if i > min && i < max {
                        wires[i].push_str("|──");
                    } else {
                        wires[i].push_str("───");
                    }
                }
            }
        }
    }

    format!("\n{}\n", wires.join("\n"))
}

pub fn init_stdlib(env: &mut Env) {
    env.set("+".to_string(), Value::NativeFn(|_env, args| {
        let mut sum = 0.0;
        for arg in args {
            if let Value::Number(n) = arg {
                sum += n;
            } else {
                return Err("Argument to + must be a number".to_string());
            }
        }
        Ok(Value::Number(sum))
    }));

    env.set("-".to_string(), Value::NativeFn(|_env, args| {
        if args.is_empty() {
            return Err("- requires at least one argument".to_string());
        }
        if let Value::Number(mut res) = args[0] {
            if args.len() == 1 {
                return Ok(Value::Number(-res));
            }
            for arg in args.iter().skip(1) {
                if let Value::Number(n) = arg {
                    res -= n;
                } else {
                    return Err("Argument to - must be a number".to_string());
                }
            }
            Ok(Value::Number(res))
        } else {
            Err("Argument to - must be a number".to_string())
        }
    }));

    env.set("*".to_string(), Value::NativeFn(|_env, args| {
        let mut prod = 1.0;
        for arg in args {
            if let Value::Number(n) = arg {
                prod *= n;
            } else {
                return Err("Argument to * must be a number".to_string());
            }
        }
        Ok(Value::Number(prod))
    }));

    env.set("=".to_string(), Value::NativeFn(|_env, args| {
        if args.len() != 2 {
            return Err("= requires 2 arguments".to_string());
        }
        Ok(Value::Bool(args[0] == args[1]))
    }));

    env.set("print".to_string(), Value::NativeFn(|env, args| {
        for arg in args {
            let s = match arg {
                Value::Number(n) => format!("{} ", n),
                Value::Bool(b) => format!("{} ", b),
                Value::String(s) => format!("{} ", s),
                Value::Keyword(k) => format!(":{} ", k),
                Value::Nil => format!("nil "),
                Value::List(_) | Value::Vector(_) => format!("{:?} ", arg),
                Value::NativeFn(_) => format!("<function> "),
                Value::Qubit(q) => format!("q{} ", q),
                Value::Quantum(gates) => draw_circuit(gates),
            };
            print!("{}", s);
            env.output.push_str(&s);
        }
        println!();
        env.output.push('\n');
        Ok(Value::Nil)
    }));

    // Quantum functions
    env.set("qalloc".to_string(), Value::NativeFn(|_env, args| {
        if args.len() != 1 {
            return Err("qalloc requires 1 argument (qubit id)".to_string());
        }
        if let Value::Number(id) = args[0] {
            Ok(Value::Qubit(id as usize))
        } else {
            Err("qalloc argument must be a number".to_string())
        }
    }));

    env.set("h".to_string(), Value::NativeFn(|_env, args| {
        if args.len() != 1 {
            return Err("h requires 1 argument (qubit)".to_string());
        }
        if let Value::Qubit(id) = args[0] {
            Ok(Value::Quantum(vec![QuantumGate::H(Qubit::Id(id))]))
        } else {
            Err("h argument must be a qubit".to_string())
        }
    }));

    env.set("x".to_string(), Value::NativeFn(|_env, args| {
        if args.len() != 1 {
            return Err("x requires 1 argument (qubit)".to_string());
        }
        if let Value::Qubit(id) = args[0] {
            Ok(Value::Quantum(vec![QuantumGate::X(Qubit::Id(id))]))
        } else {
            Err("x argument must be a qubit".to_string())
        }
    }));

    env.set("y".to_string(), Value::NativeFn(|_env, args| {
        if args.len() != 1 {
            return Err("y requires 1 argument (qubit)".to_string());
        }
        if let Value::Qubit(id) = args[0] {
            Ok(Value::Quantum(vec![QuantumGate::Y(Qubit::Id(id))]))
        } else {
            Err("y argument must be a qubit".to_string())
        }
    }));

    env.set("z".to_string(), Value::NativeFn(|_env, args| {
        if args.len() != 1 {
            return Err("z requires 1 argument (qubit)".to_string());
        }
        if let Value::Qubit(id) = args[0] {
            Ok(Value::Quantum(vec![QuantumGate::Z(Qubit::Id(id))]))
        } else {
            Err("z argument must be a qubit".to_string())
        }
    }));

    env.set("t".to_string(), Value::NativeFn(|_env, args| {
        if args.len() != 1 {
            return Err("t requires 1 argument (qubit)".to_string());
        }
        if let Value::Qubit(id) = args[0] {
            Ok(Value::Quantum(vec![QuantumGate::T(Qubit::Id(id))]))
        } else {
            Err("t argument must be a qubit".to_string())
        }
    }));

    env.set("s".to_string(), Value::NativeFn(|_env, args| {
        if args.len() != 1 {
            return Err("s requires 1 argument (qubit)".to_string());
        }
        if let Value::Qubit(id) = args[0] {
            Ok(Value::Quantum(vec![QuantumGate::S(Qubit::Id(id))]))
        } else {
            Err("s argument must be a qubit".to_string())
        }
    }));

    env.set("rx".to_string(), Value::NativeFn(|_env, args| {
        if args.len() != 2 {
            return Err("rx requires 2 arguments (theta, qubit)".to_string());
        }
        if let (Value::Number(theta), Value::Qubit(id)) = (&args[0], &args[1]) {
            Ok(Value::Quantum(vec![QuantumGate::RX(*theta, Qubit::Id(*id))]))
        } else {
            Err("rx arguments must be (number, qubit)".to_string())
        }
    }));

    env.set("ry".to_string(), Value::NativeFn(|_env, args| {
        if args.len() != 2 {
            return Err("ry requires 2 arguments (theta, qubit)".to_string());
        }
        if let (Value::Number(theta), Value::Qubit(id)) = (&args[0], &args[1]) {
            Ok(Value::Quantum(vec![QuantumGate::RY(*theta, Qubit::Id(*id))]))
        } else {
            Err("ry arguments must be (number, qubit)".to_string())
        }
    }));

    env.set("rz".to_string(), Value::NativeFn(|_env, args| {
        if args.len() != 2 {
            return Err("rz requires 2 arguments (theta, qubit)".to_string());
        }
        if let (Value::Number(theta), Value::Qubit(id)) = (&args[0], &args[1]) {
            Ok(Value::Quantum(vec![QuantumGate::RZ(*theta, Qubit::Id(*id))]))
        } else {
            Err("rz arguments must be (number, qubit)".to_string())
        }
    }));

    env.set("p".to_string(), Value::NativeFn(|_env, args| {
        if args.len() != 2 {
            return Err("p requires 2 arguments (theta, qubit)".to_string());
        }
        if let (Value::Number(theta), Value::Qubit(id)) = (&args[0], &args[1]) {
            Ok(Value::Quantum(vec![QuantumGate::P(*theta, Qubit::Id(*id))]))
        } else {
            Err("p arguments must be (number, qubit)".to_string())
        }
    }));

    env.set("cx".to_string(), Value::NativeFn(|_env, args| {
        if args.len() != 2 {
            return Err("cx requires 2 arguments (control, target)".to_string());
        }
        if let (Value::Qubit(c), Value::Qubit(t)) = (&args[0], &args[1]) {
            Ok(Value::Quantum(vec![QuantumGate::CNOT(Qubit::Id(*c), Qubit::Id(*t))]))
        } else {
            Err("cx arguments must be qubits".to_string())
        }
    }));

    env.set("cz".to_string(), Value::NativeFn(|_env, args| {
        if args.len() != 2 {
            return Err("cz requires 2 arguments (control, target)".to_string());
        }
        if let (Value::Qubit(c), Value::Qubit(t)) = (&args[0], &args[1]) {
            Ok(Value::Quantum(vec![QuantumGate::CZ(Qubit::Id(*c), Qubit::Id(*t))]))
        } else {
            Err("cz arguments must be qubits".to_string())
        }
    }));

    env.set("swap".to_string(), Value::NativeFn(|_env, args| {
        if args.len() != 2 {
            return Err("swap requires 2 arguments (q1, q2)".to_string());
        }
        if let (Value::Qubit(q1), Value::Qubit(q2)) = (&args[0], &args[1]) {
            Ok(Value::Quantum(vec![QuantumGate::SWAP(Qubit::Id(*q1), Qubit::Id(*q2))]))
        } else {
            Err("swap arguments must be qubits".to_string())
        }
    }));

    env.set("ccx".to_string(), Value::NativeFn(|_env, args| {
        if args.len() != 3 {
            return Err("ccx requires 3 arguments (control1, control2, target)".to_string());
        }
        if let (Value::Qubit(c1), Value::Qubit(c2), Value::Qubit(t)) = (&args[0], &args[1], &args[2]) {
            Ok(Value::Quantum(vec![QuantumGate::CCX(Qubit::Id(*c1), Qubit::Id(*c2), Qubit::Id(*t))]))
        } else {
            Err("ccx arguments must be qubits".to_string())
        }
    }));

    env.set("measure".to_string(), Value::NativeFn(|_env, args| {
        if args.len() != 1 {
            return Err("measure requires 1 argument (qubit)".to_string());
        }
        if let Value::Qubit(id) = args[0] {
            Ok(Value::Quantum(vec![QuantumGate::Measure(Qubit::Id(id))]))
        } else {
            Err("measure argument must be a qubit".to_string())
        }
    }));

    env.set("seq-q".to_string(), Value::NativeFn(|_env, args| {
        let mut all_gates = Vec::new();
        for arg in args {
            if let Value::Quantum(gates) = arg {
                all_gates.extend(gates.clone());
            } else {
                return Err("seq-q requires quantum values".to_string());
            }
        }
        Ok(Value::Quantum(all_gates))
    }));

    env.set("compile-qasm".to_string(), Value::NativeFn(|_env, args| {
        if args.len() != 2 {
            return Err("compile-qasm requires 2 arguments: (num-qubits, circuit)".to_string());
        }
        if let (Value::Number(num_q), Value::Quantum(gates)) = (&args[0], &args[1]) {
            let qasm = Compiler::compile_to_qasm(*num_q as usize, gates);
            Ok(Value::String(qasm))
        } else {
            Err("compile-qasm requires (number, quantum circuit)".to_string())
        }
    }));

    env.set("save-qasm".to_string(), Value::NativeFn(|env, args| {
        if args.len() != 3 {
            return Err("save-qasm requires 3 arguments: (filename, num-qubits, circuit)".to_string());
        }
        if let (Value::String(filename), Value::Number(num_q), Value::Quantum(gates)) = (&args[0], &args[1], &args[2]) {
            let qasm = Compiler::compile_to_qasm(*num_q as usize, gates);
            let filepath = format!("downloads/{}", filename);
            if let Err(e) = std::fs::write(&filepath, qasm) {
                return Err(format!("Failed to write file: {}", e));
            }
            env.downloads.push(format!("/downloads/{}", filename));
            Ok(Value::String(format!("Saved OpenQASM to {}", filename)))
        } else {
            Err("save-qasm requires (string, number, quantum circuit)".to_string())
        }
    }));

    env.set("simulate".to_string(), Value::NativeFn(|_env, args| {
        if args.len() != 2 {
            return Err("simulate requires 2 arguments: (num-qubits, circuit)".to_string());
        }
        if let (Value::Number(num_q), Value::Quantum(gates)) = (&args[0], &args[1]) {
            let mut emulator = CliffordEmulator::new(*num_q as usize);
            match emulator.execute(gates) {
                Ok(results) => {
                    let mut bool_results = Vec::new();
                    for b in results {
                        bool_results.push(Value::Bool(b));
                    }
                    Ok(Value::Vector(bool_results))
                },
                Err(e) => Err(format!("Simulation error: {}", e)),
            }
        } else {
            Err("simulate requires (number, quantum circuit)".to_string())
        }
    }));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::eval::evaluate;
    use crate::parser::Expr;

    #[test]
    fn test_stdlib_math() {
        let mut env = Env::new();
        init_stdlib(&mut env);
        
        let expr = Expr::List(vec![
            Expr::Ident("+".to_string()),
            Expr::Number(2.0),
            Expr::Number(3.0),
        ]);
        
        assert_eq!(evaluate(&expr, &mut env), Ok(Value::Number(5.0)));
    }

    #[test]
    fn test_stdlib_quantum_compile() {
        let mut env = Env::new();
        init_stdlib(&mut env);
        
        // (def q0 (qalloc 0))
        let def_q0 = Expr::List(vec![Expr::Ident("def".to_string()), Expr::Ident("q0".to_string()), Expr::List(vec![Expr::Ident("qalloc".to_string()), Expr::Number(0.0)])]);
        evaluate(&def_q0, &mut env).unwrap();
        
        // (def q1 (qalloc 1))
        let def_q1 = Expr::List(vec![Expr::Ident("def".to_string()), Expr::Ident("q1".to_string()), Expr::List(vec![Expr::Ident("qalloc".to_string()), Expr::Number(1.0)])]);
        evaluate(&def_q1, &mut env).unwrap();

        // (def circ (seq-q (h q0) (cx q0 q1) (measure q0) (measure q1)))
        let circ_expr = Expr::List(vec![
            Expr::Ident("def".to_string()),
            Expr::Ident("circ".to_string()),
            Expr::List(vec![
                Expr::Ident("seq-q".to_string()),
                Expr::List(vec![Expr::Ident("h".to_string()), Expr::Ident("q0".to_string())]),
                Expr::List(vec![Expr::Ident("cx".to_string()), Expr::Ident("q0".to_string()), Expr::Ident("q1".to_string())]),
                Expr::List(vec![Expr::Ident("measure".to_string()), Expr::Ident("q0".to_string())]),
                Expr::List(vec![Expr::Ident("measure".to_string()), Expr::Ident("q1".to_string())]),
            ])
        ]);
        evaluate(&circ_expr, &mut env).unwrap();

        // (compile-qasm 2 circ)
        let compile_expr = Expr::List(vec![
            Expr::Ident("compile-qasm".to_string()),
            Expr::Number(2.0),
            Expr::Ident("circ".to_string()),
        ]);

        let result = evaluate(&compile_expr, &mut env).unwrap();
        
        if let Value::String(qasm) = result {
            assert!(qasm.contains("OPENQASM 3.0;"));
            assert!(qasm.contains("h q[0];"));
            assert!(qasm.contains("cx q[0], q[1];"));
            assert!(qasm.contains("c[0] = measure q[0];"));
            assert!(qasm.contains("c[1] = measure q[1];"));
        } else {
            panic!("Expected string output");
        }

        // (simulate 2 circ)
        let simulate_expr = Expr::List(vec![
            Expr::Ident("simulate".to_string()),
            Expr::Number(2.0),
            Expr::Ident("circ".to_string()),
        ]);

        let sim_result = evaluate(&simulate_expr, &mut env).unwrap();
        if let Value::Vector(res) = sim_result {
            assert_eq!(res.len(), 2);
            // Emulator just mocks it to false currently
            assert_eq!(res[0], Value::Bool(false));
            assert_eq!(res[1], Value::Bool(false));
        } else {
            panic!("Expected vector output from simulate");
        }
    }
}
