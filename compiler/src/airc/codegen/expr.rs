//! Codegen : expressions (portage de la seconde moitié de `compiler/codegen_c.py`).
//!
//! Chaque expression porte son type (`node.ty`) : le générateur ne devine jamais.
//! L'ordre d'évaluation gauche → droite est garanti par hoisting en temporaires.

use super::super::ast::*;
use super::super::errors::AirError;
use super::{c_string_literal, CCodegen, DeclAccess, GResult};

impl<'a> CCodegen<'a> {
    pub(super) fn expr(&mut self, node: &N) -> GResult<String> {
        let data = node.borrow().data.clone();
        match &data {
            NodeData::IntLiteral(v) => {
                if v.abs() > 2_147_483_647 {
                    Ok(format!("INT64_C({v})"))
                } else {
                    Ok(v.to_string())
                }
            }
            NodeData::FloatLiteral(v) => {
                let s = format!("{v}");
                if s.contains(['.', 'e', 'E', 'n', 'i']) {
                    Ok(s)
                } else {
                    Ok(format!("{s}.0"))
                }
            }
            NodeData::StringLiteral(s) => Ok(format!("AIR_STR_LIT({})", c_string_literal(s))),
            NodeData::BoolLiteral(b) => Ok(if *b { "true".into() } else { "false".into() }),
            NodeData::NullLiteral => Ok("NULL".into()),
            NodeData::InterpolatedString(_) => self.interp(node),
            NodeData::Identifier(_) => {
                let b = node.borrow();
                if b.kind == Some(SymKind::Function) {
                    drop(b);
                    return self.fn_value(node);
                }
                let mut code = if b.kind == Some(SymKind::Field) {
                    format!("self->f_{}", ident_name(&data))
                } else {
                    Self::v(&ident_name(&data))
                };
                if b.narrow_from.as_ref().map_or(false, |t| Self::is_value_opt(Some(t))) {
                    code.push_str(".v"); // variable optionnelle testée non-null : on lit la valeur
                }
                Ok(code)
            }
            NodeData::BinaryOp { left, op, right } => {
                let lt = left.borrow().ty.clone();
                let rt = right.borrow().ty.clone();
                if op == "and" || op == "or" || lt.is_none() || rt.is_none() {
                    // court-circuit : pas de hoisting
                    let l = self.expr(left)?;
                    let r = self.expr(right)?;
                    return self.binary(op, &l, lt.as_ref(), &r, rt.as_ref(), node);
                }
                let l0 = self.expr(left)?;
                let r0 = self.expr(right)?;
                let lct = {
                    let lb = left.borrow();
                    self.ctype(lt.as_ref(), &lb, "")?
                };
                let rct = {
                    let rb = right.borrow();
                    self.ctype(rt.as_ref(), &rb, "")?
                };
                let (pre, codes) = self.hoist(vec![(Some(left.clone()), l0, lct), (Some(right.clone()), r0, rct)]);
                Ok(Self::wrap(&pre, &self.binary(op, &codes[0], lt.as_ref(), &codes[1], rt.as_ref(), node)?))
            }
            NodeData::UnaryOp { op, operand } => {
                let c = self.expr(operand)?;
                Ok(if op == "not" { format!("(!{c})") } else { format!("(-{c})") })
            }
            NodeData::MemberAccess { obj, member } => {
                let owner = node.borrow().owner.clone();
                if owner.as_deref() == Some("Error") {
                    return self.expr(obj); // un Error est représenté par son message
                }
                let o = self.expr(obj)?;
                Ok(format!("({o})->f_{member}"))
            }
            NodeData::NewInstance { blueprint, .. } => {
                let (resolved, field_types) = {
                    let b = node.borrow();
                    (b.resolved.clone(), b.param_types.clone())
                };
                let mut ops = Vec::new();
                for (v, ft) in resolved.iter().zip(field_types.iter()) {
                    let code = self.expr(v)?;
                    let coerced = self.coerce_code(&code, v.borrow().ty.as_ref(), Some(ft))?;
                    let ct = self.ctype(Some(ft), &v.borrow(), "")?;
                    ops.push((Some(v.clone()), coerced, ct));
                }
                let (pre, args) = self.hoist(ops);
                Ok(Self::wrap(&pre, &format!("bp_{blueprint}_new({})", args.join(", "))))
            }
            NodeData::Call { .. } => self.call(node),
            NodeData::MethodCall { .. } => self.method_call(node),
            NodeData::IfExpression { condition, then_value, else_value } => {
                let t = node.borrow().ty.clone();
                let cond = self.expr(condition)?;
                let tv = {
                    let c = self.expr(then_value)?;
                    self.coerce_code(&c, then_value.borrow().ty.as_ref(), t.as_ref())?
                };
                let ev = {
                    let c = self.expr(else_value)?;
                    self.coerce_code(&c, else_value.borrow().ty.as_ref(), t.as_ref())?
                };
                Ok(format!("(({cond}) ? {tv} : {ev})"))
            }
            NodeData::ListLiteral(_) => self.list_literal(node),
            NodeData::MapLiteral(_) => self.map_literal(node),
            NodeData::IndexAccess { obj, index } => {
                let ot = obj.borrow().ty.clone().unwrap();
                let oct = {
                    let ob = obj.borrow();
                    self.ctype(Some(&ot), &ob, "")?
                };
                let ict = if ot.is("List") { "int64_t".to_string() } else { "AirStr".to_string() };
                let o0 = self.expr(obj)?;
                let i0 = self.expr(index)?;
                let (pre, codes) = self.hoist(vec![(Some(obj.clone()), o0, oct), (Some(index.clone()), i0, ict)]);
                let (o, i) = (&codes[0], &codes[1]);
                if ot.is("List") {
                    let ect = self.ctype(Some(&ot.params[0]), &node.borrow(), "")?;
                    Ok(Self::wrap(&pre, &format!("AIR_LIST_AT({ect}, {o}, {i})")))
                } else {
                    let vct = self.ctype(Some(&ot.params[1]), &node.borrow(), "")?;
                    Ok(Self::wrap(&pre, &format!("AIR_MAP_AT({vct}, {o}, {i})")))
                }
            }
            NodeData::Lambda { .. } => self.lambda(node),
            NodeData::ErrorPropagate(inner) => {
                let r = self.fresh("_air_r");
                let ic = {
                    let ib = inner.borrow();
                    self.ctype(ib.ty.as_ref(), &ib, "")?
                };
                let oc = {
                    let nb = node.borrow();
                    self.ctype(nb.fun_ret.as_ref(), &nb, "")?
                };
                let pop = if self.try_depth > 0 { format!("air_try_pop({}); ", self.try_depth) } else { String::new() };
                let code = self.expr(inner)?;
                Ok(format!(
                    "({{ {ic} {r} = {code}; if (!{r}.ok) {{ {pop}return ({oc}){{ .ok = false, .error = {r}.error }}; }} {r}.value; }})"
                ))
            }
            NodeData::MatchExpr { .. } => self.match_expr(node),
            NodeData::RangeLiteral(_, _) => Err(self.unsupported(&node.borrow(), "un intervalle en dehors d'un `for`", "v0.3")),
            _ => Err(self.unsupported(&node.borrow(), &format!("l'expression `{}`", data.name()), "v0.3")),
        }
    }

