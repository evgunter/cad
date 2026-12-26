//! **A glued class is read whole before an act makes it one** (DESIGN
//! `[verdicts.closeness]`, `[coincidence.door]`; this crate's README
//! `[topo.one-record.token]`).
//!
//! A prism's front wall is a row of unit-wide planar strips, each on its
//! own plane record, standing off `y = 0` by a profile that climbs and
//! falls: every adjacent pair reads one carrier, while the strips' cells
//! drift from one another by the profile's spread. The merge's run is
//! the whole wall, and it acts only where some record the wall wears
//! holds every cell it moves within ε; otherwise the wall stays, every
//! strip of it, and the merge says which cell no record held. A Boolean's glue reads the class its pairs make whole,
//! every record it wears offered.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::Tol;
use topo::construction::Construct;
use topo::test_support::{finished, prism_z};
use topo::{Body, ClassReading, ClassUnheld, FaceKey, MergeCoplanarError, SkippedRun};

fn tol() -> Tol {
    Tol::witness()
}

/// The offsets (in ε) of a wall whose strips' slopes are `slopes` (in ε
/// per unit), from `y0`.
fn offsets(y0: f64, slopes: impl IntoIterator<Item = f64>) -> Vec<f64> {
    let mut y = vec![y0];
    for s in slopes {
        y.push(y.last().unwrap() + s);
    }
    y
}

/// A bump: flat at both ends, the slopes stepping by `delta` up to
/// `t·delta` and back through a level crest, which stands `delta·t²` ε
/// off the end strips' plane, interior to the wall.
fn bump(t: usize, delta: f64) -> Vec<f64> {
    let up: Vec<f64> = (1..=t)
        .chain((1..t).rev())
        .map(|k| delta * k as f64)
        .collect();
    let mut y = offsets(
        0.0,
        core::iter::once(0.0)
            .chain(up.iter().copied())
            .chain(core::iter::once(0.0))
            .chain(up.iter().map(|k| -k))
            .chain(core::iter::once(0.0)),
    );
    *y.last_mut().unwrap() = 0.0;
    y
}

/// A dome: a level crest strip with `t` strips falling away on each
/// side, the slopes stepping by `delta`, so both rims stand
/// `delta·t(t+1)/2` ε below the crest. The crest strip is strip `t`.
fn dome(t: usize, delta: f64) -> Vec<f64> {
    let rim = -delta * (t * (t + 1)) as f64 / 2.0;
    offsets(
        rim,
        (1..=t)
            .rev()
            .chain(core::iter::once(0))
            .chain(1..=t)
            .enumerate()
            .map(|(i, k)| if i < t { delta } else { -delta } * k as f64),
    )
}

/// A half dome: a level first strip, then `t` strips falling by `delta`
/// more per strip, so the far end stands `delta·t(t+1)/2` ε off the
/// first strip's plane.
fn half_dome(t: usize, delta: f64) -> Vec<f64> {
    offsets(
        0.0,
        core::iter::once(0.0).chain((1..=t).map(|k| -delta * k as f64)),
    )
}

/// A prism over `z ∈ [0, 1]` whose front wall runs through `(i, y[i]·ε)`
/// and whose back wall stands at `y = 1`, with the wall's strips in
/// order: strip `first` is the first face written, the wall's
/// arena-first member.
fn wall(y: &[f64], first: usize) -> (Body<f64>, Vec<FaceKey>) {
    let eps = tol().eps();
    let n = y.len() - 1;
    let mut profile: Vec<(f64, f64)> = y
        .iter()
        .enumerate()
        .map(|(i, &y)| (i as f64, y * eps))
        .collect();
    profile.push((n as f64, 1.0));
    profile.push((0.0, 1.0));
    profile.rotate_left(first);
    let prism = prism_z::<f64>(&profile, 0.0, 1.0, tol());
    let mut strips = prism.side_faces;
    strips.rotate_right(first);
    strips.truncate(n);
    (prism.body, strips)
}

