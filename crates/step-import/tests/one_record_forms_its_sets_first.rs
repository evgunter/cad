//! **Records of one locus are gathered into sets, and only then is one
//! kept** (`step_import`'s `one_record`, `[topo.one-record.kept]`): which
//! records become one never turns on the order the file states them in,
//! and an undecided pair over faces that share no edge stays two records,
//! so the kernel's own export of a body holding such a pair imports.
//!
//! The scenes are the kernel's own exports: square posts on one base,
//! their tops at heights a few ε apart, each top a `PLANE` of its own,
//! and a shaft with two coaxial collars, their walls' radii a few ε
//! apart. Heights are in units of the run's ε, which the export declares
//! and the file is read at.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeSet;

use geom_core::{Point2, Tol, Vec2};
use profile::{Profile, ProfileLoop, RawLoop, SketchPlane};
use step_export::{StepOptions, step_string};
use step_import::{
    ImportOptions, InterpretationReading, InterpretationRefusal, NormalizationKind, StepImport,
    StepImportError, import_step,
};
use topo::test_support::{brick, finished};
use topo::{AtRestBody, BooleanResult};

fn export(body: &AtRestBody<f64>) -> String {
    step_string(body, &StepOptions::default(), Tol::witness()).expect("the body exports")
}

fn import(text: &str) -> Result<StepImport, StepImportError> {
    import_step(text, &ImportOptions::default(), Tol::witness())
}

/// A 1 m base with a post for each of `tops`, a square of 1 m standing
/// `1 + top·ε` on it, the posts apart from each other.
fn posts(tops: &[f64]) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let base = finished(
        "the base",
        brick::<f64>((0.0, 2.0 * tops.len() as f64), (0.0, 2.0), (0.0, 1.0), tol),
        tol,
    );
    tops.iter().enumerate().fold(base, |body, (i, top)| {
        let x = 2.0 * i as f64 + 0.5;
        let top = 2.0 + top * tol.eps();
        let post = brick::<f64>((x, x + 1.0), (0.5, 1.5), (1.0, top), tol);
        let post = finished("a post", post, tol);
        let BooleanResult::Body(on) = topo::union(&body, &post, tol).expect("the post glues")
        else {
            panic!("a union of two bodies is a body")
        };
        on.body
    })
}

/// A shaft of radius 1 with a collar at each end, one of radius 2 and one
/// of radius `2 + off·ε`.
fn collars(off: f64) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let r = 2.0 + off * tol.eps();
    let corners = [
        (0.0, 0.0),
        (2.0, 0.0),
        (2.0, 1.0),
        (1.0, 1.0),
        (1.0, 2.0),
        (r, 2.0),
        (r, 3.0),
        (0.0, 3.0),
    ]
    .map(|(x, y)| Point2::new(x, y));
    let outline = ProfileLoop::polygon(corners);
    let profile = Profile::new(SketchPlane::xy(), vec![outline])
        .validate(tol)
        .expect("the outline validates");
    let axis = sweep::RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: Vec2::new(0.0, 1.0),
    };
    sweep::revolve(&profile, axis, sweep::Revolution::Full, tol)
        .expect("the outline revolves")
        .body
}

/// The distinct records of `body` that `of` picks.
fn records(body: &AtRestBody<f64>, of: impl Fn(&geom::Surface<f64>) -> bool) -> usize {
    body.faces()
        .map(|(_, f)| f.surface)
        .filter(|&s| of(body.get_surface(s).expect("a live record")))
        .collect::<BTreeSet<_>>()
        .len()
}

/// Whether `s` is the plane of a post's top.
fn a_top(s: &geom::Surface<f64>) -> bool {
    matches!(s, geom::Surface::Plane { frame }
        if frame.axis().z.abs() > 0.5 && (frame.origin().z - 2.0).abs() < 1e-2)
}

/// Whether `s` is a collar's wall.
fn a_collars_wall(s: &geom::Surface<f64>) -> bool {
    matches!(s, geom::Surface::Cylinder { radius, .. } if (radius.get() - 2.0).abs() < 1e-2)
}

