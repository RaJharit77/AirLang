//! Erreurs AirLang : hiérarchie unique et rendu lisible (ligne, colonne, extrait, aide).
//!
//! Format produit :
//!
//! ```text
//! Erreur de nom : variable inconnue `username`
//!   --> main.air:8:7
//!    |
//!  8 | print(username)
//!    |       ^^^^^^^^
//!    |
//!    = aide : déclarez la variable avant de l'utiliser
//! ```

/// Une erreur AirLang avec position, extrait de code et aide.
#[derive(Clone, Debug)]
pub struct AirError {
    pub label: &'static str,
    pub message: String,
    pub line: i32,
    pub column: i32,
    pub filename: String,
    pub source: Option<String>,
    pub hint: Option<String>,
    pub length: usize,
}

impl AirError {
    pub fn new(
        label: &'static str,
        message: impl Into<String>,
        line: i32,
        column: i32,
        filename: impl Into<String>,
        source: Option<String>,
        hint: Option<String>,
        length: usize,
    ) -> Self {
        AirError {
            label,
            message: message.into(),
            line,
            column,
            filename: filename.into(),
            source,
            hint,
            length: length.max(1),
        }
    }

    /// Erreur sans position (environnement, compilation C…).
    pub fn simple(message: impl Into<String>) -> Self {
        AirError {
            label: "Erreur",
            message: message.into(),
            line: 0,
            column: 0,
            filename: String::new(),
            source: None,
            hint: None,
            length: 1,
        }
    }

    pub fn format(&self, color: bool) -> String {
        let (r, bold, red, yel, cyan, dim) = if color {
            ("\u{1b}[0m", "\u{1b}[1m", "\u{1b}[91m", "\u{1b}[93m", "\u{1b}[96m", "\u{1b}[2m")
        } else {
            ("", "", "", "", "", "")
        };
        let mut out = vec![format!(
            "{bold}{red}{}{r}{bold} : {}{r}",
            self.label,
            demangle(&self.message)
        )];
        let gutter = if self.line > 0 { self.line.to_string().len() } else { 1 };
        let pad = " ".repeat(gutter);
        if self.line > 0 {
            out.push(format!("{pad}{cyan}-->{r} {}:{}", self.filename, self.line));
        }
        let src_lines: Vec<&str> = self
            .source
            .as_deref()
            .map(|s| s.lines().collect())
            .unwrap_or_default();
        let has_excerpt = self.line > 0 && (self.line as usize) <= src_lines.len();
        if has_excerpt {
            let text = src_lines[(self.line - 1) as usize];
            out.push(format!("{dim}{pad} |{r}"));
            out.push(format!("{dim}{} |{r} {text}", self.line));
            if self.column > 0 {
                let lead: String = text
                    .chars()
                    .take((self.column - 1).max(0) as usize)
                    .map(|c| if c == '\t' { '\t' } else { ' ' })
                    .collect();
                out.push(format!(
                    "{dim}{pad} |{r} {lead}{cyan}{}{r}",
                    "^".repeat(self.length)
                ));
            }
            if self.hint.is_some() {
                out.push(format!("{dim}{pad} |{r}"));
            }
        }
        if let Some(h) = &self.hint {
            out.push(format!("{dim}{pad} ={r} {yel}aide :{r} {}", demangle(h)));
        }
        out.join("\n")
    }
}

impl std::fmt::Display for AirError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.format(false))
    }
}

pub const LEXER: &str = "Erreur lexicale";
pub const PARSE: &str = "Erreur de syntaxe";
pub const TYPE: &str = "Erreur de type";
pub const NAME: &str = "Erreur de nom";
pub const CODEGEN: &str = "Erreur de génération";
pub const GENERIC: &str = "Erreur";