/// Why the merge leaves `y`'s wall, with the wall: the class reading's
/// refusal, over exactly the wall, the body untouched and at rest.
fn left(y: &[f64], first: usize) -> (ClassUnheld, String, Vec<FaceKey>) {
    let (mut body, strips) = wall(y, first);
    // The strips' own edges, too flat for a corner, rest in a chart.
    let scaffolds: Vec<_> = body
        .edges()
        .map(|(e, _)| e)
        .filter(|&e| {
            topo::edge_faces(&body, e)
                .iter()
                .all(|f| strips.contains(f))
        })
        .collect();
    for edge in scaffolds {
        let chart = body
            .get_face(topo::edge_faces(&body, edge)[0])
            .unwrap()
            .surface;
        let curve = body
            .get_curve_geom(body.get_edge(edge).unwrap().curve)
            .and_then(topo::CurveGeom::certified)
            .unwrap()
            .clone();
        body.set_edge_curve(edge, curve.restated_in_chart(chart), tol())
            .expect("a strip's edge lies in its plane");
    }
    let before = format!("{body:?}");
    let out = body
        .merge_coplanar_faces(tol())
        .expect("a wall no record holds stays");
    assert_eq!(format!("{body:?}"), before, "nothing of the wall moved");
    assert!(
        out.groups.is_empty() && out.joins.is_empty(),
        "nothing merged: {out:?}"
    );
    topo::validate_geometric(&body, tol()).expect("the strips rest as they are");
    let [run] = &out.skipped[..] else {
        panic!("one run is left: {:?}", out.skipped);
    };
    assert_eq!(run.run, SkippedRun::Neighbours);
    let mut wall = strips.clone();
    wall.sort();
    assert_eq!(run.faces, wall, "the run is the wall");
    let text = run.reason.to_string();
    let MergeCoplanarError::ClassUnheld { refusal } = &run.reason else {
        panic!("the class reading says why, typed: {text}");
    };
    (refusal.clone(), text, strips)
}

/// How far the reading's worst cell stands off the record it names, in ε.
fn off_in_eps(refusal: &ClassUnheld) -> f64 {
    let margin = match refusal.reading {
        ClassReading::InBand(diag) => diag.margin,
        ClassReading::Definite(margin) => margin,
        ClassReading::Unread(why) => panic!("a plane reads its cells, not {why:?}"),
    };
    let value = margin
        .diagnostic_f64_for_error_text()
        .value()
        .expect("a point margin");
    value.abs() / tol().eps()
}

/// **A bump whose crest stands 0.9ε off the end strips merges.** The end
/// strips' record holds every cell of the wall within ε, so the wall
/// becomes one face on it and the result passes tier 3. Red where the
/// reading refuses a class one record holds.
#[test]
fn a_bump_under_eps_merges_onto_a_record_that_holds_it() {
    let (mut body, strips) = wall(&bump(3, 0.1), 0);
    let kept = body.get_face(strips[0]).unwrap().surface;
    let out = body.merge_coplanar_faces(tol()).expect("the wall merges");
    let group = out
        .groups
        .iter()
        .find(|g| g.kept == strips[0] || g.absorbed.contains(&strips[0]))
        .expect("the wall is a group");
    assert_eq!(
        1 + group.absorbed.len(),
        strips.len(),
        "every strip of the wall is one face"
    );
    assert_eq!(
        body.get_face(group.kept).unwrap().surface,
        kept,
        "the merged wall wears the end strips' record"
    );
    topo::validate_geometric(&body, tol()).expect("the merged body passes tier 3");
}

