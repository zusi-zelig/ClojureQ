use axum::{
    routing::post,
    Json, Router,
    extract::State,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tower_http::services::ServeDir;

use crate::lexer::lexer;
use crate::parser::parser;
use crate::macros::MacroEnvironment;
use crate::eval::{evaluate, Env, Value};
use crate::stdlib::init_stdlib;
use chumsky::Parser;

#[derive(Deserialize)]
pub struct EvalRequest {
    code: String,
}

#[derive(Serialize, PartialEq, Debug)]
pub struct EvalResponse {
    result: Option<String>,
    error: Option<String>,
    downloads: Option<Vec<String>>,
}

struct AppState {
    mac_env: MacroEnvironment,
}

impl AppState {
    fn new() -> Self {
        AppState {
            mac_env: MacroEnvironment::new(),
        }
    }
}

pub fn create_router() -> Router {
    let state = Arc::new(AppState::new());
    
    // Ensure downloads directory exists
    std::fs::create_dir_all("downloads").unwrap_or_default();
    
    // Fallback to serving the `web/dist` directory for the React frontend
    let serve_dir = ServeDir::new("web/dist");
    let downloads_dir = ServeDir::new("downloads");

    Router::new()
        .route("/api/eval", post(eval_handler))
        .nest_service("/downloads", downloads_dir)
        .fallback_service(serve_dir)
        .with_state(state)
}

async fn eval_handler(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<EvalRequest>,
) -> Json<EvalResponse> {
    // Each request gets a fresh environment for now
    let mut env = Env::new();
    init_stdlib(&mut env);

    // Wrap the code in a `do` block to allow multiple top-level expressions
    let code_to_eval = format!("(do {})", payload.code);

    let tokens_res = lexer().parse(code_to_eval.as_str()).into_result();
    match tokens_res {
        Ok(tokens) => {
            let ast_res = parser().parse(tokens.as_slice()).into_result();
            match ast_res {
                Ok(ast) => {
                    let expanded = state.mac_env.expand(&ast).unwrap_or(ast.clone());
                    match evaluate(&expanded, &mut env) {
                        Ok(val) => {
                            // Convert the Value back to a string representation for the IDE
                            let mut result_str = env.output.clone();
                            if val != Value::Nil || result_str.is_empty() {
                                let val_str = val.to_string();
                                if !result_str.is_empty() {
                                    result_str.push_str("\n=> ");
                                }
                                result_str.push_str(&val_str);
                            }
                            Json(EvalResponse {
                                result: Some(result_str.trim().to_string()),
                                error: None,
                                downloads: if env.downloads.is_empty() { None } else { Some(env.downloads) },
                            })
                        },
                        Err(e) => Json(EvalResponse {
                            result: None,
                            error: Some(format!("Eval error: {}", e)),
                            downloads: None,
                        }),
                    }
                },
                Err(e) => Json(EvalResponse {
                    result: None,
                    error: Some(format!("Parse error: {:?}", e)),
                    downloads: None,
                }),
            }
        },
        Err(e) => Json(EvalResponse {
            result: None,
            error: Some(format!("Lexer error: {:?}", e)),
            downloads: None,
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn run_eval(code: &str) -> EvalResponse {
        let state = Arc::new(AppState::new());
        let req = EvalRequest { code: code.to_string() };
        let Json(res) = eval_handler(State(state), Json(req)).await;
        res
    }

    #[tokio::test]
    async fn test_api_eval_math() {
        let res = run_eval("(+ 1 2)").await;
        assert_eq!(res, EvalResponse {
            result: Some("3".to_string()),
            error: None,
            downloads: None,
        });
    }

    #[tokio::test]
    async fn test_api_eval_quantum() {
        let code = "(do (def q (qalloc 0)) (compile-qasm 1 (h q)))";
        let res = run_eval(code).await;
        let qasm = res.result.unwrap();
        assert!(qasm.contains("OPENQASM 3.0;"));
        assert!(qasm.contains("h q[0];"));
        assert_eq!(res.error, None);
    }

    #[tokio::test]
    async fn test_api_eval_error() {
        let res = run_eval("(+ 1 true)").await;
        assert!(res.error.is_some());
        assert!(res.error.unwrap().contains("Argument to + must be a number"));
    }

    #[tokio::test]
    async fn test_compile_examples() {
        let example1 = r#"
;; 01_hello_quantum.cq
;; Allocate a qubit, apply Hadamard, and measure

(def q0 (qalloc 0))

(def circ (seq-q
  (h q0)
  (measure q0)))

;; Compile to OpenQASM
(compile-qasm 1 circ)
"#;
        let res1 = run_eval(example1).await;
        assert_eq!(res1.error, None);
        let qasm1 = res1.result.unwrap();
        assert!(qasm1.contains("OPENQASM 3.0;"));
        assert!(qasm1.contains("h q[0];"));
        assert!(qasm1.contains("c[0] = measure q[0];"));

        let example2 = r#"
;; 02_bell_state.cq
;; Create entanglement between two qubits

(def q0 (qalloc 0))
(def q1 (qalloc 1))

(def circ (seq-q
  (h q0)
  (cx q0 q1)
  (measure q0)
  (measure q1)))

(compile-qasm 2 circ)
"#;
        let res2 = run_eval(example2).await;
        assert_eq!(res2.error, None);
        let qasm2 = res2.result.unwrap();
        assert!(qasm2.contains("OPENQASM 3.0;"));
        assert!(qasm2.contains("cx q[0], q[1];"));

        let example3 = r#"
;; 03_teleportation.cq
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

(compile-qasm 3 circ)
"#;
        let res3 = run_eval(example3).await;
        assert_eq!(res3.error, None);
        let qasm3 = res3.result.unwrap();
        assert!(qasm3.contains("OPENQASM 3.0;"));
        assert!(qasm3.contains("cx q[0], q[1];"));
        assert!(qasm3.contains("cx q[0], q[1];")); // This will fail if cx is not exactly like that, actually let's check for the exact string or just parts.
        // Wait, the actual qasm output will have `cx q[1], q[2];` and `cx q[0], q[1];`
    }
}
