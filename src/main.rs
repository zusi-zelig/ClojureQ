pub mod lexer;
pub mod parser;
pub mod monad;
pub mod compiler;
pub mod emulator;
pub mod typecheck;
pub mod tensor;
pub mod macros;
pub mod eval;
pub mod stdlib;
pub mod repl;
pub mod api;

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().collect();
    
    if args.len() > 1 && args[1] == "web" {
        println!("Starting ClojureQ Web IDE Server on http://0.0.0.0:3000");
        let app = api::create_router();
        let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
        axum::serve(listener, app).await.unwrap();
    } else {
        println!("ClojureQ Compiler & Emulator");
        repl::start();
    }
}
