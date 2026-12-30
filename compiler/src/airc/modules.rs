//! Résolution des modules — portage Rust de `compiler/modules.py`.
//!
//! Bibliothèque standard (`import math`) et fichiers (`import "./utils"`). Le module est parsé
//! et vérifié seul, ses noms sont préfixés (`math.floor` → `math__floor`), ses déclarations
//! sont ajoutées au programme avant celles de l'importateur, et les accès `math.floor(...)`
//! sont réécrits en appels directs.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;

use super::ast::*;
use super::errors::{AirError, NAME};
use super::lexer::Lexer;
use super::parser::Parser;

pub const SUPPORTED: [&str; 8] = ["io", "math", "string", "list", "time", "net", "http", "concurrency"];

pub struct Roots {
    pub stdlib_dir: PathBuf,
}

pub struct Module {
    /// nom → nom préfixé (fonctions, constantes ET types)
    pub table: HashMap<String, String>,
    /// noms visibles depuis l'extérieur
    pub exported: HashSet<String>,
    /// parmi `table`, les blueprints et traits
    pub types: HashSet<String>,
}

struct Loader<'a> {
    roots: Roots,
    cache: HashMap<String, Rc<Module>>,
    decls: Vec<N>,
    stack: Vec<PathBuf>,
    count: usize,
    source: &'a str,
    filename: &'a str,
}

fn local_names(fun_data: &FunDeclData) -> HashSet<String> {
    let mut s: HashSet<String> = binders_of_params(&fun_data.params).into_iter().collect();
    for st in &fun_data.body {
        s.extend(binders(st));
    }
    s
}

fn cycle(chain: &str, line: i32, column: i32, length: usize, filename: &str, source: &str) -> AirError {
    AirError::new(
        NAME,
        format!("import circulaire : {chain}"),
        line,
        column,
        filename,
        Some(source.to_string()),
        Some("extrayez le code commun dans un troisième fichier".to_string()),
        length,
    )
}

impl<'a> Loader<'a> {
    fn stdlib(&mut self, name: &str) -> Result<Rc<Module>, AirError> {
        let key = format!("std:{name}");
        if let Some(m) = self.cache.get(&key) {
            return Ok(m.clone());
        }
        let path = self.roots.stdlib_dir.join(format!("{name}.air"));
        let src = std::fs::read_to_string(&path).map_err(|_| {
            AirError::new(
                NAME,
                format!("module `{name}` introuvable dans la bibliothèque standard"),
                0,
                0,
                self.filename,
                Some(self.source.to_string()),
                None,
                name.len(),
            )
        })?;
        let m = self.load(&path, &key, &format!("{name}__"), true, &src)?;
        self.cache.insert(key, m.clone());
        Ok(m)
    }

    fn file(&mut self, path: &Path) -> Result<Rc<Module>, AirError> {
        let key = path.to_string_lossy().to_string();
        if let Some(m) = self.cache.get(&key) {
            return Ok(m.clone());
        }
        if self.stack.iter().any(|p| p == path) {
            let idx = self.stack.iter().position(|p| p == path).unwrap();
            let mut names: Vec<String> = self.stack[idx..]
                .iter()
                .map(|p| p.file_name().unwrap_or_default().to_string_lossy().to_string())
                .collect();
            names.push(path.file_name().unwrap_or_default().to_string_lossy().to_string());
            let chain = names.join(" -> ");
            return Err(cycle(&chain, 0, 0, 3, self.filename, self.source));
        }
        self.count += 1;
        let base: String = path
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .chars()
            .map(|c| if c.is_alphanumeric() { c } else { '_' })
            .collect();
        let src = std::fs::read_to_string(path).map_err(|e| {
            AirError::new(
                NAME,
                format!("fichier illisible : {path:?} ({e})"),
                0,
                0,
                self.filename,
                Some(self.source.to_string()),
                None,
                3,
            )
        })?;
        let m = self.load(path, &key, &format!("{base}_{}__", self.count), false, &src)?;
        self.cache.insert(key, m.clone());
        Ok(m)
    }

