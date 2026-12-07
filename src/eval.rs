use crate::parser::Expr;
use crate::monad::QuantumGate;
use std::collections::HashMap;

#[derive(Clone, Debug)]
pub enum Value {
    Number(f64),
    Bool(bool),
    String(String),
    Keyword(String),
    Nil,
    List(Vec<Value>),
    Vector(Vec<Value>),
    Qubit(usize),
    Quantum(Vec<QuantumGate>),
    NativeFn(fn(&mut Env, &[Value]) -> Result<Value, String>),
}

impl PartialEq for Value {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Value::Number(a), Value::Number(b)) => a == b,
            (Value::Bool(a), Value::Bool(b)) => a == b,
            (Value::String(a), Value::String(b)) => a == b,
            (Value::Keyword(a), Value::Keyword(b)) => a == b,
            (Value::Nil, Value::Nil) => true,
            (Value::List(a), Value::List(b)) => a == b,
            (Value::Vector(a), Value::Vector(b)) => a == b,
            (Value::Qubit(a), Value::Qubit(b)) => a == b,
            (Value::Quantum(a), Value::Quantum(b)) => a == b,
            _ => false, // NativeFn cannot be compared properly
        }
    }
}

impl std::fmt::Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Value::Number(n) => write!(f, "{}", n),
            Value::Bool(b) => write!(f, "{}", b),
            Value::String(s) => write!(f, "\"{}\"", s),
            Value::Keyword(k) => write!(f, ":{}", k),
            Value::Nil => write!(f, "nil"),
            Value::List(items) => {
                let s: Vec<String> = items.iter().map(|i| i.to_string()).collect();
                write!(f, "({})", s.join(" "))
            }
            Value::Vector(items) => {
                let s: Vec<String> = items.iter().map(|i| i.to_string()).collect();
                write!(f, "[{}]", s.join(" "))
            }
            Value::Qubit(q) => write!(f, "q{}", q),
            Value::Quantum(gates) => write!(f, "<quantum circuit ({} gates)>", gates.len()),
            Value::NativeFn(_) => write!(f, "<function>"),
        }
    }
}

#[derive(Clone)]
pub struct Env {
    bindings: HashMap<String, Value>,
    pub output: String,
    pub downloads: Vec<String>,
}

impl Env {
    pub fn new() -> Self {
        Env {
            bindings: HashMap::new(),
            output: String::new(),
            downloads: Vec::new(),
        }
    }

    pub fn set(&mut self, name: String, value: Value) {
        self.bindings.insert(name, value);
    }

    pub fn remove(&mut self, name: &str) {
        self.bindings.remove(name);
    }

    pub fn get(&self, name: &str) -> Option<Value> {
        self.bindings.get(name).cloned()
    }
}

pub fn evaluate(expr: &Expr, env: &mut Env) -> Result<Value, String> {
    match expr {
        Expr::Number(n) => Ok(Value::Number(*n)),
        Expr::Bool(b) => Ok(Value::Bool(*b)),
        Expr::String(s) => Ok(Value::String(s.clone())),
        Expr::Keyword(k) => Ok(Value::Keyword(k.clone())),
        Expr::Nil => Ok(Value::Nil),
        Expr::Ident(name) => env.get(name).ok_or_else(|| format!("Unbound identifier: {}", name)),
        Expr::Vector(items) => {
            let mut evaled = Vec::new();
            for item in items {
                evaled.push(evaluate(item, env)?);
            }
            Ok(Value::Vector(evaled))
        }
        Expr::List(items) => {
            if items.is_empty() {
                return Ok(Value::List(vec![]));
            }

            // Special forms
            if let Expr::Ident(name) = &items[0] {
                if name == "def" {
                    if items.len() != 3 {
                        return Err("def requires 2 arguments".to_string());
                    }
                    if let Expr::Ident(var_name) = &items[1] {
                        let val = evaluate(&items[2], env)?;
                        env.set(var_name.clone(), val.clone());
                        return Ok(val);
                    } else {
                        return Err("def requires an identifier".to_string());
                    }
                }
                if name == "if" {
                    if items.len() != 4 {
                        return Err("if requires 3 arguments".to_string());
                    }
                    let cond = evaluate(&items[1], env)?;
                    let is_truthy = match cond {
                        Value::Bool(false) | Value::Nil => false,
                        _ => true,
                    };
                    if is_truthy {
                        return evaluate(&items[2], env);
                    } else {
                        return evaluate(&items[3], env);
                    }
                }
                if name == "do" {
                    let mut last = Value::Nil;
                    for item in items.iter().skip(1) {
                        last = evaluate(item, env)?;
                    }
                    return Ok(last);
                }
                if name == "dotimes-q" {
                    if items.len() < 3 {
                        return Err("dotimes-q requires bindings and body".to_string());
                    }
                    let (var_name, count_expr) = if let Expr::Vector(v) = &items[1] {
                        if v.len() != 2 {
                            return Err("dotimes-q bindings must have exactly 2 elements".to_string());
                        }
                        let var_name = if let Expr::Ident(id) = &v[0] {
                            id.clone()
                        } else {
                            return Err("dotimes-q first binding must be an identifier".to_string());
                        };
                        (var_name, &v[1])
                    } else {
                        return Err("dotimes-q requires a vector for bindings".to_string());
                    };

                    let count_val = evaluate(count_expr, env)?;
                    let count = if let Value::Number(n) = count_val {
                        n as usize
                    } else {
                        return Err("dotimes-q count must be a number".to_string());
                    };

                    let mut all_gates = Vec::new();
                    
                    for i in 0..count {
                        let old_val = env.get(&var_name);
                        env.set(var_name.clone(), Value::Number(i as f64));
                        
                        for item in items.iter().skip(2) {
                            let res = evaluate(item, env)?;
                            if let Value::Quantum(gates) = res {
                                all_gates.extend(gates);
                            }
                        }
                        
                        if let Some(old) = old_val {
                            env.set(var_name.clone(), old);
                        } else {
                            env.remove(&var_name);
                        }
                    }
                    
                    return Ok(Value::Quantum(all_gates));
                }
            }

            // Function call
            let func = evaluate(&items[0], env)?;
            let mut args = Vec::new();
            for item in items.iter().skip(1) {
                args.push(evaluate(item, env)?);
            }

            match func {
                Value::NativeFn(f) => f(env, &args),
                _ => Err(format!("Not a function: {:?}", func)),
            }
        }
        Expr::Map(_) => Err("Map evaluation not yet implemented".to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_eval_literal() {
        let mut env = Env::new();
        assert_eq!(evaluate(&Expr::Number(42.0), &mut env), Ok(Value::Number(42.0)));
        assert_eq!(evaluate(&Expr::Bool(true), &mut env), Ok(Value::Bool(true)));
    }

    #[test]
    fn test_eval_def_and_lookup() {
        let mut env = Env::new();
        let def_expr = Expr::List(vec![
            Expr::Ident("def".to_string()),
            Expr::Ident("x".to_string()),
            Expr::Number(10.0),
        ]);
        assert_eq!(evaluate(&def_expr, &mut env), Ok(Value::Number(10.0)));
        assert_eq!(evaluate(&Expr::Ident("x".to_string()), &mut env), Ok(Value::Number(10.0)));
    }

    #[test]
    fn test_eval_if() {
        let mut env = Env::new();
        let if_expr = Expr::List(vec![
            Expr::Ident("if".to_string()),
            Expr::Bool(true),
            Expr::Number(1.0),
            Expr::Number(2.0),
        ]);
        assert_eq!(evaluate(&if_expr, &mut env), Ok(Value::Number(1.0)));
    }
}
