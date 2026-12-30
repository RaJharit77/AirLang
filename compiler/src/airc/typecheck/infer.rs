//! Type checker — inférence des expressions (portage de `type_checker.py`, 3e partie).

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use super::super::ast::*;
use super::super::errors::*;
use super::*;

impl<'a> TypeChecker<'a> {
    pub(super) fn infer(&mut self, node: &N, expected: Option<&AirType>) -> AirType {
        if let Some(e) = expected {
            let set_expected = matches!(
                &node.borrow().data,
                NodeData::Lambda { .. }
                    | NodeData::Call { .. }
                    | NodeData::IfExpression { .. }
                    | NodeData::MatchExpr { .. }
                    | NodeData::ListLiteral(_)
            );
            if set_expected {
                node.borrow_mut().expected = Some(e.clone());
            }
        }
        let t = self.infer_inner(node);
        node.borrow_mut().ty = Some(t.clone());
        t
    }

    fn infer_inner(&mut self, node: &N) -> AirType {
        {
            let b = node.borrow();
            match &b.data {
                NodeData::IntLiteral(_) => return t_int(),
                NodeData::FloatLiteral(_) => return t_float(),
                NodeData::StringLiteral(_) => return t_string(),
                NodeData::BoolLiteral(_) => return t_bool(),
                NodeData::NullLiteral => return t_null(),
                _ => {}
            }
        }
        let data = node.borrow().data.clone();
        match &data {
            NodeData::InterpolatedString(parts) => {
                let exprs: Vec<N> = parts
                    .iter()
                    .filter_map(|p| match p {
                        IPart::Expr(e) => Some(e.clone()),
                        _ => None,
                    })
                    .collect();
                for part in &exprs {
                    let t = self.infer(part, None);
                    if t.is("Void") {
                        self.type_err_node(part, "cette expression ne produit pas de valeur à insérer", None, None);
                    }
                }
                t_string()
            }
            NodeData::ListLiteral(elements) => {
                let exp = node.borrow().expected.clone();
                let want = exp.as_ref().and_then(|e| {
                    if e.is("List") && !e.params.is_empty() {
                        Some(e.params[0].clone())
                    } else {
                        None
                    }
                });
                let elements = elements.clone();
                let elem = self.unify_elements(&elements, "liste", want);
                t_list(elem)
            }
            NodeData::MapLiteral(pairs) => {
                let keys: Vec<N> = pairs.iter().map(|(k, _)| k.clone()).collect();
                let vals: Vec<N> = pairs.iter().map(|(_, v)| v.clone()).collect();
                let kt = self.unify_elements(&keys, "map", None);
                let vt = self.unify_elements(&vals, "map", None);
                AirType::new("Map", vec![kt, vt], false)
            }
            NodeData::RangeLiteral(start, end) => {
                self.infer(start, None);
                self.infer(end, None);
                AirType::new("Range", vec![t_int()], false)
            }
            NodeData::Identifier(_) => self.infer_identifier(node),
            NodeData::BinaryOp { op, left, right } => {
                let (op, left, right) = (op.clone(), left.clone(), right.clone());
                let lt = self.infer(&left, None);
                let rt = if op == "and" || op == "or" {
                    let (t_true, t_false) = self.null_facts(&left);
                    if op == "and" {
                        self.infer_narrowed(&right, &t_true, None)
                    } else {
                        self.infer_narrowed(&right, &t_false, None)
                    }
                } else {
                    self.infer(&right, None)
                };
                self.binary_type(&op, &lt, &rt, node)
            }
            NodeData::UnaryOp { op, operand } => {
                let (op, operand) = (op.clone(), operand.clone());
                let t = self.infer(&operand, None);
                if op == "not" {
                    if !(t.is("Bool") || t.is("Any")) {
                        self.type_err_node(node, format!("`not` attend un Bool, pas `{t}`"), None, None);
                    }
                    return t_bool();
                }
                if op == "-" {
                    if t.is("Any") || is_numeric(&t) {
                        return t;
                    }
                    self.type_err_node(node, format!("le signe `-` attend un nombre, pas `{t}`"), None, None);
                }
                t_any()
            }
            NodeData::Call { .. } => self.infer_call(node),
            NodeData::MethodCall { .. } => self.infer_method_call(node),
            NodeData::NewInstance { .. } => self.infer_new(node),
            NodeData::MemberAccess { .. } => self.infer_member(node),
            NodeData::IndexAccess { obj, index } => {
                let (obj, index) = (obj.clone(), index.clone());
                let obj_t = self.infer(&obj, None);
                let it = self.infer(&index, None);
                if obj_t.is("List") && !obj_t.params.is_empty() {
                    if !(it.is("Int") || it.is("Any")) {
                        self.type_err_node(&index, format!("l'indice d'une liste doit être un `Int`, pas `{it}`"), None, None);
                    }
                    return obj_t.params[0].clone();
                }
                if obj_t.is("Map") && obj_t.params.len() >= 2 {
                    if !(it.is("String") || it.is("Any")) {
                        self.type_err_node(&index, format!("la clé d'une map doit être une `String`, pas `{it}`"), None, None);
                    }
                    return obj_t.params[1].clone();
                }
                if !obj_t.is("Any") {
                    self.type_err_node(node, format!("une valeur de type `{obj_t}` ne peut pas être indexée avec `[...]`"), Some("seules les listes et les maps peuvent être indexées".into()), None);
                }
                t_any()
            }
            NodeData::Lambda { .. } => self.infer_lambda(node),
            NodeData::IfExpression { condition, then_value, else_value } => {
                let (condition, then_value, else_value) = (condition.clone(), then_value.clone(), else_value.clone());
                let exp = node.borrow().expected.clone();
                self.expect_bool(&condition, "la condition de `if`");
                let (f_true, f_false) = self.null_facts(&condition);
                let t1 = self.infer_narrowed(&then_value, &f_true, exp.as_ref());
                let t2 = self.infer_narrowed(&else_value, &f_false, exp.as_ref());
                match self.merge(&t1, &t2) {
                    None => {
                        self.type_err_node(&else_value, format!("les deux branches ont des types différents : `{t1}` et `{t2}`"), None, None);
                        t_any()
                    }
                    Some(t) => {
                        self.adopt(&then_value, &Some(t.clone()));
                        self.adopt(&else_value, &Some(t.clone()));
                        t
                    }
                }
            }
            NodeData::MatchExpr { .. } => self.infer_match_expr(node),
            NodeData::ErrorPropagate(_) => self.infer_propagate(node),
            NodeData::ExprStmt(e) => {
                let e = e.clone();
                self.infer(&e, None)
            }
            _ => t_any(),
        }
    }