    fn load(
        &mut self,
        path: &Path,
        _key: &str,
        prefix: &str,
        visible_all: bool,
        src: &str,
    ) -> Result<Rc<Module>, AirError> {
        let path_str = path.to_string_lossy().to_string();
        if !visible_all {
            // erreurs de types affichées avec le bon fichier
            let _ = super::driver::check(std::path::Path::new(&path_str), src)?;
        }
        self.stack.push(path.to_path_buf());
        let program = {
            let tokens = Lexer::new(src, &path_str).tokenize()?;
            let mut p = Parser::new(tokens, src, &path_str);
            p.parse()?
        };
        let body = match self.resolve_into(&program, src, &path_str) {
            Ok(b) => b,
            Err(e) => {
                self.stack.pop();
                return Err(e);
            }
        };
        self.stack.pop();

        let mut table: HashMap<String, String> = HashMap::new();
        let mut exported: HashSet<String> = HashSet::new();
        let mut types: HashSet<String> = HashSet::new();
        let mut decls: Vec<N> = Vec::new();
        for st in body {
            let d = unwrap_export(&st);
            let is_export = matches!(st.borrow().data, NodeData::ExportDecl(_));
            let (name, is_type) = match &d.borrow().data {
                NodeData::FunDecl(_) => (d.name_of(), false),
                NodeData::VarDecl { name, .. } => (name.clone(), false),
                NodeData::BlueprintDecl(_) => (d.name_of(), true),
                NodeData::TraitDecl(_) => (d.name_of(), true),
                _ => {
                    let (l, c) = (st.borrow().line, st.borrow().column);
                    return Err(AirError::new(
                        NAME,
                        "déclaration non supportée dans un module",
                        l,
                        c,
                        &path_str,
                        Some(src.to_string()),
                        Some("un module ne contient que des fonctions, constantes, blueprints, traits et imports".into()),
                        3,
                    ));
                }
            };
            table.insert(name.clone(), format!("{prefix}{name}"));
            if is_type {
                types.insert(name.clone());
            }
            if is_export {
                exported.insert(name);
            }
            decls.push(st);
        }
        let value_table: HashMap<String, String> = table
            .iter()
            .filter(|(n, _)| !types.contains(*n))
            .map(|(n, m)| (n.clone(), m.clone()))
            .collect();
        let type_table: HashMap<String, String> = types
            .iter()
            .map(|n| (n.clone(), table[n].clone()))
            .collect();

        for st in &decls {
            let d = unwrap_export(st);
            rename_types(&d, &type_table);
            let db = d.borrow();
            match &db.data {
                NodeData::FunDecl(f) => {
                    let shadow = local_names(f);
                    for p in &f.params {
                        if let Some(def) = &p.default {
                            rename_values(def, &value_table, &HashSet::new());
                        }
                    }
                    for st2 in &f.body {
                        rename_values(st2, &value_table, &shadow);
                    }
                }
                NodeData::VarDecl { value: Some(v), .. } => {
                    rename_values(v, &value_table, &HashSet::new());
                }
                NodeData::BlueprintDecl(bp) => {
                    let fields: HashSet<String> = bp.fields.iter().map(|f| f.name.clone()).collect();
                    for fl in &bp.fields {
                        if let Some(def) = &fl.default {
                            rename_values(def, &value_table, &HashSet::new());
                        }
                    }
                    for m in &bp.methods {
                        let mb = m.borrow();
                        if let NodeData::FunDecl(fd) = &mb.data {
                            let shadow: HashSet<String> = local_names(fd)
                                .into_iter()
                                .chain(fields.iter().cloned())
                                .collect();
                            for p in &fd.params {
                                if let Some(def) = &p.default {
                                    rename_values(def, &value_table, &HashSet::new());
                                }
                            }
                            for st2 in &fd.body {
                                rename_values(st2, &value_table, &shadow);
                            }
                        }
                    }
                }
                NodeData::TraitDecl(_) => {}
                _ => {}
            }
        }
        for st in &decls {
            let d = unwrap_export(st);
            let new_name = table[&d.name_of()].clone();
            let mut db = d.borrow_mut();
            match &mut db.data {
                NodeData::FunDecl(f) => f.name = new_name,
                NodeData::VarDecl { name, .. } => *name = new_name,
                NodeData::BlueprintDecl(b) => b.name = new_name,
                NodeData::TraitDecl(t) => t.name = new_name,
                _ => {}
            }
        }
        self.decls.extend(decls);
        let exported = if visible_all { table.keys().cloned().collect() } else { exported };
        Ok(Rc::new(Module { table, exported, types }))
    }

