use crate::parser::Expr;
use std::collections::HashMap;

// A macro is a function from a list of AST expressions to a new AST expression
pub type MacroFn = fn(&[Expr]) -> Result<Expr, String>;

pub struct MacroEnvironment {
    macros: HashMap<String, MacroFn>,
}

impl MacroEnvironment {
    pub fn new() -> Self {
        let mut env = MacroEnvironment {
            macros: HashMap::new(),
        };

        // Define a simple `when` macro:
        // (when cond expr1 expr2) => (if cond (do expr1 expr2) nil)
        env.macros.insert("when".to_string(), |args| {
            if args.is_empty() {
                return Err("`when` requires at least a condition".to_string());
            }
            let cond = args[0].clone();
            
            let mut do_body = vec![Expr::Ident("do".to_string())];
            do_body.extend(args[1..].iter().cloned());
            
            let do_expr = Expr::List(do_body);
            
            Ok(Expr::List(vec![
                Expr::Ident("if".to_string()),
                cond,
                do_expr,
                Expr::Nil,
            ]))
        });

        env
    }

    pub fn expand(&self, expr: &Expr) -> Result<Expr, String> {
        match expr {
            // Only lists can be macro calls
            Expr::List(items) => {
                if items.is_empty() {
                    return Ok(expr.clone());
                }

                // Check if the first item is an identifier that matches a macro
                if let Expr::Ident(name) = &items[0] {
                    if let Some(macro_fn) = self.macros.get(name) {
                        // Apply the macro to the arguments (un-expanded)
                        let expanded_ast = macro_fn(&items[1..])?;
                        // Recursively expand the result in case the macro returned another macro
                        return self.expand(&expanded_ast);
                    }
                }

                // If it's not a macro, expand its children
                let mut expanded_items = Vec::new();
                for item in items {
                    expanded_items.push(self.expand(item)?);
                }
                Ok(Expr::List(expanded_items))
            }
            Expr::Vector(items) => {
                let mut expanded_items = Vec::new();
                for item in items {
                    expanded_items.push(self.expand(item)?);
                }
                Ok(Expr::Vector(expanded_items))
            }
            Expr::Map(pairs) => {
                let mut expanded_pairs = Vec::new();
                for (k, v) in pairs {
                    expanded_pairs.push((self.expand(k)?, self.expand(v)?));
                }
                Ok(Expr::Map(expanded_pairs))
            }
            // Atoms return themselves
            _ => Ok(expr.clone()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_macro_expand_when() {
        let env = MacroEnvironment::new();
        
        // (when true (h q0) (measure q0))
        let input = Expr::List(vec![
            Expr::Ident("when".to_string()),
            Expr::Bool(true),
            Expr::List(vec![Expr::Ident("h".to_string()), Expr::Ident("q0".to_string())]),
            Expr::List(vec![Expr::Ident("measure".to_string()), Expr::Ident("q0".to_string())]),
        ]);

        let expanded = env.expand(&input).unwrap();

        // Should expand to:
        // (if true (do (h q0) (measure q0)) nil)
        let expected = Expr::List(vec![
            Expr::Ident("if".to_string()),
            Expr::Bool(true),
            Expr::List(vec![
                Expr::Ident("do".to_string()),
                Expr::List(vec![Expr::Ident("h".to_string()), Expr::Ident("q0".to_string())]),
                Expr::List(vec![Expr::Ident("measure".to_string()), Expr::Ident("q0".to_string())]),
            ]),
            Expr::Nil,
        ]);

        assert_eq!(expanded, expected);
    }
}