/// **A bump whose crest stands 1.6ε off every record stays, all of it.**
/// Merging it would delete the crest. The reading names a crest vertex
/// against the arena-first strip's record. Red where the merge flattens the
/// crest, merges part of the wall, or refuses.
#[test]
fn a_bump_in_band_stays_whole_naming_its_crest() {
    let (refusal, text, strips) = left(&bump(4, 0.1), 0);
    assert!(
        matches!(refusal.reading, ClassReading::InBand(_)),
        "the crest stands in band: {text}"
    );
    assert_eq!(
        refusal.kept, strips[0],
        "the arena-first strip's record: {text}"
    );
    assert!(
        (off_in_eps(&refusal) - 1.6).abs() < 1e-6
            && matches!(refusal.cell, topo::EntityId::Vertex(_)),
        "the worst cell is a crest vertex, 1.6ε off: {text}"
    );
}

/// **A bump whose crest stands 12.1ε off, past K·ε, stays, and definitely
/// so**, though every link reads Zero. Red where it merges, or reads in
/// band.
#[test]
fn a_bump_past_k_eps_stays_whole_and_definitely() {
    let (refusal, text, _) = left(&bump(5, 0.484), 0);
    assert!(
        matches!(refusal.reading, ClassReading::Definite(_)),
        "the crest stands definitely off: {text}"
    );
    assert!(
        (off_in_eps(&refusal) - 12.1).abs() < 1e-6,
        "the worst cell is the crest: {text}"
    );
}

/// **A dome whose rims stand 1.5ε below its crest strip stays, naming a
/// rim vertex against the crest's record.** The crest strip is the
/// arena-first member, and no record holds both rims. Red where it merges
/// onto the crest, or refuses at a rim edge's certification there.
#[test]
fn a_dome_stays_whole_naming_a_rim_against_the_crest() {
    let (refusal, text, strips) = left(&dome(5, 0.1), 5);
    assert!(matches!(refusal.reading, ClassReading::InBand(_)), "{text}");
    assert_eq!(refusal.kept, strips[5], "the crest strip's record: {text}");
    assert!(
        (off_in_eps(&refusal) - 1.5).abs() < 1e-6,
        "a rim stands 1.5ε off the crest: {text}"
    );
}

/// **A half dome merges onto the first record that holds it, which is
/// not the arena-first member's.** The level first strip's plane misses
/// the far end by 1.2ε, while the second strip's holds every cell within
/// 0.72ε: the key rule keeps the first record that holds. Red where the
/// merge keeps the arena-first record regardless, or refuses.
#[test]
fn a_half_dome_keeps_the_first_record_that_holds_it() {
    let (mut body, strips) = wall(&half_dome(4, 0.12), 0);
    let second = body.get_face(strips[1]).unwrap().surface;
    let out = body.merge_coplanar_faces(tol()).expect("the wall merges");
    let group = out
        .groups
        .iter()
        .find(|g| g.kept == strips[0] || g.absorbed.contains(&strips[0]))
        .expect("the wall is a group");
    assert_eq!(
        1 + group.absorbed.len(),
        strips.len(),
        "the wall is one face"
    );
    assert_eq!(
        body.get_face(group.kept).unwrap().surface,
        second,
        "the merged wall wears the second strip's record"
    );
    topo::validate_geometric(&body, tol()).expect("the merged body passes tier 3");
}