    pub(super) fn coerce(&mut self, node: &N, target: Option<&AirType>) -> GResult<String> {
        let code = self.expr(node)?;
        let src = node.borrow().ty.clone();
        self.coerce_code(&code, src.as_ref(), target)
    }

    /// Conversions implicites (déjà validées par le type checker) :
    /// valeur → optionnel, Int → Float, enfant → parent, null/ blueprint → trait.
    pub(super) fn coerce_code(&mut self, code: &str, src: Option<&AirType>, dst: Option<&AirType>) -> GResult<String> {
        if let Some(dst) = dst {
            if Self::is_value_opt(Some(dst)) {
                let probe = Node::new(NodeData::NullLiteral, 0, 0);
                let oc = {
                    let pb = probe.borrow();
                    self.ctype(Some(dst), &pb, "")?
                };
                let src = match src {
                    None => return Ok(code.to_string()),
                    Some(s) => s.clone(),
                };
                if src.is("Null") {
                    return Ok(format!("(({oc}){{ .has = false }})"));
                }
                if !src.optional {
                    let base = dst.non_optional();
                    let inner = self.coerce_code(code, Some(&src), Some(&base))?;
                    return Ok(format!("(({oc}){{ .has = true, .v = {inner} }})"));
                }
                return Ok(code.to_string());
            }
            if let Some(src) = src {
                if src.is("Int") && dst.is("Float") {
                    return Ok(format!("((double)({code}))"));
                }
                if !src.is(dst.name.as_str())
                    && self.blueprints.contains_key(&src.name)
                    && self.blueprints.contains_key(&dst.name)
                {
                    return Ok(format!("((bp_{}*)({code}))", dst.name)); // enfant → parent
                }
                if self.traits.contains_key(&dst.name) && src.is("Null") {
                    return Ok(format!("((tr_{}){{ 0 }})", dst.name));
                }
                if self.traits.contains_key(&dst.name) && self.blueprints.contains_key(&src.name) {
                    return Ok(format!("((tr_{}){{ (void*)({code}), &trv_{}_{} }})", dst.name, dst.name, src.name));
                }
            }
        }
        Ok(code.to_string())
    }

    /// Code C qui convertit `node` en AirStr (selon son type statique).
    pub(super) fn to_str(&mut self, node: &N) -> GResult<String> {
        let t = node.borrow().ty.clone();
        let t = match t {
            None => return Err(self.unsupported(&node.borrow(), "une valeur sans type", "v0.3")),
            Some(t) => t,
        };
        let code = self.expr(node)?;
        self.to_str_code(&code, &t, node)
    }

    fn to_str_code(&mut self, code: &str, t: &AirType, node: &N) -> GResult<String> {
        if Self::is_value_opt(Some(t)) {
            let o = self.fresh("_air_o");
            let oc = self.ctype(Some(t), &node.borrow(), "")?;
            let inner = self.to_str_code(&format!("{o}.v"), &t.non_optional(), node)?;
            return Ok(format!(
                "({{ {oc} {o} = {code}; {o}.has ? {inner} : AIR_STR_LIT(\"null\"); }})"
            ));
        }
        if t.is("String") || t.is("Error") {
            return Ok(code.to_string());
        }
        if t.is("Int") {
            return Ok(format!("air_int_to_str({code})"));
        }
        if t.is("Float") {
            return Ok(format!("air_float_to_str({code})"));
        }
        if t.is("Bool") {
            return Ok(format!("air_bool_to_str({code})"));
        }
        if t.is("List") && !t.params.is_empty() {
            self.ctype(Some(t), &node.borrow(), "")?;
            return Ok(format!("air_list_to_str({code}, {})", Self::kind(&t.params[0])));
        }
        if t.is("Map") && t.params.len() == 2 {
            self.ctype(Some(t), &node.borrow(), "")?;
            return Ok(format!("air_map_to_str({code}, {})", Self::kind(&t.params[1])));
        }
        if t.is("Result") && !t.params.is_empty() {
            let rc = self.ctype(Some(t), &node.borrow(), "")?;
            let r = self.fresh("_air_r");
            let val = self.to_str_code(&format!("{r}.value"), &t.params[0], node)?;
            return Ok(format!(
                "({{ {rc} {r} = {code}; {r}.ok ? air_concat(air_concat(AIR_STR_LIT(\"Ok(\"), {val}), AIR_STR_LIT(\")\")) : air_concat(air_concat(AIR_STR_LIT(\"Err(\"), {r}.error), AIR_STR_LIT(\")\")); }})"
            ));
        }
        Err(self.unsupported(&node.borrow(), &format!("l'affichage d'une valeur de type `{t}`"), "v0.3"))
    }