/// Retire les préfixes de module (`geo_1__Point` -> `Point`) dans les messages affichés.
pub fn demangle(text: &str) -> String {
    if text.is_empty() {
        return text.to_string();
    }
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '_' && i + 2 < chars.len() && chars[i + 1] == '_' && chars[i + 2].is_alphabetic()
        {
            // préfixe : course de caractères de mot juste avant, elle-même précédée
            // d'un non-mot (ou du début)
            let mut j = i;
            while j > 0 && (chars[j - 1].is_alphanumeric() || chars[j - 1] == '_') {
                j -= 1;
            }
            if j == 0 || !(chars[j - 1].is_alphanumeric() || chars[j - 1] == '_') {
                let prefix: String = chars[j..i].iter().collect();
                let mangleable = prefix.ends_with('_')
                    && prefix.len() > 1
                    && prefix[..prefix.len() - 1]
                        .chars()
                        .all(|c| c.is_alphanumeric() || c == '_')
                    && prefix[..prefix.len() - 1]
                        .rsplit('_')
                        .next()
                        .map_or(false, |last| !last.is_empty() && last.chars().all(|c| c.is_ascii_digit()));
                let plain = !prefix.is_empty()
                    && prefix.chars().all(|c| c.is_ascii_alphanumeric());
                if mangleable || plain {
                    i += 2; // saute `__`
                    continue;
                }
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

fn similarity(a: &str, b: &str) -> f64 {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    if a.is_empty() && b.is_empty() {
        return 1.0;
    }
    let (m, n) = (a.len(), b.len());
    let mut prev = vec![0u32; n + 1];
    let mut cur = vec![0u32; n + 1];
    for i in 1..=m {
        for j in 1..=n {
            cur[j] = if a[i - 1] == b[j - 1] {
                prev[j - 1] + 1
            } else {
                prev[j].max(cur[j - 1])
            };
        }
        std::mem::swap(&mut prev, &mut cur);
        cur.iter_mut().for_each(|x| *x = 0);
    }
    let l = prev[n] as f64;
    2.0 * l / ((m + n) as f64)
}

/// Noms proches de `name` (distance d'édition), pour « vouliez-vous dire ».
pub fn did_you_mean(name: &str, candidates: Vec<String>) -> Vec<String> {
    let mut scored: Vec<(f64, String)> = candidates
        .into_iter()
        .filter(|c| c != name)
        .map(|c| (similarity(name, &c), c))
        .filter(|(r, _)| *r >= 0.6)
        .collect();
    scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap().then(a.1.cmp(&b.1)));
    scored.truncate(3);
    scored.into_iter().map(|(_, c)| c).collect()
}

// ── Constructeurs de messages ────────────────────────────────────────────────

pub fn err_unexpected_char(ch: char, line: i32, col: i32, filename: &str, source: &str) -> AirError {
    AirError::new(
        LEXER,
        format!("caractère inattendu `{ch}`"),
        line,
        col,
        filename,
        Some(source.to_string()),
        Some(format!(
            "`{ch}` n'est pas valide en AirLang ; supprimez-le ou placez-le dans une chaîne"
        )),
        1,
    )
}

pub fn err_unterminated_string(line: i32, col: i32, filename: &str, source: &str) -> AirError {
    AirError::new(
        LEXER,
        "chaîne de caractères non fermée",
        line,
        col,
        filename,
        Some(source.to_string()),
        Some("ajoutez un guillemet fermant \" à la fin de la chaîne".to_string()),
        1,
    )
}

pub fn err_expected_token(
    expected: &str,
    got: &str,
    line: i32,
    col: i32,
    filename: &str,
    source: &str,
    hint: Option<String>,
) -> AirError {
    AirError::new(
        PARSE,
        format!("`{expected}` attendu, mais `{got}` trouvé"),
        line,
        col,
        filename,
        Some(source.to_string()),
        Some(hint.unwrap_or_else(|| "vérifiez la syntaxe à cet endroit".to_string())),
        got.chars().count().max(1),
    )
}

pub fn err_expected_end(construct: &str, line: i32, col: i32, filename: &str, source: &str) -> AirError {
    AirError::new(
        PARSE,
        format!("mot-clé `end` manquant pour fermer le bloc `{construct}`"),
        line,
        col,
        filename,
        Some(source.to_string()),
        Some(format!("ajoutez `end` après le corps du bloc `{construct}`")),
        1,
    )
}

pub fn err_undefined_var(
    name: &str,
    line: i32,
    col: i32,
    suggestions: &[String],
    filename: &str,
    source: &str,
) -> AirError {
    let hint = if suggestions.is_empty() {
        "déclarez la variable avant de l'utiliser".to_string()
    } else {
        format!(
            "vouliez-vous dire {} ?",
            suggestions
                .iter()
                .map(|s| format!("`{s}`"))
                .collect::<Vec<_>>()
                .join(" ou ")
        )
    };
    AirError::new(
        NAME,
        format!("variable inconnue `{name}`"),
        line,
        col,
        filename,
        Some(source.to_string()),
        Some(hint),
        name.chars().count(),
    )
}

pub fn err_undefined_fun(
    name: &str,
    line: i32,
    col: i32,
    suggestions: &[String],
    filename: &str,
    source: &str,
) -> AirError {
    let hint = if suggestions.is_empty() {
        format!("définissez `fun {name}(...)` avant de l'appeler")
    } else {
        format!(
            "vouliez-vous dire {} ?",
            suggestions
                .iter()
                .map(|s| format!("`{s}`"))
                .collect::<Vec<_>>()
                .join(" ou ")
        )
    };
    AirError::new(
        NAME,
        format!("fonction inconnue `{name}`"),
        line,
        col,
        filename,
        Some(source.to_string()),
        Some(hint),
        name.chars().count(),
    )
}

pub fn err_undefined_blueprint(
    name: &str,
    line: i32,
    col: i32,
    filename: &str,
    source: &str,
    length: usize,
) -> AirError {
    AirError::new(
        NAME,
        format!("blueprint inconnu `{name}`"),
        line,
        col,
        filename,
        Some(source.to_string()),
        Some(format!("déclarez `blueprint {name}` avant de l'utiliser")),
        length,
    )
}

pub fn err_type_mismatch(
    expected: &str,
    got: &str,
    line: i32,
    col: i32,
    filename: &str,
    source: &str,
    hint: Option<String>,
    length: usize,
) -> AirError {
    AirError::new(
        TYPE,
        format!("type incompatible : `{expected}` attendu, `{got}` reçu"),
        line,
        col,
        filename,
        Some(source.to_string()),
        Some(hint.unwrap_or_else(|| {
            format!("fournissez une valeur de type `{expected}` ou corrigez l'annotation")
        })),
        length,
    )
}

pub fn err_wrong_arg_count(
    fun: &str,
    expected: usize,
    got: usize,
    line: i32,
    col: i32,
    filename: &str,
    source: &str,
    length: usize,
) -> AirError {
    AirError::new(
        TYPE,
        format!("`{fun}` attend {expected} argument(s), mais {got} fourni(s)"),
        line,
        col,
        filename,
        Some(source.to_string()),
        Some(format!("vérifiez la signature de `{fun}`")),
        length,
    )
}

pub fn err_null_access(name: &str, line: i32, col: i32, filename: &str, source: &str, length: usize) -> AirError {
    AirError::new(
        TYPE,
        format!("accès potentiel à une valeur nulle : `{name}`"),
        line,
        col,
        filename,
        Some(source.to_string()),
        Some(format!(
            "vérifiez que `{name}` n'est pas null (ex : if {name} != null)"
        )),
        length,
    )
}

pub fn err_missing_return(fun: &str, line: i32, col: i32, filename: &str, source: &str, length: usize) -> AirError {
    AirError::new(
        TYPE,
        format!("la fonction `{fun}` doit retourner une valeur, mais un chemin n'a pas de `return`"),
        line,
        col,
        filename,
        Some(source.to_string()),
        Some(format!("ajoutez `return <valeur>` à la fin de `{fun}`")),
        length,
    )
}

pub fn err_trait_not_implemented(
    blueprint: &str,
    trait_: &str,
    method: &str,
    line: i32,
    col: i32,
    filename: &str,
    source: &str,
    length: usize,
) -> AirError {
    AirError::new(
        TYPE,
        format!("`{blueprint}` implémente `{trait_}` mais la méthode `{method}` est manquante"),
        line,
        col,
        filename,
        Some(source.to_string()),
        Some(format!(
            "ajoutez `fun {method}(...)` dans `blueprint {blueprint}`"
        )),
        length,
    )
}
