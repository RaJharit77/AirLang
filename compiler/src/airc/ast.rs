//! AirLang AST — portage Rust de `compiler/ast_nodes.py` et des types du `type_checker.py`.
//!
//! Chaque nœud est `Rc<RefCell<Node>>` : le vérificateur de types ANNOTE les nœuds
//! (`ty`, `kind`, `resolved`…) et le générateur de code C lit ces annotations —
//! il ne devine jamais un type.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

pub type N = Rc<RefCell<Node>>;

// ── Types AirLang ────────────────────────────────────────────────────────────

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct AirType {
    pub name: String,
    pub params: Vec<AirType>,
    pub optional: bool,
}

impl AirType {
    pub fn new(name: &str, params: Vec<AirType>, optional: bool) -> AirType {
        AirType { name: name.to_string(), params, optional }
    }
    pub fn non_optional(&self) -> AirType {
        AirType { name: self.name.clone(), params: self.params.clone(), optional: false }
    }
    pub fn with(&self, name: &str, params: Vec<AirType>, optional: bool) -> AirType {
        AirType::new(name, params, optional)
    }
    pub fn is(&self, name: &str) -> bool {
        self.name == name
    }
}

impl std::fmt::Display for AirType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut s = self.name.clone();
        if !self.params.is_empty() {
            s += "[";
            s += &self
                .params
                .iter()
                .map(|p| p.to_string())
                .collect::<Vec<_>>()
                .join(", ");
            s += "]";
        }
        if self.optional {
            s += "?";
        }
        write!(f, "{s}")
    }
}

pub fn t_int() -> AirType {
    AirType::new("Int", vec![], false)
}
pub fn t_float() -> AirType {
    AirType::new("Float", vec![], false)
}
pub fn t_bool() -> AirType {
    AirType::new("Bool", vec![], false)
}
pub fn t_string() -> AirType {
    AirType::new("String", vec![], false)
}
pub fn t_null() -> AirType {
    AirType::new("Null", vec![], false)
}
pub fn t_void() -> AirType {
    AirType::new("Void", vec![], false)
}
pub fn t_any() -> AirType {
    AirType::new("Any", vec![], false)
}
pub fn t_error() -> AirType {
    AirType::new("Error", vec![], false)
}
pub fn t_result(inner: AirType) -> AirType {
    AirType::new("Result", vec![inner], false)
}
pub fn t_list(elem: AirType) -> AirType {
    AirType::new("List", vec![elem], false)
}
pub fn t_fun(params: Vec<AirType>) -> AirType {
    AirType::new("Fun", params, false)
}

pub fn is_primitive_type_name(name: &str) -> bool {
    matches!(
        name,
        "Int" | "Float"
            | "Bool"
            | "String"
            | "Char"
            | "Null"
            | "Void"
            | "Any"
            | "List"
            | "Map"
            | "Result"
            | "Fun"
            | "Error"
    )
}

pub fn is_numeric(t: &AirType) -> bool {
    (t.is("Int") || t.is("Float")) && !t.optional
}

// ── Nœud de base ─────────────────────────────────────────────────────────────

/// Genre d'identifiant annoté par le vérificateur.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SymKind {
    Local,
    Global,
    Field,
    Function,
}

impl SymKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            SymKind::Local => "local",
            SymKind::Global => "global",
            SymKind::Field => "field",
            SymKind::Function => "function",
        }
    }
}

/// Partie d'une chaîne interpolée après parsing : texte ou expression déjà parsée.
#[derive(Clone, Debug)]
pub enum IPart {
    Text(String),
    Expr(N),
}

/// Un paramètre de fonction (`name: Type = default`). N'est pas un nœud autonome :
/// il vit dans une `FunDecl` ou une `Lambda`.
#[derive(Clone, Debug)]
pub struct Param {
    pub name: String,
    pub type_ann: Option<N>, // TypeAnnotation
    pub default: Option<N>,
    pub line: i32,
    pub column: i32,
    /// Type résolu par le vérificateur.
    pub ty: Option<AirType>,
}