    fn interp(&mut self, node: &N) -> GResult<String> {
        let parts = match &node.borrow().data {
            NodeData::InterpolatedString(p) => p.clone(),
            _ => unreachable!(),
        };
        let mut ops: Vec<(Option<N>, String, String)> = Vec::new();
        for p in &parts {
            match p {
                IPart::Text(s) => ops.push((None, format!("AIR_STR_LIT({})", c_string_literal(s)), "AirStr".into())),
                IPart::Expr(e) => {
                    let code = self.to_str(e)?;
                    ops.push((Some(e.clone()), code, "AirStr".into()));
                }
            }
        }
        let (pre, pieces) = self.hoist(ops);
        let mut code = pieces[0].clone();
        for nxt in &pieces[1..] {
            code = format!("air_concat({code}, {nxt})");
        }
        Ok(Self::wrap(&pre, &code))
    }

    // ── Fonctions anonymes et fermetures ─────────────────────────────────────

    /// Type du pointeur de fonction C d'un `Fun[P..., R]` (le premier paramètre est l'environnement).
    fn fn_sig(&mut self, ft: &AirType, node: &Node) -> GResult<String> {
        let ret = self.ctype(Some(&ft.params[ft.params.len() - 1]), node, "")?;
        let mut params = String::new();
        for p in &ft.params[..ft.params.len() - 1] {
            params.push_str(", ");
            params.push_str(&self.ctype(Some(p), node, "")?);
        }
        Ok(format!("{ret}(*)(void*{params})"))
    }

    /// Appelle la fermeture déjà évaluée `f` (une variable C). args : [(code, type de l'argument)].
    fn direct_call(&mut self, f: &str, ft: &AirType, args: &[(String, AirType)], node: &Node) -> GResult<String> {
        let mut conv = Vec::new();
        for ((c, t), pt) in args.iter().zip(ft.params[..ft.params.len() - 1].iter()) {
            conv.push(self.coerce_code(c, Some(t), Some(pt))?);
        }
        let sig = self.fn_sig(ft, node)?;
        Ok(format!("(({sig}){f}.fn)({f}.env{})", conv.iter().map(|c| format!(", {c}")).collect::<String>()))
    }

    fn lambda(&mut self, node: &N) -> GResult<String> {
        let (params, body, ft, captures, uses_self) = {
            let b = node.borrow();
            match &b.data {
                NodeData::Lambda { params, body } => (params.clone(), body.clone(), b.ty.clone(), b.captures.clone(), b.uses_self),
                _ => unreachable!(),
            }
        };
        let ft = ft.unwrap();
        let ret_t = ft.params[ft.params.len() - 1].clone();
        self.lam_count += 1;
        let name = format!("_air_lam{}", self.lam_count);
        let uses_self = uses_self && self.cur_bp.is_some();
        let ret_c = self.ctype(Some(&ret_t), &node.borrow(), "")?;
        let mut plist = vec!["void* _env".to_string()];
        for p in &params {
            let pt = p.ty.clone().ok_or_else(|| {
                AirError::new(
                    "Erreur de type",
                    format!("le paramètre `{}` n'a pas de type", p.name),
                    p.line,
                    p.column,
                    self.filename,
                    Some(self.source.to_string()),
                    Some(format!("annotez-le, ex : `{}: Int`", p.name)),
                    p.name.len(),
                )
            })?;
            let ct = self.ctype(Some(&pt), &node.borrow(), "")?;
            plist.push(format!("{ct} {}", Self::v(&p.name)));
        }
        let body_code = if ret_t.is("Void") { self.expr(&body)? } else { self.coerce(&body, Some(&ret_t))? };
        let mut lines: Vec<String> = Vec::new();
        if !captures.is_empty() || uses_self {
            lines.push(format!("struct {name}_env {{"));
            for (cname, ctyp) in &captures {
                let ct = self.ctype(Some(ctyp), &node.borrow(), &format!("la variable capturée `{cname}`"))?;
                lines.push(format!("    {ct} {};", Self::v(cname)));
            }
            if uses_self {
                lines.push(format!("    bp_{}* self;", self.cur_bp.clone().unwrap()));
            }
            lines.push("};".into());
        }
        lines.push(format!("static {ret_c} {name}({}) {{", plist.join(", ")));
        if !captures.is_empty() || uses_self {
            lines.push(format!("    struct {name}_env* _e = (struct {name}_env*)_env;"));
            for (cname, _) in &captures {
                lines.push(format!("    __auto_type {} = _e->{};", Self::v(cname), Self::v(cname)));
            }
            if uses_self {
                lines.push(format!("    bp_{}* self = _e->self;", self.cur_bp.clone().unwrap()));
            }
        }
        let kw = if ret_t.is("Void") { "" } else { "return " };
        lines.push(format!("    {kw}{body_code};"));
        lines.push("}".into());
        lines.push(String::new());
        self.lam_lines.extend(lines);
        if captures.is_empty() && !uses_self {
            return Ok(format!("((AirFn){{ (void*){name}, NULL }})"));
        }
        let mut sets = String::new();
        for (c, _) in &captures {
            sets.push_str(&format!("_ae->{} = {}; ", Self::v(c), Self::v(c)));
        }
        if uses_self {
            sets.push_str("_ae->self = self;");
        }
        Ok(format!(
            "({{ struct {name}_env* _ae = (struct {name}_env*)air_alloc(sizeof(struct {name}_env)); {sets} (AirFn){{ (void*){name}, _ae }}; }})"
        ))
    }

