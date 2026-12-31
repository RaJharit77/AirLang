//! AirLang codegen C — portage Rust de `compiler/codegen_c.py` (socle : structure,
//! blueprints/vtables, traits, instructions).
//!
//! Principe : le générateur ne devine jamais un type. Chaque expression porte son type
//! (`node.ty`), chaque identifiant sa portée (`node.kind`), chaque appel ses arguments
//! ordonnés (`node.resolved`).
//!
//! Représentation : List[T] → AirList*, Map[String, V] → AirMap*, Int → int64_t,
//! Float → double, Bool → bool, String → AirStr, blueprint Nom → bp_Nom*.

mod expr;

use std::collections::{HashMap, HashSet};

use super::ast::*;
use super::errors::{AirError, CODEGEN};

pub fn c_string_literal(value: &str) -> String {
    let mut out = String::from("\"");
    for b in value.as_bytes() {
        match b {
            b'\\' => out.push_str("\\\\"),
            b'"' => out.push_str("\\\""),
            b'\n' => out.push_str("\\n"),
            b'\t' => out.push_str("\\t"),
            b'\r' => out.push_str("\\r"),
            b'?' => out.push_str("\\?"), // évite les trigraphes
            32..=126 => out.push(*b as char),
            _ => out.push_str(&format!("\\{:03o}", b)),
        }
    }
    out.push('"');
    out
}

pub struct CCodegen<'a> {
    pub(super) source: &'a str,
    pub(super) filename: &'a str,
    pub(super) output: Vec<String>,
    pub(super) indent: usize,
    pub(super) tmp: u32,
    pub(super) blueprints: HashMap<String, N>,
    pub(super) traits: HashMap<String, N>,
    pub(super) cur_ret: Option<AirType>,
    pub(super) cur_bp: Option<String>,
    /// Fonctions C des lambdas / adaptateurs (émises avant les corps).
    pub(super) lam_lines: Vec<String>,
    pub(super) lam_count: u32,
    pub(super) fn_wrappers: HashSet<String>,
    pub(super) res_types: HashMap<String, String>,
    pub(super) opt_types: HashMap<String, String>,
    pub(super) res_marker: usize,
    /// Nombre de `try` ouverts dans la fonction courante.
    pub(super) try_depth: u32,
    pub(super) loop_try: Vec<u32>,
    /// Variables modifiées dans un `try` (déclarées `volatile`).
    pub(super) volatile: HashSet<String>,
}

pub(super) type GResult<T> = Result<T, AirError>;

fn codegen_error(node: &Node, message: String, hint: Option<String>, filename: &str, source: &str, length: usize) -> AirError {
    AirError::new(CODEGEN, message, node.line, node.column, filename, Some(source.to_string()), hint, length)
}

