use crate::parser::Expr;
use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq)]
pub enum Type {
    Number,
    Bool,
    String,
    Keyword,
    Nil,
    List(Box<Type>),
    Vector(Box<Type>),
    Map(Box<Type>, Box<Type>),
    Function(Vec<Type>, Box<Type>),
    Qubit,
    Quantum(Box<Type>),
    Any, // For un-annotated or generic types in early stages
}

pub struct TypeEnvironment {
    bindings: HashMap<String, Type>,
}

impl TypeEnvironment {
    pub fn new() -> Self {
        TypeEnvironment {
            bindings: HashMap::new(),
        }
    }

    pub fn insert(&mut self, name: String, ty: Type) {
        self.bindings.insert(name, ty);
    }

    pub fn get(&self, name: &str) -> Option<&Type> {
        self.bindings.get(name)
    }

    pub fn check(&self, expr: &Expr) -> Result<Type, String> {
        match expr {
            Expr::Number(_) => Ok(Type::Number),
            Expr::Bool(_) => Ok(Type::Bool),
            Expr::String(_) => Ok(Type::String),
            Expr::Keyword(_) => Ok(Type::Keyword),
            Expr::Nil => Ok(Type::Nil),
            Expr::Ident(name) => self
                .get(name)
                .cloned()
                .ok_or_else(|| format!("Unbound identifier: {}", name)),
            Expr::Vector(items) => {
                if items.is_empty() {
                    return Ok(Type::Vector(Box::new(Type::Any)));
                }
                let first_type = self.check(&items[0])?;
                for item in items.iter().skip(1) {
                    let t = self.check(item)?;
                    if t != first_type && t != Type::Any && first_type != Type::Any {
                        return Err(format!("Vector contains mismatched types: {:?} and {:?}", first_type, t));
                    }
                }
                Ok(Type::Vector(Box::new(first_type)))
            }
            Expr::List(items) => {
                if items.is_empty() {
                    return Ok(Type::List(Box::new(Type::Any)));
                }
                // Check if it's a function call
                let first_type = self.check(&items[0])?;
                if let Type::Function(arg_types, ret_type) = first_type {
                    if arg_types.len() != items.len() - 1 {
                        return Err(format!("Arity mismatch: expected {} args, got {}", arg_types.len(), items.len() - 1));
                    }
                    for (i, arg_expr) in items.iter().skip(1).enumerate() {
                        let t = self.check(arg_expr)?;
                        if arg_types[i] != t && arg_types[i] != Type::Any && t != Type::Any {
                            return Err(format!("Type mismatch at argument {}: expected {:?}, got {:?}", i + 1, arg_types[i], t));
                        }
                    }
                    return Ok(*ret_type);
                } else {
                    // For now, if it's not a function, we treat it as a list of elements
                    let common_type = first_type;
                    for item in items.iter().skip(1) {
                        let t = self.check(item)?;
                        if t != common_type && t != Type::Any && common_type != Type::Any {
                            return Err(format!("List contains mismatched types: {:?} and {:?}", common_type, t));
                        }
                    }
                    Ok(Type::List(Box::new(common_type)))
                }
            }
            Expr::Map(pairs) => {
                if pairs.is_empty() {
                    return Ok(Type::Map(Box::new(Type::Any), Box::new(Type::Any)));
                }
                let (first_k, first_v) = &pairs[0];
                let k_type = self.check(first_k)?;
                let v_type = self.check(first_v)?;

                for (k, v) in pairs.iter().skip(1) {
                    let kt = self.check(k)?;
                    let vt = self.check(v)?;
                    if kt != k_type && kt != Type::Any && k_type != Type::Any {
                        return Err(format!("Map key type mismatch"));
                    }
                    if vt != v_type && vt != Type::Any && v_type != Type::Any {
                        return Err(format!("Map value type mismatch"));
                    }
                }
                Ok(Type::Map(Box::new(k_type), Box::new(v_type)))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_check_literals() {
        let env = TypeEnvironment::new();
        assert_eq!(env.check(&Expr::Number(42.0)), Ok(Type::Number));
        assert_eq!(env.check(&Expr::Bool(true)), Ok(Type::Bool));
        assert_eq!(env.check(&Expr::String("foo".to_string())), Ok(Type::String));
        assert_eq!(env.check(&Expr::Keyword("bar".to_string())), Ok(Type::Keyword));
        assert_eq!(env.check(&Expr::Nil), Ok(Type::Nil));
    }

    #[test]
    fn test_check_vector() {
        let env = TypeEnvironment::new();
        let vec_expr = Expr::Vector(vec![Expr::Number(1.0), Expr::Number(2.0)]);
        assert_eq!(env.check(&vec_expr), Ok(Type::Vector(Box::new(Type::Number))));

        let bad_vec = Expr::Vector(vec![Expr::Number(1.0), Expr::Bool(false)]);
        assert!(env.check(&bad_vec).is_err());
    }

    #[test]
    fn test_check_function_call() {
        let mut env = TypeEnvironment::new();
        env.insert(
            "+".to_string(),
            Type::Function(vec![Type::Number, Type::Number], Box::new(Type::Number)),
        );

        let call_expr = Expr::List(vec![
            Expr::Ident("+".to_string()),
            Expr::Number(1.0),
            Expr::Number(2.0),
        ]);
        assert_eq!(env.check(&call_expr), Ok(Type::Number));

        let bad_call = Expr::List(vec![
            Expr::Ident("+".to_string()),
            Expr::Number(1.0),
            Expr::Bool(true),
        ]);
        assert!(env.check(&bad_call).is_err());
    }

    #[test]
    fn test_quantum_types() {
        let mut env = TypeEnvironment::new();
        env.insert(
            "h".to_string(),
            Type::Function(vec![Type::Qubit], Box::new(Type::Quantum(Box::new(Type::Nil)))),
        );
        env.insert("q0".to_string(), Type::Qubit);

        let call_expr = Expr::List(vec![
            Expr::Ident("h".to_string()),
            Expr::Ident("q0".to_string()),
        ]);

        assert_eq!(env.check(&call_expr), Ok(Type::Quantum(Box::new(Type::Nil))));
    }
}