    /// Une fonction nommée utilisée comme valeur : adaptateur sans environnement.
    fn fn_value(&mut self, node: &N) -> GResult<String> {
        let (ft, name) = {
            let b = node.borrow();
            (b.ty.clone().unwrap(), ident_name(&b.data))
        };
        let w = format!("_air_fnw_{name}");
        if !self.fn_wrappers.contains(&name) {
            self.fn_wrappers.insert(name.clone());
            let ret_t = ft.params[ft.params.len() - 1].clone();
            let ps: Vec<String> = (0..ft.params.len() - 1).map(|i| format!("a{i}")).collect();
            let mut decl = vec!["void* _env".to_string()];
            for (t, a) in ft.params[..ft.params.len() - 1].iter().zip(ps.iter()) {
                let ct = self.ctype(Some(t), &node.borrow(), "")?;
                decl.push(format!("{ct} {a}"));
            }
            let kw = if ret_t.is("Void") { "" } else { "return " };
            let ret_c = self.ctype(Some(&ret_t), &node.borrow(), "")?;
            self.lam_lines.extend(vec![
                format!("static {ret_c} {w}({}) {{", decl.join(", ")),
                format!("    {kw}air_fn_{name}({});", ps.join(", ")),
                "}".into(),
                String::new(),
            ]);
        }
        Ok(format!("((AirFn){{ (void*){w}, NULL }})"))
    }

    /// map / filter / reduce / each / any / all, en boucle C inline (pas de générique runtime).
    fn list_hof(&mut self, node: &N, obj: &str, a: &[String]) -> GResult<String> {
        let (method, param_types) = {
            let b = node.borrow();
            match &b.data {
                NodeData::MethodCall { method, .. } => (method.clone(), b.param_types.clone()),
                _ => unreachable!(),
            }
        };
        let lst_t = {
            let b = node.borrow();
            match &b.data {
                NodeData::MethodCall { obj, .. } => obj.borrow().ty.clone().unwrap(),
                _ => unreachable!(),
            }
        };
        let et = lst_t.params[0].clone();
        let ect = self.ctype(Some(&et), &node.borrow(), "")?;
        let m = method;
        let (l, f, i) = (self.fresh("_air_l"), self.fresh("_air_f"), self.fresh("_air_i"));
        let item = format!("AIR_LIST_AT({ect}, {l}, {i})");
        let head = format!("AirList* {l} = {obj}; AirFn {f} = {};", a[a.len() - 1]);
        let lp = format!("for (int64_t {i} = 0; {i} < air_list_length({l}); {i}++)");
        if m == "reduce" {
            let (acc_t, ft) = (param_types[0].clone(), param_types[1].clone());
            let act = self.ctype(Some(&acc_t), &node.borrow(), "")?;
            let acc = self.fresh("_air_acc");
            let call = self.direct_call(&f, &ft, &[(acc.clone(), acc_t.clone()), (item, et)], &node.borrow())?;
            return Ok(format!("({{ {head} {act} {acc} = {}; {lp} {{ {acc} = {call}; }} {acc}; }})", a[0]));
        }
        let ft = param_types[0].clone();
        let call = self.direct_call(&f, &ft, &[(item.clone(), et.clone())], &node.borrow())?;
        if m == "each" {
            return Ok(format!("({{ {head} {lp} {{ {call}; }} }})"));
        }
        if m == "any" {
            return Ok(format!("({{ {head} bool _air_r = false; {lp} {{ if ({call}) {{ _air_r = true; break; }} }} _air_r; }})"));
        }
        if m == "all" {
            return Ok(format!("({{ {head} bool _air_r = true; {lp} {{ if (!({call})) {{ _air_r = false; break; }} }} _air_r; }})"));
        }
        let out = self.fresh("_air_o");
        if m == "filter" {
            return Ok(format!(
                "({{ {head} AirList* {out} = air_list_new(sizeof({ect})); {lp} {{ {ect} _air_x = {item}; if ({}) AIR_LIST_PUSH({ect}, {out}, _air_x); }} {out}; }})",
                self.direct_call(&f, &ft, &[("_air_x".into(), et.clone())], &node.borrow())?
            ));
        }
        let rt = ft.params[ft.params.len() - 1].clone(); // map
        let rct = self.ctype(Some(&rt), &node.borrow(), "")?;
        Ok(format!(
            "({{ {head} AirList* {out} = air_list_new(sizeof({rct})); {lp} {{ AIR_LIST_PUSH({rct}, {out}, {call}); }} {out}; }})"
        ))
    }

    fn list_literal(&mut self, node: &N) -> GResult<String> {
        let (elements, ty) = {
            let b = node.borrow();
            match &b.data {
                NodeData::ListLiteral(els) => (els.clone(), b.ty.clone().unwrap()),
                _ => unreachable!(),
            }
        };
        let et = ty.params[0].clone();
        let ct = self.ctype(Some(&et), &node.borrow(), "les éléments de la liste")?;
        if elements.is_empty() {
            return Ok(format!("air_list_new(sizeof({ct}))"));
        }
        let mut ops = Vec::new();
        for e in &elements {
            let code = self.coerce(e, Some(&et))?;
            ops.push((Some(e.clone()), code, ct.clone()));
        }
        let (pre, vals) = self.hoist(ops);
        let items = vals.join(", ");
        Ok(Self::wrap(&pre, &format!("air_list_from(({ct}[]){{{items}}}, {}, sizeof({ct}))", elements.len())))
    }