    fn infer_propagate(&mut self, node: &N) -> AirType {
        // `expr?` : si `expr` est un Err, la fonction courante retourne l'erreur.
        let expr = match &node.borrow().data {
            NodeData::ErrorPropagate(e) => e.clone(),
            _ => unreachable!(),
        };
        let inner = self.infer(&expr, None);
        if inner.is("Any") {
            return t_any();
        }
        if !(inner.is("Result") && !inner.params.is_empty()) {
            self.type_err_node(node, format!("l'opérateur `?` s'applique à un `Result`, pas à `{inner}`"), Some("`?` propage l'erreur d'un `Result[T]` et donne la valeur `T`".into()), None);
            return inner;
        }
        let in_lambda = {
            let mut in_lambda = false;
            let mut s = Some(self.scope.clone());
            while let Some(cur) = s {
                in_lambda = in_lambda || cur.borrow().lambda_node.borrow().is_some();
                s = cur.borrow().parent.clone();
            }
            in_lambda
        };
        let decl = self.fun_ctx.as_ref().and_then(|c| c.declared.clone());
        match decl {
            Some(d) if d.is("Result") && !in_lambda => {
                node.borrow_mut().fun_ret = Some(d);
            }
            _ => {
                let hint = if !in_lambda {
                    "ajoutez `-> Result[Type]` à la fonction".to_string()
                } else {
                    "dans une fonction anonyme, utilisez `match` à la place".to_string()
                };
                self.type_err_node(node, "`?` n'est valide que dans une fonction qui retourne un `Result[...]`", Some(hint), None);
            }
        }
        inner.params[0].clone()
    }

    pub(super) fn check_pattern_pub(&mut self, pattern: &N, subj: &AirType) -> HashMap<String, AirType> {
        self.check_pattern(pattern, subj)
    }

    fn check_pattern(&mut self, pattern: &N, subj: &AirType) -> HashMap<String, AirType> {
        let kind = {
            let b = pattern.borrow();
            match &b.data {
                NodeData::Identifier(n) if n == "_" => {
                    drop(b);
                    pattern.borrow_mut().ty = Some(t_any());
                    return HashMap::new();
                }
                NodeData::ResultPattern { kind, var } => Some((kind.clone(), var.clone())),
                _ => None,
            }
        };
        if let Some((kind, var)) = kind {
            let t = if subj.is("Any") {
                t_any()
            } else if !(subj.is("Result") && !subj.params.is_empty()) {
                self.type_err_node(pattern, format!("le motif `{kind}(...)` ne s'applique qu'à un `Result`, pas à `{subj}`"), None, Some(kind.len()));
                return HashMap::new();
            } else if kind == "Ok" {
                subj.params[0].clone()
            } else {
                t_string()
            };
            pattern.borrow_mut().ty = Some(t.clone());
            if var == "_" {
                HashMap::new()
            } else {
                HashMap::from([(var, t)])
            }
        } else {
            let pt = self.infer(pattern, None);
            if subj.is("Result") {
                self.type_err_node(pattern, "un `Result` se teste avec `Ok(valeur)` et `Err(message)`", None, None);
            } else if matches!(
                &pattern.borrow().data,
                NodeData::IntLiteral(_) | NodeData::FloatLiteral(_) | NodeData::StringLiteral(_) | NodeData::BoolLiteral(_)
            ) && !self.assignable(&pt, subj)
                && !self.assignable(subj, &pt)
            {
                self.type_err_node(pattern, format!("ce motif est de type `{pt}` mais la valeur testée est de type `{subj}`"), None, None);
            }
            HashMap::new()
        }
    }

    pub(super) fn check_exhaustive_pub(&mut self, node: &N, subj: &AirType, pats: &[N], as_value: bool) {
        self.check_exhaustive(node, subj, pats, as_value)
    }

    fn check_exhaustive(&mut self, node: &N, subj: &AirType, pats: &[N], as_value: bool) {
        if pats.iter().any(|p| matches!(&p.borrow().data, NodeData::Identifier(n) if n == "_")) {
            return;
        }
        if subj.is("Result") {
            let kinds: HashSet<String> = pats
                .iter()
                .filter_map(|p| match &p.borrow().data {
                    NodeData::ResultPattern { kind, .. } => Some(kind.clone()),
                    _ => None,
                })
                .collect();
            for k in ["Ok", "Err"] {
                if !kinds.contains(k) {
                    self.type_err_node(node, format!("ce `match` ne couvre pas le cas `{k}(...)`"), Some("ajoutez la branche manquante, ou `_ => ...` pour tous les autres cas".into()), Some(5));
                    return;
                }
            }
        } else if as_value {
            let is_bool_total = subj.is("Bool")
                && {
                    let vals: HashSet<bool> = pats
                        .iter()
                        .filter_map(|p| match &p.borrow().data {
                            NodeData::BoolLiteral(v) => Some(*v),
                            _ => None,
                        })
                        .collect();
                    vals == HashSet::from([true, false])
                };
            if !is_bool_total {
                self.type_err_node(node, "un `match` utilisé comme valeur doit couvrir tous les cas", Some("ajoutez une dernière branche `_ => ...`".into()), Some(5));
            }
        }
    }

    fn infer_match_expr(&mut self, node: &N) -> AirType {
        let (subject, cases) = match &node.borrow().data {
            NodeData::MatchExpr { subject, cases } => (subject.clone(), cases.clone()),
            _ => unreachable!(),
        };
        let exp = node.borrow().expected.clone();
        let subj = self.infer(&subject, None);
        for (pattern, value) in &cases {
            let binds = self.check_pattern(pattern, &subj);
            let outer = self.scope.clone();
            self.scope = Scope::child(&outer, "match");
            for (name, t) in binds {
                self.scope.borrow().define_var(&name, t, SymKind::Local, false);
            }
            self.infer(value, exp.as_ref());
            self.scope = outer;
        }
        let pats: Vec<N> = cases.iter().map(|(p, _)| p.clone()).collect();
        self.check_exhaustive(node, &subj, &pats, true);
        if cases.is_empty() {
            self.type_err_node(node, "ce `match` n'a aucune branche", None, Some(5));
            return t_any();
        }
        let mut result = cases[0].1.borrow().ty.clone().unwrap_or_else(t_any);
        for (_, v) in &cases[1..] {
            let vt = v.borrow().ty.clone().unwrap_or_else(t_any);
            match self.merge(&result, &vt) {
                None => {
                    self.type_err_node(v, format!("les branches du `match` ont des types différents : `{result}` et `{vt}`"), None, None);
                    return t_any();
                }
                Some(m) => result = m,
            }
        }
        for (_, v) in &cases {
            self.adopt(v, &Some(result.clone()));
        }
        result
    }

