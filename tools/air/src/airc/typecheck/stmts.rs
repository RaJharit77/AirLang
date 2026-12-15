//! Type checker — vérification des instructions (portage de `type_checker.py`, 2e partie).

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use super::super::ast::*;
use super::super::errors::*;
use super::*;

impl<'a> TypeChecker<'a> {
    pub(super) fn check_stmts(&mut self, stmts: &[N]) {
        for s in stmts {
            self.check_stmt(s);
            let facts = {
                let b = s.borrow();
                match &b.data {
                    NodeData::IfStmt { condition, elif_clauses, then_body, else_body } => {
                        let (t_true, t_false) = self.null_facts(condition);
                        if elif_clauses.is_empty() && self.always_exits(then_body) && else_body.is_empty() {
                            Some(t_false)
                        } else if elif_clauses.is_empty()
                            && !else_body.is_empty()
                            && self.always_exits(else_body)
                            && !self.always_exits(then_body)
                        {
                            Some(t_true)
                        } else {
                            None
                        }
                    }
                    _ => None,
                }
            };
            if let Some(names) = facts {
                self.narrow(&names);
            }
        }
    }

    pub(super) fn check_stmt(&mut self, node: &N) {
        let is = |n: &N, p: fn(&NodeData) -> bool| matches!(&n.borrow().data, d if p(d));
        let is_var = is(node, |d| matches!(d, NodeData::VarDecl { .. }));
        let is_assign = is(node, |d| matches!(d, NodeData::Assign { .. }));
        let is_fun = is(node, |d| matches!(d, NodeData::FunDecl(_)));
        let is_bp = is(node, |d| matches!(d, NodeData::BlueprintDecl(_)));
        let is_if = is(node, |d| matches!(d, NodeData::IfStmt { .. }));
        let is_unless = is(node, |d| matches!(d, NodeData::UnlessStmt { .. }));
        let is_while = is(node, |d| matches!(d, NodeData::WhileStmt { .. }));
        let is_break = is(node, |d| matches!(d, NodeData::Break));
        let is_continue = is(node, |d| matches!(d, NodeData::Continue));
        let is_for = is(node, |d| matches!(d, NodeData::ForStmt { .. }));
        let is_match = is(node, |d| matches!(d, NodeData::MatchStmt { .. }));
        let is_try = is(node, |d| matches!(d, NodeData::TryCatch { .. }));
        let is_return = is(node, |d| matches!(d, NodeData::Return { .. }));
        let is_expr = is(node, |d| matches!(d, NodeData::ExprStmt(_)));
        let is_export = is(node, |d| matches!(d, NodeData::ExportDecl(_)));

        if is_var {
            self.check_var_decl(node);
        } else if is_assign {
            self.check_assign(node);
        } else if is_fun {
            let info = self
                .infos
                .get(&(Rc::as_ptr(node) as *const u8 as usize))
                .cloned();
            let info = match info {
                Some(i) => i,
                None => {
                    let info = self.make_info(node, None);
                    let name = node.name_of();
                    self.scope.borrow().funs.borrow_mut().insert(name, info.clone());
                    info
                }
            };
            self.check_fun(&info);
        } else if is_bp {
            self.check_blueprint(node);
        } else if is_if {
            self.check_if(node);
        } else if is_unless {
            let (cond, body) = match &node.borrow().data {
                NodeData::UnlessStmt { condition, body } => (condition.clone(), body.clone()),
                _ => unreachable!(),
            };
            self.expect_bool(&cond, "la condition de `unless`");
            self.check_block(&body, "unless", HashSet::new());
        } else if is_while {
            let (cond, body) = match &node.borrow().data {
                NodeData::WhileStmt { condition, body } => (condition.clone(), body.clone()),
                _ => unreachable!(),
            };
            self.expect_bool(&cond, "la condition de `while`");
            self.loop_depth += 1;
            self.check_block(&body, "while", HashSet::new());
            self.loop_depth -= 1;
        } else if is_break || is_continue {
            if self.loop_depth == 0 {
                let word = if is_break { "break" } else { "continue" };
                self.type_err_node(node, format!("`{word}` en dehors d'une boucle"), Some(format!("`{word}` n'est valide que dans un `while` ou un `for`")), Some(word.len()));
            }
        } else if is_for {
            self.check_for(node);
        } else if is_match {
            self.check_match(node);
        } else if is_try {
            self.check_try_catch(node);
        } else if is_return {
            self.check_return(node);
        } else if is_expr {
            let expr = match &node.borrow().data {
                NodeData::ExprStmt(e) => e.clone(),
                _ => unreachable!(),
            };
            self.infer(&expr, None);
        } else if is_export {
            let inner = unwrap_export(node);
            self.check_stmt(&inner);
        }
        // ImportDecl / TraitDecl : rien à vérifier
    }

