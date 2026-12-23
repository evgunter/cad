#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use crate::fixture::{Recorder, len};
use crate::m10_6_clearance_assertion_interval as clr;
use editor_core::analysis::ParamBox;
use editor_core::{
    AssertionRelation, AssertionVerdict, ClearanceBounds, Dimension, Formula, Node, ValuePayload,
};
use geom_core::Tol;

const OFFSETS: [f64; 13] = [
    -40.0, -20.0, -9.0, -3.0, -1.5, -0.5, 0.0, 0.5, 1.5, 3.0, 9.0, 20.0, 40.0,
];

#[test]
fn probe() {
    let eps = Tol::witness().eps();
    let boxes: [(&str, Option<(f64, f64)>); 5] = [
        ("point", None),
        ("half", Some((-0.25 * eps, 0.25 * eps))),
        ("down", Some((-0.05, 0.0))),
        ("up", Some((0.0, 0.05))),
        ("both", Some((-0.05, 0.05))),
    ];
    let rel = [
        AssertionRelation::AtMost,
        AssertionRelation::AtLeast,
        AssertionRelation::Equal,
    ];
    // k is how far the value is ABOVE the bound, in eps.
    let mut r = Recorder::new();
    clr::declare_gap(&mut r);
    let mut ids = Vec::new();
    for relation in rel {
        for k in OFFSETS {
            let value = clr::gap_translation();
            let id = r.insert(Node::Assertion(editor_core::Claim::Value {
                value,
                relation,
                bound: len(1.4 - k * eps),
            }));
            ids.push((relation, k, id));
        }
    }
    let _ = (Dimension::Length, None::<Formula>);
    let gap = r.doc.var_named("gap").unwrap();
    let over = |b: Option<(f64, f64)>| b.map(|b| clr::axis_box(gap, b));
    let f = clr::eval_over::<f64>(&r.doc, None);
    for &(relation, k, id) in &ids {
        let ValuePayload::Assertion(v) = &f.usable(id).unwrap().payload else {
            panic!()
        };
        println!("ROW length f64 point {relation:?} {k} {}", v.label());
    }
    for (what, b) in boxes {
        let ev = clr::eval_over::<geom_core::Interval>(&r.doc, over(b));
        for &(relation, k, id) in &ids {
            match &ev.usable(id) {
                Ok(n) => {
                    let ValuePayload::Assertion(v) = &n.payload else {
                        panic!()
                    };
                    println!("ROW length interval {what} {relation:?} {k} {}", v.label());
                }
                Err(_) => println!(
                    "ROW length interval {what} {relation:?} {k} ERR {:?}",
                    ev.node_error(id).map(|e| &e.kind)
                ),
            }
            if let Some(b) = over(b) {
                let v = editor_core::drive::assertion_at(
                    &r.doc,
                    id,
                    &b,
                    editor_core::drive::SymbolicDials::default(),
                    &editor_core::Stop::default(),
                    Tol::witness(),
                )
                .unwrap()
                .unwrap();
                println!("ROW length sym {what} {relation:?} {k} {}", v.label());
            }
        }
    }
    let mut bounds = Vec::new();
    let mut keys = Vec::new();
    for k in OFFSETS {
        let c = 0.4 - k * eps;
        for (n, b) in [
            ("AtMost", ClearanceBounds::AtMost(c)),
            ("AtLeast", ClearanceBounds::AtLeast(c)),
            ("Equal", ClearanceBounds::Equal(c)),
        ] {
            keys.push((n, k));
            bounds.push(b);
        }
    }
    let d = clr::facing(&bounds);
    let gap = d.doc.var_named("gap").unwrap();
    for (what, b) in boxes {
        let b: Option<ParamBox> = b.map(|b| clr::axis_box(gap, b));
        let ev = clr::eval_over::<geom_core::Interval>(&d.doc, b);
        for ((n, k), id) in keys.iter().zip(&d.assertions) {
            let ValuePayload::Assertion(AssertionVerdict::Clearance(v)) =
                &ev.usable(*id).unwrap().payload
            else {
                panic!()
            };
            println!(
                "ROW clearance interval {what} {n} {k} {} {}",
                v.verdict().label(),
                v.render().to_string().replace('\n', " ")
            );
        }
    }
    use crate::m10_5_clearance_interval as tubes;
    use editor_core::clearance::*;
    let (doc, minted, _) = tubes::tube();
    let (outer, inner) = tubes::tube_walls(&doc, minted);
    let leaf = tubes::box_of(&doc, "place");
    for k in OFFSETS {
        let c = geom_core::Interval::from_bounds(0.5 - k * eps, 0.5 - k * eps);
        for (n, bound) in [
            ("AtMost", ClearanceBound::AtMost(c)),
            ("AtLeast", ClearanceBound::AtLeast(c)),
            ("Equal", ClearanceBound::Within { lo: c, hi: c }),
        ] {
            let q = ClearanceQuery {
                config: ClearanceConfig {
                    budgets: Budgets {
                        max_cell_depth: 6,
                        ..ClearanceConfig::default().budgets
                    },
                    ..ClearanceConfig::default()
                },
                ..ClearanceQuery::at_dials(bound, crate::fixture::no_stop(), Tol::witness())
            };
            let v = clearance_at_dials(&doc, &leaf, &outer, &inner, &q);
            println!(
                "ROW tube interval leaf {n} {k} {} {}",
                v.verdict().label(),
                v.render().to_string().replace('\n', " ")
            );
        }
    }
}