    fn infer_lambda(&mut self, node: &N) -> AirType {
        let (params, body) = match &node.borrow().data {
            NodeData::Lambda { params, body } => (params.clone(), body.clone()),
            _ => unreachable!(),
        };
        let exp = node.borrow().expected.clone();
        let (exp_params, exp_ret): (Vec<AirType>, Option<AirType>) = match &exp {
            Some(e) if e.is("Fun") && !e.params.is_empty() => {
                let p = &e.params[..e.params.len() - 1];
                let r = e.params[e.params.len() - 1].clone();
                if p.len() != params.len() {
                    self.type_err_node(node, format!("cette fonction anonyme prend {} paramètre(s), mais {} sont attendus ici", params.len(), p.len()), None, Some(3));
                }
                (p.to_vec(), Some(r))
            }
            _ => (Vec::new(), None),
        };
        node.borrow_mut().captures = Vec::new();
        node.borrow_mut().uses_self = false;
        let outer = self.scope.clone();
        self.scope = Scope::child(&outer, "lambda");
        *self.scope.borrow().lambda_node.borrow_mut() = Some(node.clone());
        let mut ptypes = Vec::new();
        for (i, p) in params.iter().enumerate() {
            let t = if p.type_ann.is_some() {
                self.resolve_type(&p.type_ann)
            } else if i < exp_params.len() {
                exp_params[i].clone()
            } else {
                self.type_err_node(
                    &Node::new(NodeData::Identifier(p.name.clone()), p.line, p.column),
                    format!("le type du paramètre `{}` ne peut pas être déduit", p.name),
                    Some(format!("annotez-le : `fun({}: Int) => ...`", p.name)),
                    Some(p.name.chars().count()),
                );
                t_any()
            };
            self.scope
                .borrow()
                .define_var(&p.name, t.clone(), SymKind::Local, false);
            ptypes.push(t);
        }
        let ret = self.infer(&body, None);
        self.scope = outer;
        {
            let mut b = node.borrow_mut();
            if let NodeData::Lambda { params, .. } = &mut b.data {
                for (p, t) in params.iter_mut().zip(ptypes.iter()) {
                    p.ty = Some(t.clone());
                }
            }
        }
        let ret = match &exp_ret {
            Some(er) if !(er.is("Any") || er.is("Void")) && self.assignable(&ret, er) => er.clone(),
            _ => ret,
        };
        node.borrow_mut().ret_ty = Some(ret.clone());
        t_fun([ptypes, vec![ret]].concat())
    }

    fn note_capture(&mut self, name: &str, sym: &Symbol) {
        if sym.kind == SymKind::Global {
            return;
        }
        let mut s = Some(self.scope.clone());
        while let Some(cur) = s {
            let has = cur.borrow().syms.borrow().contains_key(name);
            if has {
                break;
            }
            let lam = cur.borrow().lambda_node.borrow().clone();
            if let Some(lam) = lam {
                if sym.kind == SymKind::Field {
                    lam.borrow_mut().uses_self = true;
                } else {
                    let ty = sym.narrow_from.clone().unwrap_or_else(|| sym.ty.clone());
                    let mut lb = lam.borrow_mut();
                    if !lb.captures.iter().any(|(n, _)| n == name) {
                        lb.captures.push((name.to_string(), ty));
                    }
                }
            }
            s = cur.borrow().parent.clone();
        }
    }

    fn note_self_use(&self) {
        let mut s = Some(self.scope.clone());
        while let Some(cur) = s {
            let lam = cur.borrow().lambda_node.borrow().clone();
            if let Some(lam) = lam {
                lam.borrow_mut().uses_self = true;
            }
            s = cur.borrow().parent.clone();
        }
    }

    fn common_ancestor(&self, a: &AirType, b: &AirType) -> Option<AirType> {
        let is_bp = Scope::resolve_typedef(&self.global_scope, &a.name)
            .map_or(false, |i| i.borrow().blueprint().is_some());
        if is_bp {
            for anc in self.bp_chain(&a.name) {
                let cand = AirType::new(&anc, vec![], a.optional);
                if self.assignable(b, &cand) && self.assignable(a, &cand) {
                    return Some(cand);
                }
            }
        }
        None
    }

    fn unify_elements(&mut self, elems: &[N], what: &str, want: Option<AirType>) -> AirType {
        if elems.is_empty() {
            return match want {
                Some(w) if !w.is("Any") => w,
                _ => t_any(),
            };
        }
        if let Some(w) = &want {
            if !w.is("Any") {
                for e in elems {
                    let t = self.infer(e, Some(w));
                    self.expect(e, &t, w, Some("les éléments de la liste doivent convenir au type annoncé".into()));
                }
                return w.clone();
            }
        }
        let mut result = self.infer(&elems[0], None);
        for e in &elems[1..] {
            let t = self.infer(e, None);
            if self.assignable(&t, &result) {
                continue;
            }
            if self.assignable(&result, &t) {
                result = t;
                continue;
            }
            match self.common_ancestor(&result, &t) {
                Some(common) => result = common,
                None => {
                    self.type_err_node(e, format!("élément de type `{t}` dans une {what} de `{result}`"), Some("tous les éléments doivent avoir le même type".into()), None);
                }
            }
        }
        result
    }

    fn infer_identifier(&mut self, node: &N) -> AirType {
        let name = match &node.borrow().data {
            NodeData::Identifier(n) => n.clone(),
            _ => unreachable!(),
        };
        if name == "_" {
            return t_any();
        }
        match Scope::resolve_symbol(&self.scope, &name) {
            Some(sym) => {
                node.borrow_mut().kind = Some(sym.kind);
                node.borrow_mut().narrow_from = sym.narrow_from.clone();
                self.note_capture(&name, &sym);
                sym.ty.clone()
            }
            None => {
                if let Some(finfo) = Scope::resolve_fun(&self.scope, &name) {
                    self.ensure_checked(&finfo);
                    node.borrow_mut().kind = Some(SymKind::Function);
                    let f = finfo.borrow();
                    return t_fun([
                        f.params.iter().map(|(_, t)| t.clone()).collect(),
                        vec![f.return_type.clone().unwrap_or_else(t_any)],
                    ]
                    .concat());
                }
                let all = Scope::all_var_names(&self.scope);
                let sugg = did_you_mean(&name, all);
                let b = node.borrow();
                let kw = self.kw_of(&b);
                self.errors.push(err_undefined_var(&name, kw.line, kw.column, &sugg, self.filename, self.source));
                t_any()
            }
        }
    }

