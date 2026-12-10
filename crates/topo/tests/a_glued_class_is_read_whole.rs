//! **A glued class is read whole before an act makes it one** (DESIGN
//! `[verdicts.closeness]`, `[coincidence.door]`; this crate's README
//! `[topo.one-record.token]`).
//!
//! A prism's front wall is a row of unit-wide planar strips, each on its
//! own plane record, standing off `y = 0` by a profile that climbs and
//! falls: every adjacent pair reads one carrier, while the strips' cells
//! drift from one another by the profile's spread. The merge's run is
//! the whole wall, and it acts only where some record the wall wears
//! holds every cell it moves within ε; otherwise it refuses typed, the
//! input to blame. One fold step reads the faces it moves against the
//! record they land on, whatever verdict proposed the pair.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::Tol;
use topo::test_support::{finished, prism_z};
use topo::{
    Body, BooleanError, ClassReading, ClassUnheld, FaceKey, MergeCoplanarError, NaryEnd,
    NaryRefusal,
};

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

/// The merge's refusal of `y`'s wall, with the wall: the class reading's,
/// the body untouched.
fn refused(y: &[f64], first: usize) -> (ClassUnheld, String, Vec<FaceKey>) {
    let (mut body, strips) = wall(y, first);
    let before = body.faces().count();
    let err = body
        .merge_coplanar_faces(tol())
        .expect_err("no record the wall wears holds every cell it moves");
    assert_eq!(
        body.faces().count(),
        before,
        "a refusal leaves the body as found"
    );
    let text = err.to_string();
    let MergeCoplanarError::ClassUnheld { refusal } = err else {
        panic!("the class reading refuses, typed: {text}");
    };
    assert!(
        !text.contains(geom_core::KERNEL_DEFECT_ENDING) && text.contains("tighten ε"),
        "the refusal blames the input and offers the class's lever: {text}"
    );
    (refusal, text, strips)
}

/// How far the refusal's worst cell stands off the record it names, in ε.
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