    fn resolve_into(&mut self, program: &Program, source: &str, filename: &str) -> Result<Vec<N>, AirError> {
        let imports: Vec<N> = program
            .statements
            .iter()
            .filter(|s| matches!(s.borrow().data, NodeData::ImportDecl { .. }))
            .cloned()
            .collect();
        let mut body: Vec<N> = program
            .statements
            .iter()
            .filter(|s| !matches!(s.borrow().data, NodeData::ImportDecl { .. }))
            .cloned()
            .collect();
        let mut modules: HashMap<String, Rc<Module>> = HashMap::new();
        let base_dir = if !filename.starts_with('<') {
            std::fs::canonicalize(filename)
                .ok()
                .and_then(|p| p.parent().map(|p| p.to_path_buf()))
                .unwrap_or_else(|| PathBuf::from("."))
        } else {
            std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
        };
        for imp in &imports {
            let (path, alias, line, column) = match &imp.borrow().data {
                NodeData::ImportDecl { path, alias, .. } => (path.clone(), alias.clone(), imp.borrow().line, imp.borrow().column),
                _ => continue,
            };
            let span = path.chars().count() + 9;
            let is_file = path.contains('/')
                || path.starts_with('.')
                || super::SOURCE_EXTS.iter().any(|e| path.ends_with(&format!(".{e}")));
            let module = if !is_file && SUPPORTED.contains(&path.as_str()) {
                self.stdlib(&path)?
            } else if !is_file {
                // paquets installés par `air add` : air_modules/<nom>.air (recherché vers la racine)
                let mut air_dir = base_dir.clone();
                let mut pkg_path: Option<PathBuf> = None;
                loop {
                    let cand = air_dir.join("air_modules").join(format!("{path}.air"));
                    if cand.is_file() {
                        pkg_path = Some(cand);
                        break;
                    }
                    if !air_dir.pop() {
                        break;
                    }
                }
                if let Some(pkg) = pkg_path {
                    self.file(&pkg)?
                } else {
                    return Err(AirError::new(
                        NAME,
                        format!("module `{path}` introuvable"),
                        line,
                        column,
                        filename,
                        Some(source.to_string()),
                        Some(format!(
                            "modules standard : {} ; pour un fichier, écrivez le chemin : import \"./{path}\" ; pour installer un paquet : air add {path}",
                            SUPPORTED.join(", ")
                        )),
                        span,
                    ));
                }
            } else {
                let base = base_dir.join(&path);
                let mut fpath: Option<PathBuf> = None;
                if base.extension().is_some() && base.is_file() {
                    fpath = Some(base);
                } else {
                    for e in super::SOURCE_EXTS {
                        let mut cand = base_dir.join(&path);
                        cand.set_extension(e);
                        if cand.is_file() {
                            fpath = Some(cand);
                            break;
                        }
                    }
                }
                let fpath = normalize_path(&fpath.unwrap_or_else(|| {
                    let mut p = base_dir.join(&path);
                    p.set_extension("air");
                    p
                }));
                if !fpath.is_file() {
                    return Err(AirError::new(
                        NAME,
                        format!("fichier introuvable : {path}"),
                        line,
                        column,
                        filename,
                        Some(source.to_string()),
                        Some(format!("cherché ici : {}", fpath.display())),
                        span,
                    ));
                }
                self.file(&fpath).map_err(|e| {
                    if e.message.starts_with("import circulaire") {
                        cycle(&e.message["import circulaire : ".len()..], line, column, span, filename, source)
                    } else {
                        e
                    }
                })?
            };
            let alias = alias.unwrap_or_else(|| {
                Path::new(&path)
                    .file_stem()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .chars()
                    .map(|c| if c.is_alphanumeric() { c } else { '_' })
                    .collect()
            });
            modules.insert(alias, module);
        }

        if !modules.is_empty() {
            for st in &mut body {
                rewrite_access(st, &modules, filename, source)?;
            }
        }
        Ok(body)
    }
}