impl Param {
    pub fn new(name: String, type_ann: Option<N>, default: Option<N>, line: i32, column: i32) -> Param {
        Param { name, type_ann, default, line, column, ty: None }
    }
}

/// Champ d'un blueprint (`name: Type = default`).
#[derive(Clone, Debug)]
pub struct Field {
    pub name: String,
    pub type_ann: Option<N>,
    pub default: Option<N>,
    pub line: i32,
    pub column: i32,
    pub ty: Option<AirType>,
}

#[derive(Clone, Debug)]
pub enum NodeData {
    // Littéraux
    IntLiteral(i64),
    FloatLiteral(f64),
    StringLiteral(String),
    BoolLiteral(bool),
    NullLiteral,
    InterpolatedString(Vec<IPart>),
    ListLiteral(Vec<N>),
    MapLiteral(Vec<(N, N)>),
    RangeLiteral(N, N),

    // Identifiants et accès
    Identifier(String),
    MemberAccess { obj: N, member: String },
    IndexAccess { obj: N, index: N },

    // Expressions
    BinaryOp { left: N, op: String, right: N },
    UnaryOp { op: String, operand: N },
    Call { callee: N, args: Vec<N>, kwargs: Vec<(String, N)> },
    MethodCall { obj: N, method: String, args: Vec<N>, kwargs: Vec<(String, N)> },
    NewInstance { blueprint: String, kwargs: Vec<(String, N)> },
    Lambda { params: Vec<Param>, body: N },
    IfExpression { condition: N, then_value: N, else_value: N },
    ErrorPropagate(N),

    // Types
    TypeAnnotation { name: String, params: Vec<N>, optional: bool },

    // Déclarations
    VarDecl { name: String, type_ann: Option<N>, value: Option<N>, is_const: bool },
    FunDecl(FunDeclData),
    BlueprintDecl(BlueprintData),
    TraitDecl(TraitData),
    ImportDecl { path: String, alias: Option<String> },
    ExportDecl(N),

    // Instructions
    Assign { target: N, op: String, value: N },
    Return { value: Option<N> },
    Break,
    Continue,
    IfStmt { condition: N, then_body: Vec<N>, elif_clauses: Vec<(N, Vec<N>)>, else_body: Vec<N> },
    UnlessStmt { condition: N, body: Vec<N> },
    WhileStmt { condition: N, body: Vec<N> },
    ForStmt { var: String, index_var: Option<String>, iterable: N, body: Vec<N> },
    MatchStmt { subject: N, cases: Vec<(N, Vec<N>)> },
    MatchExpr { subject: N, cases: Vec<(N, N)> },
    ResultPattern { kind: String, var: String },
    TryCatch { try_body: Vec<N>, error_var: String, error_type: Option<N>, catch_body: Vec<N> },
    ExprStmt(N),
}