    fn check_var_decl(&mut self, node: &N) {
        let (name, type_ann, value, is_const, line, column) = match &node.borrow().data {
            NodeData::VarDecl { name, type_ann, value, is_const } => {
                (name.clone(), type_ann.clone(), value.clone(), *is_const, node.borrow().line, node.borrow().column)
            }
            _ => return,
        };
        let ann = type_ann.as_ref().map(|a| self.resolve_type(&Some(a.clone())));
        let mut val = match &value {
            Some(v) => Some(self.infer(v, ann.as_ref())),
            None => None,
        };
        if let Some(vt) = &val {
            if vt.is("Void") {
                if let Some(v) = &value {
                    self.type_err_node(v, "cette expression ne produit pas de valeur", None, None);
                }
                val = Some(t_any());
            }
        }
        if let (Some(a), Some(v), Some(vnode)) = (&ann, &val, &value) {
            self.expect(vnode, v, a, None);
        }
        let mut declared = ann.clone().or(val.clone()).unwrap_or_else(t_any);
        let kw = Kw { line, column, length: name.chars().count() };
        if ann.is_none() && untyped_collection(&declared) {
            self.err_at(kw, format!("impossible de déduire le type des éléments de `{name}`"), Some(format!("annotez-le, ex : `{name}: List[Int] = []`")));
        }
        if declared.is("Null") && ann.is_none() {
            self.err_at(kw, format!("impossible de déduire le type de `{name}` à partir de `null`"), Some(format!("annotez le type, ex : `{name}: String? = null`")));
            declared = t_any();
        }
        let dup = self
            .scope
            .borrow()
            .syms
            .borrow()
            .get(&name)
            .map_or(false, |s| s.kind != SymKind::Field);
        if dup {
            self.err_at(kw, format!("la variable `{name}` est déjà déclarée dans ce bloc"), Some("supprimez la déclaration en double ou utilisez un autre nom".into()));
        }
        let kind = if self.scope.borrow().parent.is_none() {
            SymKind::Global
        } else {
            SymKind::Local
        };
        self.scope.borrow().define_var(&name, declared.clone(), kind, is_const);
        node.borrow_mut().var_type = Some(declared);
        node.borrow_mut().kind = Some(kind);
    }