/// **A record a cell stands at the band's edge of is kept only where the
/// write gate certifies it.** `half_dome(5, 0.1)` (offsets 0, 0, −0.1,
/// −0.3, −0.6, −1.0, −1.5 ε) and `half_dome(6, 0.1)`: the second strip's
/// record holds the far end at 1.0ε to within rounding, where a point
/// margin can read Zero while the edge certificate's enclosure straddles
/// ε. Each wall either merges onto a record the gate certifies or stays,
/// read in band, and passes tier 3 either way. Red where the class reads an
/// edge by its point margins alone: it then keeps the second strip's record
/// and the act refuses `OneRecordUncertified`.
#[test]
fn a_record_at_the_band_edge_of_a_cell_is_kept_only_where_the_gate_certifies_it() {
    for t in [5, 6] {
        let (mut body, _) = wall(&half_dome(t, 0.1), 0);
        let out = body
            .merge_coplanar_faces(tol())
            .unwrap_or_else(|e| panic!("half_dome({t}, 0.1): the wall merges or stays: {e}"));
        for left in &out.skipped {
            assert!(
                matches!(
                    &left.reason,
                    MergeCoplanarError::ClassUnheld { refusal }
                        if matches!(refusal.reading, ClassReading::InBand(_))
                ),
                "half_dome({t}, 0.1): a cell at the band's edge reads in band: {left:?}"
            );
        }
        topo::validate_geometric(&body, tol())
            .unwrap_or_else(|e| panic!("half_dome({t}, 0.1): the wall passes tier 3: {e:?}"));
    }
}

/// How many faces of `body` lie on a plane square to `up`.
fn faces_across(body: &Body<f64>, up: [f64; 3]) -> usize {
    body.faces()
        .filter(|(_, face)| match body.get_surface(face.surface) {
            Ok(geom::Surface::Plane { frame, .. }) => {
                let n = frame.axis();
                (n.x * up[0] + n.y * up[1] + n.z * up[2]).abs() > 0.9
            }
            _ => false,
        })
        .count()
}

/// **A staircase across a filled notch builds in either member order.**
/// A U-shaped block whose two lands stand 1.5ε apart (two records, not
/// adjacent, so the block is a finished body), united with a brick
/// filling the notch whose top stands midway, 0.75ε from each land. The
/// glue's pairs make the three tops one class, read whole: neither
/// land's record holds the other land, and the fill's holds both. "U
/// then fill" lists the lands first, neither holds, so the fill's is
/// kept; "fill then U" keeps the fill's, the first listed. Both build
/// with one top. Red where the glue offers only its census's record, so
/// "U then fill" refuses
/// (`work/topo/the-n-ary-folds-build-or-refuse-turns-on-member-order.md`).
#[test]
fn a_staircase_across_a_filled_notch_builds_in_either_order() {
    let tol = tol();
    let eps = tol.eps();
    let h = 0.75;
    let (y1, y2, ym) = (1.0, 1.0 - 2.0 * h * eps, 1.0 - h * eps);
    let u = prism_z::<f64>(
        &[
            (0.0, 0.0),
            (3.0, 0.0),
            (3.0, y2),
            (2.0, y2),
            (2.0, 0.5),
            (1.0, 0.5),
            (1.0, y1),
            (0.0, y1),
        ],
        0.0,
        1.0,
        tol,
    )
    .body;
    let fill = prism_z::<f64>(
        &[(1.0, 0.5), (2.0, 0.5), (2.0, ym), (1.0, ym)],
        0.0,
        1.0,
        tol,
    )
    .body;
    let a = finished("the U block", u, tol);
    let b = finished("the fill", fill, tol);
    let union = |order: [&topo::AtRestBody<f64>; 2]| {
        let members: [topo::NaryMember<'_, f64>; 2] = [
            topo::NaryMember {
                body: order[0],
                rank: 0,
            },
            topo::NaryMember {
                body: order[1],
                rank: 1,
            },
        ];
        topo::nary_boolean(
            topo::NaryOp::Union,
            &members,
            topo::SweepStrategy::Realized,
            tol,
        )
    };
    for (label, order) in [("U then fill", [&a, &b]), ("fill then U", [&b, &a])] {
        let run = union(order);
        let Some(result) = run.result() else {
            panic!("{label} builds: {:?}", run.end);
        };
        assert_eq!(
            faces_across(&result.body, [0.0, 1.0, 0.0]),
            2,
            "{label}: the three tops are one face, the bottom another"
        );
        topo::validate_geometric(&result.body, tol)
            .unwrap_or_else(|e| panic!("{label}: the result passes tier 3: {e:?}"));
    }
}