#[derive(Clone, Debug)]
pub struct FunDeclData {
    pub name: String,
    pub params: Vec<Param>,
    pub return_type: Option<N>,
    pub body: Vec<N>,
    pub is_export: bool,
    pub decorators: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct BlueprintData {
    pub name: String,
    pub extends: Option<String>,
    pub implements: Vec<String>,
    pub fields: Vec<Field>,
    pub methods: Vec<N>,
    pub is_export: bool,
}

#[derive(Clone, Debug)]
pub struct TraitData {
    pub name: String,
    pub methods: Vec<N>,
    pub is_export: bool,
}

#[derive(Debug)]
pub struct Node {
    pub line: i32,
    pub column: i32,
    pub data: NodeData,
    // ── Annotations posées par le vérificateur, lues par le codegen ──
    /// Type calculé de l'expression.
    pub ty: Option<AirType>,
    pub kind: Option<SymKind>,
    /// Variable optionnelle promue non-null : type d'origine (avec `?`).
    pub narrow_from: Option<AirType>,
    /// Type `Fun[...]` attendu par le contexte (lambdas, littéraux).
    pub expected: Option<AirType>,
    /// Arguments ordonnés d'un appel (valeurs par défaut incluses).
    pub resolved: Vec<N>,
    pub param_types: Vec<AirType>,
    /// Nom de la fonction intégrée (`print`, `len`, `Ok`, `Err`…).
    pub builtin: Option<String>,
    /// Méthode du blueprint courant appelée sans `self` explicite.
    pub self_method: Option<String>,
    /// Propriétaire d'un appel de méthode (blueprint, trait, "String", "List"…).
    pub owner: Option<String>,
    /// Un `x = v` au premier niveau déclare une globale.
    pub declares: bool,
    pub target_type: Option<AirType>,
    pub var_type: Option<AirType>,
    /// Appel d'une valeur de type `Fun[...]`.
    pub is_fun_call: bool,
    /// `expr?` : type de retour de la fonction englobante.
    pub fun_ret: Option<AirType>,
    /// Type de retour résolu d'une FunDecl.
    pub ret_ty: Option<AirType>,
    pub info: Option<Rc<RefCell<FunInfo>>>,
    /// Variables capturées par une lambda (nom, type).
    pub captures: Vec<(String, AirType)>,
    pub uses_self: bool,
}

impl Node {
    pub fn new(data: NodeData, line: i32, column: i32) -> N {
        Rc::new(RefCell::new(Node {
            line,
            column,
            data,
            ty: None,
            kind: None,
            narrow_from: None,
            expected: None,
            resolved: Vec::new(),
            param_types: Vec::new(),
            builtin: None,
            self_method: None,
            owner: None,
            declares: false,
            target_type: None,
            var_type: None,
            is_fun_call: false,
            fun_ret: None,
            ret_ty: None,
            info: None,
            captures: Vec::new(),
            uses_self: false,
        }))
    }
}

/// Déclaration `export <decl>` → déclaration intérieure.
pub fn unwrap_export(node: &N) -> N {
    if let NodeData::ExportDecl(inner) = &node.borrow().data {
        inner.clone()
    } else {
        node.clone()
    }
}

pub fn name_of(node: &N) -> String {
    match &node.borrow().data {
        NodeData::FunDecl(f) => f.name.clone(),
        NodeData::BlueprintDecl(b) => b.name.clone(),
        NodeData::TraitDecl(t) => t.name.clone(),
        NodeData::VarDecl { name, .. } => name.clone(),
        _ => String::new(),
    }
}

/// Sucre : `node.name_of()` au lieu de `name_of(&node)`.
pub trait NameOfExt {
    fn name_of(&self) -> String;
}

impl NameOfExt for N {
    fn name_of(&self) -> String {
        name_of(self)
    }
}

// ── Tables du vérificateur ───────────────────────────────────────────────────

#[derive(Debug)]
pub struct FunInfo {
    pub params: Vec<(String, AirType)>,
    /// None = à inférer à partir des `return`.
    pub return_type: Option<AirType>,
    pub decl: Option<N>,
    pub owner: Option<String>,
    pub defaults: HashMap<String, N>,
    pub checked: bool,
    pub in_progress: bool,
}

impl FunInfo {
    pub fn new(params: Vec<(String, AirType)>, return_type: Option<AirType>, decl: Option<N>, owner: Option<String>) -> Rc<RefCell<FunInfo>> {
        Rc::new(RefCell::new(FunInfo {
            params,
            return_type,
            decl,
            owner,
            defaults: HashMap::new(),
            checked: false,
            in_progress: false,
        }))
    }
}

#[derive(Default)]
pub struct BlueprintInfo {
    pub name: String,
    pub fields: HashMap<String, AirType>,
    /// Ordre de déclaration (HashMap ne garde pas l'ordre).
    pub field_order: Vec<String>,
    pub methods: HashMap<String, Rc<RefCell<FunInfo>>>,
    pub extends: Option<String>,
    pub implements: Vec<String>,
    pub defaults: HashMap<String, N>,
}

#[derive(Default)]
pub struct TraitInfo {
    pub name: String,
    pub methods: HashMap<String, Rc<RefCell<FunInfo>>>,
}

pub enum TypeDefInfo {
    Blueprint(BlueprintInfo),
    Trait(TraitInfo),
}

impl TypeDefInfo {
    pub fn blueprint(&self) -> Option<&BlueprintInfo> {
        match self {
            TypeDefInfo::Blueprint(b) => Some(b),
            _ => None,
        }
    }
    pub fn trait_(&self) -> Option<&TraitInfo> {
        match self {
            TypeDefInfo::Trait(t) => Some(t),
            _ => None,
        }
    }
    pub fn trait_mut(&mut self) -> Option<&mut TraitInfo> {
        match self {
            TypeDefInfo::Trait(t) => Some(t),
            _ => None,
        }
    }
}

// ── Programme ────────────────────────────────────────────────────────────────

pub struct Program {
    pub statements: Vec<N>,
    pub line: i32,
    pub column: i32,
}

// ── Parcours générique ───────────────────────────────────────────────────────

/// Tous les enfants nœuds d'un nœud (y compris les champs des Param/Field imbriqués).
pub fn children(node: &Node) -> Vec<N> {
    let mut out: Vec<N> = Vec::new();
    let mut push = |n: &Option<N>, out: &mut Vec<N>| {
        if let Some(n) = n {
            out.push(n.clone());
        }
    };
    match &node.data {
        NodeData::InterpolatedString(parts) => {
            for p in parts {
                if let IPart::Expr(e) = p {
                    out.push(e.clone());
                }
            }
        }
        NodeData::ListLiteral(es) => out.extend(es.iter().cloned()),
        NodeData::MapLiteral(pairs) => {
            for (k, v) in pairs {
                out.push(k.clone());
                out.push(v.clone());
            }
        }
        NodeData::RangeLiteral(a, b) => {
            out.push(a.clone());
            out.push(b.clone());
        }
        NodeData::MemberAccess { obj, .. } => out.push(obj.clone()),
        NodeData::IndexAccess { obj, index } => {
            out.push(obj.clone());
            out.push(index.clone());
        }
        NodeData::BinaryOp { left, right, .. } => {
            out.push(left.clone());
            out.push(right.clone());
        }
        NodeData::UnaryOp { operand, .. } => out.push(operand.clone()),
        NodeData::Call { callee, args, kwargs } => {
            out.push(callee.clone());
            out.extend(args.iter().cloned());
            for (_, v) in kwargs {
                out.push(v.clone());
            }
        }
        NodeData::MethodCall { obj, args, kwargs, .. } => {
            out.push(obj.clone());
            out.extend(args.iter().cloned());
            for (_, v) in kwargs {
                out.push(v.clone());
            }
        }
        NodeData::NewInstance { kwargs, .. } => {
            for (_, v) in kwargs {
                out.push(v.clone());
            }
        }
        NodeData::Lambda { params, body } => {
            for p in params {
                push(&p.type_ann, &mut out);
                push(&p.default, &mut out);
            }
            out.push(body.clone());
        }
        NodeData::IfExpression { condition, then_value, else_value } => {
            out.push(condition.clone());
            out.push(then_value.clone());
            out.push(else_value.clone());
        }
        NodeData::ErrorPropagate(e) => out.push(e.clone()),
        NodeData::TypeAnnotation { params, .. } => out.extend(params.iter().cloned()),
        NodeData::VarDecl { type_ann, value, .. } => {
            push(type_ann, &mut out);
            push(value, &mut out);
        }
        NodeData::FunDecl(f) => {
            for p in &f.params {
                push(&p.type_ann, &mut out);
                push(&p.default, &mut out);
            }
            push(&f.return_type, &mut out);
            out.extend(f.body.iter().cloned());
        }
        NodeData::BlueprintDecl(b) => {
            for f in &b.fields {
                push(&f.type_ann, &mut out);
                push(&f.default, &mut out);
            }
            out.extend(b.methods.iter().cloned());
        }
        NodeData::TraitDecl(t) => out.extend(t.methods.iter().cloned()),
        NodeData::ExportDecl(d) => out.push(d.clone()),
        NodeData::Assign { target, value, .. } => {
            out.push(target.clone());
            out.push(value.clone());
        }
        NodeData::Return { value } => push(value, &mut out),
        NodeData::IfStmt { condition, then_body, elif_clauses, else_body } => {
            out.push(condition.clone());
            out.extend(then_body.iter().cloned());
            for (c, b) in elif_clauses {
                out.push(c.clone());
                out.extend(b.iter().cloned());
            }
            out.extend(else_body.iter().cloned());
        }
        NodeData::UnlessStmt { condition, body } => {
            out.push(condition.clone());
            out.extend(body.iter().cloned());
        }
        NodeData::WhileStmt { condition, body } => {
            out.push(condition.clone());
            out.extend(body.iter().cloned());
        }
        NodeData::ForStmt { iterable, body, .. } => {
            out.push(iterable.clone());
            out.extend(body.iter().cloned());
        }
        NodeData::MatchStmt { subject, cases } => {
            out.push(subject.clone());
            for (p, b) in cases {
                out.push(p.clone());
                out.extend(b.iter().cloned());
            }
        }
        NodeData::MatchExpr { subject, cases } => {
            out.push(subject.clone());
            for (p, v) in cases {
                out.push(p.clone());
                out.push(v.clone());
            }
        }
        NodeData::TryCatch { try_body, error_type, catch_body, .. } => {
            out.extend(try_body.iter().cloned());
            push(error_type, &mut out);
            out.extend(catch_body.iter().cloned());
        }
        NodeData::ExprStmt(e) => out.push(e.clone()),
        NodeData::IntLiteral(_)
        | NodeData::FloatLiteral(_)
        | NodeData::StringLiteral(_)
        | NodeData::BoolLiteral(_)
        | NodeData::NullLiteral
        | NodeData::Identifier(_)
        | NodeData::VarDecl { value: None, type_ann: None, .. }
        | NodeData::ImportDecl { .. }
        | NodeData::Break
        | NodeData::Continue
        | NodeData::ResultPattern { .. } => {}
    }
    out
}

/// Applique `f` à chaque nœud de l'arbre (bas en haut, dans un ordre quelconque
/// déterministe). `f` peut remplacer `node.data` sur place.
pub fn walk(node: &N, f: &mut dyn FnMut(&N)) {
    let kids = children(&node.borrow());
    for k in &kids {
        walk(k, f);
    }
    f(node);
}

/// Noms liés localement (paramètres, variables, boucles, catch, motifs).
pub fn binders_of_params(params: &[Param]) -> Vec<String> {
    params.iter().map(|p| p.name.clone()).collect()
}

pub fn binders(root: &N) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    walk(root, &mut |n| {
        let b = n.borrow();
        match &b.data {
            NodeData::VarDecl { name, .. } => names.push(name.clone()),
            NodeData::Assign { target, .. } => {
                if let NodeData::Identifier(t) = &target.borrow().data {
                    names.push(t.clone());
                }
            }
            NodeData::ForStmt { var, index_var, .. } => {
                names.push(var.clone());
                if let Some(ix) = index_var {
                    names.push(ix.clone());
                }
            }
            NodeData::TryCatch { error_var, .. } => names.push(error_var.clone()),
            NodeData::ResultPattern { var, .. } => names.push(var.clone()),
            _ => {}
        }
    });
    names
}