    pub(super) fn binary_type(&mut self, op: &str, lt: &AirType, rt: &AirType, node: &N) -> AirType {
        if !matches!(op, "==" | "!=" | "and" | "or") {
            let sides = match &node.borrow().data {
                NodeData::BinaryOp { left, right, .. } => Some((left.clone(), right.clone())),
                NodeData::Assign { target, value, .. } => Some((target.clone(), value.clone())),
                _ => None,
            };
            if let Some((left, right)) = sides {
                for (side, t) in [(&left, lt), (&right, rt)] {
                    if t.optional && !(t.is("Any") || t.is("Null")) {
                        let who = match &side.borrow().data {
                            NodeData::Identifier(n) => format!("`{n}`"),
                            _ => "cette valeur".to_string(),
                        };
                        let len = match &side.borrow().data {
                            NodeData::Identifier(n) => Some(n.chars().count()),
                            _ => Some(1),
                        };
                        self.type_err_node(side, format!("{who} peut être null (`{t}`) : on ne peut pas l'utiliser ici"), Some("testez-la d'abord : `if x == null ... end` (puis `return`, `continue`...)".into()), len);
                        return if matches!(op, "<" | ">" | "<=" | ">=") {
                            t_bool()
                        } else {
                            t_any()
                        };
                    }
                }
            }
        }
        if lt.is("Any") || rt.is("Any") {
            return if matches!(op, "==" | "!=" | "<" | ">" | "<=" | ">=" | "and" | "or") {
                t_bool()
            } else {
                t_any()
            };
        }

        if matches!(op, "+" | "-" | "*" | "/" | "%") {
            if is_numeric(lt) && is_numeric(rt) {
                return if lt.is("Float") || rt.is("Float") {
                    t_float()
                } else {
                    t_int()
                };
            }
            if op == "+" && lt.is("String") && rt.is("String") {
                return t_string();
            }
            if op == "+" && (lt.is("String") || rt.is("String")) {
                let other = if lt.is("String") { rt } else { lt };
                self.type_err_node(node, format!("impossible d'ajouter `String` et `{other}` : AirLang ne convertit pas implicitement"), Some("utilisez l'interpolation, ex : \"texte {valeur}\"".into()), None);
                return t_string();
            }
            self.type_err_node(node, format!("l'opérateur `{op}` n'est pas défini pour `{lt}` et `{rt}`"), None, None);
            return t_any();
        }

        if matches!(op, "==" | "!=" | "<" | ">" | "<=" | ">=") && (lt.is("Fun") || rt.is("Fun")) {
            self.type_err_node(node, "on ne peut pas comparer des fonctions", Some("comparez plutôt leurs résultats".into()), None);
            return t_bool();
        }
        if matches!(op, "==" | "!=") {
            let ok = self.assignable(lt, rt) || self.assignable(rt, lt);
            if !ok {
                self.type_err_node(node, format!("impossible de comparer `{lt}` et `{rt}` avec `{op}`"), None, None);
            }
            return t_bool();
        }
        if matches!(op, "<" | ">" | "<=" | ">=") {
            if !((is_numeric(lt) && is_numeric(rt)) || (lt.is("String") && rt.is("String"))) {
                self.type_err_node(node, format!("l'opérateur `{op}` attend des nombres (ou deux String), pas `{lt}` et `{rt}`"), None, None);
            }
            return t_bool();
        }
        if matches!(op, "and" | "or") {
            for t in [lt, rt] {
                if !t.is("Bool") {
                    self.type_err_node(node, format!("`{op}` attend des Bool, mais reçoit `{t}`"), Some("utilisez une comparaison pour obtenir un Bool".into()), None);
                    break;
                }
            }
            return t_bool();
        }
        t_any()
    }

    // appels ──────────────────────────────────────────────────────────────────

    fn bind_args(&mut self, label: &str, info: &Rc<RefCell<FunInfo>>, node: &N, args: &[N], kwargs: &[(String, N)]) -> Vec<N> {
        let params: Vec<(String, AirType)> = info.borrow().params.clone();
        node.borrow_mut().param_types = params.iter().map(|(_, t)| t.clone()).collect();
        let mut resolved: HashMap<String, N> = HashMap::new();
        if args.len() > params.len() {
            let b = node.borrow();
            let kw = self.kw_of(&b);
            self.errors.push(err_wrong_arg_count(label, params.len(), args.len() + kwargs.len(), kw.line, kw.column, self.filename, self.source, kw.length));
            for a in args {
                self.infer(a, None);
            }
            for (_, v) in kwargs {
                self.infer(v, None);
            }
            return Vec::new();
        }
        for ((pname, _), a) in params.iter().zip(args.iter()) {
            resolved.insert(pname.clone(), a.clone());
        }
        let names: Vec<String> = params.iter().map(|(p, _)| p.clone()).collect();
        for (kname, v) in kwargs {
            if !names.contains(kname) {
                let near = did_you_mean(kname, names.clone());
                let hint = if near.is_empty() {
                    format!(
                        "paramètres : {}",
                        if names.is_empty() { "(aucun)".into() } else { names.join(", ") }
                    )
                } else {
                    format!(
                        "vouliez-vous dire {} ?",
                        near.iter().map(|n| format!("`{n}`")).collect::<Vec<_>>().join(" ou ")
                    )
                };
                self.type_err_node(v, format!("`{label}` n'a pas de paramètre `{kname}`"), Some(hint), Some(kname.chars().count()));
                self.infer(v, None);
            } else if resolved.contains_key(kname) {
                self.type_err_node(v, format!("le paramètre `{kname}` est fourni deux fois"), None, Some(kname.chars().count()));
            } else {
                resolved.insert(kname.clone(), v.clone());
            }
        }
        let mut out = Vec::new();
        for (pname, ptype) in &params {
            if let Some(a) = resolved.get(pname) {
                let a = a.clone();
                let at = self.infer(&a, Some(ptype));
                if at.is("Void") {
                    self.type_err_node(&a, "cette expression ne produit pas de valeur", None, None);
                } else {
                    self.expect(&a, &at, ptype, None);
                }
                out.push(a);
            } else if let Some(d) = info.borrow().defaults.get(pname) {
                let d = d.clone();
                if d.borrow().ty.is_none() {
                    self.infer(&d, None);
                }
                out.push(d);
            } else {
                self.type_err_node(node, format!("argument `{pname}` manquant dans l'appel à `{label}`"), Some(format!("fournissez `{pname}` (type `{ptype}`)")), None);
                return Vec::new();
            }
        }
        out
    }

    /// Appel d'une valeur de type `Fun[P..., R]`.
    fn infer_fun_value_call(&mut self, node: &N, ft: &AirType, label: &str) -> AirType {
        node.borrow_mut().is_fun_call = true;
        let (params, ret) = (
            ft.params[..ft.params.len() - 1].to_vec(),
            ft.params[ft.params.len() - 1].clone(),
        );
        let info = FunInfo::new(
            params.iter().enumerate().map(|(i, t)| (format!("arg{i}"), t.clone())).collect(),
            Some(ret.clone()),
            None,
            None,
        );
        let (args, kwargs) = match &node.borrow().data {
            NodeData::Call { args, kwargs, .. } => (args.clone(), kwargs.clone()),
            _ => unreachable!(),
        };
        let resolved = self.bind_args(label, &info, node, &args, &kwargs);
        node.borrow_mut().resolved = resolved;
        ret
    }

