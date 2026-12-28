//! AirLang type checker — portage Rust de `compiler/type_checker.py` (socle : types,
//! portées, hoisting, sous-typage nominal, promotion après test de nullité).

mod infer;
mod stmts;

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use super::ast::*;
use super::errors::*;

// ── Table des symboles ───────────────────────────────────────────────────────

#[derive(Clone)]
pub struct Symbol {
    pub ty: AirType,
    pub kind: SymKind,
    pub const_: bool,
    pub narrow_from: Option<AirType>,
}

pub struct Scope {
    pub parent: Option<Rc<RefCell<Scope>>>,
    pub name: String,
    pub syms: RefCell<HashMap<String, Symbol>>,
    pub funs: RefCell<HashMap<String, Rc<RefCell<FunInfo>>>>,
    pub blueprints: RefCell<HashMap<String, Rc<RefCell<TypeDefInfo>>>>,
    /// La lambda qui possède cette portée (captures).
    pub lambda_node: RefCell<Option<N>>,
}

impl Scope {
    pub fn new_root() -> Rc<RefCell<Scope>> {
        Rc::new(RefCell::new(Scope {
            parent: None,
            name: "<global>".into(),
            syms: RefCell::new(HashMap::new()),
            funs: RefCell::new(HashMap::new()),
            blueprints: RefCell::new(HashMap::new()),
            lambda_node: RefCell::new(None),
        }))
    }

    pub fn child(parent: &Rc<RefCell<Scope>>, name: &str) -> Rc<RefCell<Scope>> {
        Rc::new(RefCell::new(Scope {
            parent: Some(parent.clone()),
            name: name.to_string(),
            syms: RefCell::new(HashMap::new()),
            funs: RefCell::new(HashMap::new()),
            blueprints: RefCell::new(HashMap::new()),
            lambda_node: RefCell::new(None),
        }))
    }

    pub fn define_var(&self, name: &str, ty: AirType, kind: SymKind, const_: bool) {
        self.syms
            .borrow_mut()
            .insert(name.to_string(), Symbol { ty, kind, const_, narrow_from: None });
    }

    pub fn resolve_symbol(scope: &Rc<RefCell<Scope>>, name: &str) -> Option<Symbol> {
        let mut s = Some(scope.clone());
        while let Some(cur) = s {
            if let Some(sym) = cur.borrow().syms.borrow().get(name) {
                return Some(sym.clone());
            }
            s = cur.borrow().parent.clone();
        }
        None
    }

    pub fn all_var_names(scope: &Rc<RefCell<Scope>>) -> Vec<String> {
        let mut names = Vec::new();
        let mut s = Some(scope.clone());
        while let Some(cur) = s {
            names.extend(cur.borrow().syms.borrow().keys().cloned());
            s = cur.borrow().parent.clone();
        }
        names
    }

    pub fn resolve_fun(scope: &Rc<RefCell<Scope>>, name: &str) -> Option<Rc<RefCell<FunInfo>>> {
        let mut s = Some(scope.clone());
        while let Some(cur) = s {
            if let Some(f) = cur.borrow().funs.borrow().get(name) {
                return Some(f.clone());
            }
            s = cur.borrow().parent.clone();
        }
        None
    }

    pub fn all_fun_names(scope: &Rc<RefCell<Scope>>) -> Vec<String> {
        let mut names = Vec::new();
        let mut s = Some(scope.clone());
        while let Some(cur) = s {
            names.extend(cur.borrow().funs.borrow().keys().cloned());
            s = cur.borrow().parent.clone();
        }
        names
    }

    pub fn resolve_typedef(scope: &Rc<RefCell<Scope>>, name: &str) -> Option<Rc<RefCell<TypeDefInfo>>> {
        let mut s = Some(scope.clone());
        while let Some(cur) = s {
            if let Some(b) = cur.borrow().blueprints.borrow().get(name) {
                return Some(b.clone());
            }
            s = cur.borrow().parent.clone();
        }
        None
    }
}

// ── Méthodes intégrées ───────────────────────────────────────────────────────

