//! Fonctions imbriquées — portage Rust de `compiler/lift.py`.
//!
//! Une fonction déclarée dans une autre est remontée au premier niveau :
//! `fact` dans `total` devient `total__fact`, et les appels `fact(...)` du parent
//! sont réécrits. Une fonction imbriquée ne capture rien (erreur claire sinon).

use std::collections::HashSet;

use super::ast::*;
use super::errors::{AirError, NAME};

fn strip_funs(n: &N, nested: &mut Vec<N>) {
    // Les FunDecl des listes d'instructions de ce nœud sont extraits (pas descendus) ;
    // les autres enfants sont traités récursivement.
    let kids = children(&n.borrow());
    for k in &kids {
        if matches!(k.borrow().data, NodeData::FunDecl(_)) {
            continue;
        }
        descend(k, nested);
    }
    filter_stmt_lists(n, nested);
}

fn filter_stmt_lists(n: &N, nested: &mut Vec<N>) {
    let mut b = n.borrow_mut();
    match &mut b.data {
        NodeData::FunDecl(f) => {
            retain_funs(&mut f.body, nested);
        }
        NodeData::IfStmt { then_body, elif_clauses, else_body, .. } => {
            retain_funs(then_body, nested);
            for (_, body) in elif_clauses.iter_mut() {
                retain_funs(body, nested);
            }
            retain_funs(else_body, nested);
        }
        NodeData::UnlessStmt { body, .. } | NodeData::WhileStmt { body, .. } => {
            retain_funs(body, nested);
        }
        NodeData::ForStmt { body, .. } => {
            retain_funs(body, nested);
        }
        NodeData::MatchStmt { cases, .. } => {
            for (_, body) in cases.iter_mut() {
                retain_funs(body, nested);
            }
        }
        NodeData::TryCatch { try_body, catch_body, .. } => {
            retain_funs(try_body, nested);
            retain_funs(catch_body, nested);
        }
        _ => {}
    }
}

fn retain_funs(stmts: &mut Vec<N>, nested: &mut Vec<N>) {
    let mut i = 0;
    while i < stmts.len() {
        if matches!(stmts[i].borrow().data, NodeData::FunDecl(_)) {
            nested.push(stmts.remove(i));
        } else {
            descend(&stmts[i], nested);
            i += 1;
        }
    }
}

fn descend(value: &N, nested: &mut Vec<N>) {
    if matches!(value.borrow().data, NodeData::BlueprintDecl(_)) {
        return;
    }
    strip_funs(value, nested);
}

fn rename_ident(root: &N, old: &str, new: &str, shadow: &HashSet<String>) {
    if shadow.contains(old) {
        return;
    }
    walk(root, &mut |n| {
        let mut b = n.borrow_mut();
        if let NodeData::Identifier(name) = &b.data {
            if name == old {
                b.data = NodeData::Identifier(new.to_string());
            }
        }
    });
}