    fn check_assign(&mut self, node: &N) {
        let (target, op, value) = match &node.borrow().data {
            NodeData::Assign { target, op, value } => (target.clone(), op.clone(), value.clone()),
            _ => return,
        };
        let expected = match (&value.borrow().data, &target.borrow().data) {
            (NodeData::Lambda { .. }, NodeData::Identifier(name)) => {
                Scope::resolve_symbol(&self.scope, name).map(|s| s.ty)
            }
            _ => None,
        };
        let mut val = self.infer(&value, expected.as_ref());
        if val.is("Void") {
            self.type_err_node(&value, "cette expression ne produit pas de valeur", None, None);
            val = t_any();
        }
        node.borrow_mut().declares = false;

        let target_is_ident = matches!(&target.borrow().data, NodeData::Identifier(_));
        let target_is_access = matches!(&target.borrow().data, NodeData::MemberAccess { .. } | NodeData::IndexAccess { .. });
        if target_is_ident {
            let tname = match &target.borrow().data {
                NodeData::Identifier(n) => n.clone(),
                _ => unreachable!(),
            };
            {
                let sym = Scope::resolve_symbol(&self.scope, &tname);
                match sym {
                    None => {
                        if op != "=" {
                            let all = Scope::all_var_names(&self.scope);
                            let sugg = did_you_mean(&tname, all);
                            let b = target.borrow();
                            let kw = self.kw_of(&b);
                            self.errors.push(err_undefined_var(&tname, kw.line, kw.column, &sugg, self.filename, self.source));
                            target.borrow_mut().ty = Some(t_any());
                            return;
                        }
                        if val.is("Null") {
                            self.type_err_node(&target, format!("impossible de déduire le type de `{tname}` à partir de `null`"), Some(format!("annotez le type, ex : `{tname}: String? = null`")), None);
                            val = t_any();
                        }
                        if untyped_collection(&val) {
                            self.type_err_node(&target, format!("impossible de déduire le type des éléments de `{tname}`"), Some(format!("annotez-le, ex : `{tname}: List[Int] = []`")), Some(tname.chars().count()));
                        }
                        let kind = if self.scope.borrow().parent.is_none() {
                            SymKind::Global
                        } else {
                            SymKind::Local
                        };
                        self.scope.borrow().define_var(&tname, val.clone(), kind, false);
                        node.borrow_mut().declares = true;
                        target.borrow_mut().ty = Some(val.clone());
                        target.borrow_mut().kind = Some(kind);
                        node.borrow_mut().target_type = Some(val.clone());
                    }
                    Some(sym) => {
                        if sym.const_ {
                            self.type_err_node(&target, format!("impossible de modifier la constante `{tname}`"), Some("déclarez-la sans `const` si elle doit changer".into()), None);
                        }
                        target.borrow_mut().ty = Some(sym.ty.clone());
                        target.borrow_mut().kind = Some(sym.kind);
                        node.borrow_mut().target_type = Some(sym.ty.clone());
                        self.check_compound(node, &sym.ty, &val);
                    }
                }
            }
        } else if target_is_access {
            let target_t = self.infer(&target, None);
            node.borrow_mut().target_type = Some(target_t.clone());
            self.check_compound(node, &target_t, &val);
        } else {
            self.type_err_node(&target, "cible d'affectation invalide", None, None);
        }
    }

    fn check_compound(&mut self, node: &N, target_t: &AirType, val: &AirType) {
        let op = match &node.borrow().data {
            NodeData::Assign { op, .. } => op.clone(),
            _ => return,
        };
        if op == "=" {
            let value = match &node.borrow().data {
                NodeData::Assign { value, .. } => value.clone(),
                _ => unreachable!(),
            };
            self.expect(&value, val, target_t, None);
            return;
        }
        let bin_op = op[..op.len() - 1].to_string();
        let (target, value) = match &node.borrow().data {
            NodeData::Assign { target, value, .. } => (target.clone(), value.clone()),
            _ => unreachable!(),
        };
        let res = self.binary_type(&bin_op, target_t, val, node);
        self.expect(&value, &res, target_t, None);
        let _ = target;
    }

    // fonctions ───────────────────────────────────────────────────────────────

    pub(super) fn check_fun(&mut self, info: &Rc<RefCell<FunInfo>>) {
        if info.borrow().checked {
            return;
        }
        if info.borrow().in_progress {
            let node = info.borrow().decl.clone().unwrap();
            let name = node.name_of();
            let b = node.borrow();
            let kw = self.kw_of(&b);
            self.err_at(kw, format!("le type de retour de `{name}` ne peut pas être déduit (récursion)"), Some(format!("annotez-le : `fun {name}(...) -> Int`")));
            info.borrow_mut().return_type = Some(t_any());
            return;
        }
        info.borrow_mut().in_progress = true;

        let node = info.borrow().decl.clone().unwrap();
        let (name, params_data, body, decorators) = {
            let b = node.borrow();
            match &b.data {
                NodeData::FunDecl(f) => (f.name.clone(), f.params.clone(), f.body.clone(), f.decorators.clone()),
                _ => return,
            }
        };
        let saved_scope = self.scope.clone();
        let saved_fun_ctx = std::mem::replace(&mut self.fun_ctx, None);
        let saved_bp = self.current_bp.clone();
        let saved_loop = self.loop_depth;
        self.loop_depth = 0;

        let bp = match &info.borrow().owner {
            Some(owner) => Scope::resolve_typedef(&self.global_scope, owner).filter(|t| t.borrow().blueprint().is_some()),
            None => None,
        };
        self.current_bp = bp.clone();
        self.scope = Scope::child(&self.global_scope, &name);
        if let Some(b) = &bp {
            let bname = b.borrow().blueprint().unwrap().name.clone();
            for (fname, ftype) in self.all_fields(&bname) {
                self.scope
                    .borrow()
                    .define_var(&fname, ftype, SymKind::Field, false);
            }
        }
        for p in &params_data {
            self.scope
                .borrow()
                .define_var(&p.name, p.ty.clone().unwrap_or_else(t_any), SymKind::Local, false);
            if let Some(d) = &p.default {
                let dt = self.infer(d, None);
                self.expect(d, &dt, &p.ty.clone().unwrap_or_else(t_any), None);
            }
        }

        let declared = info.borrow().return_type.clone();
        self.fun_ctx = Some(FunCtx { declared: declared.clone(), returns: Vec::new(), name: name.clone() });
        self.check_stmts(&body);

        // type de retour déduit
        if info.borrow().return_type.is_none() {
            let ctx = self.fun_ctx.take().unwrap();
            let unified = self.unify_returns(&ctx, &name);
            info.borrow_mut().return_type = Some(unified);
            self.fun_ctx = Some(ctx);
        }
        let ret = info.borrow().return_type.clone().unwrap();
        let native = decorators.iter().any(|d| d.starts_with("native:"));
        if !native && !(ret.is("Void") || ret.is("Any")) && !self.always_returns(&body) {
            let b = node.borrow();
            let mut kw = self.kw_of(&b);
            kw.length = name.chars().count();
            self.errors.push(err_missing_return(&name, kw.line, kw.column, self.filename, self.source, kw.length));
        }
        node.borrow_mut().ret_ty = Some(ret);
        node.borrow_mut().info = Some(info.clone());

        self.scope = saved_scope;
        self.fun_ctx = saved_fun_ctx;
        self.current_bp = saved_bp;
        self.loop_depth = saved_loop;
        let mut i = info.borrow_mut();
        i.in_progress = false;
        i.checked = true;
    }

