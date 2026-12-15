//! Compilateur AirLang v2.0.0, écrit en Rust.

pub mod ast;
pub mod codegen;
pub mod driver;
pub mod errors;
pub mod lexer;
pub mod lift;
pub mod modules;
pub mod parser;
pub mod typecheck;