fn normalize_path(p: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for comp in p.components() {
        match comp {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                out.pop();
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

fn rewrite_access(n: &N, modules: &HashMap<String, Rc<Module>>, filename: &str, source: &str) -> Result<(), AirError> {
    // Les enfants d'abord, puis ce nœud.
    let kids = children(&n.borrow());
    for k in &kids {
        rewrite_access(k, modules, filename, source)?;
    }
    enum Acc {
        Type(String),
        New(String),
        Call { module: String, method: String },
        Member { module: String, member: String },
    }
    let (line, column, kind) = {
        let b = n.borrow();
        let kind = match &b.data {
            NodeData::TypeAnnotation { name, .. } if name.contains('.') => Acc::Type(name.clone()),
            NodeData::NewInstance { blueprint, .. } if blueprint.contains('.') => Acc::New(blueprint.clone()),
            NodeData::MethodCall { obj, method, .. } => {
                let mod_name = match &obj.borrow().data {
                    NodeData::Identifier(mn) => Some(mn.clone()),
                    _ => None,
                };
                match mod_name {
                    Some(mn) if modules.contains_key(&mn) => Acc::Call { module: mn, method: method.clone() },
                    _ => Acc::Type(String::new()),
                }
            }
            NodeData::MemberAccess { obj, member, .. } => {
                let mod_name = match &obj.borrow().data {
                    NodeData::Identifier(mn) => Some(mn.clone()),
                    _ => None,
                };
                match mod_name {
                    Some(mn) if modules.contains_key(&mn) => Acc::Member { module: mn, member: member.clone() },
                    _ => Acc::Type(String::new()),
                }
            }
            _ => Acc::Type(String::new()),
        };
        (b.line, b.column, kind)
    };
    match kind {
        Acc::Type(name) if !name.is_empty() => {
            let new = type_lookup(modules, &name, filename, source, line, column, name.len())?;
            if let NodeData::TypeAnnotation { name, .. } = &mut n.borrow_mut().data {
                *name = new;
            }
        }
        Acc::New(blueprint) => {
            let new = type_lookup(modules, &blueprint, filename, source, line, column, blueprint.len())?;
            if let NodeData::NewInstance { blueprint, .. } = &mut n.borrow_mut().data {
                *blueprint = new;
            }
        }
        Acc::Call { module: mod_name, method } => {
            let (callee, args, kwargs) = {
                let b = n.borrow();
                match &b.data {
                    NodeData::MethodCall { method: m, args, kwargs, .. } => (
                        lookup(modules, &mod_name, &method, filename, source, line, column,
                               mod_name.chars().count() + method.chars().count() + 1)?,
                        args.clone(),
                        kwargs.clone(),
                    ),
                    _ => unreachable!(),
                }
            };
            n.borrow_mut().data = NodeData::Call { callee, args, kwargs };
        }
        Acc::Member { module: mod_name, member } => {
            let ident = lookup(modules, &mod_name, &member, filename, source, line, column,
                               mod_name.chars().count() + member.chars().count() + 1)?;
            let new_data = ident.borrow().data.clone();
            n.borrow_mut().data = new_data;
        }
        _ => {}
    }
    // BlueprintDecl : extends/implements venant d'un module
    if matches!(n.borrow().data, NodeData::BlueprintDecl(_)) {
        let mut updates: (Option<String>, Vec<String>) = (None, Vec::new());
        {
            let b = n.borrow();
            if let NodeData::BlueprintDecl(bd) = &b.data {
                if let Some(e) = &bd.extends {
                    if e.contains('.') {
                        updates.0 = Some(type_lookup(modules, e, filename, source, line, column, e.len())?);
                    }
                }
                for i in &bd.implements {
                    if i.contains('.') {
                        updates.1.push(type_lookup(modules, i, filename, source, line, column, i.len())?);
                    } else {
                        updates.1.push(i.clone());
                    }
                }
            }
        }
        if updates.0.is_some() || !updates.1.is_empty() {
            if let NodeData::BlueprintDecl(bd) = &mut n.borrow_mut().data {
                if updates.0.is_some() {
                    bd.extends = updates.0;
                }
                if !updates.1.is_empty() {
                    bd.implements = updates.1;
                }
            }
        }
    }
    Ok(())
}

fn lookup(
    modules: &HashMap<String, Rc<Module>>,
    mod_name: &str,
    member: &str,
    filename: &str,
    source: &str,
    line: i32,
    column: i32,
    length: usize,
) -> Result<N, AirError> {
    let module = &modules[mod_name];
    if !module.table.contains_key(member) {
        let mut avail: Vec<&String> = module.exported.iter().collect();
        avail.sort();
        return Err(AirError::new(
            NAME,
            format!("le module `{mod_name}` n'a pas de `{member}`"),
            line,
            column,
            filename,
            Some(source.to_string()),
            Some(format!("disponible : {}", if avail.is_empty() { "(rien d'exporté)".into() } else { avail.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", ") })),
            length,
        ));
    }
    if !module.exported.contains(member) {
        return Err(AirError::new(
            NAME,
            format!("`{member}` n'est pas exporté par `{mod_name}`"),
            line,
            column,
            filename,
            Some(source.to_string()),
            Some(format!("ajoutez `export` devant `{member}` dans le module")),
            length,
        ));
    }
    Ok(Node::new(NodeData::Identifier(module.table[member].clone()), line, column))
}

fn type_lookup(
    modules: &HashMap<String, Rc<Module>>,
    dotted: &str,
    filename: &str,
    source: &str,
    line: i32,
    column: i32,
    length: usize,
) -> Result<String, AirError> {
    let (alias, member) = dotted.split_once('.').unwrap();
    let module = match modules.get(alias) {
        Some(m) => m,
        None => return Ok(dotted.to_string()), // laissé tel quel : le vérificateur signalera
    };
    if !module.types.contains(member) {
        let mut avail: Vec<&String> = module.types.intersection(&module.exported).collect();
        avail.sort();
        return Err(AirError::new(
            NAME,
            format!("le module `{alias}` n'a pas de type `{member}`"),
            line,
            column,
            filename,
            Some(source.to_string()),
            Some(format!("types disponibles : {}", if avail.is_empty() { "(aucun)".into() } else { avail.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", ") })),
            length,
        ));
    }
    if !module.exported.contains(member) {
        return Err(AirError::new(
            NAME,
            format!("`{member}` n'est pas exporté par `{alias}`"),
            line,
            column,
            filename,
            Some(source.to_string()),
            Some(format!("ajoutez `export` devant `{member}` dans le module")),
            length,
        ));
    }
    Ok(module.table[member].clone())
}

fn rename_types(n: &N, type_table: &HashMap<String, String>) {
    walk(n, &mut |node| {
        let mut b = node.borrow_mut();
        match &mut b.data {
            NodeData::TypeAnnotation { name, .. } => {
                if let Some(new) = type_table.get(name) {
                    *name = new.clone();
                }
            }
            NodeData::NewInstance { blueprint, .. } => {
                if let Some(new) = type_table.get(blueprint) {
                    *blueprint = new.clone();
                }
            }
            NodeData::BlueprintDecl(bd) => {
                if let Some(e) = &bd.extends {
                    if let Some(new) = type_table.get(e) {
                        bd.extends = Some(new.clone());
                    }
                }
                bd.implements = bd
                    .implements
                    .iter()
                    .map(|i| type_table.get(i).cloned().unwrap_or_else(|| i.clone()))
                    .collect();
            }
            _ => {}
        }
    });
}

fn rename_values(root: &N, value_table: &HashMap<String, String>, shadow: &HashSet<String>) {
    walk(root, &mut |node| {
        let is_ident = matches!(node.borrow().data, NodeData::Identifier(_));
        if !is_ident {
            return;
        }
        let mut b = node.borrow_mut();
        if let NodeData::Identifier(name) = &b.data {
            if value_table.contains_key(name) && !shadow.contains(name) {
                b.data = NodeData::Identifier(value_table[name].clone());
            }
        }
    });
}

pub fn resolve_imports(
    program: &mut Program,
    source: &str,
    filename: &str,
    stdlib_dir: &Path,
) -> Result<(), AirError> {
    let mut loader = Loader {
        roots: Roots { stdlib_dir: stdlib_dir.to_path_buf() },
        cache: HashMap::new(),
        decls: Vec::new(),
        stack: Vec::new(),
        count: 0,
        source,
        filename,
    };
    if !filename.starts_with('<') {
        if let Ok(rp) = std::fs::canonicalize(filename) {
            loader.stack.push(rp);
        }
    }
    let body = loader.resolve_into(program, source, filename)?;
    let mut statements = loader.decls;
    statements.extend(body);
    program.statements = statements;
    Ok(())
}