    fn unify_returns(&mut self, ctx: &FunCtx, name: &str) -> AirType {
        let types: Vec<&(AirType, N)> = ctx.returns.iter().filter(|(t, _)| !t.is("Void")).collect();
        if types.is_empty() {
            return t_void();
        }
        let mut result = types[0].0.clone();
        for (t, n) in &types[1..] {
            if self.assignable(t, &result) {
                continue;
            }
            if self.assignable(&result, t) {
                result = t.clone();
            } else {
                self.type_err_node(n, format!("`return` incohérent : `{t}` alors que les autres retournent `{result}`"), Some(format!("annotez le type de retour de `{name}`")), None);
            }
        }
        result
    }

    pub(super) fn always_returns(&self, stmts: &[N]) -> bool {
        for s in stmts {
            let b = s.borrow();
            match &b.data {
                NodeData::Return { .. } => return true,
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
                    if branches.iter().all(|b| self.always_returns(b)) {
                        return true;
                    }
                }
                NodeData::TryCatch { try_body, catch_body, .. }
                    if self.always_returns(try_body) && self.always_returns(catch_body) =>
                {
                    return true;
                }
                NodeData::MatchStmt { cases, .. } if !cases.is_empty() => {
                    let total = cases.iter().any(|(p, _)| {
                        matches!(&p.borrow().data, NodeData::Identifier(n) if n == "_")
                    }) || {
                        let kinds: HashSet<String> = cases
                            .iter()
                            .filter_map(|(p, _)| match &p.borrow().data {
                                NodeData::ResultPattern { kind, .. } => Some(kind.clone()),
                                _ => None,
                            })
                            .collect();
                        kinds == HashSet::from(["Ok".to_string(), "Err".to_string()])
                    };
                    if total && cases.iter().all(|(_, b)| self.always_returns(b)) {
                        return true;
                    }
                }
                _ => {}
            }
        }
        false
    }

    pub(super) fn ensure_checked(&mut self, info: &Rc<RefCell<FunInfo>>) {
        if info.borrow().return_type.is_none() && info.borrow().decl.is_some() {
            self.check_fun(info);
        }
    }

    fn check_return(&mut self, node: &N) {
        let value = match &node.borrow().data {
            NodeData::Return { value } => value.clone(),
            _ => return,
        };
        if self.fun_ctx.is_none() {
            self.type_err_node(node, "`return` en dehors d'une fonction", Some("`return` n'est valide que dans le corps d'une fonction".into()), Some(6));
            return;
        }
        let declared = self.fun_ctx.as_ref().unwrap().declared.clone();
        let t = match &value {
            Some(v) => self.infer(v, declared.as_ref()),
            None => t_void(),
        };
        let declared = {
            let ctx = self.fun_ctx.as_mut().unwrap();
            ctx.returns.push((t.clone(), node.clone()));
            match &ctx.declared {
                Some(d) => d.clone(),
                None => return,
            }
        };
        let cname = self.fun_ctx.as_ref().map(|c| ctx_name(&c.name)).unwrap_or_default();
        if declared.is("Void") {
            if let Some(v) = &value {
                self.type_err_node(v, format!("`{cname}` ne retourne pas de valeur, mais un `return` en fournit une"), Some("supprimez la valeur ou ajoutez `-> Type` à la fonction".into()), None);
            }
        } else if value.is_none() {
            self.type_err_node(node, format!("`return` sans valeur dans une fonction qui retourne `{declared}`"), Some(format!("retournez une valeur de type `{declared}`")), Some(6));
        } else {
            let v = value.unwrap();
            self.expect(&v, &t, &declared, None);
        }
    }

    // blueprints ──────────────────────────────────────────────────────────────

    fn check_blueprint(&mut self, node: &N) {
        let (name, extends, implements, fields, methods) = {
            let b = node.borrow();
            match &b.data {
                NodeData::BlueprintDecl(bp) => (bp.name.clone(), bp.extends.clone(), bp.implements.clone(), bp.fields.clone(), bp.methods.clone()),
                _ => return,
            }
        };
        let info = Scope::resolve_typedef(&self.global_scope, &name);
        if info.is_none() {
            self.type_err_node(node, format!("le blueprint `{name}` doit être déclaré à la racine du fichier"), Some("sortez-le des fonctions et des blocs (`if`, `for`, `while`...) ; c'est une limite connue de la 1.0 (docs/spec.md, section 12)".into()), None);
            return;
        }
        if extends.is_some() {
            let chain = self.bp_chain(&name);
            let mut seen = HashSet::new();
            if chain.iter().any(|c| !seen.insert(c.clone())) {
                self.type_err_node(node, format!("héritage circulaire pour `{name}`"), None, None);
            }
        }
        for trait_name in &implements {
            let trait_info = Scope::resolve_typedef(&self.global_scope, trait_name);
            let is_trait = trait_info.as_ref().map_or(false, |t| t.borrow().trait_().is_some());
            if !is_trait {
                let kw = self.kw_of(&node.borrow());
                let err = err_undefined_blueprint(trait_name, kw.line, kw.column, self.filename, self.source, kw.length);
                self.errors.push(err);
                continue;
            }
            let trait_methods: Vec<String> = {
                let t = trait_info.unwrap();
                let guard = t.borrow();
                let methods = guard.trait_().map(|ti| ti.methods.keys().cloned().collect());
                methods.unwrap_or_default()
            };
            for mname in trait_methods {
                if self.find_method(&name, &mname).is_none() {
                    let kw = self.kw_of(&node.borrow());
                    let err = err_trait_not_implemented(&name, trait_name, &mname, kw.line, kw.column, self.filename, self.source, kw.length);
                    self.errors.push(err);
                }
            }
        }
        for f in &fields {
            if let Some(d) = &f.default {
                let dt = self.infer(d, None);
                let fty = f.ty.clone().unwrap_or_else(t_any);
                self.expect(d, &dt, &fty, None);
            }
        }
        for m in &methods {
            let minfo = info
                .as_ref()
                .unwrap()
                .borrow()
                .blueprint()
                .unwrap()
                .methods
                .get(&m.name_of())
                .cloned();
            if let Some(minfo) = minfo {
                self.check_fun(&minfo);
            }
        }
    }

    // contrôle de flux ────────────────────────────────────────────────────────

    fn check_if(&mut self, node: &N) {
        let (condition, then_body, elif_clauses, else_body) = match &node.borrow().data {
            NodeData::IfStmt { condition, then_body, elif_clauses, else_body } => {
                (condition.clone(), then_body.clone(), elif_clauses.clone(), else_body.clone())
            }
            _ => return,
        };
        self.expect_bool(&condition, "la condition de `if`");
        let (t_true, mut t_false) = self.null_facts(&condition);
        self.check_block(&then_body, "if", t_true);
        for (cond, body) in &elif_clauses {
            self.expect_bool(cond, "la condition de `else if`");
            let (et, ef) = self.null_facts(cond);
            let mut merged = et;
            merged.extend(t_false.iter().cloned());
            self.check_block(body, "else if", merged);
            t_false.extend(ef);
        }
        if !else_body.is_empty() {
            self.check_block(&else_body, "else", t_false);
        }
    }

    fn check_for(&mut self, node: &N) {
        let (var, index_var, iterable, body) = match &node.borrow().data {
            NodeData::ForStmt { var, index_var, iterable, body } => (var.clone(), index_var.clone(), iterable.clone(), body.clone()),
            _ => return,
        };
        let elem;
        let is_range = matches!(&iterable.borrow().data, NodeData::RangeLiteral(_, _));
        if is_range {
            let (start, end) = match &iterable.borrow().data {
                NodeData::RangeLiteral(s, e) => (s.clone(), e.clone()),
                _ => unreachable!(),
            };
            let st = self.infer(&start, None);
            let et = self.infer(&end, None);
            for (n, t) in [(&start, st), (&end, et)] {
                if !(t.is("Int") || t.is("Any")) {
                    self.type_err_node(n, format!("les bornes d'un intervalle doivent être des Int, pas `{t}`"), None, None);
                }
            }
            iterable.borrow_mut().ty = Some(AirType::new("Range", vec![t_int()], false));
            elem = t_int();
        } else {
            let t = self.infer(&iterable, None);
            if t.is("List") && !t.params.is_empty() {
                elem = t.params[0].clone();
            } else if t.is("Map") && t.params.len() == 2 {
                elem = t.params[0].clone();
            } else if t.is("String") {
                elem = t_string();
            } else if t.is("Any") {
                elem = t_any();
            } else {
                self.type_err_node(&iterable, format!("on ne peut pas parcourir une valeur de type `{t}`"), Some("parcourez une liste, une map ou un intervalle, ex : `for i in 0..10`".into()), None);
                elem = t_any();
            }
        }
        let outer = self.scope.clone();
        self.scope = Scope::child(&outer, "for");
        self.scope.borrow().define_var(&var, elem.clone(), SymKind::Local, false);
        node.borrow_mut().var_type = Some(elem);
        if let Some(ix) = &index_var {
            self.scope.borrow().define_var(ix, t_int(), SymKind::Local, false);
        }
        self.loop_depth += 1;
        self.check_stmts(&body);
        self.loop_depth -= 1;
        self.scope = outer;
    }

    fn check_match(&mut self, node: &N) {
        let (subject, cases) = match &node.borrow().data {
            NodeData::MatchStmt { subject, cases } => (subject.clone(), cases.clone()),
            _ => return,
        };
        let subj = self.infer(&subject, None);
        for (pattern, body) in &cases {
            let binds = self.check_pattern_pub(pattern, &subj);
            let outer = self.scope.clone();
            self.scope = Scope::child(&outer, "match");
            for (name, t) in binds {
                self.scope.borrow().define_var(&name, t, SymKind::Local, false);
            }
            for st in body {
                self.check_stmt(st);
            }
            self.scope = outer;
        }
        let pats: Vec<N> = cases.iter().map(|(p, _)| p.clone()).collect();
        self.check_exhaustive_pub(node, &subj, &pats, false);
    }

    fn check_try_catch(&mut self, node: &N) {
        let (try_body, error_var, error_type, catch_body) = match &node.borrow().data {
            NodeData::TryCatch { try_body, error_var, error_type, catch_body } => (try_body.clone(), error_var.clone(), error_type.clone(), catch_body.clone()),
            _ => return,
        };
        self.check_block(&try_body, "try", HashSet::new());
        let outer = self.scope.clone();
        self.scope = Scope::child(&outer, "catch");
        if !error_var.is_empty() {
            let mut t = match &error_type {
                Some(e) => self.resolve_type(&Some(e.clone())),
                None => t_error(),
            };
            if !(t.is("Error") || t.is("Any")) {
                if let Some(e) = &error_type {
                    self.type_err_node(e, format!("`catch` attend le type `Error`, pas `{t}`"), Some("écrivez `catch err` ou `catch err: Error`".into()), None);
                }
                t = t_error();
            }
            self.scope.borrow().define_var(&error_var, t, SymKind::Local, false);
        }
        self.check_stmts(&catch_body);
        self.scope = outer;
    }
}

fn ctx_name(n: &str) -> &str {
    n
}