/// The farthest a vertex of `back` stands from its nearest of `built`.
fn vertices_apart(built: &AtRestBody<f64>, back: &AtRestBody<f64>) -> f64 {
    back.vertex_points()
        .map(|(_, p)| {
            built
                .vertex_points()
                .map(|(_, q)| (p - q).norm())
                .fold(f64::INFINITY, f64::min)
        })
        .fold(0.0, f64::max)
}

/// **An export imports at the tolerance it was built at, within ε of the
/// body, whatever two faces that share no edge read as.** At 0 and 0.5ε
/// apart the two tops (or the two collars' walls) read one locus and are
/// one record; at 5ε, undecided, and at 50ε, apart, they stay the two
/// records the kernel built.
#[test]
fn an_undecided_pair_over_faces_that_share_no_edge_stays_two_records() {
    let eps = Tol::witness().eps();
    for (off, kept) in [(0.0, 1), (0.5, 1), (5.0, 2), (50.0, 2)] {
        for (scene, built, of) in [
            (
                "posts",
                posts(&[0.0, off]),
                a_top as fn(&geom::Surface<f64>) -> bool,
            ),
            ("collars", collars(off), a_collars_wall),
        ] {
            assert_eq!(records(&built, of), 2, "{scene} {off}ε apart as built");
            let imported = import(&export(&built))
                .unwrap_or_else(|e| panic!("{scene} {off}ε: {}", e.render()));
            let StepImport::Solid { body: back, .. } = imported else {
                panic!("{scene} {off}ε: a solid")
            };
            assert_eq!(records(&back, of), kept, "{scene} {off}ε apart, imported");
            assert_eq!(
                (back.faces().count(), back.vertices().count()),
                (built.faces().count(), built.vertices().count()),
                "{scene} {off}ε: the cells"
            );
            let moved = vertices_apart(&built, &back);
            assert!(
                moved <= eps,
                "{scene} {off}ε: within ε of the body, not {moved:e}"
            );
        }
    }
}

/// `text` with its `PLANE`s numbered `ids` stated in that order, in the
/// places the file gives them.
fn stated_in_order(text: &str, ids: &[u64]) -> String {
    let mut lines: Vec<&str> = text.lines().collect();
    let place = |id: u64| {
        let head = format!("#{id} = PLANE(");
        lines
            .iter()
            .position(|l| l.starts_with(&head))
            .expect("the record's line")
    };
    let mut places: Vec<usize> = ids.iter().map(|&id| place(id)).collect();
    let stated: Vec<&str> = places.iter().map(|&at| lines[at]).collect();
    places.sort_unstable();
    for (at, line) in places.into_iter().zip(stated) {
        lines[at] = line;
    }
    lines.join("\n")
}

/// Every order of `ids`.
fn orders(ids: &[u64]) -> Vec<Vec<u64>> {
    if ids.is_empty() {
        return vec![Vec::new()];
    }
    ids.iter()
        .flat_map(|&first| {
            let rest: Vec<u64> = ids.iter().copied().filter(|&id| id != first).collect();
            orders(&rest).into_iter().map(move |mut o| {
                o.insert(0, first);
                o
            })
        })
        .collect()
}

/// The export of [`posts`] at `tops`, and each top's `PLANE`, by post:
/// the plane whose placement stands at the top's printed height.
fn stated(tops: &[f64]) -> (String, Vec<u64>) {
    let text = export(&posts(tops));
    let args = |id: u64| {
        let head = format!("#{id} = ");
        let line = text
            .lines()
            .find(|l| l.starts_with(&head))
            .expect("a record");
        line[head.len()..].to_owned()
    };
    let refs = |record: &str| -> Vec<u64> {
        record
            .split('#')
            .skip(1)
            .map(|r| {
                let end = r.find(|c: char| !c.is_ascii_digit()).expect("a reference");
                r[..end].parse().expect("an id")
            })
            .collect()
    };
    let coords = |record: &str| -> Vec<f64> {
        record[record.rfind('(').expect("a list") + 1..record.find(')').expect("its end")]
            .split(',')
            .map(|c| c.trim().parse().expect("a real"))
            .collect()
    };
    let faces: Vec<(u64, f64, f64)> = text
        .lines()
        .filter(|l| l.contains(" = PLANE("))
        .filter_map(|l| {
            let id = l[1..l.find(' ').expect("an id")].parse().expect("an id");
            let placed = refs(&args(refs(&args(id))[0]));
            let (at, axis) = (coords(&args(placed[0])), coords(&args(placed[1])));
            (axis[2].abs() > 0.5 && at[2] > 1.5).then(|| (id, at[0], at[2]))
        })
        .collect();
    let ids = (0..tops.len())
        .map(|i| {
            let x = 2.0 * i as f64 + 1.0;
            let on: Vec<_> = faces.iter().filter(|f| (f.1 - x).abs() < 0.75).collect();
            assert_eq!(on.len(), 1, "one top plane on post {i}: {faces:?}");
            on[0].0
        })
        .collect();
    (text, ids)
}