    fn infer_call(&mut self, node: &N) -> AirType {
        let (callee, args, kwargs) = match &node.borrow().data {
            NodeData::Call { callee, args, kwargs } => (callee.clone(), args.clone(), kwargs.clone()),
            _ => unreachable!(),
        };
        let callee_name = match &callee.borrow().data {
            NodeData::Identifier(n) => Some(n.clone()),
            _ => None,
        };
        let callee_name = match callee_name {
            Some(n) => n,
            None => {
                let ct = self.infer(&callee, None);
                if ct.is("Fun") && !ct.params.is_empty() {
                    return self.infer_fun_value_call(node, &ct, "fonction");
                }
                for a in &args {
                    self.infer(a, None);
                }
                if !ct.is("Any") {
                    self.type_err_node(node, format!("on ne peut pas appeler une valeur de type `{ct}`"), Some("seules les fonctions (`Fun[...]`) peuvent être appelées".into()), None);
                }
                return t_any();
            }
        };

        // variable de type Fun appelée
        if let Some(sym) = Scope::resolve_symbol(&self.scope, &callee_name) {
            if sym.ty.is("Fun") && !sym.ty.params.is_empty() {
                callee.borrow_mut().ty = Some(sym.ty.clone());
                callee.borrow_mut().kind = Some(sym.kind);
                self.note_capture(&callee_name, &sym);
                return self.infer_fun_value_call(node, &sym.ty, &callee_name);
            }
        }
        let info = Scope::resolve_fun(&self.scope, &callee_name);
        callee.borrow_mut().ty = Some(t_any());

        if info.is_none() {
            if let Some(bp) = &self.current_bp {
                let bp_name = bp.borrow().blueprint().unwrap().name.clone();
                if let Some((owner, minfo)) = self.find_method(&bp_name, &callee_name) {
                    node.borrow_mut().self_method = Some(owner);
                    self.note_self_use();
                    self.ensure_checked(&minfo);
                    let resolved = self.bind_args(&callee_name, &minfo, node, &args, &kwargs);
                    node.borrow_mut().resolved = resolved;
                    return minfo.borrow().return_type.clone().unwrap_or_else(t_any);
                }
            }
        }

        if info.is_none() && BUILTINS.contains(&callee_name.as_str()) {
            return self.infer_builtin(&callee_name, node, &args, &kwargs);
        }

        let info = match info {
            Some(i) => i,
            None => {
                let mut candidates = Scope::all_fun_names(&self.scope);
                candidates.extend(BUILTINS.iter().map(|s| s.to_string()));
                let sugg = did_you_mean(&callee_name, candidates);
                let b = callee.borrow();
                let kw = self.kw_of(&b);
                self.errors.push(err_undefined_fun(&callee_name, kw.line, kw.column, &sugg, self.filename, self.source));
                for a in &args {
                    self.infer(a, None);
                }
                return t_any();
            }
        };
        self.ensure_checked(&info);
        let resolved = self.bind_args(&callee_name, &info, node, &args, &kwargs);
        node.borrow_mut().resolved = resolved;
        let rt = info.borrow().return_type.clone();
        rt.unwrap_or_else(t_any)
    }

    fn infer_ok_err(&mut self, name: &str, node: &N, args: &[N], kwargs: &[(String, N)]) -> AirType {
        node.borrow_mut().builtin = Some(name.to_string());
        let exp = node.borrow().expected.clone();
        let exp_res = exp.as_ref().filter(|e| e.is("Result") && !e.params.is_empty()).cloned();
        if args.len() != 1 || !kwargs.is_empty() {
            let b = node.borrow();
            let kw = self.kw_of(&b);
            self.errors.push(err_wrong_arg_count(name, 1, args.len() + kwargs.len(), kw.line, kw.column, self.filename, self.source, kw.length));
            for a in args {
                self.infer(a, None);
            }
            return t_result(t_any());
        }
        let a = args[0].clone();
        node.borrow_mut().resolved = vec![a.clone()];
        if name == "Err" {
            let at = self.infer(&a, None);
            self.expect(&a, &at, &t_string(), Some("le message d'une erreur est une String".into()));
            return exp_res.unwrap_or_else(|| t_result(t_any()));
        }
        let want = exp_res.as_ref().and_then(|e| {
            if !e.params.is_empty() && !e.params[0].is("Any") {
                Some(e.params[0].clone())
            } else {
                None
            }
        });
        let at = self.infer(&a, want.as_ref());
        if at.is("Void") || at.is("Null") {
            self.type_err_node(&a, format!("`Ok(...)` attend une valeur, pas `{at}`"), None, None);
            return t_result(t_any());
        }
        if let Some(w) = &want {
            self.expect(&a, &at, w, None);
            return exp_res.unwrap();
        }
        t_result(at)
    }

