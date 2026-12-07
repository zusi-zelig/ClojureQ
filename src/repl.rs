use std::io::{self, Write};
use chumsky::Parser;

use crate::lexer::lexer;
use crate::parser::parser;
use crate::macros::MacroEnvironment;
use crate::eval::{evaluate, Env};
use crate::stdlib::init_stdlib;

pub fn start() {
    let mut env = Env::new();
    init_stdlib(&mut env);
    let mac_env = MacroEnvironment::new();

    println!("Welcome to ClojureQ REPL");
    println!("Type '(exit)' to quit.");

    let stdin = io::stdin();
    let mut stdout = io::stdout();

    loop {
        print!("cq> ");
        if stdout.flush().is_err() {
            break;
        }

        let mut input = String::new();
        if stdin.read_line(&mut input).is_err() {
            break;
        }
        
        let input = input.trim();
        if input.is_empty() {
            continue;
        }
        if input == "(exit)" || input == "exit" {
            break;
        }

        let tokens_res = lexer().parse(input).into_result();
        match tokens_res {
            Ok(tokens) => {
                let ast_res = parser().parse(tokens.as_slice()).into_result();
                match ast_res {
                    Ok(ast) => {
                        let expanded = mac_env.expand(&ast).unwrap_or(ast.clone());
                        match evaluate(&expanded, &mut env) {
                            Ok(val) => println!("{:?}", val),
                            Err(e) => println!("Eval error: {}", e),
                        }
                    },
                    Err(e) => {
                        println!("Parse error: {:?}", e);
                    }
                }
            },
            Err(e) => {
                println!("Lexer error: {:?}", e);
            }
        }
    }
}