    fn map_literal(&mut self, node: &N) -> GResult<String> {
        let (pairs, ty) = {
            let b = node.borrow();
            match &b.data {
                NodeData::MapLiteral(p) => (p.clone(), b.ty.clone().unwrap()),
                _ => unreachable!(),
            }
        };
        self.ctype(Some(&ty), &node.borrow(), "la map")?;
        let vt = ty.params[1].clone();
        let ct = self.ctype(Some(&vt), &node.borrow(), "les valeurs de la map")?;
        if pairs.is_empty() {
            return Ok(format!("air_map_new(sizeof({ct}))"));
        }
        let mut ops: Vec<(Option<N>, String, String)> = Vec::new();
        for (k, v) in &pairs {
            // clé puis valeur, paire après paire
            let kc = self.expr(k)?;
            ops.push((Some(k.clone()), kc, "AirStr".into()));
            let vc = self.coerce(v, Some(&vt))?;
            ops.push((Some(v.clone()), vc, ct.clone()));
        }
        let (pre, codes) = self.hoist(ops);
        let keys: Vec<&String> = codes.iter().step_by(2).collect();
        let vals: Vec<&String> = codes.iter().skip(1).step_by(2).collect();
        Ok(Self::wrap(
            &pre,
            &format!(
                "air_map_from((AirStr[]){{{}}}, ({ct}[]){{{}}}, {}, sizeof({ct}))",
                keys.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", "),
                vals.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", "),
                pairs.len()
            ),
        ))
    }

    // ── Opérateurs ────────────────────────────────────────────────────────────

    /// `==` / `!=` quand un côté est optionnel : comparaison à `null` ou à une valeur.
    fn opt_equals(&mut self, op: &str, l: &str, lt: &AirType, r: &str, rt: &AirType, node: &Node) -> GResult<String> {
        let neg = if op == "==" { "!" } else { "" }; // `x == null` ⇔ !x.has
        if rt.is("Null") {
            return Ok(if op == "==" { format!("({neg}({l}).has)") } else { format!("(({l}).has)") });
        }
        if lt.is("Null") {
            return Ok(if op == "==" { format!("({neg}({r}).has)") } else { format!("(({r}).has)") });
        }
        let (a, b) = (self.fresh("_air_p"), self.fresh("_air_q"));
        let la = if Self::is_value_opt(Some(lt)) { format!("{a}.v") } else { a.clone() };
        let rb = if Self::is_value_opt(Some(rt)) { format!("{b}.v") } else { b.clone() };
        let mut guards = Vec::new();
        if Self::is_value_opt(Some(lt)) {
            guards.push(format!("{a}.has"));
        }
        if Self::is_value_opt(Some(rt)) {
            guards.push(format!("{b}.has"));
        }
        let guard = if guards.is_empty() { "true".to_string() } else { guards.join(" && ") };
        let both = Self::is_value_opt(Some(lt)) && Self::is_value_opt(Some(rt));
        let base_l = lt.non_optional();
        let base_r = rt.non_optional();
        let eq_code = self.equals(&la, &base_l, &rb, &base_r)?;
        let eq = if both {
            format!("({a}.has == {b}.has && (!{a}.has || {eq_code}))")
        } else {
            format!("({guard} && {eq_code})")
        };
        let lct = self.ctype(Some(lt), node, "")?;
        let rct = self.ctype(Some(rt), node, "")?;
        let res = format!("({{ {lct} {a} = {l}; {rct} {b} = {r}; {eq}; }})");
        Ok(if op == "==" { res } else { format!("(!{res})") })
    }

    pub(super) fn equals(&mut self, l: &str, lt: &AirType, r: &str, rt: &AirType) -> GResult<String> {
        if lt.is("String") && rt.is("String") {
            return Ok(format!("air_str_eq({l}, {r})"));
        }
        Ok(format!("({l} == {r})"))
    }

    pub(super) fn result_type(&self, op: &str, lt: Option<&AirType>, rt: Option<&AirType>) -> AirType {
        if matches!(op, "+" | "-" | "*" | "/" | "%") {
            if lt.map_or(false, |t| t.is("String")) {
                return t_string();
            }
            let is_float = [lt, rt].iter().any(|t| t.map_or(false, |t| t.is("Float")));
            return if is_float { t_float() } else { t_int() };
        }
        t_bool()
    }

    pub(super) fn binary(&mut self, op: &str, l: &str, lt: Option<&AirType>, r: &str, rt: Option<&AirType>, node: &N) -> GResult<String> {
        let (lt, rt) = match (lt, rt) {
            (Some(lt), Some(rt)) if !lt.is("Any") && !rt.is("Any") => (lt.clone(), rt.clone()),
            _ => {
                return Err(self.unsupported(&node.borrow(), "une opération sur un type indéterminé", "v0.4 (Any)"));
            }
        };
        let l = l.to_string();
        let r = r.to_string();
        if op == "and" {
            return Ok(format!("({l} && {r})"));
        }
        if op == "or" {
            return Ok(format!("({l} || {r})"));
        }
        if (op == "==" || op == "!=") && (Self::is_value_opt(Some(&lt)) || Self::is_value_opt(Some(&rt))) {
            return self.opt_equals(op, &l, &lt, &r, &rt, &node.borrow());
        }
        if (op == "==" || op == "!=") && (lt.is("Null") || rt.is("Null")) {
            if self.traits.contains_key(&lt.name) {
                return Ok(format!("(({l}).self {op} NULL)")); // trait optionnel : `self` vaut NULL
            }
            if self.traits.contains_key(&rt.name) {
                return Ok(format!("(({r}).self {op} NULL)"));
            }
            return Ok(format!("({l} {op} {r})")); // pointeur comparé à NULL
        }
        if matches!(op, "<" | ">" | "<=" | ">=") && lt.is("String") && rt.is("String") {
            return Ok(format!("(air_str_cmp({l}, {r}) {op} 0)"));
        }
        if op == "==" || op == "!=" {
            let (l, r) = if lt.is("Int") && rt.is("Float") {
                (format!("((double)({l}))"), r)
            } else if lt.is("Float") && rt.is("Int") {
                (l, format!("((double)({r}))"))
            } else {
                (l, r)
            };
            let eq = self.equals(&l, &lt, &r, &rt)?;
            return Ok(if op == "==" { eq } else { format!("(!{eq})") });
        }
        if lt.is("String") && rt.is("String") && op == "+" {
            return Ok(format!("air_concat({l}, {r})"));
        }
        let is_float = lt.is("Float") || rt.is("Float");
        if is_float {
            let (l, r) = if lt.is("Int") { (format!("((double)({l}))"), r) } else { (l, r) };
            let (l, r) = if rt.is("Int") { (l, format!("((double)({r}))")) } else { (l, r) };
            if op == "%" {
                return Ok(format!("fmod({l}, {r})"));
            }
            return Ok(format!("({l} {op} {r})"));
        }
        if op == "/" {
            return Ok(format!("air_idiv({l}, {r})"));
        }
        if op == "%" {
            return Ok(format!("air_imod({l}, {r})"));
        }
        Ok(format!("({l} {op} {r})"))
    }

    // ── Appels ────────────────────────────────────────────────────────────────

    fn call(&mut self, node: &N) -> GResult<String> {
        let (is_fun_call, builtin, line) = {
            let b = node.borrow();
            (b.is_fun_call, b.builtin.clone(), b.line)
        };
        if is_fun_call {
            let (callee, param_types) = {
                let b = node.borrow();
                match &b.data {
                    NodeData::Call { callee, .. } => (callee.clone(), b.param_types.clone()),
                    _ => unreachable!(),
                }
            };
            let ft = callee.borrow().ty.clone().unwrap();
            let mut ops = vec![(Some(callee.clone()), self.expr(&callee)?, "AirFn".to_string())];
            ops.extend(self.arg_operands(&node.borrow())?);
            let (pre, codes) = self.hoist(ops);
            let f = self.fresh("_air_f");
            let args: Vec<(String, AirType)> = codes[1..]
                .iter()
                .cloned()
                .zip(param_types.iter().cloned())
                .collect();
            let call = self.direct_call(&f, &ft, &args, &node.borrow())?;
            return Ok(Self::wrap(&pre, &format!("({{ AirFn {f} = {}; {call}; }})", codes[0])));
        }
        let name = {
            let b = node.borrow();
            match &b.data {
                NodeData::Call { callee, .. } => match &callee.borrow().data {
                    NodeData::Identifier(n) => n.clone(),
                    _ => return Err(self.unsupported(&b, "l'appel d'une expression", "v0.3")),
                },
                _ => unreachable!(),
            }
        };
        let args: Vec<N> = {
            let b = node.borrow();
            match &b.data {
                NodeData::Call { args, .. } => args.clone(),
                _ => unreachable!(),
            }
        };
        let b = match &builtin {
            Some(b) => b.as_str(),
            None => "",
        };
        if b == "print" || b == "echo" || b == "println" || b == "write" {
            let out_fn = if b == "write" { "air_io_print" } else { "air_print" };
            if args.is_empty() {
                return Ok(format!("{out_fn}(AIR_STR_LIT(\"\"))"));
            }
            let mut ops = Vec::new();
            for a in &args {
                let code = self.to_str(a)?;
                ops.push((Some(a.clone()), code, "AirStr".into()));
            }
            let (pre, parts) = self.hoist(ops);
            let mut code = parts[0].clone();
            for p in &parts[1..] {
                code = format!("air_concat(air_concat({code}, AIR_STR_LIT(\" \")), {p})");
            }
            return Ok(Self::wrap(&pre, &format!("{out_fn}({code})")));
        }
        if b == "debug" || b == "info" || b == "warn" {
            if args.is_empty() {
                return Ok(format!("air_log(AIR_STR_LIT(\"{b}\"), AIR_STR_LIT(\"\"))"));
            }
            let mut ops = Vec::new();
            for a in &args {
                let code = self.to_str(a)?;
                ops.push((Some(a.clone()), code, "AirStr".into()));
            }
            let (pre, parts) = self.hoist(ops);
            let mut code = parts[0].clone();
            for p in &parts[1..] {
                code = format!("air_concat(air_concat({code}, AIR_STR_LIT(\" \")), {p})");
            }
            return Ok(Self::wrap(&pre, &format!("air_log(AIR_STR_LIT(\"{b}\"), {code})")));
        }
        if b == "str" {
            return self.to_str(&args[0]);
        }
        if b == "fail" {
            let c = self.expr(&args[0])?;
            return Ok(format!("air_fail({c})"));
        }
        if b == "exit" {
            let c = self.expr(&args[0])?;
            return Ok(format!("air_exit({c})"));
        }
        if b == "assert" {
            let msg = if args.len() == 2 {
                self.expr(&args[1])?
            } else {
                "AIR_STR_LIT(\"assertion échouée\")".to_string()
            };
            let cond = self.expr(&args[0])?;
            return Ok(format!("air_assert({cond}, {msg}, {line})"));
        }
        if b == "assert_eq" {
            let (a, c) = (&args[0], &args[1]);
            let at = a.borrow().ty.clone().unwrap();
            let ct2 = c.borrow().ty.clone().unwrap();
            let t = if at.is("Float") || ct2.is("Float") { t_float() } else { at.clone() };
            let (x, y) = (self.fresh("_air_a"), self.fresh("_air_b"));
            let tc = self.ctype(Some(&t), &node.borrow(), "")?;
            let ca = {
                let code = self.expr(a)?;
                self.coerce_code(&code, Some(&at), Some(&t))?
            };
            let cb = {
                let code = self.expr(c)?;
                self.coerce_code(&code, Some(&ct2), Some(&t))?
            };
            let sa = self.to_str_code(&x, &t, node)?;
            let sb = self.to_str_code(&y, &t, node)?;
            let eq = self.equals(&x, &t, &y, &t)?;
            return Ok(format!(
                "({{ {tc} {x} = {ca}; {tc} {y} = {cb}; if (!{eq}) air_assert_eq_fail({sa}, {sb}, {line}); }})"
            ));
        }
        if b == "int" || b == "float" || b == "len" {
            let a = &args[0];
            let t = a.borrow().ty.clone().unwrap();
            let c = self.expr(a)?;
            if b == "len" {
                if t.is("String") {
                    return Ok(format!("air_str_length({c})"));
                }
                if t.is("List") {
                    return Ok(format!("air_list_length({c})"));
                }
                if t.is("Map") {
                    return Ok(format!("air_map_length({c})"));
                }
                return Err(self.unsupported(&node.borrow(), &format!("`len` sur `{t}`"), "v0.3"));
            }
            if b == "int" {
                if t.is("String") {
                    return Ok(format!("air_str_to_int({c})"));
                }
                if t.is("Int") || t.is("Float") || t.is("Bool") {
                    return Ok(format!("((int64_t)({c}))"));
                }
            }
            if b == "float" {
                if t.is("String") {
                    return Ok(format!("air_str_to_float({c})"));
                }
                if t.is("Int") || t.is("Float") || t.is("Bool") {
                    return Ok(format!("((double)({c}))"));
                }
            }
            return Err(self.unsupported(&node.borrow(), &format!("`{b}` sur `{t}`"), "v0.3"));
        }
        if b == "Ok" || b == "Err" {
            let rc = self.ctype(node.borrow().ty.as_ref(), &node.borrow(), "")?;
            let params0 = node.borrow().ty.clone().unwrap().params[0].clone();
            if b == "Ok" {
                let v = self.coerce(&args[0], Some(&params0))?;
                return Ok(format!("(({rc}){{ .ok = true, .value = {v} }})"));
            }
            let e = self.expr(&args[0])?;
            return Ok(format!("(({rc}){{ .ok = false, .error = {e} }})"));
        }
        let operands = self.arg_operands(&node.borrow())?;
        let (pre, args_c) = self.hoist(operands);
        let self_method = node.borrow().self_method.clone();
        if let Some(_owner) = self_method {
            let cur_bp = self.cur_bp.clone().unwrap();
            let ic = self
                .virtuals(&cur_bp)
                .into_iter()
                .find(|(n, _, _)| *n == name)
                .map(|(_, c, _)| c)
                .unwrap_or_else(|| cur_bp.clone());
            return Ok(Self::wrap(
                &pre,
                &format!("((bp_{ic}*)self)->vt->m_{name}({})", std::iter::once(format!("(bp_{ic}*)self")).chain(args_c.iter().cloned()).collect::<Vec<_>>().join(", ")),
            ));
        }
        Ok(Self::wrap(&pre, &format!("air_fn_{name}({})", args_c.join(", "))))
    }

    fn method_call(&mut self, node: &N) -> GResult<String> {
        let (owner, method, obj) = {
            let b = node.borrow();
            match &b.data {
                NodeData::MethodCall { obj, method, .. } => (b.owner.clone(), method.clone(), obj.clone()),
                _ => unreachable!(),
            }
        };
        let oct = {
            let ob = obj.borrow();
            self.ctype(ob.ty.as_ref(), &ob, "")?
        };
        let mut ops = vec![(Some(obj.clone()), self.expr(&obj)?, oct)];
        ops.extend(self.arg_operands(&node.borrow())?);
        let (pre, codes) = self.hoist(ops);
        let (obj_c, args) = (codes[0].clone(), codes[1..].to_vec());
        let owner = owner.unwrap_or_default();
        if owner == "String" {
            let fn_name = STR_METHODS.iter().find(|(m, _)| *m == method).map(|(_, f)| *f);
            let fn_name = match fn_name {
                Some(f) => f,
                None => return Err(self.unsupported(&node.borrow(), &format!("`String.{method}`"), "v0.3")),
            };
            return Ok(Self::wrap(&pre, &format!("{}({})", fn_name, std::iter::once(obj_c).chain(args.iter().cloned()).collect::<Vec<_>>().join(", "))));
        }
        if owner == "List" {
            if matches!(method.as_str(), "map" | "filter" | "reduce" | "each" | "any" | "all") {
                let hof = self.list_hof(node, &obj_c, &args)?;
                return Ok(Self::wrap(&pre, &hof));
            }
            let m = self.list_method(node, &obj_c, &args)?;
            return Ok(Self::wrap(&pre, &m));
        }
        if owner == "Map" {
            let m = self.map_method(node, &obj_c, &args)?;
            return Ok(Self::wrap(&pre, &m));
        }
        if owner == "Result" {
            let m = self.result_method(node, &obj_c, &args)?;
            return Ok(Self::wrap(&pre, &m));
        }
        if self.traits.contains_key(&owner) {
            let o = self.fresh("_air_o");
            return Ok(Self::wrap(
                &pre,
                &format!(
                    "({{ tr_{owner} {o} = {obj_c}; {o}.vt->m_{method}({}); }})",
                    std::iter::once(format!("{o}.self")).chain(args.iter().cloned()).collect::<Vec<_>>().join(", ")
                ),
            ));
        }
        if self.blueprints.contains_key(&owner) {
            let st = obj.borrow().ty.clone().unwrap().name;
            let ic = self
                .virtuals(&st)
                .into_iter()
                .find(|(n, _, _)| *n == method)
                .map(|(_, c, _)| c)
                .ok_or_else(|| self.unsupported(&node.borrow(), &format!("la méthode `{method}` sur `{st}`"), "v0.3"))?;
            let o = self.fresh("_air_o");
            return Ok(Self::wrap(
                &pre,
                &format!(
                    "({{ bp_{ic}* {o} = (bp_{ic}*)({obj_c}); {o}->vt->m_{method}({}); }})",
                    std::iter::once(o.clone()).chain(args.iter().cloned()).collect::<Vec<_>>().join(", ")
                ),
            ));
        }
        Err(self.unsupported(&node.borrow(), &format!("la méthode `{method}` sur ce type"), "v0.4"))
    }

    fn result_method(&mut self, node: &N, obj: &str, a: &[String]) -> GResult<String> {
        let (method, ot) = {
            let b = node.borrow();
            match &b.data {
                NodeData::MethodCall { obj, method, .. } => (method.clone(), obj.borrow().ty.clone().unwrap()),
                _ => unreachable!(),
            }
        };
        let rc = self.ctype(Some(&ot), &node.borrow(), "")?;
        let r = self.fresh("_air_r");
        let m = method.as_str();
        if m == "is_ok" {
            return Ok(format!("(({obj}).ok)"));
        }
        if m == "is_err" {
            return Ok(format!("(!({obj}).ok)"));
        }
        if m == "message" {
            return Ok(format!("({{ {rc} {r} = {obj}; {r}.ok ? AIR_STR_LIT(\"\") : {r}.error; }})"));
        }
        if m == "unwrap_or" {
            return Ok(format!("({{ {rc} {r} = {obj}; {r}.ok ? {r}.value : ({}); }})", a[0]));
        }
        if m == "unwrap" {
            return Ok(format!(
                "({{ {rc} {r} = {obj}; if (!{r}.ok) air_runtime_error(\"unwrap() sur une erreur : %.*s\", (int){r}.error.len, {r}.error.data); {r}.value; }})"
            ));
        }
        Err(self.unsupported(&node.borrow(), &format!("`Result.{m}`"), "v0.3"))
    }

    fn list_method(&mut self, node: &N, obj: &str, a: &[String]) -> GResult<String> {
        let (method, et) = {
            let b = node.borrow();
            match &b.data {
                NodeData::MethodCall { obj, method, .. } => (method.clone(), obj.borrow().ty.clone().unwrap().params[0].clone()),
                _ => unreachable!(),
            }
        };
        let ct = self.ctype(Some(&et), &node.borrow(), "")?;
        let k = Self::kind(&et);
        let m = method.as_str();
        Ok(match m {
            "append" => format!("AIR_LIST_PUSH({ct}, {obj}, {})", a[0]),
            "length" => format!("air_list_length({obj})"),
            "pop" => format!("AIR_LIST_POP({ct}, {obj})"),
            "first" => format!("AIR_LIST_FIRST({ct}, {obj})"),
            "last" => format!("AIR_LIST_LAST({ct}, {obj})"),
            "contains" => format!("AIR_LIST_CONTAINS({ct}, {obj}, {}, {k})", a[0]),
            "index_of" => format!("AIR_LIST_INDEX_OF({ct}, {obj}, {}, {k})", a[0]),
            "remove_at" => format!("AIR_LIST_REMOVE_AT({ct}, {obj}, {})", a[0]),
            "clear" => format!("air_list_clear({obj})"),
            "reverse" => format!("air_list_reversed({obj})"),
            "sort" => format!("air_list_sorted({obj}, {k})"),
            "join" => format!("air_list_join({obj}, {})", a[0]),
            _ => return Err(self.unsupported(&node.borrow(), &format!("`List.{m}`"), "v0.3")),
        })
    }

    fn map_method(&mut self, node: &N, obj: &str, a: &[String]) -> GResult<String> {
        let (method, ot) = {
            let b = node.borrow();
            match &b.data {
                NodeData::MethodCall { obj, method, .. } => (method.clone(), obj.borrow().ty.clone().unwrap()),
                _ => unreachable!(),
            }
        };
        self.ctype(Some(&ot), &node.borrow(), "")?;
        let ct = self.ctype(Some(&ot.params[1]), &node.borrow(), "")?;
        let m = method.as_str();
        Ok(match m {
            "length" => format!("air_map_length({obj})"),
            "has" => format!("air_map_has({obj}, {})", a[0]),
            "get_or" => format!("AIR_MAP_GET_OR({ct}, {obj}, {}, {})", a[0], a[1]),
            "keys" => format!("air_map_keys({obj})"),
            "values" => format!("air_map_values({obj})"),
            "delete" => format!("air_map_delete({obj}, {})", a[0]),
            "clear" => format!("air_map_clear({obj})"),
            _ => return Err(self.unsupported(&node.borrow(), &format!("`Map.{m}`"), "v0.3")),
        })
    }

    fn match_expr(&mut self, node: &N) -> GResult<String> {
        let (subject, cases, st, rt) = {
            let b = node.borrow();
            match &b.data {
                NodeData::MatchExpr { subject, cases } => (subject.clone(), cases.clone(), b.ty.clone().unwrap(), b.ty.clone().unwrap()),
                _ => unreachable!(),
            }
        };
        let st = subject.borrow().ty.clone().unwrap();
        if !(st.is("Int") || st.is("String") || st.is("Bool") || st.is("Float") || st.is("Result")) {
            return Err(self.unsupported(&node.borrow(), &format!("`match` sur une valeur de type `{st}`"), "v0.4"));
        }
        let (tmp, res) = (self.fresh("_air_m"), self.fresh("_air_v"));
        let mut chain = String::new();
        let mut closed = false;
        for (i, (pattern, value)) in cases.iter().enumerate() {
            let (cond, binds) = self.pattern_test(&tmp, &st, pattern)?;
            let vc = self.coerce(value, Some(&rt))?;
            let arm = format!("{{ {} {res} = {vc}; }}", binds.join(" "));
            match cond {
                None => {
                    if i > 0 {
                        chain.push_str("else ");
                    }
                    chain.push_str(&arm);
                    closed = true;
                    break;
                }
                Some(c) => {
                    if i > 0 {
                        chain.push_str("else ");
                    }
                    chain.push_str(&format!("if ({c}) {arm} "));
                }
            }
        }
        if !closed {
            chain.push_str("else { air_runtime_error(\"aucun motif du `match` ne correspond\"); }");
        }
        let stc = self.ctype(Some(&st), &node.borrow(), "")?;
        let rtc = self.ctype(Some(&rt), &node.borrow(), "")?;
        let subj = self.expr(&subject)?;
        Ok(format!("({{ {stc} {tmp} = {subj}; {rtc} {res}; {chain} {res}; }})"))
    }
}

const STR_METHODS: [(&str, &str); 12] = [
    ("length", "air_str_length"),
    ("upper", "air_str_upper"),
    ("lower", "air_str_lower"),
    ("trim", "air_str_trim"),
    ("contains", "air_str_contains"),
    ("starts_with", "air_string_starts_with"),
    ("ends_with", "air_string_ends_with"),
    ("replace", "air_str_replace"),
    ("split", "air_str_split"),
    ("slice", "air_str_slice"),
    ("to_int", "air_str_parse_int"),
    ("to_float", "air_str_parse_float"),
];

fn ident_name(data: &NodeData) -> String {
    match data {
        NodeData::Identifier(n) => n.clone(),
        _ => unreachable!("identifiant attendu"),
    }
}