/// **A bump whose crest stands 1.6ε off every record refuses in band,
/// the input to blame.** It used to merge, deleting the crest. The
/// refusal names a crest vertex against the arena-first strip's record,
/// the one the key rule keeps. Red where the merge flattens the crest, or
/// refuses with the kernel-defect wording.
#[test]
fn a_bump_in_band_refuses_typed_naming_its_crest() {
    let (refusal, text, strips) = refused(&bump(4, 0.1), 0);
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

/// **A bump whose crest stands 12.1ε off, past K·ε, refuses typed and
/// definite**, though every link reads Zero. It used to merge and pass
/// tier 3. Red where it merges, or refuses in band.
#[test]
fn a_bump_past_k_eps_refuses_typed_and_definite() {
    let (refusal, text, _) = refused(&bump(5, 0.484), 0);
    assert!(
        matches!(refusal.reading, ClassReading::Definite(_)),
        "the crest stands definitely off: {text}"
    );
    assert!(
        (off_in_eps(&refusal) - 12.1).abs() < 1e-6,
        "the worst cell is the crest: {text}"
    );
}

/// **A dome whose rims stand 1.5ε below its crest strip refuses in band,
/// the input to blame, naming a rim vertex against the crest's record.**
/// The crest strip is the arena-first member, and no record holds both
/// rims. It used to refuse with the kernel-defect wording, from a rim
/// edge's certification on the crest's plane. Red where the refusal
/// blames the kernel.
#[test]
fn a_dome_refuses_naming_a_rim_against_the_crest() {
    let (refusal, text, strips) = refused(&dome(5, 0.1), 5);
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
/// ε. Each wall either merges onto a record the gate certifies (tier 3
/// passes) or refuses typed in band; it never refuses with the
/// kernel-defect wording. Red where the class reads an edge by its point
/// margins alone: it then keeps the second strip's record and the act
/// refuses `OneRecordUncertified`.
#[test]
fn a_record_at_the_band_edge_of_a_cell_is_kept_only_where_the_gate_certifies_it() {
    for t in [5, 6] {
        let (mut body, _) = wall(&half_dome(t, 0.1), 0);
        match body.merge_coplanar_faces(tol()) {
            Ok(_) => topo::validate_geometric(&body, tol()).unwrap_or_else(|e| {
                panic!("half_dome({t}, 0.1): the merged wall passes tier 3: {e:?}")
            }),
            Err(MergeCoplanarError::ClassUnheld { refusal }) => assert!(
                matches!(refusal.reading, ClassReading::InBand(_)),
                "half_dome({t}, 0.1): a cell at the band's edge refuses in band: {refusal}"
            ),
            Err(other) => panic!(
                "half_dome({t}, 0.1): the wall merges or refuses its class in band, \
                 not: {other}"
            ),
        }
    }
}

/// **A fold step reads the faces it moves against the record they land
/// on.** Three slabs: A flat, B falling 0.4ε per unit from A's edge, and
/// C, 30 long, continuing B's plane, so C's far top corner stands 12.4ε
/// off A's. The judgement of B and C reads them one carrier; the step
/// joining C to the accumulation, whose top wears A's record, reads C's
/// top against that record and refuses typed and definite, rather than
/// handing B–C's verdict to the accumulation and C. Red where the step
/// glues C onto A's record, or refuses with the kernel-defect wording.
#[test]
fn a_fold_step_reads_the_faces_it_moves_against_the_kept_record() {
    let tol = tol();
    let s = -0.4 * tol.eps();
    let z = |x: f64| if x <= 1.0 { 1.0 } else { 1.0 - s * (x - 1.0) };
    let slab = |x0: f64, x1: f64| {
        let profile = [(x0, 0.0), (x1, 0.0), (x1, z(x1)), (x0, z(x0))];
        finished("a slab", prism_z::<f64>(&profile, 0.0, 1.0, tol).body, tol)
    };
    let blocks = [slab(0.0, 1.0), slab(1.0, 2.0), slab(2.0, 32.0)];
    let members: Vec<topo::NaryMember<'_, f64>> = blocks
        .iter()
        .zip(0..)
        .map(|(body, rank)| topo::NaryMember { body, rank })
        .collect();
    let run = topo::nary_boolean(
        topo::NaryOp::Union,
        &members,
        topo::SweepStrategy::Realized,
        tol,
    );
    let NaryEnd::Refused(NaryRefusal::Step { member: 2, error }) = &run.end else {
        panic!("the step joining C refuses: {:?}", run.end);
    };
    let BooleanError::ClassUnheld { refusal } = &**error else {
        panic!("the step refuses at the class reading: {error}");
    };
    assert!(
        matches!(refusal.reading, ClassReading::Definite(_)),
        "C's far corner stands definitely off A's record: {error}"
    );
    assert!(
        !error.to_string().contains(geom_core::KERNEL_DEFECT_ENDING),
        "the refusal blames the input: {error}"
    );
}

/// **The glue's refusal turns on member order, and says so.** A U-shaped
/// block whose two lands stand 1.5ε apart (two records, not adjacent, so
/// the block is a finished body), united with a brick filling the notch
/// whose top stands midway, 0.75ε from each land. The fill's record
/// holds all three tops; neither land's holds the other. "U then fill"
/// keeps a land's record (the census's), so the glue refuses typed in
/// band, saying the record the glue keeps does not hold and naming
/// member order in its recourse; "fill then U" keeps the fill's and
/// builds (`work/topo/the-n-ary-folds-build-or-refuse-turns-on-member-order.md`).
#[test]
fn a_staircase_across_a_filled_notch_turns_on_member_order() {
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
        .end
    };
    let end = union([&a, &b]);
    let NaryEnd::Refused(NaryRefusal::Judgement { error, .. }) = &end else {
        panic!("U then fill refuses at the glue: {end:?}");
    };
    let BooleanError::ClassUnheld { refusal } = &**error else {
        panic!("U then fill refuses at the class reading: {error}");
    };
    let said = error.to_string();
    println!("U then fill: {said}");
    assert!(
        matches!(refusal.reading, ClassReading::InBand(_))
            && refusal.offered == topo::ClassOffer::GluesRecord,
        "{said}"
    );
    assert!(
        said.contains("the record the glue keeps")
            && !said.contains("no record they wear")
            && said.contains("the-n-ary-folds-build-or-refuse-turns-on-member-order"),
        "the refusal names the glue's record and member order: {said}"
    );
    let end = union([&b, &a]);
    assert!(
        !matches!(end, NaryEnd::Refused(_)),
        "fill then U builds: {end:?}"
    );
}
