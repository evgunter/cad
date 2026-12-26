//! **Review of PR 10879**: what a member of three nested indices binds,
//! where an inner count reads an outer index, and what a variable bound
//! by [`VarEnv::bind`] reads as.
#![allow(clippy::unwrap_used, clippy::panic)]

use editor_core::expr::ParamValue;
use editor_core::{
    Dimension, DocEdit, EvalError, Formula, ProfileDoc, VarDecl, VarId, VarName, eval_var_count,
};
use geom_core::Tol;

fn declare(doc: &ProfileDoc, name: &str, def: VarDecl) -> (ProfileDoc, VarId) {
    let edit = DocEdit::DeclareVar {
        name: VarName::new(name.to_owned()).unwrap(),
        def,
    };
    let doc = editor_core::apply(doc, &edit, Tol::witness()).unwrap().doc;
    let var = doc.var_named(name).unwrap();
    (doc, var)
}

/// `text`, read against `doc`'s names.
fn parsed(doc: &ProfileDoc, text: &str) -> Formula {
    let dims = doc
        .var_ids()
        .into_iter()
        .filter_map(|id| Some((doc.var_name(id)?.clone(), doc.var(id)?.kind().dimension()?)))
        .collect();
    editor_core::parse_formula(text, &dims).unwrap()
}

fn index(doc: &ProfileDoc, name: &str, count: &str, after: Option<VarId>) -> (ProfileDoc, VarId) {
    let def = VarDecl::Index {
        count: parsed(doc, count),
        after: after.map(|outer| Formula::var(outer, Dimension::Count)),
    };
    declare(doc, name, def)
}

fn defined(doc: &ProfileDoc, name: &str, text: &str) -> (ProfileDoc, VarId) {
    declare(doc, name, VarDecl::defined(parsed(doc, text)))
}

/// **Three indices, each inner count read off the outer ones through a
/// definition**: `i < 3`, `j < i + 1`, `k < i + j`. Every member binds
/// each definition at its own values, one refuses at some members and at
/// no other, and the document's own environment is left as it was.
#[test]
fn three_nested_indices_bind_each_member_at_its_own_values() {
    let doc = ProfileDoc::empty_derived("review-10879", Tol::witness());
    let (doc, i) = index(&doc, "i", "3", None);
    let (doc, rows) = defined(&doc, "rows", "i + 1");
    let (doc, j) = index(&doc, "j", "rows", Some(i));
    let (doc, across) = defined(&doc, "across", "i + j");
    let (doc, k) = index(&doc, "k", "across", Some(j));
    let (doc, all) = defined(&doc, "all", "100 * i + 10 * j + k");
    let (doc, past) = defined(&doc, "past", &format!("{} + j", i64::MAX));
    let (doc, beside) = defined(&doc, "beside", "2 + 3");
    let own = format!("{:?}", doc.var_env::<f64>());
    let chain = [i, j, k];
    let mut found = Vec::new();
    for member in doc.member_envs::<f64>(&chain) {
        let member = member.unwrap();
        let [a, b, c] = member.at[..] else {
            panic!("three values")
        };
        let count = |var| eval_var_count(var, &member.env);
        assert_eq!([count(i), count(j), count(k)], [Ok(a), Ok(b), Ok(c)]);
        assert_eq!([count(rows), count(across)], [Ok(a + 1), Ok(a + b)]);
        assert_eq!(
            [count(all), count(beside)],
            [Ok(100 * a + 10 * b + c), Ok(5)]
        );
        assert_eq!(count(past).is_ok(), b == 0, "{:?}", member.at);
        found.push((a, b, c));
    }
    let expected: Vec<_> = (0..3)
        .flat_map(|a| (0..=a).flat_map(move |b| (0..a + b).map(move |c| (a, b, c))))
        .collect();
    assert_eq!(found, expected);
    assert_eq!(format!("{:?}", doc.var_env::<f64>()), own);
    assert_eq!(format!("{:?}", doc.nominal_env()), own);
    assert!(matches!(
        doc.nominal_env().binding(i),
        Err(EvalError::IndexOutsideMember { .. } | EvalError::DefinitionRefused { .. })
    ));
}

/// **A variable bound to a value turns by that value.** `VarEnv::bind`
/// says that it binds `var` "in place of what it is bound to"; an angle
/// defined as a fraction of a turn keeps that fraction beside its value,
/// and a rotation reads the fraction.
#[test]
fn a_bound_angle_turns_by_what_it_is_bound_to() {
    let doc = ProfileDoc::empty_derived("review-10879", Tol::witness());
    let (doc, quarter) = defined(&doc, "quarter", "turn/4");
    let mut env = doc.var_env::<f64>();
    let turned = |env: &editor_core::VarEnv<f64>| {
        editor_core::expr::eval_angle(quarter, env)
            .unwrap()
            .sin_cos()
    };
    assert_eq!(turned(&env), (1.0, 0.0));
    let value = 0.5;
    env.bind(
        quarter,
        ParamValue::Continuous {
            dim: Dimension::Angle,
            value,
        },
    );
    let (sin, cos) = turned(&env);
    assert!(
        (sin - value.sin()).abs() < 1e-12 && (cos - value.cos()).abs() < 1e-12,
        "bound to {value} rad, it turns by ({sin}, {cos})"
    );
}