pub(super) fn string_methods() -> Vec<(&'static str, Vec<AirType>, AirType)> {
    vec![
        ("length", vec![], t_int()),
        ("upper", vec![], t_string()),
        ("lower", vec![], t_string()),
        ("trim", vec![], t_string()),
        ("contains", vec![t_string()], t_bool()),
        ("starts_with", vec![t_string()], t_bool()),
        ("ends_with", vec![t_string()], t_bool()),
        ("replace", vec![t_string(), t_string()], t_string()),
        ("split", vec![t_string()], t_list(t_string())),
        ("slice", vec![t_int(), t_int()], t_string()),
        ("to_int", vec![], AirType::new("Int", vec![], true)),
        ("to_float", vec![], AirType::new("Float", vec![], true)),
    ]
}

pub(super) fn list_methods(elem: &AirType) -> Vec<(&'static str, Vec<AirType>, AirType)> {
    let lst = t_list(elem.clone());
    let mut m = vec![
        ("append", vec![elem.clone()], t_void()),
        ("length", vec![], t_int()),
        ("pop", vec![], elem.clone()),
        ("first", vec![], elem.clone()),
        ("last", vec![], elem.clone()),
        ("contains", vec![elem.clone()], t_bool()),
        ("index_of", vec![elem.clone()], t_int()),
        ("remove_at", vec![t_int()], elem.clone()),
        ("clear", vec![], t_void()),
        ("reverse", vec![], lst.clone()),
        ("sort", vec![], lst.clone()),
    ];
    if elem.is("String") {
        m.push(("join", vec![t_string()], t_string()));
    }
    m
}

pub(super) fn map_methods(key: &AirType, val: &AirType) -> Vec<(&'static str, Vec<AirType>, AirType)> {
    vec![
        ("length", vec![], t_int()),
        ("has", vec![key.clone()], t_bool()),
        ("get_or", vec![key.clone(), val.clone()], val.clone()),
        ("keys", vec![], t_list(key.clone())),
        ("values", vec![], t_list(val.clone())),
        ("delete", vec![key.clone()], t_void()),
        ("clear", vec![], t_void()),
    ]
}

pub(super) const LIST_HOF: [&str; 6] = ["map", "filter", "reduce", "each", "any", "all"];
pub(super) const BUILTINS: [&str; 17] =
    ["echo", "write", "print", "println", "debug", "info", "warn", "len", "str", "int", "float", "Ok", "Err", "fail", "assert", "assert_eq", "exit"];

// ── Contexte de fonction ─────────────────────────────────────────────────────

pub(super) struct FunCtx {
    pub declared: Option<AirType>,
    pub returns: Vec<(AirType, N)>,
    pub name: String,
}

#[derive(Clone, Copy)]
pub(super) struct Kw {
    pub line: i32,
    pub column: i32,
    pub length: usize,
}

pub(super) fn untyped_collection(t: &AirType) -> bool {
    (t.is("List") || t.is("Map")) && (t.params.is_empty() || t.params.iter().any(|p| p.is("Any")))
}

pub(super) fn returns_value_of(stmts: &[N]) -> bool {
    for s in stmts {
        let b = s.borrow();
        match &b.data {
            NodeData::Return { value: Some(_) } => return true,
            NodeData::FunDecl(_) => continue,
            NodeData::IfStmt { then_body, elif_clauses, else_body, .. } => {
                let mut bodies: Vec<&Vec<N>> = vec![then_body];
                bodies.extend(elif_clauses.iter().map(|(_, b)| b));
                bodies.push(else_body);
                if bodies.iter().any(|b| returns_value_of(b)) {
                    return true;
                }
            }
            NodeData::UnlessStmt { body, .. } | NodeData::WhileStmt { body, .. } | NodeData::ForStmt { body, .. } => {
                if returns_value_of(body) {
                    return true;
                }
            }
            NodeData::TryCatch { try_body, catch_body, .. } => {
                if returns_value_of(try_body) || returns_value_of(catch_body) {
                    return true;
                }
            }
            NodeData::MatchStmt { cases, .. } => {
                if cases.iter().any(|(_, b)| returns_value_of(b)) {
                    return true;
                }
            }
            _ => {}
        }
    }
    false
}

// ── TypeChecker ──────────────────────────────────────────────────────────────

pub struct TypeChecker<'a> {
    pub(super) source: &'a str,
    pub(super) filename: &'a str,
    pub errors: Vec<AirError>,
    pub(super) global_scope: Rc<RefCell<Scope>>,
    pub(super) scope: Rc<RefCell<Scope>>,
    pub(super) fun_ctx: Option<FunCtx>,
    pub(super) current_bp: Option<Rc<RefCell<TypeDefInfo>>>,
    pub(super) defaults_in_progress: HashSet<usize>,
    pub(super) infos: HashMap<usize, Rc<RefCell<FunInfo>>>,
    pub(super) loop_depth: u32,
}

