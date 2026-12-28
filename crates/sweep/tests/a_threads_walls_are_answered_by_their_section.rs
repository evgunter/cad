//! **The embedding question answers a thread's walls from their section**
//! (`topo::clearance::embedded`): each wall against itself, and each two,
//! whole and by no split, however many the turns; on a rod, a spring and a
//! round wire, and on a thread that a cylinder has turned down or bored. What
//! it must leave unanswered no sweep builds, and is `topo`'s own rows'
//! (`screw_faces`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::Band;
use topo::clearance::{Budgets, Embedding, EmbeddingReport, embedded};
use topo::{Body, BooleanResult, FaceKey};

use super::screw_walls_cut_square::Pose;
use super::sections_swept_along_a_screw::{P, tol};

fn asked(what: &str, body: &Body<f64>, faces: Vec<FaceKey>) -> EmbeddingReport {
    let of = topo::geometric(body, tol()).unwrap_or_else(|e| panic!("{what}: {e:?}"));
    let budgets = Budgets {
        max_cell_pairs: 1 << 16,
        ..Budgets::MIN_SEPARATION
    };
    embedded(&of, faces, Band::linear(tol()).unwrap(), budgets)
}

fn walls(body: &Body<f64>) -> Vec<FaceKey> {
    let faces = body.faces().map(|(f, _)| f);
    faces
        .filter(|&f| body.face_surface(f).unwrap().screw().is_some())
        .collect()
}

/// Each wall of `body` is embedded by its section, and each two are: `count`
/// walls, and `struts` pairs of them that share one. Two that share a strut
/// are asked about their edges too, for a time that grows with the turns, so
/// those pairs are asked where `struts` is given.
fn by_section(what: &str, body: &Body<f64>, count: usize, struts: Option<usize>) {
    let walls = walls(body);
    assert_eq!(walls.len(), count, "{what}");
    let mut sharing = 0;
    for (i, &a) in walls.iter().enumerate() {
        for &b in &walls[i..] {
            let shares = a != b && share_an_edge(body, a, b);
            sharing += usize::from(shares);
            if shares && struts.is_none() {
                continue;
            }
            let faces = if a == b { vec![a] } else { vec![a, b] };
            let pairs = if a == b { 1 } else { 3 };
            let report = asked(what, body, faces);
            assert!(
                matches!(report.verdict, Embedding::Embedded),
                "{what}: {a:?} and {b:?}: {:?}",
                report.verdict
            );
            let receipt = report.receipt;
            // Two walls whose boxes are apart are no candidate at all.
            let answered = receipt.by_section == receipt.candidates;
            assert!(
                receipt.splits == 0 && answered && receipt.candidates <= pairs,
                "{what}: {a:?} and {b:?}: {receipt:?}"
            );
        }
    }
    if let Some(struts) = struts {
        assert_eq!(sharing, struts, "{what}");
    }
}

fn share_an_edge(body: &Body<f64>, a: FaceKey, b: FaceKey) -> bool {
    body.edge_views().into_iter().any(|edge| {
        let sides = topo::readback::edge_sides(body, edge.key()).unwrap();
        let on = [sides.plus.face, sides.minus.face];
        on == [a, b] || on == [b, a]
    })
}

/// *Red where* a wall is searched, or a pair of them that share nothing, at one
/// turn or at eight; or where the numbers of a leaning axis, which round, are
/// taken for ranges. At twenty turns the reading alone is asked
/// (`topo::screw_faces`' `every_pair_of_a_threads_walls_is_answered`).
#[test]
fn a_threads_walls_are_answered_at_one_turn_and_at_eight() {
    for (pose, turns) in [(Pose::upright(), 1.0), (Pose::leaning(), 8.0)] {
        let rod = pose.thread((0.1 * P, 1.0), (0.0, turns * P));
        by_section(&format!("rod, {turns}"), &rod, 4, None);
        let coil = pose.coil((5.0e-3, 0.5e-3), 2.0e-3, turns);
        by_section(&format!("coil, {turns}"), &coil, 2, None);
    }
}

/// *Red where* two walls are not read at the strut that they share, or the
/// climb at which the last wall runs on into the first is missed.
#[test]
fn a_threads_walls_are_answered_across_their_struts() {
    let pose = Pose::leaning();
    let rod = pose.thread((0.7 * P, -1.0), (0.0, P));
    by_section("rod", &rod, 4, Some(4));
}

/// A thread turned down to a radius between its crest and its root, and bored
/// to it: three walls are left of the four, cut along a column. *Red where* a
/// wall that a cut has left is not read, or its edges on the strut are not
/// told from the others.
#[test]
fn a_cut_threads_walls_are_answered() {
    let (pose, turns) = (Pose::upright(), 2.0);
    let thread = pose.thread((0.1 * P, 1.0), (0.0, turns * P));
    let through = pose.bar(2.7e-3, (-0.6 * P, (turns + 0.6) * P));
    for (what, cut) in [
        ("turned", topo::intersect(&thread, &through, tol())),
        ("bored", topo::subtract(&thread, &through, tol())),
    ] {
        match cut {
            Ok(BooleanResult::Body(made)) => by_section(what, &made.body, 3, Some(2)),
            // A cylinder leaves these edges at too small an angle for a loose
            // tolerance (`screw_walls_turned_and_bored`).
            other => assert!(tol().eps() >= 1.0e-7, "{what}: {:?}", other.err()),
        }
    }
}