    fn infer_builtin(&mut self, name: &str, node: &N, args: &[N], kwargs: &[(String, N)]) -> AirType {
        if name == "Ok" || name == "Err" {
            return self.infer_ok_err(name, node, args, kwargs);
        }
        node.borrow_mut().builtin = Some(name.to_string());
        for a in args {
            self.infer(a, None);
        }
        for (_, v) in kwargs {
            self.infer(v, None);
        }
        node.borrow_mut().resolved = args.to_vec();
        let arg_count_err = |tc: &mut Self, expected: usize| {
            let b = node.borrow();
            let kw = tc.kw_of(&b);
            tc.errors.push(err_wrong_arg_count(name, expected, args.len(), kw.line, kw.column, tc.filename, tc.source, kw.length));
        };
        match name {
            "print" | "echo" | "println" | "write" | "debug" | "info" | "warn" => {
                for a in args {
                    let is_void = a.borrow().ty.as_ref().map_or(false, |t| t.is("Void"));
                    if is_void {
                        self.type_err_node(a, "cette expression ne produit pas de valeur à afficher", None, None);
                    }
                }
                t_void()
            }
            "fail" => {
                if args.len() != 1 {
                    arg_count_err(self, 1);
                } else {
                    let at = args[0].borrow().ty.clone().unwrap_or_else(t_any);
                    self.expect(&args[0], &at, &t_string(), Some("`fail(\"message\")` prend un message".into()));
                }
                t_void()
            }
            "exit" => {
                if args.len() != 1 {
                    arg_count_err(self, 1);
                } else {
                    let at = args[0].borrow().ty.clone().unwrap_or_else(t_any);
                    self.expect(&args[0], &at, &t_int(), Some("`exit(0)` prend un code de sortie entier".into()));
                }
                t_void()
            }
            "assert" => {
                if args.len() != 1 && args.len() != 2 {
                    arg_count_err(self, 2);
                } else {
                    let at = args[0].borrow().ty.clone().unwrap_or_else(t_any);
                    self.expect(&args[0], &at, &t_bool(), Some("`assert(condition, \"message\")`".into()));
                    if args.len() == 2 {
                        let at = args[1].borrow().ty.clone().unwrap_or_else(t_any);
                        self.expect(&args[1], &at, &t_string(), Some("le message est une String".into()));
                    }
                }
                t_void()
            }
            "assert_eq" => {
                if args.len() != 2 {
                    arg_count_err(self, 2);
                } else {
                    let at = args[0].borrow().ty.clone().unwrap_or_else(t_any);
                    let bt = args[1].borrow().ty.clone().unwrap_or_else(t_any);
                    let ok = (at == bt && matches!(at.name.as_str(), "Int" | "Float" | "Bool" | "String"))
                        || (at.is("Int") && bt.is("Float"))
                        || (at.is("Float") && bt.is("Int"));
                    if !ok {
                        self.type_err_node(&args[0], format!("`assert_eq` compare deux valeurs de même type simple (Int, Float, Bool, String), pas `{at}` et `{bt}`"), Some("comparez les champs un par un, ou utilisez `assert(a == b)`".into()), None);
                    }
                }
                t_void()
            }
            "len" | "str" | "int" | "float" => {
                if args.len() != 1 {
                    arg_count_err(self, 1);
                } else if name == "len" {
                    let at = args[0].borrow().ty.clone().unwrap_or_else(t_any);
                    if !(at.is("String") || at.is("List") || at.is("Map") || at.is("Any")) {
                        self.type_err_node(&args[0], format!("`len` attend une String, une List ou une Map, pas `{at}`"), None, None);
                    }
                }
                match name {
                    "len" | "int" => t_int(),
                    "str" => t_string(),
                    _ => t_float(),
                }
            }
            _ => t_result(t_any()),
        }
    }

    fn infer_list_hof(&mut self, node: &N, lst: &AirType) -> AirType {
        let elem = lst.params[0].clone();
        let (method, args, kwargs) = match &node.borrow().data {
            NodeData::MethodCall { method, args, kwargs, .. } => (method.clone(), args.clone(), kwargs.clone()),
            _ => unreachable!(),
        };
        node.borrow_mut().owner = Some("List".into());
        let want = if method == "reduce" { 2 } else { 1 };
        if args.len() != want || !kwargs.is_empty() {
            let b = node.borrow();
            let kw = self.kw_of(&b);
            self.errors.push(err_wrong_arg_count(&method, want, args.len() + kwargs.len(), kw.line, kw.column, self.filename, self.source, kw.length));
            for a in &args {
                self.infer(a, None);
            }
            return t_any();
        }
        if method == "reduce" {
            let acc = self.infer(&args[0], None);
            if acc.is("Null") || acc.is("Any") || acc.is("Void") || acc.optional {
                self.type_err_node(&args[0], format!("la valeur initiale de `reduce` doit avoir un type précis, pas `{acc}`"), None, None);
                self.infer(&args[1], None);
                return t_any();
            }
            let want_t = t_fun(vec![acc.clone(), elem.clone(), acc.clone()]);
            let ft = self.infer(&args[1], Some(&want_t));
            self.expect(&args[1], &ft, &want_t, Some(format!("la fonction reçoit (accumulateur: {acc}, élément: {elem}) et retourne {acc}")));
            node.borrow_mut().param_types = vec![acc.clone(), want_t];
            node.borrow_mut().resolved = args.clone();
            return acc;
        }
        let exp_ret = match method.as_str() {
            "map" | "each" => t_any(),
            _ => t_bool(),
        };
        let ft = self.infer(&args[0], Some(&t_fun(vec![elem.clone(), exp_ret])));
        if !(ft.is("Fun") && ft.params.len() == 2) {
            if !ft.is("Any") {
                self.type_err_node(&args[0], format!("`{method}` attend une fonction à 1 paramètre, pas `{ft}`"), Some(format!("ex : `{method}(fun(x) => ...)`")), None);
            }
            return t_any();
        }
        if !self.assignable(&elem, &ft.params[0]) {
            self.type_err_node(&args[0], format!("cette fonction prend un `{}`, mais les éléments sont des `{elem}`", ft.params[0]), None, None);
        }
        let ret = ft.params[1].clone();
        if matches!(method.as_str(), "filter" | "any" | "all") && !(ret.is("Bool") || ret.is("Any")) {
            self.type_err_node(&args[0], format!("la fonction de `{method}` doit retourner un Bool, pas `{ret}`"), Some("utilisez une comparaison, ex : `fun(x) => x > 0`".into()), None);
        }
        node.borrow_mut().param_types = vec![ft.clone()];
        node.borrow_mut().resolved = vec![args[0].clone()];
        match method.as_str() {
            "map" => {
                if ret.is("Void") || ret.is("Any") {
                    self.type_err_node(&args[0], "la fonction de `map` doit retourner une valeur", None, None);
                    return t_any();
                }
                t_list(ret)
            }
            "filter" => lst.clone(),
            "each" => t_void(),
            "any" | "all" => t_bool(),
            _ => t_any(),
        }
    }