/// The joins `(joined, kept)` among `tops`, or the refusal.
fn joins(text: &str, tops: &[u64]) -> Result<BTreeSet<(u64, u64)>, StepImportError> {
    let imported = import(text)?;
    Ok(imported
        .normalizations()
        .iter()
        .filter_map(|n| match n.kind {
            NormalizationKind::OneRecord { kept, joined, .. } => Some((joined, kept)),
            _ => None,
        })
        .filter(|(joined, _)| tops.contains(joined))
        .collect())
}

/// **A chain is kept on the record that holds it, in every order.** Tops
/// A, B, C at 0, 0.8ε, 1.6ε: A–B and B–C read Zero, A–C is undecided. B
/// alone holds the other two, so both join it wherever the file states it.
#[test]
fn a_chain_joins_the_one_record_that_holds_it_in_every_order() {
    let (text, tops) = stated(&[0.0, 0.8, 1.6]);
    let [a, b, c] = tops[..] else {
        panic!("three tops")
    };
    for order in orders(&tops) {
        let joined = joins(&stated_in_order(&text, &order), &tops)
            .unwrap_or_else(|e| panic!("{order:?} of {tops:?}: {}", e.render()));
        assert_eq!(joined, BTreeSet::from([(a, b), (c, b)]), "{order:?}");
    }
}

/// **An undecided record keeps no two others apart, and joins neither, in
/// every order.** Top G at 0, Q at 0.8ε and P at 5ε: G and Q read Zero,
/// and P is undecided against both. G and Q are one record, the earlier of
/// them, and P its own, wherever the file states P.
#[test]
fn an_undecided_record_changes_no_join_whichever_order_states_it() {
    let (text, tops) = stated(&[0.0, 0.8, 5.0]);
    let [g, q, _] = tops[..] else {
        panic!("three tops")
    };
    for order in orders(&tops) {
        let joined = joins(&stated_in_order(&text, &order), &tops)
            .unwrap_or_else(|e| panic!("{order:?} of {tops:?}: {}", e.render()));
        let place = |id: u64| order.iter().position(|&o| o == id);
        let (kept, moved) = if place(g) < place(q) { (g, q) } else { (q, g) };
        assert_eq!(joined, BTreeSet::from([(moved, kept)]), "{order:?}");
    }
}

/// **A set no record holds refuses the file, in every order.** Four tops
/// 0.8ε apart each read Zero with the next, and each stands 1.6ε or more
/// off some other. The refusal is of the first stated, read against the
/// farthest from it.
#[test]
fn a_chain_no_record_holds_refuses_in_every_order() {
    let eps = Tol::witness().eps();
    let heights = [0.0, 0.8, 1.6, 2.4];
    let (text, tops) = stated(&heights);
    for order in orders(&tops) {
        let first = tops.iter().position(|&t| t == order[0]).unwrap();
        let farthest = heights
            .iter()
            .map(|h| (h - heights[first]).abs())
            .fold(0.0, f64::max);
        match joins(&stated_in_order(&text, &order), &tops) {
            Err(StepImportError::Interpretation {
                id,
                refusal: InterpretationRefusal::MissInBand { reading, miss },
                ..
            }) => {
                assert_eq!(reading, InterpretationReading::OneRecord, "{order:?}");
                assert!(tops.contains(&id) && id != order[0], "{order:?}: #{id}");
                assert!(
                    (miss - farthest * eps).abs() <= 0.05 * eps,
                    "{order:?}: {miss:e} off the first stated, not {farthest}ε"
                );
            }
            other => panic!("{order:?}: a set no record holds refuses: {other:?}"),
        }
    }
}