impl<'a> CCodegen<'a> {
    pub fn new(source: &'a str, filename: &'a str) -> CCodegen<'a> {
        CCodegen {
            source,
            filename,
            output: Vec::new(),
            indent: 0,
            tmp: 0,
            blueprints: HashMap::new(),
            traits: HashMap::new(),
            cur_ret: None,
            cur_bp: None,
            lam_lines: Vec::new(),
            lam_count: 0,
            fn_wrappers: HashSet::new(),
            res_types: HashMap::new(),
            opt_types: HashMap::new(),
            res_marker: 0,
            try_depth: 0,
            loop_try: Vec::new(),
            volatile: HashSet::new(),
        }
    }

    pub(super) fn emit(&mut self, line: impl Into<String>) {
        let line = line.into();
        if line.is_empty() {
            self.output.push(String::new());
        } else {
            self.output.push(format!("{}{}", "    ".repeat(self.indent), line));
        }
    }

    pub(super) fn blank(&mut self) {
        self.output.push(String::new());
    }

    pub(super) fn fresh(&mut self, prefix: &str) -> String {
        self.tmp += 1;
        format!("{prefix}{}", self.tmp)
    }

    pub(super) fn unsupported(&self, node: &Node, what: &str, version: &str) -> AirError {
        codegen_error(
            node,
            format!("{what} n'est pas encore supporté par le compilateur"),
            Some(format!("prévu en {version} ; voir la feuille de route (ROADMAP.md)")),
            self.filename,
            self.source,
            1,
        )
    }

    pub(super) fn ctype(&mut self, t: Option<&AirType>, node: &Node, what: &str) -> GResult<String> {
        let t = match t {
            None => {
                return Err(codegen_error(
                    node,
                    format!("type indéterminé{}", if what.is_empty() { String::new() } else { format!(" pour {what}") }),
                    Some("ajoutez une annotation de type, ex : `x: Int`".into()),
                    self.filename,
                    self.source,
                    1,
                ));
            }
            Some(t) => t.clone(),
        };
        if t.is("Any") {
            return Err(codegen_error(
                node,
                format!("type indéterminé{}", if what.is_empty() { String::new() } else { format!(" pour {what}") }),
                Some("ajoutez une annotation de type, ex : `x: Int`".into()),
                self.filename,
                self.source,
                1,
            ));
        }
        if t.is("Null") {
            return Ok("void*".into());
        }
        let in_bp = self.blueprints.contains_key(&t.name);
        let in_tr = self.traits.contains_key(&t.name);
        if t.optional && !in_bp && !in_tr && !(t.is("List") || t.is("Map")) {
            if !Self::is_value_opt(Some(&t)) {
                return Err(self.unsupported(node, &format!("le type optionnel `{t}`"), "v0.3"));
            }
            let base = t.non_optional();
            let name = format!("AirOpt_{}", sanitize(&base.to_string()));
            if !Self::PREDEFINED_OPT.contains(&name.as_str()) {
                let ct = self.ctype(Some(&base), node, what)?;
                self.opt_types.entry(name.clone()).or_insert(ct);
            }
            return Ok(name);
        }
        let simple = ["Int", "Float", "Bool", "String", "Void"];
        if simple.contains(&t.name.as_str()) {
            return Ok(match t.name.as_str() {
                "Int" => "int64_t".into(),
                "Float" => "double".into(),
                "Bool" => "bool".into(),
                "String" => "AirStr".into(),
                _ => "void".into(),
            });
        }
        if in_bp {
            return Ok(format!("bp_{}*", t.name));
        }
        if in_tr {
            return Ok(format!("tr_{}", t.name));
        }
        if t.is("List") && !t.params.is_empty() {
            self.ctype(Some(&t.params[0]), node, what)?; // valide le type des éléments
            return Ok("AirList*".into());
        }
        if t.is("Map") && t.params.len() == 2 {
            if !t.params[0].is("String") {
                return Err(self.unsupported(
                    node,
                    &format!("une map dont les clés sont de type `{}` (seules les clés `String` existent)", t.params[0]),
                    "v0.5",
                ));
            }
            self.ctype(Some(&t.params[1]), node, what)?;
            return Ok("AirMap*".into());
        }
        if t.is("Result") && !t.params.is_empty() {
            let vt = self.ctype(Some(&t.params[0]), node, what)?;
            let name = format!("AirRes_{}", sanitize(&t.params[0].to_string()));
            self.res_types.entry(name.clone()).or_insert(vt);
            return Ok(name);
        }
        if t.is("Error") {
            return Ok("AirStr".into()); // un Error est son message
        }
        if t.is("Fun") && !t.params.is_empty() {
            for p in &t.params[..t.params.len() - 1] {
                self.ctype(Some(p), node, what)?;
            }
            self.ctype(Some(&t.params[t.params.len() - 1]), node, what)?; // le retour peut être Void
            return Ok("AirFn".into());
        }
        Err(self.unsupported(node, &format!("le type `{t}`"), "v0.3"))
    }

    const PREDEFINED_OPT: [&str; 4] = ["AirOpt_Int", "AirOpt_Float", "AirOpt_Bool", "AirOpt_String"];

    /// Un optionnel dont la valeur n'est pas un pointeur (il porte donc un drapeau `has`).
    pub(super) fn is_value_opt(t: Option<&AirType>) -> bool {
        t.map_or(false, |t| {
            t.optional && matches!(t.name.as_str(), "Int" | "Float" | "Bool" | "String" | "Fun")
        })
    }

    pub(super) fn kind(t: &AirType) -> &'static str {
        match t.name.as_str() {
            "Int" => "AIR_K_INT",
            "Float" => "AIR_K_FLOAT",
            "Bool" => "AIR_K_BOOL",
            "String" => "AIR_K_STRING",
            _ => "AIR_K_OBJ",
        }
    }

    pub(super) fn v(name: &str) -> String {
        format!("v_{name}")
    }

    // ── Ordre d'évaluation : toujours de gauche à droite ─────────────────────

    pub(super) fn impure(node: &Node) -> bool {
        match &node.data {
            NodeData::Call { .. } | NodeData::MethodCall { .. } | NodeData::NewInstance { .. }
            | NodeData::ErrorPropagate(_) => true,
            _ => children(node).iter().any(|c| CCodegen::impure(&c.borrow())),
        }
    }

    /// operands : [(nœud ou None, code, type C)]. Retourne (préfixe, codes).
    pub(super) fn hoist(&mut self, operands: Vec<(Option<N>, String, String)>) -> (String, Vec<String>) {
        let any_impure = operands.len() >= 2
            && operands
                .iter()
                .any(|(n, _, _)| n.as_ref().map_or(false, |n| CCodegen::impure(&n.borrow())));
        if !any_impure {
            return (String::new(), operands.into_iter().map(|(_, c, _)| c).collect());
        }
        let mut decls = Vec::new();
        let mut names = Vec::new();
        for (_, code, ct) in operands {
            let t = self.fresh("_air_a");
            decls.push(format!("{ct} {t} = {code};"));
            names.push(t);
        }
        (format!("{} ", decls.join(" ")), names)
    }

    pub(super) fn wrap(prefix: &str, code: &str) -> String {
        if prefix.is_empty() {
            code.to_string()
        } else {
            format!("({{ {prefix}{code}; }})")
        }
    }

    /// Les arguments résolus d'un appel, déjà convertis vers le type du paramètre.
    pub(super) fn arg_operands(&mut self, node: &Node) -> GResult<Vec<(Option<N>, String, String)>> {
        let mut out = Vec::new();
        for (a, pt) in node.resolved.iter().zip(node.param_types.iter()) {
            let code = self.expr(a)?;
            let coerced = self.coerce_code(&code, a.borrow().ty.as_ref(), Some(pt))?;
            let ct = self.ctype(Some(pt), &a.borrow(), "")?;
            out.push((Some(a.clone()), coerced, ct));
        }
        Ok(out)
    }

    // ── Point d'entrée ────────────────────────────────────────────────────────

    pub fn generate(&mut self, program: &mut Program) -> GResult<String> {
        self.output = Vec::new();
        self.indent = 0;
        self.tmp = 0;
        self.blueprints = HashMap::new();
        self.traits = HashMap::new();

        let (mut funs, mut bps, mut toplevel) = (Vec::new(), Vec::new(), Vec::new());
        for st in std::mem::take(&mut program.statements) {
            let d = unwrap_export(&st);
            let (name, cat) = {
                let b = d.borrow();
                match &b.data {
                    NodeData::FunDecl(_) => (String::new(), 0),
                    NodeData::BlueprintDecl(x) => (x.name.clone(), 1),
                    NodeData::TraitDecl(x) => (x.name.clone(), 2),
                    NodeData::ImportDecl { .. } => (String::new(), 3),
                    _ => (String::new(), 4),
                }
            };
            match cat {
                0 => funs.push(d),
                1 => {
                    self.blueprints.insert(name, d.clone());
                    bps.push(d);
                }
                2 => {
                    self.traits.insert(name, d);
                }
                3 => {}
                _ => toplevel.push(d),
            }
        }

        self.emit("/* Généré par AirLang (airc) — ne pas modifier à la main. */");
        self.emit("#include \"air_runtime.h\"");
        self.blank();

        for bp in &bps {
            let name = bp.borrow().blueprint_data().name.clone();
            self.emit(format!("typedef struct bp_{name} bp_{name};"));
        }
        self.res_marker = self.output.len();
        self.res_types = HashMap::new();
        self.opt_types = HashMap::new();
        for tr in self.traits.clone().values() {
            self.trait_struct(tr)?;
        }
        for bp in &bps {
            self.check_overrides(bp)?;
            self.vt_struct(bp)?;
        }
        for bp in &bps {
            self.struct_def(bp)?;
        }

        // prototypes
        for bp in &bps {
            let sig = self.ctor_sig(bp)?;
            self.emit(format!("{sig};"));
            let methods = bp.borrow().blueprint_data().methods.clone();
            for m in &methods {
                let sig = self.method_sig(bp, m)?;
                self.emit(format!("{sig};"));
            }
        }
        for f in &funs {
            let sig = self.fun_sig(f)?;
            self.emit(format!("{sig};"));
        }
        self.blank();
        for bp in &bps {
            self.vt_instance(bp)?;
        }
        self.blank();
        for bp in &bps {
            self.trait_adapters(bp)?;
        }
        self.blank();

        // globales
        for st in &toplevel {
            let b = st.borrow();
            match &b.data {
                NodeData::VarDecl { name, .. } if b.kind == Some(SymKind::Global) => {
                    let t = b.var_type.clone();
                    let ct = self.ctype(t.as_ref(), &b, &format!("la variable `{name}`"))?;
                    self.emit(format!("static {} {};", ct, Self::v(name)));
                }
                NodeData::Assign { target, .. } if b.declares => {
                    if let NodeData::Identifier(name) = &target.borrow().data {
                        let t = b.target_type.clone();
                        let ct = self.ctype(t.as_ref(), &b, &format!("la variable `{name}`"))?;
                        self.emit(format!("static {} {};", ct, Self::v(name)));
                    }
                }
                _ => {}
            }
        }
        self.blank();

        let head = self.output.len();
        self.lam_lines = Vec::new();
        self.lam_count = 0;
        self.fn_wrappers = HashSet::new();
        for bp in &bps {
            self.ctor(bp)?;
            let methods = bp.borrow().blueprint_data().methods.clone();
            for m in &methods {
                self.method(bp, m)?;
            }
        }
        for f in &funs {
            self.function(f)?;
        }

        self.emit("int main(void) {");
        self.indent += 1;
        self.emit("air_gc_init(__builtin_frame_address(0));");
        let assigned = Self::try_assigned(&toplevel);
        self.volatile = assigned;
        self.try_depth = 0;
        self.loop_try = Vec::new();
        for st in &toplevel {
            self.stmt(st, true)?;
        }
        self.emit("return 0;");
        self.indent -= 1;
        self.emit("}");
        // Les fonctions des lambdas doivent précéder leur utilisation.
        let lam = std::mem::take(&mut self.lam_lines);
        let mut insert = lam;
        if !insert.is_empty() {
            insert.push(String::new());
        }
        for (i, line) in insert.into_iter().enumerate() {
            self.output.insert(head + i, line);
        }
        if !self.res_types.is_empty() || !self.opt_types.is_empty() {
            let mut defs: Vec<String> = self
                .opt_types
                .iter()
                .map(|(name, vt)| format!("typedef struct {{ bool has; {vt} v; }} {name};"))
                .collect();
            defs.extend(
                self.res_types
                    .iter()
                    .map(|(name, vt)| format!("typedef struct {{ bool ok; {vt} value; AirStr error; }} {name};")),
            );
            defs.push(String::new());
            for (i, line) in defs.iter().enumerate() {
                self.output.insert(self.res_marker + i, line.clone());
            }
        }
        Ok(self.output.join("\n") + "\n")
    }

    // ── Blueprints (héritage par table virtuelle) ─────────────────────────────

    pub(super) fn chain(&self, name: &str) -> Vec<String> {
        let mut out = Vec::new();
        let mut cur = name.to_string();
        while !cur.is_empty() && self.blueprints.contains_key(&cur) && !out.contains(&cur) {
            out.push(cur.clone());
            cur = self.blueprints[&cur].borrow().blueprint_data().extends.clone().unwrap_or_default();
        }
        out.into_iter().rev().collect()
    }

    /// Champs aplatis, parent d'abord (même ordre que le type checker).
    pub(super) fn all_fields(&self, name: &str) -> Vec<(String, Option<AirType>)> {
        let mut seen: Vec<(String, Option<AirType>)> = Vec::new();
        for c in self.chain(name) {
            for f in &self.blueprints[&c].borrow().blueprint_data().fields {
                if !seen.iter().any(|(n, _)| *n == f.name) {
                    seen.push((f.name.clone(), f.ty.clone()));
                }
            }
        }
        seen
    }

    /// nom de méthode -> (classe qui l'introduit, FunDecl), dans l'ordre.
    pub(super) fn virtuals(&self, name: &str) -> Vec<(String, String, N)> {
        let mut seen: Vec<(String, String, N)> = Vec::new();
        for c in self.chain(name) {
            for m in &self.blueprints[&c].borrow().blueprint_data().methods {
                let mname = m.name_of();
                if !seen.iter().any(|(n, _, _)| *n == mname) {
                    seen.push((mname, c.clone(), m.clone()));
                }
            }
        }
        seen
    }

    /// Classe la plus proche de `name` (feuille → racine) qui définit `method`.
    pub(super) fn impl_of(&self, name: &str, method: &str) -> Option<(String, N)> {
        for c in self.chain(name).into_iter().rev() {
            for m in &self.blueprints[&c].borrow().blueprint_data().methods {
                if m.name_of() == method {
                    return Some((c, m.clone()));
                }
            }
        }
        None
    }

    fn check_overrides(&mut self, bp: &N) -> GResult<()> {
        let bp_name = bp.borrow().blueprint_data().name.clone();
        let virt = self.virtuals(&bp_name);
        let methods = bp.borrow().blueprint_data().methods.clone();
        for m in &methods {
            let mname = m.name_of();
            let (_, ic, im) = virt.iter().find(|(n, _, _)| *n == mname).unwrap();
            let (ic, im) = (ic.clone(), im.clone());
            if ic == bp_name {
                continue;
            }
            let same = {
                let (mb, imb) = (m.borrow(), im.borrow());
                let (mfd, ifd) = (mb.fun_data(), imb.fun_data());
                mfd.params.len() == ifd.params.len()
                    && self.ctype(mb.ret_ty.as_ref(), &mb, "")? == self.ctype(imb.ret_ty.as_ref(), &imb, "")?
                    && mfd
                        .params
                        .iter()
                        .zip(ifd.params.iter())
                        .all(|(a, b)| {
                            let at = a.ty.clone();
                            let bt = b.ty.clone();
                            // ctype sur les nœuds des paramètres
                            let an = Node::new(NodeData::NullLiteral, a.line, a.column);
                            let bn = Node::new(NodeData::NullLiteral, b.line, b.column);
                            at.zip(bt).map_or(false, |(x, y)| {
                                self.ctype_quiet(&x, &an.borrow()) == self.ctype_quiet(&y, &bn.borrow())
                            })
                        })
            };
            if !same {
                let mb = m.borrow();
                return Err(codegen_error(
                    &mb,
                    format!("la méthode `{mname}` de `{bp_name}` n'a pas la même signature que celle de `{ic}`"),
                    Some("une méthode redéfinie doit garder les mêmes paramètres et le même type de retour".into()),
                    self.filename,
                    self.source,
                    mname.chars().count(),
                ));
            }
        }
        Ok(())
    }

    /// ctype sans effet de bord (utilisé dans les comparaisons de signatures).
    fn ctype_quiet(&mut self, t: &AirType, node: &Node) -> String {
        self.ctype(Some(t), node, "").unwrap_or_else(|_| "<err>".into())
    }

    fn vt_fn_type(&mut self, ic: &str, im: &N) -> GResult<String> {
        let imb = im.borrow();
        let ifd = imb.fun_data();
        let ret = self.ctype(imb.ret_ty.as_ref(), &imb, "")?;
        let params = self.params_str(&ifd.params, Some(format!("bp_{ic}* self")), &imb)?;
        Ok(format!("{ret} (*)({params})"))
    }

    fn vt_struct(&mut self, bp: &N) -> GResult<()> {
        let bp_name = bp.borrow().blueprint_data().name.clone();
        self.emit(format!("typedef struct bp_{bp_name}_vt {{"));
        self.indent += 1;
        let virt = self.virtuals(&bp_name);
        if virt.is_empty() {
            self.emit("char _air_unused;");
        }
        for (name, ic, im) in &virt {
            let imb = im.borrow();
            let ifd = imb.fun_data();
            let ret = self.ctype(imb.ret_ty.as_ref(), &imb, "")?;
            let params = self.params_str(&ifd.params, Some(format!("bp_{ic}* self")), &imb)?;
            self.emit(format!("{ret} (*m_{name})({params});"));
        }
        self.indent -= 1;
        self.emit(format!("}} bp_{bp_name}_vt;"));
        self.blank();
        Ok(())
    }

    // ── Traits comme types de valeur : (objet, table de méthodes) ──────────────

    fn trait_sig(&mut self, _tr: &N, m: &N, name: &str) -> GResult<String> {
        let mb = m.borrow();
        let mfd = mb.fun_data();
        let mut params = vec!["void* self".to_string()];
        for p in &mfd.params {
            let pt = p.ty.clone().ok_or_else(|| {
                codegen_error(&mb, format!("le paramètre `{}` n'a pas de type", p.name), Some(format!("annotez-le, ex : `{}: Int`", p.name)), self.filename, self.source, p.name.chars().count())
            })?;
            let ct = self.ctype(Some(&pt), &mb, &format!("le paramètre `{}`", p.name))?;
            params.push(format!("{ct} p_{}", p.name));
        }
        let ret = self.ctype(mb.ret_ty.as_ref(), &mb, "")?;
        Ok(format!("{ret} {name}({})", params.join(", ")))
    }

    fn trait_struct(&mut self, tr: &N) -> GResult<()> {
        let (tname, methods) = {
            let b = tr.borrow();
            let td = b.trait_data();
            (td.name.clone(), td.methods.clone())
        };
        self.emit(format!("typedef struct tr_{tname} tr_{tname};"));
        self.emit(format!("typedef struct tr_{tname}_vt {{"));
        for m in &methods {
            let mb = m.borrow();
            let mfd = mb.fun_data();
            let ret = self.ctype(mb.ret_ty.as_ref(), &mb, "")?;
            let mut ps = vec!["void*".to_string()];
            for p in &mfd.params {
                let pt = p.ty.clone().ok_or_else(|| {
                    codegen_error(&mb, format!("le paramètre `{}` n'a pas de type", p.name), Some(format!("annotez-le, ex : `{}: Int`", p.name)), self.filename, self.source, p.name.chars().count())
                })?;
                ps.push(self.ctype(Some(&pt), &mb, "")?);
            }
            self.emit(format!("    {ret} (*m_{})({});", m.name_of(), ps.join(", ")));
        }
        if methods.is_empty() {
            self.emit("    int unused;");
        }
        self.emit(format!("}} tr_{tname}_vt;"));
        self.emit(format!("struct tr_{tname} {{ void* self; const tr_{tname}_vt* vt; }};"));
        self.blank();
        Ok(())
    }

    fn implemented_traits(&self, bp_name: &str) -> Vec<String> {
        let mut out = Vec::new();
        for c in self.chain(bp_name) {
            for t in &self.blueprints[&c].borrow().blueprint_data().implements {
                if self.traits.contains_key(t) && !out.contains(t) {
                    out.push(t.clone());
                }
            }
        }
        out
    }

    fn trait_adapters(&mut self, bp: &N) -> GResult<()> {
        let bp_name = bp.borrow().blueprint_data().name.clone();
        let virt = self.virtuals(&bp_name);
        for tname in self.implemented_traits(&bp_name) {
            let tr = self.traits[&tname].clone();
            let methods = tr.borrow().trait_data().methods.clone();
            for m in &methods {
                let mname = m.name_of();
                let (_, ic, _) = virt.iter().find(|(n, _, _)| *n == mname).unwrap();
                let mut args = vec!["o".to_string()];
                let mb = m.borrow();
                let mfd = mb.fun_data();
                for p in &mfd.params {
                    args.push(format!("p_{}", p.name));
                }
                let ret_void = mb.ret_ty.as_ref().map_or(false, |t| t.is("Void"));
                let sig = self.trait_sig(&tr, m, &format!("trw_{tname}_{bp_name}_{mname}"))?;
                self.emit(format!("static {sig} {{"));
                self.emit(format!("    bp_{ic}* o = (bp_{ic}*)self;"));
                self.emit(format!(
                    "    {}o->vt->m_{}({});",
                    if ret_void { "" } else { "return " },
                    mname,
                    args.join(", ")
                ));
                self.emit("}");
            }
            self.emit(format!("static const tr_{tname}_vt trv_{tname}_{bp_name} = {{"));
            for m in &methods {
                self.emit(format!("    .m_{} = trw_{tname}_{bp_name}_{},", m.name_of(), m.name_of()));
            }
            if methods.is_empty() {
                self.emit("    0");
            }
            self.emit("};");
        }
        Ok(())
    }

    fn vt_instance(&mut self, bp: &N) -> GResult<()> {
        let bp_name = bp.borrow().blueprint_data().name.clone();
        let virt = self.virtuals(&bp_name);
        self.emit(format!("static const bp_{bp_name}_vt bp_{bp_name}_vtable = {{"));
        self.indent += 1;
        if virt.is_empty() {
            self.emit("0");
        }
        for (name, ic, im) in &virt {
            let (impl_c, _) = self.impl_of(&bp_name, name).unwrap();
            let fn_type = self.vt_fn_type(ic, im)?;
            self.emit(format!(".m_{name} = ({fn_type})bp_{impl_c}_m_{name},"));
        }
        self.indent -= 1;
        self.emit("};");
        Ok(())
    }

    fn struct_def(&mut self, bp: &N) -> GResult<()> {
        let bp_name = bp.borrow().blueprint_data().name.clone();
        self.emit(format!("struct bp_{bp_name} {{"));
        self.indent += 1;
        self.emit(format!("const bp_{bp_name}_vt* vt;"));
        for (fname, fty) in self.all_fields(&bp_name) {
            let ft = fty.ok_or_else(|| {
                let b = bp.borrow();
                codegen_error(&b, format!("le champ `{fname}` n'a pas de type"), Some(format!("annotez-le, ex : `{fname}: Int`")), self.filename, self.source, fname.chars().count())
            })?;
            let probe = Node::new(NodeData::NullLiteral, 0, 0);
            let pb = probe.borrow();
            let ct = self.ctype(Some(&ft), &pb, &format!("le champ `{fname}`"))?;
            self.emit(format!("{ct} f_{fname};"));
        }
        self.indent -= 1;
        self.emit("};");
        self.blank();
        Ok(())
    }

    fn ctor_sig(&mut self, bp: &N) -> GResult<String> {
        let bp_name = bp.borrow().blueprint_data().name.clone();
        let mut params = Vec::new();
        for (fname, fty) in self.all_fields(&bp_name) {
            let ft = fty.ok_or_else(|| {
                let b = bp.borrow();
                codegen_error(&b, format!("le champ `{fname}` n'a pas de type"), None, self.filename, self.source, fname.chars().count())
            })?;
            let probe = Node::new(NodeData::NullLiteral, 0, 0);
            let pb = probe.borrow();
            let ct = self.ctype(Some(&ft), &pb, "")?;
            params.push(format!("{ct} {}", Self::v(&fname)));
        }
        Ok(format!(
            "bp_{bp_name}* bp_{bp_name}_new({})",
            if params.is_empty() { "void".to_string() } else { params.join(", ") }
        ))
    }

    fn ctor(&mut self, bp: &N) -> GResult<()> {
        let bp_name = bp.borrow().blueprint_data().name.clone();
        let sig = self.ctor_sig(bp)?;
        self.emit(format!("{sig} {{"));
        self.indent += 1;
        self.emit(format!("bp_{bp_name}* self = (bp_{bp_name}*)air_alloc(sizeof(bp_{bp_name}));"));
        self.emit(format!("self->vt = &bp_{bp_name}_vtable;"));
        for (fname, _) in self.all_fields(&bp_name) {
            self.emit(format!("self->f_{fname} = {};", Self::v(&fname)));
        }
        self.emit("return self;");
        self.indent -= 1;
        self.emit("}");
        self.blank();
        Ok(())
    }

    fn params_str(&mut self, params: &[Param], extra: Option<String>, owner: &Node) -> GResult<String> {
        let mut items: Vec<String> = Vec::new();
        if let Some(e) = extra {
            items.push(e);
        }
        for p in params {
            let t = p.ty.clone().ok_or_else(|| {
                codegen_error(
                    owner,
                    format!("le paramètre `{}` n'a pas de type", p.name),
                    Some(format!("annotez-le, ex : `{}: Int`", p.name)),
                    self.filename,
                    self.source,
                    p.name.chars().count(),
                )
            })?;
            if t.is("Any") {
                return Err(codegen_error(
                    owner,
                    format!("le paramètre `{}` n'a pas de type", p.name),
                    Some(format!("annotez-le, ex : `{}: Int`", p.name)),
                    self.filename,
                    self.source,
                    p.name.chars().count(),
                ));
            }
            let probe = Node::new(NodeData::NullLiteral, p.line, p.column);
            let pb = probe.borrow();
            let ct = self.ctype(Some(&t), &pb, "")?;
            items.push(format!("{ct} {}", Self::v(&p.name)));
        }
        Ok(if items.is_empty() { "void".to_string() } else { items.join(", ") })
    }

    fn method_sig(&mut self, bp: &N, m: &N) -> GResult<String> {
        let bp_name = bp.borrow().blueprint_data().name.clone();
        let mb = m.borrow();
        let mfd = mb.fun_data();
        let ret = self.ctype(mb.ret_ty.as_ref(), &mb, "")?;
        let params = self.params_str(&mfd.params, Some(format!("bp_{bp_name}* self")), &mb)?;
        Ok(format!("{ret} bp_{bp_name}_m_{}({params})", mfd.name))
    }

    fn method(&mut self, bp: &N, m: &N) -> GResult<()> {
        let bp_name = bp.borrow().blueprint_data().name.clone();
        let prev = self.cur_bp.clone();
        self.cur_bp = Some(bp_name.clone());
        let sig = self.method_sig(bp, m)?;
        self.emit(format!("{sig} {{"));
        self.body(m)?;
        self.emit("}");
        self.blank();
        self.cur_bp = prev;
        Ok(())
    }

    // ── Fonctions ─────────────────────────────────────────────────────────────

    fn fun_sig(&mut self, f: &N) -> GResult<String> {
        let fb = f.borrow();
        let fd = fb.fun_data();
        let ret = self.ctype(fb.ret_ty.as_ref(), &fb, "")?;
        let params = self.params_str(&fd.params, None, &fb)?;
        Ok(format!("{ret} air_fn_{}({params})", fd.name))
    }

    fn native_symbol(f: &Node) -> Option<String> {
        let fd = f.fun_data();
        fd.decorators
            .iter()
            .find(|d| d.starts_with("native:"))
            .map(|d| d["native:".len()..].to_string())
    }

    fn function(&mut self, f: &N) -> GResult<()> {
        let fb = f.borrow();
        let sym = Self::native_symbol(&fb);
        match sym {
            Some(sym) => {
                // corps natif : délègue à la fonction C du runtime
                let fd = fb.fun_data();
                let ret = self.ctype(fb.ret_ty.as_ref(), &fb, "")?;
                let params = self.params_str(&fd.params, None, &fb)?;
                self.emit(format!("extern {ret} {sym}({params});"));
                self.emit(format!("{ret} air_fn_{}({params}) {{", fd.name));
                let args: Vec<String> = fd.params.iter().map(|p| Self::v(&p.name)).collect();
                let ret_void = fb.ret_ty.as_ref().map_or(false, |t| t.is("Void"));
                self.emit(format!(
                    "    {}{sym}({});",
                    if ret_void { "" } else { "return " },
                    args.join(", ")
                ));
                self.emit("}");
                self.blank();
                Ok(())
            }
            None => {
                let sig = self.fun_sig(f)?;
                self.emit(format!("{sig} {{"));
                self.body(f)?;
                self.emit("}");
                self.blank();
                Ok(())
            }
        }
    }

    fn body(&mut self, f: &N) -> GResult<()> {
        let (body, ret_ty) = {
            let fb = f.borrow();
            (fb.fun_data().body.clone(), fb.ret_ty.clone())
        };
        let prev = self.cur_ret.clone();
        self.cur_ret = ret_ty;
        let saved = (self.try_depth, self.loop_try.clone(), self.volatile.clone());
        self.try_depth = 0;
        self.loop_try = Vec::new();
        self.volatile = Self::try_assigned(&body);
        self.indent += 1;
        for s in &body {
            self.stmt(s, false)?;
        }
        self.indent -= 1;
        (self.try_depth, self.loop_try, self.volatile) = saved;
        self.cur_ret = prev;
        Ok(())
    }

    pub(super) fn block(&mut self, stmts: &[N]) -> GResult<()> {
        self.indent += 1;
        for s in stmts {
            self.stmt(s, false)?;
        }
        self.indent -= 1;
        Ok(())
    }

    // ── Statements ────────────────────────────────────────────────────────────

    pub(super) fn stmt(&mut self, node: &N, _top: bool) -> GResult<()> {
        let data = node.borrow().data.clone();
        match &data {
            NodeData::VarDecl { name, value, is_const, .. } => {
                let t = node.borrow().var_type.clone();
                let nb = node.borrow();
                let ct = self.ctype(t.as_ref(), &nb, &format!("la variable `{name}`"))?;
                let val = match value {
                    Some(v) => {
                        let code = self.expr(v)?;
                        self.coerce_code(&code, v.borrow().ty.as_ref(), t.as_ref())?
                    }
                    None => self.default_value(t.as_ref().unwrap(), &nb)?,
                };
                let is_global = node.borrow().kind == Some(SymKind::Global);
                if is_global {
                    self.emit(format!("{} = {val};", Self::v(name)));
                } else {
                    let cst = if *is_const { "const " } else { "" };
                    self.emit(format!("{cst}{ct} {} = {val};", Self::v(name)));
                }
            }
            NodeData::Assign { .. } => self.assign(node)?,
            NodeData::IfStmt { condition, then_body, elif_clauses, else_body } => {
                let cond = self.expr(condition)?;
                self.emit(format!("if ({cond}) {{"));
                self.block(then_body)?;
                for (c, b) in elif_clauses {
                    let cc = self.expr(c)?;
                    self.emit(format!("}} else if ({cc}) {{"));
                    self.block(b)?;
                }
                if !else_body.is_empty() {
                    self.emit("} else {");
                    self.block(else_body)?;
                }
                self.emit("}");
            }
            NodeData::UnlessStmt { condition, body } => {
                let cond = self.expr(condition)?;
                self.emit(format!("if (!({cond})) {{"));
                self.block(body)?;
                self.emit("}");
            }
            NodeData::WhileStmt { condition, body } => {
                self.loop_try.push(self.try_depth);
                let cond = self.expr(condition)?;
                self.emit(format!("while ({cond}) {{"));
                self.block(body)?;
                self.emit("}");
                self.loop_try.pop();
            }
            NodeData::ForStmt { .. } => {
                self.loop_try.push(self.try_depth);
                self.for_stmt(node)?;
                self.loop_try.pop();
            }
            NodeData::MatchStmt { .. } => self.match_stmt(node)?,
            NodeData::Return { value } => {
                let pop = if self.try_depth > 0 {
                    format!("air_try_pop({}); ", self.try_depth)
                } else {
                    String::new()
                };
                let ret_t = self.cur_ret.clone();
                match value {
                    None => self.emit(format!("{pop}return;")),
                    Some(v) if !pop.is_empty() => {
                        // on sort de `try` : dépiler les cadres APRÈS avoir évalué la valeur
                        let code = self.expr(v)?;
                        let coerced = self.coerce_code(&code, v.borrow().ty.as_ref(), ret_t.as_ref())?;
                        let ct = self.ctype(ret_t.as_ref(), &node.borrow(), "")?;
                        self.emit(format!("{{ {ct} _air_rv = {coerced}; {pop}return _air_rv; }}"));
                    }
                    Some(v) => {
                        let code = self.expr(v)?;
                        let coerced = self.coerce_code(&code, v.borrow().ty.as_ref(), ret_t.as_ref())?;
                        self.emit(format!("return {coerced};"));
                    }
                }
            }
            NodeData::ExprStmt(e) => {
                let code = self.expr(e)?;
                if matches!(&e.borrow().data, NodeData::Call { .. } | NodeData::MethodCall { .. }) {
                    self.emit(format!("{code};"));
                } else {
                    self.emit(format!("(void)({code});"));
                }
            }
            NodeData::Break | NodeData::Continue => {
                let n = self.try_depth as i64 - self.loop_try.last().map_or(0, |d| *d as i64);
                let pop = if n > 0 { format!("air_try_pop({n}); ") } else { String::new() };
                if matches!(&data, NodeData::Break) {
                    self.emit(format!("{pop}break;"));
                } else {
                    self.emit(format!("{pop}continue;"));
                }
            }
            NodeData::TryCatch { .. } => self.try_catch(node)?,
            NodeData::FunDecl(_) | NodeData::BlueprintDecl(_) => {
                return Err(self.unsupported(&node.borrow(), "un blueprint déclaré dans un bloc", "après la 1.0"));
            }
            NodeData::ImportDecl { .. } | NodeData::TraitDecl { .. } => {}
            NodeData::ExportDecl(d) => self.stmt(d, _top)?,
            _ => {
                return Err(self.unsupported(&node.borrow(), &format!("l'instruction `{}`", data.name()), "v2.0"));
            }
        }
        Ok(())
    }

    fn default_value(&mut self, t: &AirType, node: &Node) -> GResult<String> {
        if Self::is_value_opt(Some(t)) {
            let ct = self.ctype(Some(t), node, "")?;
            return Ok(format!("(({ct}){{ .has = false }})"));
        }
        let in_bp = self.blueprints.contains_key(&t.name);
        let in_tr = self.traits.contains_key(&t.name);
        if t.optional && in_tr {
            return Ok(format!("((tr_{}){{ 0 }})", t.name));
        }
        if t.optional && (t.is("List") || t.is("Map") || in_bp) {
            return Ok("NULL".into());
        }
        match t.name.as_str() {
            "Int" => return Ok("0".into()),
            "Float" => return Ok("0.0".into()),
            "Bool" => return Ok("false".into()),
            "String" => return Ok("AIR_STR_LIT(\"\")".into()),
            _ => {}
        }
        if in_bp {
            return Ok("NULL".into());
        }
        if t.is("List") {
            let ct = self.ctype(Some(&t.params[0]), node, "")?;
            return Ok(format!("air_list_new(sizeof({ct}))"));
        }
        if t.is("Map") {
            self.ctype(Some(t), node, "")?;
            let ct = self.ctype(Some(&t.params[1]), node, "")?;
            return Ok(format!("air_map_new(sizeof({ct}))"));
        }
        Err(self.unsupported(node, &format!("la valeur par défaut du type `{t}`"), "v0.3"))
    }

    fn assign(&mut self, node: &N) -> GResult<()> {
        let (target, op, value, declares, target_type) = {
            let b = node.borrow();
            match &b.data {
                NodeData::Assign { target, op, value } => (target.clone(), op.clone(), value.clone(), b.declares, b.target_type.clone()),
                _ => unreachable!(),
            }
        };
        let is_index = matches!(&target.borrow().data, NodeData::IndexAccess { .. });
        if is_index {
            return self.assign_index(node);
        }
        let (target_code, tgt_name, tgt_kind) = {
            let tb = target.borrow();
            match &tb.data {
                NodeData::Identifier(name) => {
                    if declares {
                        (Self::v(name), name.clone(), tb.kind)
                    } else {
                        (self.expr(&target)?, name.clone(), tb.kind)
                    }
                }
                _ => (self.expr(&target)?, String::new(), None),
            }
        };
        if node.borrow().declares {
            let vol = if self.volatile.contains(&tgt_name) { " volatile" } else { "" };
            let ct = self.ctype(target_type.as_ref(), &node.borrow(), &format!("la variable `{tgt_name}`"))?;
            let vcode = self.expr(&value)?;
            let val = self.coerce_code(&vcode, value.borrow().ty.as_ref(), target_type.as_ref())?;
            if tgt_kind != Some(SymKind::Global) {
                self.emit(format!("{ct}{vol} {target_code} = {val};"));
            } else {
                self.emit(format!("{target_code} = {val};"));
            }
            return Ok(());
        }
        let val = if op == "=" {
            let vcode = self.expr(&value)?;
            self.coerce_code(&vcode, value.borrow().ty.as_ref(), target_type.as_ref())?
        } else {
            let bin_op = &op[..op.len() - 1];
            let lhs_code = target_code.clone();
            let lhs_ty = target.borrow().ty.clone().or(target_type.clone());
            let rhs_code = self.expr(&value)?;
            let code = self.binary(bin_op, &lhs_code, lhs_ty.as_ref(), &rhs_code, value.borrow().ty.as_ref(), node)?;
            let res_t = self.result_type(bin_op, lhs_ty.as_ref(), value.borrow().ty.as_ref());
            self.coerce_code(&code, Some(&res_t), target_type.as_ref())?
        };
        self.emit(format!("{target_code} = {val};"));
        Ok(())
    }

    fn assign_index(&mut self, node: &N) -> GResult<()> {
        let (target, op, value) = {
            let b = node.borrow();
            match &b.data {
                NodeData::Assign { target, op, value } => (target.clone(), op.clone(), value.clone()),
                _ => unreachable!(),
            }
        };
        let (obj, index) = match &target.borrow().data {
            NodeData::IndexAccess { obj, index } => (obj.clone(), index.clone()),
            _ => unreachable!(),
        };
        let ot = obj.borrow().ty.clone().unwrap();
        let is_list = ot.is("List");
        let et = if is_list { ot.params[0].clone() } else { ot.params[1].clone() };
        let probe = Node::new(NodeData::NullLiteral, 0, 0);
        let pb = probe.borrow();
        let oct = self.ctype(Some(&ot), &pb, "")?;
        let _ = oct;
        let ct = self.ctype(Some(&et), &pb, "")?;
        let obj_code = self.expr(&obj)?;
        let idx_code = self.expr(&index)?;
        let ptr = self.fresh("_air_p");
        let val = self.fresh("_air_v");
        let getptr = if is_list {
            format!("({ct}*)air_list_at({obj_code}, {idx_code})")
        } else if op == "=" {
            format!("({ct}*)air_map_slot({obj_code}, {idx_code})") // crée la clé si absente
        } else {
            format!("({ct}*)air_map_get_ptr({obj_code}, {idx_code})") // erreur si absente
        };
        self.emit("{");
        self.indent += 1;
        if op == "=" {
            let vcode = self.expr(&value)?;
            let v = self.coerce_code(&vcode, value.borrow().ty.as_ref(), Some(&et))?;
            self.emit(format!("{ct} {val} = {v};"));
            self.emit(format!("{ct}* {ptr} = {getptr};"));
            self.emit(format!("*{ptr} = {val};"));
        } else {
            let vct = self.ctype(value.borrow().ty.as_ref(), &value.borrow(), "")?;
            let v = self.expr(&value)?;
            self.emit(format!("{vct} {val} = {v};"));
            self.emit(format!("{ct}* {ptr} = {getptr};"));
            let bin_op = &op[..op.len() - 1];
            let code = self.binary(bin_op, &format!("(*{ptr})"), Some(&et), &val, value.borrow().ty.as_ref(), node)?;
            let res_t = self.result_type(bin_op, Some(&et), value.borrow().ty.as_ref());
            let coerced = self.coerce_code(&code, Some(&res_t), Some(&et))?;
            self.emit(format!("*{ptr} = {coerced};"));
        }
        self.indent -= 1;
        self.emit("}");
        Ok(())
    }

    fn for_stmt(&mut self, node: &N) -> GResult<()> {
        let (var, index_var, iterable, body) = match &node.borrow().data {
            NodeData::ForStmt { var, index_var, iterable, body } => (var.clone(), index_var.clone(), iterable.clone(), body.clone()),
            _ => unreachable!(),
        };
        let is_range = matches!(&iterable.borrow().data, NodeData::RangeLiteral(_, _));
        if is_range {
            let (start, end) = match &iterable.borrow().data {
                NodeData::RangeLiteral(s, e) => (s.clone(), e.clone()),
                _ => unreachable!(),
            };
            let (i, endv) = (self.fresh("_air_i"), self.fresh("_air_end"));
            self.emit("{");
            self.indent += 1;
            let end_code = self.expr(&end)?;
            self.emit(format!("int64_t {endv} = {end_code};"));
            let start_code = self.expr(&start)?;
            self.emit(format!("for (int64_t {i} = {start_code}; {i} < {endv}; {i}++) {{"));
            self.indent += 1;
            self.emit(format!("int64_t {} = {i};", Self::v(&var)));
            if let Some(ix) = &index_var {
                let start_code = self.expr(&start)?;
                self.emit(format!("int64_t {} = {i} - ({start_code});", Self::v(ix)));
            }
            for s in &body {
                self.stmt(s, false)?;
            }
            self.indent -= 1;
            self.emit("}");
            self.indent -= 1;
            self.emit("}");
            return Ok(());
        }
        let t = iterable.borrow().ty.clone().unwrap();
        if t.is("String") && !t.optional {
            return self.for_string(node);
        }
        let (src, free) = if t.is("List") {
            (self.expr(&iterable)?, false)
        } else if t.is("Map") {
            self.ctype(Some(&t), &node.borrow(), "")?;
            let code = self.expr(&iterable)?;
            (format!("air_map_keys({code})"), true) // on parcourt les clés
        } else {
            return Err(self.unsupported(&node.borrow(), &format!("le parcours d'une valeur de type `{t}`"), "v0.3"));
        };
        let et = node.borrow().var_type.clone().unwrap();
        let probe = Node::new(NodeData::NullLiteral, 0, 0);
        let pb = probe.borrow();
        let ct = self.ctype(Some(&et), &pb, &format!("la variable `{var}`"))?;
        let (lst, i) = (self.fresh("_air_l"), self.fresh("_air_i"));
        self.emit("{");
        self.indent += 1;
        self.emit(format!("AirList* {lst} = {src};"));
        self.emit(format!("for (int64_t {i} = 0; {i} < air_list_length({lst}); {i}++) {{"));
        self.indent += 1;
        self.emit(format!("{ct} {} = AIR_LIST_AT({ct}, {lst}, {i});", Self::v(&var)));
        if let Some(ix) = &index_var {
            self.emit(format!("int64_t {} = {i};", Self::v(ix)));
        }
        for s in &body {
            self.stmt(s, false)?;
        }
        self.indent -= 1;
        self.emit("}");
        if free {
            self.emit(format!("air_list_free({lst});"));
        }
        self.indent -= 1;
        self.emit("}");
        Ok(())
    }

    fn for_string(&mut self, node: &N) -> GResult<()> {
        let (var, index_var, iterable, body) = match &node.borrow().data {
            NodeData::ForStmt { var, index_var, iterable, body } => (var.clone(), index_var.clone(), iterable.clone(), body.clone()),
            _ => unreachable!(),
        };
        // Parcourt une chaîne caractère Unicode par caractère (pas octet par octet).
        let (s, i, n, k) = (self.fresh("_air_s"), self.fresh("_air_i"), self.fresh("_air_n"), self.fresh("_air_k"));
        self.emit("{");
        self.indent += 1;
        let src = self.expr(&iterable)?;
        self.emit(format!("AirStr {s} = {src}; int64_t {k} = 0;"));
        self.emit(format!("for (size_t {i} = 0; {i} < {s}.len; ) {{"));
        self.indent += 1;
        self.emit(format!(
            "size_t {n} = 1; while ({i} + {n} < {s}.len && (((unsigned char){s}.data[{i} + {n}]) & 0xC0) == 0x80) {n}++;"
        ));
        self.emit(format!("AirStr {} = air_str_n({s}.data + {i}, {n});", Self::v(&var)));
        if let Some(ix) = &index_var {
            self.emit(format!("int64_t {} = {k};", Self::v(ix)));
        }
        self.emit(format!("{i} += {n}; {k}++;"));
        for st in &body {
            self.stmt(st, false)?;
        }
        self.indent -= 1;
        self.emit("}");
        self.indent -= 1;
        self.emit("}");
        Ok(())
    }

    fn try_catch(&mut self, node: &N) -> GResult<()> {
        // try/catch par setjmp/longjmp : une erreur d'exécution (ou `fail`) saute au `catch`.
        let (try_body, error_var, catch_body) = match &node.borrow().data {
            NodeData::TryCatch { try_body, error_var, catch_body, .. } => (try_body.clone(), error_var.clone(), catch_body.clone()),
            _ => unreachable!(),
        };
        let tf = self.fresh("_air_tf");
        self.emit("{");
        self.indent += 1;
        self.emit(format!("AirTryFrame {tf}; {tf}.prev = air_try_top; air_try_top = &{tf};"));
        self.emit(format!("if (setjmp({tf}.jb) == 0) {{"));
        self.try_depth += 1;
        self.block(&try_body)?;
        self.try_depth -= 1;
        self.indent += 1;
        self.emit(format!("air_try_top = {tf}.prev;"));
        self.indent -= 1;
        self.emit("} else {");
        self.indent += 1;
        if !error_var.is_empty() {
            self.emit(format!("AirStr {} = air_last_error;", Self::v(&error_var)));
        }
        self.indent -= 1;
        self.block(&catch_body)?;
        self.emit("}");
        self.indent -= 1;
        self.emit("}");
        Ok(())
    }

    /// Noms des variables affectées dans un `try` (déclarées `volatile` après un longjmp).
    fn try_assigned(tree: &[N]) -> HashSet<String> {
        fn collect(n: &N, names: &mut HashSet<String>) {
            let b = n.borrow();
            if let NodeData::Assign { target, .. } = &b.data {
                if let NodeData::Identifier(name) = &target.borrow().data {
                    names.insert(name.clone());
                }
            }
        }
        fn visit(n: &N, names: &mut HashSet<String>) {
            collect(n, names);
            for c in children(&n.borrow()) {
                visit(&c, names);
            }
        }
        let mut names = HashSet::new();
        for n in tree {
            visit(n, &mut names);
        }
        names
    }

    fn pattern_test(&mut self, tmp: &str, st: &AirType, pattern: &N) -> GResult<(Option<String>, Vec<String>)> {
        let pb = pattern.borrow();
        match &pb.data {
            NodeData::Identifier(n) if n == "_" => Ok((None, Vec::new())),
            NodeData::ResultPattern { kind, var } => {
                let mut binds = Vec::new();
                if var != "_" {
                    if kind == "Ok" {
                        let ct = self.ctype(pb.ty.as_ref(), &pb, "")?;
                        binds.push(format!("{ct} {} = {tmp}.value;", Self::v(var)));
                    } else {
                        binds.push(format!("AirStr {} = {tmp}.error;", Self::v(var)));
                    }
                }
                Ok((
                    Some(if kind == "Ok" { format!("{tmp}.ok") } else { format!("!{tmp}.ok") }),
                    binds,
                ))
            }
            NodeData::IntLiteral(_) | NodeData::StringLiteral(_) | NodeData::BoolLiteral(_) | NodeData::FloatLiteral(_) => {
                drop(pb);
                let code = self.expr(pattern)?;
                let pt = pattern.borrow().ty.clone().unwrap();
                Ok((Some(self.equals(tmp, st, &code, &pt)?), Vec::new()))
            }
            _ => Err(self.unsupported(&pb, "ce motif de `match`", "v0.4")),
        }
    }

    fn match_stmt(&mut self, node: &N) -> GResult<()> {
        let (subject, cases) = match &node.borrow().data {
            NodeData::MatchStmt { subject, cases } => (subject.clone(), cases.clone()),
            _ => unreachable!(),
        };
        let st = subject.borrow().ty.clone().unwrap();
        if !(st.is("Int") || st.is("String") || st.is("Bool") || st.is("Float") || st.is("Result")) {
            return Err(self.unsupported(&node.borrow(), &format!("`match` sur une valeur de type `{st}`"), "v0.4"));
        }
        let probe = Node::new(NodeData::NullLiteral, 0, 0);
        let pb = probe.borrow();
        let ct = self.ctype(Some(&st), &pb, "")?;
        let tmp = self.fresh("_air_m");
        self.emit("{");
        self.indent += 1;
        let subj = self.expr(&subject)?;
        self.emit(format!("{ct} {tmp} = {subj};"));
        let mut first = true;
        for (pattern, body) in &cases {
            let (cond, binds) = self.pattern_test(&tmp, &st, pattern)?;
            match &cond {
                None => {
                    if first {
                        self.emit("{");
                    } else {
                        self.emit("} else {");
                    }
                }
                Some(c) => {
                    if first {
                        self.emit(format!("if ({c}) {{"));
                    } else {
                        self.emit(format!("}} else if ({c}) {{"));
                    }
                }
            }
            self.indent += 1;
            for b in binds {
                self.emit(b);
            }
            for stmt in body {
                self.stmt(stmt, false)?;
            }
            self.indent -= 1;
            first = false;
            if cond.is_none() {
                break; // tout ce qui suit un `_` est inatteignable
            }
        }
        if !cases.is_empty() {
            self.emit("}");
        }
        self.indent -= 1;
        self.emit("}");
        Ok(())
    }
}