    fn infer_method_call(&mut self, node: &N) -> AirType {
        let (obj, method, args, kwargs) = match &node.borrow().data {
            NodeData::MethodCall { obj, method, args, kwargs } => (obj.clone(), method.clone(), args.clone(), kwargs.clone()),
            _ => unreachable!(),
        };
        let obj_t = self.infer(&obj, None);
        if obj_t.is("Void") {
            self.type_err_node(node, format!("impossible d'appeler `.{method}()` : l'expression précédente ne produit aucune valeur"), Some("une ligne qui commence par `.` continue l'expression de la ligne précédente ; écrivez l'objet en entier sur cette ligne".into()), Some(method.chars().count()));
            for a in &args {
                if !matches!(&a.borrow().data, NodeData::Lambda { .. }) {
                    self.infer(a, None);
                }
            }
            return t_any();
        }
        let hof = obj_t.is("List") && !obj_t.params.is_empty() && LIST_HOF.contains(&method.as_str());
        if !hof {
            for a in &args {
                if !matches!(&a.borrow().data, NodeData::Lambda { .. }) {
                    self.infer(a, None);
                }
            }
            for (_, v) in &kwargs {
                if !matches!(&v.borrow().data, NodeData::Lambda { .. }) {
                    self.infer(v, None);
                }
            }
        }
        if hof {
            return self.infer_list_hof(node, &obj_t);
        }

        if obj_t.optional && !(obj_t.is("Any") || obj_t.is("Null")) {
            let name = match &obj.borrow().data {
                NodeData::Identifier(n) => n.clone(),
                _ => "valeur".to_string(),
            };
            let b = obj.borrow();
            let kw = self.kw_of(&b);
            self.errors.push(err_null_access(&name, kw.line, kw.column, self.filename, self.source, kw.length));
        }

        if obj_t.is("Result") && !obj_t.params.is_empty() {
            let t = obj_t.params[0].clone();
            let table: Vec<(&str, Vec<AirType>, AirType)> = vec![
                ("is_ok", vec![], t_bool()),
                ("is_err", vec![], t_bool()),
                ("unwrap", vec![], t.clone()),
                ("unwrap_or", vec![t.clone()], t.clone()),
                ("message", vec![], t_string()),
            ];
            match table.iter().find(|(m, _, _)| *m == method) {
                None => {
                    self.type_err_node(node, format!("`{obj_t}` n'a pas de méthode `{method}`"), Some(format!("méthodes : {} ; ou utilisez `match` avec Ok/Err", table.iter().map(|(m, _, _)| *m).collect::<Vec<_>>().join(", "))), Some(method.chars().count()));
                    t_any()
                }
                Some((_, params, ret)) => {
                    node.borrow_mut().owner = Some("Result".into());
                    let info = FunInfo::new(
                        params.iter().enumerate().map(|(i, pt)| (format!("arg{i}"), pt.clone())).collect(),
                        Some(ret.clone()),
                        None,
                        None,
                    );
                    let resolved = self.bind_args(&method, &info, node, &args, &kwargs);
                    node.borrow_mut().resolved = resolved;
                    ret.clone()
                }
            }
        } else if obj_t.is("String") {
            let table = string_methods();
            match table.iter().find(|(m, _, _)| *m == method) {
                None => {
                    self.type_err_node(node, format!("`String` n'a pas de méthode `{method}`"), Some(format!("méthodes : {}", table.iter().map(|(m, _, _)| *m).collect::<Vec<_>>().join(", "))), Some(method.chars().count()));
                    t_any()
                }
                Some((_, params, ret)) => {
                    node.borrow_mut().owner = Some("String".into());
                    let info = FunInfo::new(
                        params.iter().enumerate().map(|(i, pt)| (format!("arg{i}"), pt.clone())).collect(),
                        Some(ret.clone()),
                        None,
                        None,
                    );
                    let resolved = self.bind_args(&method, &info, node, &args, &kwargs);
                    node.borrow_mut().resolved = resolved;
                    ret.clone()
                }
            }
        } else if (obj_t.is("List") || obj_t.is("Map")) && !obj_t.params.is_empty() {
            let table = if obj_t.is("List") {
                list_methods(&obj_t.params[0])
            } else {
                map_methods(&obj_t.params[0], &obj_t.params[1])
            };
            match table.iter().find(|(m, _, _)| *m == method) {
                None => {
                    let names: Vec<String> = table.iter().map(|(m, _, _)| m.to_string()).collect();
                    let near = did_you_mean(&method, names);
                    let extra = if method == "join" && obj_t.is("List") {
                        " ; `join` n'existe que pour `List[String]`"
                    } else {
                        ""
                    };
                    let hint = if near.is_empty() {
                        format!("méthodes : {}{extra}", table.iter().map(|(m, _, _)| *m).collect::<Vec<_>>().join(", "))
                    } else {
                        format!("vouliez-vous dire {} ?{extra}", near.iter().map(|n| format!("`{n}`")).collect::<Vec<_>>().join(" ou "))
                    };
                    self.type_err_node(node, format!("`{obj_t}` n'a pas de méthode `{method}`"), Some(hint), Some(method.chars().count()));
                    t_any()
                }
                Some((_, params, ret)) => {
                    node.borrow_mut().owner = Some(obj_t.name.clone());
                    if method == "sort"
                        && !(obj_t.params[0].is("Int") || obj_t.params[0].is("Float") || obj_t.params[0].is("String"))
                    {
                        self.type_err_node(node, format!("on ne peut trier que des `Int`, `Float` ou `String`, pas `{}`", obj_t.params[0]), None, Some(4));
                    }
                    let info = FunInfo::new(
                        params.iter().enumerate().map(|(i, pt)| (format!("arg{i}"), pt.clone())).collect(),
                        Some(ret.clone()),
                        None,
                        None,
                    );
                    let resolved = self.bind_args(&method, &info, node, &args, &kwargs);
                    node.borrow_mut().resolved = resolved;
                    ret.clone()
                }
            }
        } else {
            let info = Scope::resolve_typedef(&self.global_scope, &obj_t.name);
            if let Some(info) = info {
                let is_bp = info.borrow().blueprint().is_some();
                let is_tr = info.borrow().trait_().is_some();
                if is_bp {
                    return self.infer_blueprint_method(node, &obj_t, &method, &args, &kwargs);
                }
                if is_tr {
                    let minfo = info.borrow().trait_().unwrap().methods.get(&method).cloned();
                    return match minfo {
                        None => {
                            self.type_err_node(node, format!("le trait `{}` n'a pas de méthode `{method}`", obj_t.name), None, None);
                            t_any()
                        }
                        Some(minfo) => {
                            node.borrow_mut().owner = Some(obj_t.name.clone());
                            let resolved = self.bind_args(&method, &minfo, node, &args, &kwargs);
                            node.borrow_mut().resolved = resolved;
                            minfo.borrow().return_type.clone().unwrap_or_else(t_void)
                        }
                    };
                }
            }
            if matches!(obj_t.name.as_str(), "Int" | "Float" | "Bool" | "Fun" | "Null") {
                self.type_err_node(node, format!("`{obj_t}` n'a pas de méthode `{method}`"), Some("les types `Int`, `Float` et `Bool` n'ont pas de méthodes ; utilisez `str(x)` pour convertir en texte".into()), Some(method.chars().count()));
            }
            t_any()
        }
    }

    fn infer_blueprint_method(&mut self, node: &N, obj_t: &AirType, method: &str, args: &[N], kwargs: &[(String, N)]) -> AirType {
        match self.find_method(&obj_t.name, method) {
            None => {
                let mut methods = Vec::new();
                for b in self.bp_chain(&obj_t.name) {
                    if let Some(bi) = Scope::resolve_typedef(&self.global_scope, &b) {
                        if let Some(bp) = bi.borrow().blueprint() {
                            methods.extend(bp.methods.keys().cloned());
                        }
                    }
                }
                let near = did_you_mean(method, methods);
                let hint = if near.is_empty() {
                    None
                } else {
                    Some(format!(
                        "vouliez-vous dire {} ?",
                        near.iter().map(|n| format!("`{n}`")).collect::<Vec<_>>().join(" ou ")
                    ))
                };
                self.type_err_node(node, format!("`{}` n'a pas de méthode `{method}`", obj_t.name), hint, Some(method.chars().count()));
                t_any()
            }
            Some((owner, minfo)) => {
                node.borrow_mut().owner = Some(owner);
                self.ensure_checked(&minfo);
                let resolved = self.bind_args(method, &minfo, node, args, kwargs);
                node.borrow_mut().resolved = resolved;
                minfo.borrow().return_type.clone().unwrap_or_else(t_any)
            }
        }
    }

