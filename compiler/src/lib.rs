//! Bibliothèque du compilateur AirLang.
//!
//! Expose le pipeline complet (`airc` : lexer → parser → modules → vérificateur de types →
//! génération de C + driver), le formateur (`fmt`) et son lexer de ligne (`lexer`).
//! La CLI `air` (`main.rs`) est une mince couche par-dessus cette bibliothèque, et les tests
//! d'intégration (`tests/`) l'utilisent directement : aucun passage par Python.

pub mod airc;
pub mod fmt;
pub mod lexer;