fn sanitize(s: &str) -> String {
    s.chars()
        .map(|c| if c.is_alphanumeric() || c == '_' { c } else { '_' })
        .collect()
}

impl NodeData {
    pub fn name(&self) -> &'static str {
        match self {
            NodeData::IntLiteral(_) => "IntLiteral",
            NodeData::FloatLiteral(_) => "FloatLiteral",
            NodeData::StringLiteral(_) => "StringLiteral",
            NodeData::BoolLiteral(_) => "BoolLiteral",
            NodeData::NullLiteral => "NullLiteral",
            NodeData::InterpolatedString(_) => "InterpolatedString",
            NodeData::ListLiteral(_) => "ListLiteral",
            NodeData::MapLiteral(_) => "MapLiteral",
            NodeData::RangeLiteral(_, _) => "RangeLiteral",
            NodeData::Identifier(_) => "Identifier",
            NodeData::MemberAccess { .. } => "MemberAccess",
            NodeData::IndexAccess { .. } => "IndexAccess",
            NodeData::BinaryOp { .. } => "BinaryOp",
            NodeData::UnaryOp { .. } => "UnaryOp",
            NodeData::Call { .. } => "Call",
            NodeData::MethodCall { .. } => "MethodCall",
            NodeData::NewInstance { .. } => "NewInstance",
            NodeData::Lambda { .. } => "Lambda",
            NodeData::IfExpression { .. } => "IfExpression",
            NodeData::ErrorPropagate(_) => "ErrorPropagate",
            NodeData::TypeAnnotation { .. } => "TypeAnnotation",
            NodeData::VarDecl { .. } => "VarDecl",
            NodeData::FunDecl(_) => "FunDecl",
            NodeData::BlueprintDecl(_) => "BlueprintDecl",
            NodeData::TraitDecl(_) => "TraitDecl",
            NodeData::ImportDecl { .. } => "ImportDecl",
            NodeData::ExportDecl(_) => "ExportDecl",
            NodeData::Assign { .. } => "Assign",
            NodeData::Return { .. } => "Return",
            NodeData::Break => "Break",
            NodeData::Continue => "Continue",
            NodeData::IfStmt { .. } => "IfStmt",
            NodeData::UnlessStmt { .. } => "UnlessStmt",
            NodeData::WhileStmt { .. } => "WhileStmt",
            NodeData::ForStmt { .. } => "ForStmt",
            NodeData::MatchStmt { .. } => "MatchStmt",
            NodeData::MatchExpr { .. } => "MatchExpr",
            NodeData::ResultPattern { .. } => "ResultPattern",
            NodeData::TryCatch { .. } => "TryCatch",
            NodeData::ExprStmt(_) => "ExprStmt",
        }
    }
}

// Raccourcis d'accès aux données de déclaration.
pub(super) trait DeclAccess {
    fn blueprint_data(&self) -> BlueprintData;
    fn trait_data(&self) -> TraitData;
    fn fun_data(&self) -> FunDeclData;
}

impl DeclAccess for Node {
    fn blueprint_data(&self) -> BlueprintData {
        match &self.data {
            NodeData::BlueprintDecl(b) => b.clone(),
            _ => unreachable!("blueprint attendu"),
        }
    }
    fn trait_data(&self) -> TraitData {
        match &self.data {
            NodeData::TraitDecl(t) => t.clone(),
            _ => unreachable!("trait attendu"),
        }
    }
    fn fun_data(&self) -> FunDeclData {
        match &self.data {
            NodeData::FunDecl(f) => f.clone(),
            _ => unreachable!("fonction attendue"),
        }
    }
}