fn lift_fun(fun: &N, prefix: &str, out: &mut Vec<N>, source: &str, filename: &str) -> Result<(), AirError> {
    let mut nested: Vec<N> = Vec::new();
    strip_funs(fun, &mut nested);
    if nested.is_empty() {
        return Ok(());
    }

    // lieurs du parent
    let mut enclosing: HashSet<String> = HashSet::new();
    {
        let b = fun.borrow();
        if let NodeData::FunDecl(f) = &b.data {
            enclosing.extend(binders_of_params(&f.params));
            for s in &f.body {
                enclosing.extend(binders(s));
            }
        }
    }
    let nested_names: HashSet<String> = nested
        .iter()
        .map(|n| match &n.borrow().data {
            NodeData::FunDecl(f) => f.name.clone(),
            _ => String::new(),
        })
        .collect();

    // d'abord leurs propres fonctions imbriquées
    for nd in &nested {
        let name = match &nd.borrow().data {
            NodeData::FunDecl(f) => f.name.clone(),
            _ => continue,
        };
        lift_fun(nd, &format!("{prefix}__{name}"), out, source, filename)?;
    }

    // une fonction imbriquée ne capture rien
    for nd in &nested {
        let own: HashSet<String> = {
            let b = nd.borrow();
            if let NodeData::FunDecl(f) = &b.data {
                let mut s: HashSet<String> = binders_of_params(&f.params).into_iter().collect();
                for st in &f.body {
                    s.extend(binders(st));
                }
                s
            } else {
                HashSet::new()
            }
        };
        let mut offender: Option<(String, i32, i32)> = None;
        {
            let b = nd.borrow();
            if let NodeData::FunDecl(f) = &b.data {
                for st in &f.body {
                    walk(st, &mut |n| {
                        let nb = n.borrow();
                        if let NodeData::Identifier(name) = &nb.data {
                            if !own.contains(name)
                                && enclosing.contains(name)
                                && !nested_names.contains(name)
                                && offender.is_none()
                            {
                                offender = Some((name.clone(), nb.line, nb.column));
                            }
                        }
                    });
                }
            }
        }
        if let Some((vname, line, column)) = offender {
            let fname = match &fun.borrow().data {
                NodeData::FunDecl(f) => f.name.clone(),
                _ => String::new(),
            };
            return Err(AirError::new(
                NAME,
                format!("la fonction imbriquée `{}` utilise la variable `{vname}` de `{fname}`",
                    match &nd.borrow().data { NodeData::FunDecl(f) => f.name.clone(), _ => String::new() }),
                line,
                column,
                filename,
                Some(source.to_string()),
                Some(format!(
                    "une fonction imbriquée ne capture rien : passez `{vname}` en paramètre, ou utilisez une fonction anonyme `fun(x) => ...`"
                )),
                vname.len(),
            ));
        }
    }

    // renommages : appels depuis le parent et les frères
    let parent_shadow: HashSet<String> = {
        let b = fun.borrow();
        if let NodeData::FunDecl(f) = &b.data {
            let mut s: HashSet<String> = binders_of_params(&f.params).into_iter().collect();
            for st in &f.body {
                s.extend(binders(st));
            }
            s
        } else {
            HashSet::new()
        }
    };
    for nd in &nested {
        let old = match &nd.borrow().data {
            NodeData::FunDecl(f) => f.name.clone(),
            _ => continue,
        };
        let new = format!("{prefix}__{old}");
        {
            let b = fun.borrow();
            if let NodeData::FunDecl(f) = &b.data {
                for st in &f.body {
                    rename_ident(st, &old, &new, &parent_shadow);
                }
            }
        }
        for other in &nested {
            let own: HashSet<String> = {
                let b = other.borrow();
                if let NodeData::FunDecl(f) = &b.data {
                    let mut s: HashSet<String> = binders_of_params(&f.params).into_iter().collect();
                    for st in &f.body {
                        s.extend(binders(st));
                    }
                    s
                } else {
                    HashSet::new()
                }
            };
            let shadow = if own.contains(&old) { own } else { HashSet::new() };
            let b = other.borrow();
            if let NodeData::FunDecl(f) = &b.data {
                for st in &f.body {
                    rename_ident(st, &old, &new, &shadow);
                }
            }
        }
    }
    for nd in nested {
        let new_name = match &nd.borrow().data {
            NodeData::FunDecl(f) => format!("{prefix}__{}", f.name),
            _ => continue,
        };
        if let NodeData::FunDecl(f) = &mut nd.borrow_mut().data {
            f.name = new_name;
        }
        out.push(nd);
    }
    Ok(())
}

pub fn lift_nested(program: &mut Program, source: &str, filename: &str) -> Result<(), AirError> {
    let mut lifted: Vec<N> = Vec::new();
    for st in &program.statements {
        let d = unwrap_export(st);
        let tag = matches!(&d.borrow().data, NodeData::FunDecl(_));
        if tag {
            let name = fun_name(&d);
            lift_fun(&d, &name, &mut lifted, source, filename)?;
            continue;
        }
        let bp = match &d.borrow().data {
            NodeData::BlueprintDecl(_) => {
                let b = d.borrow();
                match &b.data {
                    NodeData::BlueprintDecl(x) => Some((x.name.clone(), x.methods.clone())),
                    _ => None,
                }
            }
            _ => None,
        };
        if let Some((bp_name, methods)) = bp {
            for m in &methods {
                let mname = fun_name(m);
                lift_fun(m, &format!("{bp_name}_{mname}"), &mut lifted, source, filename)?;
            }
        }
    }
    program.statements.extend(lifted);
    Ok(())
}

fn fun_name(node: &N) -> String {
    match &node.borrow().data {
        NodeData::FunDecl(f) => f.name.clone(),
        _ => String::new(),
    }
}