    fn infer_new(&mut self, node: &N) -> AirType {
        let (blueprint, kwargs) = match &node.borrow().data {
            NodeData::NewInstance { blueprint, kwargs } => (blueprint.clone(), kwargs.clone()),
            _ => unreachable!(),
        };
        let info = Scope::resolve_typedef(&self.global_scope, &blueprint);
        let is_bp = info.as_ref().map_or(false, |i| i.borrow().blueprint().is_some());
        if !is_bp {
            let b = node.borrow();
            let kw = self.kw_of(&b);
            self.errors.push(err_undefined_blueprint(&blueprint, kw.line, kw.column, self.filename, self.source, blueprint.chars().count()));
            for (_, v) in &kwargs {
                self.infer(v, None);
            }
            return t_any();
        }
        let fields = self.all_fields(&blueprint);
        let defaults = self.all_defaults(&blueprint);
        let mut given: HashMap<String, N> = HashMap::new();
        for (fname, v) in &kwargs {
            let vt = self.infer(v, fields.get(fname));
            if !fields.contains_key(fname) {
                let near = did_you_mean(fname, fields.keys().cloned().collect());
                let hint = if near.is_empty() {
                    let mut ks: Vec<&String> = fields.keys().collect();
                    ks.sort();
                    format!("champs : {}", if ks.is_empty() { "(aucun)".into() } else { ks.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", ") })
                } else {
                    format!("vouliez-vous dire {} ?", near.iter().map(|n| format!("`{n}`")).collect::<Vec<_>>().join(" ou "))
                };
                self.type_err_node(v, format!("`{blueprint}` n'a pas de champ `{fname}`"), Some(hint), Some(fname.chars().count()));
            } else if given.contains_key(fname) {
                self.type_err_node(v, format!("le champ `{fname}` est fourni deux fois"), None, Some(fname.chars().count()));
            } else {
                self.expect(v, &vt, &fields[fname], None);
                given.insert(fname.clone(), v.clone());
            }
        }
        let mut resolved: Vec<(String, N)> = Vec::new();
        for (fname, ftype) in self.all_fields_ordered(&blueprint) {
            if let Some(g) = given.get(&fname) {
                resolved.push((fname, g.clone()));
            } else if let Some(d) = defaults.get(&fname) {
                let d = d.clone();
                if d.borrow().ty.is_none() {
                    let key = Rc::as_ptr(&d) as *const u8 as usize;
                    if self.defaults_in_progress.contains(&key) {
                        self.type_err_node(node, format!("la valeur par défaut du champ `{fname}` crée un `{blueprint}` : récursion infinie"), Some("donnez au champ une autre valeur par défaut, ou rendez-le optionnel (`T?`)".into()), None);
                        return t_any();
                    }
                    self.defaults_in_progress.insert(key);
                    self.infer(&d, None);
                    self.defaults_in_progress.remove(&key);
                }
                resolved.push((fname, d));
            } else if ftype.optional {
                let n = Node::new(NodeData::NullLiteral, node.borrow().line, node.borrow().column);
                n.borrow_mut().ty = Some(t_null());
                resolved.push((fname, n));
            } else {
                self.type_err_node(node, format!("le champ `{fname}` de `{blueprint}` est requis"), Some(format!("ajoutez `{fname}: ...` dans `{blueprint}.new(...)`")), Some(blueprint.chars().count()));
            }
        }
        node.borrow_mut().resolved = resolved.iter().map(|(_, n)| n.clone()).collect();
        node.borrow_mut().param_types = resolved.iter().map(|(n, _)| fields[n].clone()).collect();
        AirType::new(&blueprint, vec![], false)
    }

    fn all_fields_ordered(&self, bp_name: &str) -> Vec<(String, AirType)> {
        let mut out = Vec::new();
        let mut seen = HashSet::new();
        for name in self.bp_chain(bp_name).into_iter().rev() {
            if let Some(info) = Scope::resolve_typedef(&self.global_scope, &name) {
                if let Some(bp) = info.borrow().blueprint() {
                    for k in bp.field_order.clone() {
                        if seen.insert(k.clone()) {
                            if let Some(v) = bp.fields.get(&k) {
                                out.push((k.clone(), v.clone()));
                            }
                        }
                    }
                }
            }
        }
        out
    }

    fn infer_member(&mut self, node: &N) -> AirType {
        let (obj, member) = match &node.borrow().data {
            NodeData::MemberAccess { obj, member } => (obj.clone(), member.clone()),
            _ => unreachable!(),
        };
        let obj_t = self.infer(&obj, None);
        if obj_t.is("Any") {
            return t_any();
        }
        if obj_t.optional {
            let name = match &obj.borrow().data {
                NodeData::Identifier(n) => n.clone(),
                _ => "valeur".to_string(),
            };
            let b = obj.borrow();
            let kw = self.kw_of(&b);
            self.errors.push(err_null_access(&name, kw.line, kw.column, self.filename, self.source, kw.length));
        }
        let info = Scope::resolve_typedef(&self.global_scope, &obj_t.name);
        if let Some(info) = info {
            if info.borrow().blueprint().is_some() {
                let fields = self.all_fields(&obj_t.name);
                if fields.contains_key(&member) {
                    node.borrow_mut().owner = Some(obj_t.name.clone());
                    return fields[&member].clone();
                }
                let near = did_you_mean(&member, fields.keys().cloned().collect());
                let hint = if near.is_empty() {
                    let mut ks: Vec<&String> = fields.keys().collect();
                    ks.sort();
                    format!("champs : {}", if ks.is_empty() { "(aucun)".into() } else { ks.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", ") })
                } else {
                    format!("vouliez-vous dire {} ?", near.iter().map(|n| format!("`{n}`")).collect::<Vec<_>>().join(" ou "))
                };
                self.type_err_node(node, format!("`{}` n'a pas de champ `{member}`", obj_t.name), Some(hint), Some(member.chars().count()));
                return t_any();
            }
        }
        if obj_t.is("String") && member == "length" {
            return t_int();
        }
        if obj_t.is("Error") {
            if member != "message" {
                self.type_err_node(node, format!("`Error` n'a pas de champ `{member}`"), Some("le seul champ est `message`".into()), Some(member.chars().count()));
                return t_any();
            }
            node.borrow_mut().owner = Some("Error".into());
            return t_string();
        }
        t_any()
    }
}
