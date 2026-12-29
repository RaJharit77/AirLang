//! Compilateur AirLang, écrit en Rust.

/// Extensions de fichiers sources reconnues par la CLI et les outils.
/// La première (`.air`) reste la convention ; les autres sont acceptées partout.
pub const SOURCE_EXTS: [&str; 4] = ["air", "arl", "ar", "a"];

/// True si le nom de fichier porte une extension de source AirLang.
pub fn is_source_file(name: &str) -> bool {
    std::path::Path::new(name)
        .extension()
        .and_then(|e| e.to_str())
        .map_or(false, |e| SOURCE_EXTS.contains(&e))
}

pub mod ast;
pub mod codegen;
pub mod driver;
pub mod errors;
pub mod lexer;
pub mod lint;
pub mod lift;
pub mod modules;
pub mod parser;
pub mod pkg;
pub mod typecheck;