impl<'a> TypeChecker<'a> {
    pub fn new(source: &'a str, filename: &'a str) -> TypeChecker<'a> {
        let global = Scope::new_root();
        TypeChecker {
            source,
            filename,
            errors: Vec::new(),
            global_scope: global.clone(),
            scope: global,
            fun_ctx: None,
            current_bp: None,
            defaults_in_progress: HashSet::new(),
            infos: HashMap::new(),
            loop_depth: 0,
        }
    }

    /// Longueur par défaut pour souligner l'erreur (comme `_kw`).
    pub(super) fn kw_of(&self, node: &Node) -> Kw {
        let length = match &node.data {
            NodeData::Identifier(n) => n.chars().count(),
            NodeData::Call { callee, .. } => match &callee.borrow().data {
                NodeData::Identifier(n) => n.chars().count(),
                _ => 1,
            },
            NodeData::BinaryOp { op, .. } => op.chars().count(),
            NodeData::FunDecl(f) => f.name.chars().count(),
            NodeData::VarDecl { name, .. } => name.chars().count(),
            NodeData::BlueprintDecl(b) => b.name.chars().count(),
            _ => 1,
        };
        Kw { line: node.line, column: node.column, length }
    }

    pub(super) fn err_at(&mut self, kw: Kw, message: impl Into<String>, hint: Option<String>) {
        self.errors.push(AirError::new(
            TYPE,
            message,
            kw.line,
            kw.column,
            self.filename,
            Some(self.source.to_string()),
            hint,
            kw.length,
        ));
    }

    pub(super) fn name_err_at(&mut self, kw: Kw, message: impl Into<String>, hint: Option<String>) {
        self.errors.push(AirError::new(
            NAME,
            message,
            kw.line,
            kw.column,
            self.filename,
            Some(self.source.to_string()),
            hint,
            kw.length,
        ));
    }

    pub(super) fn type_err_node(&mut self, node: &N, message: impl Into<String>, hint: Option<String>, length: Option<usize>) {
        let b = node.borrow();
        let mut kw = self.kw_of(&b);
        if let Some(l) = length {
            kw.length = l;
        }
        self.err_at(kw, message, hint);
    }

    // ── Résolution des annotations de type ──────────────────────────────────

    pub(super) fn resolve_type(&mut self, ann: &Option<N>) -> AirType {
        let ann = match ann {
            Some(a) => a.clone(),
            None => return t_any(),
        };
        let (name, params, optional) = {
            let b = ann.borrow();
            match &b.data {
                NodeData::TypeAnnotation { name, params, optional } => (name.clone(), params.clone(), *optional),
                _ => return t_any(),
            }
        };
        if !is_primitive_type_name(&name) && Scope::resolve_typedef(&self.global_scope, &name).is_none() {
            let mut candidates: Vec<String> = vec![
                "Int".into(), "Float".into(), "Bool".into(), "String".into(), "Char".into(),
                "Null".into(), "Void".into(), "Any".into(), "List".into(), "Map".into(),
                "Result".into(), "Fun".into(), "Error".into(),
            ];
            candidates.extend(self.all_blueprint_names());
            let near = did_you_mean(&name, candidates);
            let b = ann.borrow();
            let kw = Kw { line: b.line, column: b.column, length: name.chars().count() };
            let hint = if near.is_empty() {
                format!("déclarez `blueprint {name}` ou utilisez un type existant")
            } else {
                format!(
                    "vouliez-vous dire {} ?",
                    near.iter().map(|n| format!("`{n}`")).collect::<Vec<_>>().join(" ou ")
                )
            };
            self.name_err_at(kw, format!("type inconnu `{name}`"), Some(hint));
            return t_any();
        }
        let params_t: Vec<AirType> = params.iter().map(|p| self.resolve_type(&Some(p.clone()))).collect();
        if name == "List" && params_t.len() != 1 {
            self.type_err_node(&ann, "`List` attend un type d'élément", Some("écrivez par exemple `List[Int]`".into()), Some(4));
            return t_any();
        }
        if name == "Result" {
            if params_t.len() != 1 {
                self.type_err_node(&ann, "`Result` attend un type de valeur", Some("écrivez par exemple `Result[Float]`".into()), Some(6));
                return t_any();
            }
            if params_t[0].is("Void") || params_t[0].is("Any") || params_t[0].is("Null") {
                self.type_err_node(&ann, format!("`Result[{}]` n'est pas supporté", params_t[0]), Some("utilisez un type précis, ex : `Result[Bool]`".into()), Some(6));
                return t_any();
            }
        }
        if name == "Fun" && params_t.is_empty() {
            self.type_err_node(&ann, "`Fun` attend ses types", Some("écrivez par exemple `Fun[Int, Int]` (paramètres puis type de retour)".into()), Some(3));
            return t_any();
        }
        if name == "Map" {
            if params_t.len() != 2 {
                self.type_err_node(&ann, "`Map` attend un type de clé et un type de valeur", Some("écrivez par exemple `Map[String, Int]`".into()), Some(3));
                return t_any();
            }
            if !(params_t[0].is("String") || params_t[0].is("Any")) {
                self.type_err_node(&ann, format!("les clés d'une `Map` doivent être des `String`, pas `{}`", params_t[0]), Some("seules les clés `String` sont supportées pour l'instant".into()), Some(3));
                return t_any();
            }
        }
        AirType::new(&name, params_t, optional)
    }

    pub(super) fn all_blueprint_names(&self) -> Vec<String> {
        self.global_scope.borrow().blueprints.borrow().keys().cloned().collect()
    }

    /// Sous-typage nominal des blueprints : racine → feuille.
    pub(super) fn bp_chain(&self, name: &str) -> Vec<String> {
        let mut chain = Vec::new();
        let mut cur = name.to_string();
        while !cur.is_empty() && !chain.contains(&cur) {
            chain.push(cur.clone());
            let info = Scope::resolve_typedef(&self.global_scope, &cur);
            cur = match info.and_then(|i| i.borrow().blueprint().and_then(|b| b.extends.clone())) {
                Some(e) => e,
                None => String::new(),
            };
        }
        chain
    }

    pub(super) fn assignable(&self, src: &AirType, dst: &AirType) -> bool {
        if src.is("Any") || dst.is("Any") {
            return true;
        }
        if src.is("Null") {
            return dst.optional || dst.is("Null");
        }
        if src.optional && !dst.optional {
            return false;
        }
        if src.is("Int") && dst.is("Float") {
            return true;
        }
        if src.name != dst.name {
            let info = Scope::resolve_typedef(&self.global_scope, &src.name);
            if info.as_ref().map_or(false, |i| i.borrow().blueprint().is_some()) {
                if self.bp_chain(&src.name).iter().any(|b| *b == dst.name) {
                    return true;
                }
                for b in self.bp_chain(&src.name) {
                    if let Some(bi) = Scope::resolve_typedef(&self.global_scope, &b) {
                        if let Some(bp) = bi.borrow().blueprint() {
                            if bp.implements.iter().any(|i| *i == dst.name) {
                                return true;
                            }
                        }
                    }
                }
            }
            return false;
        }
        if src.params.len() != dst.params.len() {
            return src.params.is_empty() || dst.params.is_empty();
        }
        // Types paramétrés invariants : `List[Int]` n'est PAS une `List[Float]`.
        src.params.iter().zip(dst.params.iter()).all(|(a, b)| self.same_type(a, b))
    }

    pub(super) fn same_type(&self, a: &AirType, b: &AirType) -> bool {
        if a.is("Any") || b.is("Any") {
            return true;
        }
        a.name == b.name
            && a.optional == b.optional
            && a.params.len() == b.params.len()
            && a.params.iter().zip(b.params.iter()).all(|(x, y)| self.same_type(x, y))
    }

    /// `x: List[Float] = [1, 2]` : un littéral liste/map prend le type attendu et chaque
    /// élément est vérifié (et converti) vers le type d'élément.
    pub(super) fn retype_literal(&mut self, node: &N, expected: &AirType) -> bool {
        let kind = {
            let b = node.borrow();
            match (&b.data, expected.name.as_str()) {
                (NodeData::ListLiteral(_), "List")
                    if !expected.params.is_empty() && !expected.params[0].is("Any") =>
                {
                    1
                }
                (NodeData::MapLiteral(_), "Map")
                    if expected.params.len() == 2 && !expected.params[1].is("Any") =>
                {
                    2
                }
                _ => return false,
            }
        };
        if kind == 1 {
            let elements = match &node.borrow().data {
                NodeData::ListLiteral(es) => es.clone(),
                _ => return false,
            };
            let et = expected.params[0].clone();
            for e in &elements {
                let ety = if e.borrow().ty.is_none() {
                    self.infer(e, None)
                } else {
                    e.borrow().ty.clone().unwrap()
                };
                self.expect(e, &ety, &et, None);
            }
        } else {
            let pairs = match &node.borrow().data {
                NodeData::MapLiteral(p) => p.clone(),
                _ => return false,
            };
            let (kt, vt) = (expected.params[0].clone(), expected.params[1].clone());
            for (k, v) in &pairs {
                for n in [k, v] {
                    if n.borrow().ty.is_none() {
                        self.infer(n, None);
                    }
                }
                let kty = k.borrow().ty.clone().unwrap_or_else(t_any);
                let vty = v.borrow().ty.clone().unwrap_or_else(t_any);
                self.expect(k, &kty, &kt, None);
                self.expect(v, &vty, &vt, None);
            }
        }
        node.borrow_mut().ty = Some(expected.non_optional());
        true
    }

    pub(super) fn has_any(&self, t: &AirType) -> bool {
        t.is("Any") || t.params.iter().any(|p| self.has_any(p))
    }

    /// Type commun de deux branches (`if`/`match`) ; préfère le plus précis.
    pub(super) fn merge(&self, a: &AirType, b: &AirType) -> Option<AirType> {
        let (ha, hb) = (self.has_any(a), self.has_any(b));
        if ha && !hb && self.assignable(a, b) {
            return Some(b.clone());
        }
        if hb && !ha && self.assignable(b, a) {
            return Some(a.clone());
        }
        if self.assignable(a, b) {
            return Some(b.clone());
        }
        if self.assignable(b, a) {
            return Some(a.clone());
        }
        None
    }

    /// Pousse un `Result[T]` connu dans les `Ok(...)`/`Err(...)` à travers `if` et `match`.
    pub(super) fn adopt(&mut self, node: &N, target: &Option<AirType>) {
        let target = match target {
            Some(t) if t.is("Result") && !t.params.is_empty() && !self.has_any(t) => t.clone(),
            _ => return,
        };
        let (is_ok_err, if_branches, match_values, cur_is_generic) = {
            let b = node.borrow();
            let is_ok_err = matches!(b.data, NodeData::Call { .. })
                && b.builtin.as_deref().map_or(false, |x| x == "Ok" || x == "Err");
            let if_branches = match &b.data {
                NodeData::IfExpression { then_value, else_value, .. } => {
                    Some((then_value.clone(), else_value.clone()))
                }
                _ => None,
            };
            let match_values = match &b.data {
                NodeData::MatchExpr { cases, .. } => Some(cases.iter().map(|(_, v)| v.clone()).collect::<Vec<_>>()),
                _ => None,
            };
            let generic = b.ty.as_ref().map_or(false, |c| self.has_any(c));
            (is_ok_err, if_branches, match_values, generic)
        };
        if is_ok_err {
            if cur_is_generic {
                node.borrow_mut().ty = Some(target);
            }
        } else if let Some((tv, ev)) = if_branches {
            self.adopt(&tv, &Some(target.clone()));
            self.adopt(&ev, &Some(target.clone()));
            if cur_is_generic {
                node.borrow_mut().ty = Some(target);
            }
        } else if let Some(values) = match_values {
            for v in &values {
                self.adopt(v, &Some(target.clone()));
            }
            if cur_is_generic {
                node.borrow_mut().ty = Some(target);
            }
        }
    }

    pub(super) fn expect(&mut self, node: &N, got: &AirType, expected: &AirType, hint: Option<String>) {
        self.adopt(node, &Some(expected.clone()));
        if self.retype_literal(node, expected) {
            return;
        }
        if !self.assignable(got, expected) {
            let kw = {
                let b = node.borrow();
                self.kw_of(&b)
            };
            let hint = hint.or_else(|| {
                if got.optional && !expected.optional && got.name == expected.name {
                    let who = match &node.borrow().data {
                        NodeData::Identifier(n) => format!("`{n}`"),
                        _ => "cette valeur".to_string(),
                    };
                    Some(format!(
                        "{who} peut être null : testez-la d'abord, ex : `if x == null ... end` ou `if x != null ... end`"
                    ))
                } else {
                    None
                }
            });
            self.errors.push(err_type_mismatch(
                &expected.to_string(),
                &got.to_string(),
                kw.line,
                kw.column,
                self.filename,
                self.source,
                hint,
                kw.length,
            ));
        }
    }

    pub(super) fn expect_bool(&mut self, node: &N, what: &str) {
        let t = self.infer(node, None);
        if !(t.is("Bool") || t.is("Any")) {
            self.type_err_node(node, format!("{what} doit être un Bool, mais c'est un `{t}`"), Some("utilisez une comparaison, ex : `x != 0` ou `x > 0`".into()), None);
        }
    }

    // ── Point d'entrée ───────────────────────────────────────────────────────

    pub fn check(&mut self, program: &mut Program) {
        self.hoist(&program.statements);
        // Passe 1 : instructions de premier niveau. Passe 2 : corps des fonctions/blueprints.
        let mut deferred = Vec::new();
        for stmt in &program.statements {
            let d = unwrap_export(stmt);
            if matches!(d.borrow().data, NodeData::FunDecl(_) | NodeData::BlueprintDecl(_)) {
                deferred.push(stmt.clone());
            } else {
                self.check_stmt(stmt);
            }
        }
        for stmt in &deferred {
            self.check_stmt(stmt);
        }
    }

    // ── Hoisting ─────────────────────────────────────────────────────────────

    fn hoist(&mut self, stmts: &[N]) {
        // 1. noms de blueprints/traits
        for node in stmts {
            let d = unwrap_export(node);
            let (name, is_bp) = {
                let b = d.borrow();
                match &b.data {
                    NodeData::BlueprintDecl(bp) => (bp.name.clone(), true),
                    NodeData::TraitDecl(t) => (t.name.clone(), false),
                    _ => continue,
                }
            };
            let info = if is_bp {
                Rc::new(RefCell::new(TypeDefInfo::Blueprint(BlueprintInfo { name: name.clone(), ..Default::default() })))
            } else {
                Rc::new(RefCell::new(TypeDefInfo::Trait(TraitInfo { name: name.clone(), methods: HashMap::new() })))
            };
            self.global_scope
                .borrow()
                .blueprints
                .borrow_mut()
                .insert(name, info);
        }
        // 2. signatures
        for node in stmts {
            let d = unwrap_export(node);
            let tag = match &d.borrow().data {
                NodeData::FunDecl(_) => 0,
                NodeData::BlueprintDecl(_) => 1,
                NodeData::TraitDecl(_) => 2,
                _ => 3,
            };
            match tag {
                0 => self.hoist_fun(&d),
                1 => self.hoist_blueprint(&d),
                2 => self.hoist_trait(&d),
                _ => {}
            }
        }
    }

    pub(super) fn make_info(&mut self, node: &N, owner: Option<String>) -> Rc<RefCell<FunInfo>> {
        let params_data = match &node.borrow().data {
            NodeData::FunDecl(f) => f.params.clone(),
            _ => Vec::new(),
        };
        let mut params = Vec::new();
        for p in &params_data {
            let t = self.resolve_type(&p.type_ann);
            if let NodeData::FunDecl(f) = &mut node.borrow_mut().data {
                if let Some(pp) = f.params.iter_mut().find(|pp| pp.name == p.name) {
                    pp.ty = Some(t.clone());
                }
            }
            params.push((p.name.clone(), t));
        }
        let ret = {
            let b = node.borrow();
            match &b.data {
                NodeData::FunDecl(f) => match &f.return_type {
                    Some(rt) => Some(self.resolve_type(&Some(rt.clone()))),
                    None => {
                        if returns_value_of(&f.body) {
                            None
                        } else {
                            Some(t_void())
                        }
                    }
                },
                _ => Some(t_void()),
            }
        };
        let rc = FunInfo::new(params, ret, Some(node.clone()), owner);
        {
            let mut info = rc.borrow_mut();
            if let NodeData::FunDecl(f) = &node.borrow().data {
                for p in &f.params {
                    if let Some(d) = &p.default {
                        info.defaults.insert(p.name.clone(), d.clone());
                    }
                }
            }
        }
        self.infos.insert(Rc::as_ptr(node) as *const u8 as usize, rc.clone());
        rc
    }

    fn hoist_fun(&mut self, node: &N) {
        let name = match &node.borrow().data {
            NodeData::FunDecl(f) => f.name.clone(),
            _ => return,
        };
        let already = self.global_scope.borrow().funs.borrow().contains_key(&name);
        if already {
            self.type_err_node(node, format!("la fonction `{name}` est déjà définie"), Some("renommez l'une des deux fonctions".into()), None);
        }
        let info = self.make_info(node, None);
        self.global_scope.borrow().funs.borrow_mut().insert(name, info);
    }

    fn hoist_blueprint(&mut self, node: &N) {
        let (name, extends, implements, fields, methods) = {
            let b = node.borrow();
            match &b.data {
                NodeData::BlueprintDecl(bp) => (bp.name.clone(), bp.extends.clone(), bp.implements.clone(), bp.fields.clone(), bp.methods.clone()),
                _ => return,
            }
        };
        let info_rc = match Scope::resolve_typedef(&self.global_scope, &name) {
            Some(i) => i,
            None => return,
        };
        if let Some(e) = &extends {
            if Scope::resolve_typedef(&self.global_scope, e).is_none() {
                let kw = self.kw_of(&node.borrow());
                let err = err_undefined_blueprint(e, kw.line, kw.column, self.filename, self.source, kw.length);
                self.errors.push(err);
            }
        }
        {
            let mut info = info_rc.borrow_mut();
            if let TypeDefInfo::Blueprint(bp) = &mut *info {
                bp.extends = extends;
                bp.implements = implements;
                for f in &fields {
                    let ty = self.resolve_type(&f.type_ann);
                    if let NodeData::BlueprintDecl(bd) = &mut node.borrow_mut().data {
                        if let Some(ff) = bd.fields.iter_mut().find(|ff| ff.name == f.name) {
                            ff.ty = Some(ty.clone());
                        }
                    }
                    bp.fields.insert(f.name.clone(), ty);
                    if !bp.field_order.contains(&f.name) {
                        bp.field_order.push(f.name.clone());
                    }
                    if let Some(d) = &f.default {
                        bp.defaults.insert(f.name.clone(), d.clone());
                    }
                }
                for m in &methods {
                    let minfo = self.make_info(m, Some(name.clone()));
                    bp.methods.insert(m.name_of(), minfo);
                }
            }
        }
    }

    fn hoist_trait(&mut self, node: &N) {
        let (name, methods) = {
            let b = node.borrow();
            match &b.data {
                NodeData::TraitDecl(t) => (t.name.clone(), t.methods.clone()),
                _ => return,
            }
        };
        let info_rc = match Scope::resolve_typedef(&self.global_scope, &name) {
            Some(i) => i,
            None => return,
        };
        for m in &methods {
            let minfo = self.make_info(m, Some(name.clone()));
            let rt = minfo.borrow().return_type.clone().unwrap_or_else(t_void);
            if let Some(t) = info_rc.borrow_mut().trait_mut() {
                t.methods.insert(m.name_of(), minfo.clone());
            }
            m.borrow_mut().ret_ty = Some(rt);
        }
    }

    // champs / méthodes avec héritage ────────────────────────────────────────

    pub(super) fn all_fields(&self, bp_name: &str) -> HashMap<String, AirType> {
        let mut out = HashMap::new();
        for name in self.bp_chain(bp_name).into_iter().rev() {
            if let Some(info) = Scope::resolve_typedef(&self.global_scope, &name) {
                if let Some(bp) = info.borrow().blueprint() {
                    for (k, v) in &bp.fields {
                        out.insert(k.clone(), v.clone());
                    }
                }
            }
        }
        out
    }

    pub(super) fn all_defaults(&self, bp_name: &str) -> HashMap<String, N> {
        let mut out = HashMap::new();
        for name in self.bp_chain(bp_name).into_iter().rev() {
            if let Some(info) = Scope::resolve_typedef(&self.global_scope, &name) {
                if let Some(bp) = info.borrow().blueprint() {
                    for (k, v) in &bp.defaults {
                        out.insert(k.clone(), v.clone());
                    }
                }
            }
        }
        out
    }

    pub(super) fn find_method(&self, bp_name: &str, method: &str) -> Option<(String, Rc<RefCell<FunInfo>>)> {
        for name in self.bp_chain(bp_name) {
            if let Some(info) = Scope::resolve_typedef(&self.global_scope, &name) {
                if let Some(bp) = info.borrow().blueprint() {
                    if let Some(m) = bp.methods.get(method) {
                        return Some((name, m.clone()));
                    }
                }
            }
        }
        None
    }

    // ── Promotion après un test de nullité ──────────────────────────────────

    pub(super) fn null_facts(&self, cond: &N) -> (HashSet<String>, HashSet<String>) {
        let b = cond.borrow();
        match &b.data {
            NodeData::BinaryOp { op, left, right } if op == "==" || op == "!=" => {
                let ident = match (&left.borrow().data, &right.borrow().data) {
                    (NodeData::Identifier(n), NodeData::NullLiteral) => Some(n.clone()),
                    (NodeData::NullLiteral, NodeData::Identifier(n)) => Some(n.clone()),
                    _ => None,
                };
                match ident {
                    Some(n) => {
                        if op == "!=" {
                            (HashSet::from([n]), HashSet::new())
                        } else {
                            (HashSet::new(), HashSet::from([n]))
                        }
                    }
                    None => (HashSet::new(), HashSet::new()),
                }
            }
            NodeData::BinaryOp { op, left, right } if op == "and" || op == "or" => {
                let (lt, lf) = self.null_facts(left);
                let (rt, rf) = self.null_facts(right);
                if op == "and" {
                    (
                        lt.union(&rt).cloned().collect(),
                        lf.intersection(&rf).cloned().collect(),
                    )
                } else {
                    (
                        lt.intersection(&rt).cloned().collect(),
                        lf.union(&rf).cloned().collect(),
                    )
                }
            }
            NodeData::UnaryOp { op, operand } if op == "not" => {
                let (t, f) = self.null_facts(operand);
                (f, t)
            }
            _ => (HashSet::new(), HashSet::new()),
        }
    }

    /// Dans la portée courante, `names` (variables optionnelles) deviennent non-null.
    pub(super) fn narrow(&mut self, names: &HashSet<String>) {
        for name in names {
            if let Some(sym) = Scope::resolve_symbol(&self.scope, name) {
                if sym.ty.optional && sym.kind != SymKind::Field {
                    let ns = Symbol {
                        ty: AirType::new(&sym.ty.name, sym.ty.params.clone(), false),
                        kind: sym.kind,
                        const_: sym.const_,
                        narrow_from: Some(sym.narrow_from.clone().unwrap_or_else(|| sym.ty.clone())),
                    };
                    self.scope.borrow().syms.borrow_mut().insert(name.clone(), ns);
                }
            }
        }
    }

    pub(super) fn always_exits(&self, stmts: &[N]) -> bool {
        for st in stmts {
            let b = st.borrow();
            match &b.data {
                NodeData::Return { .. } | NodeData::Break | NodeData::Continue => return true,
                NodeData::ExprStmt(e) => {
                    let eb = e.borrow();
                    if matches!(eb.data, NodeData::Call { .. })
                        && eb.builtin.as_deref().map_or(false, |x| x == "fail" || x == "exit")
                    {
                        return true;
                    }
                }
                NodeData::IfStmt { elif_clauses, else_body, then_body, .. } if !else_body.is_empty() => {
                    let mut branches: Vec<&Vec<N>> = vec![then_body];
                    branches.extend(elif_clauses.iter().map(|(_, b)| b));
                    branches.push(else_body);
                    if branches.iter().all(|b| self.always_exits(b)) {
                        return true;
                    }
                }
                _ => {}
            }
        }
        false
    }

    pub(super) fn check_block(&mut self, stmts: &[N], name: &str, narrow: HashSet<String>) {
        let outer = self.scope.clone();
        self.scope = Scope::child(&outer, name);
        self.narrow(&narrow);
        self.check_stmts(stmts);
        self.scope = outer;
    }

    pub(super) fn infer_narrowed(&mut self, node: &N, names: &HashSet<String>, expected: Option<&AirType>) -> AirType {
        let outer = self.scope.clone();
        self.scope = Scope::child(&outer, "test");
        self.narrow(names);
        let t = self.infer(node, expected);
        self.scope = outer;
        t
    }
}
