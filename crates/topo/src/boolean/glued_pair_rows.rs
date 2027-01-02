//! **A glued pair is read through its record** (`[coincidence.booleans]`:
//! nothing is decided twice). The glue door decides a pair once, on its
//! margin over both faces, and records it; these rows pin what the
//! consuming sites read of such a pair, and the n-ary fold step that is
//! given one.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::{Glue, GluedPairs, glue, verify_glued_contacts};
use crate::AtRestBody;
use crate::boolean::fan::FanRead;
use crate::contact::GlueClass;
use crate::face_boxes::Indexed;
use crate::face_normal::face_carrier_desc;
use crate::test_support::finished;
use crate::test_support_fixtures::{
    FaceGeometry, brick, describe_as_intersections, prism_ops, prism_z,
};
use geom_brep::CarrierDesc;
use geom_core::{Band, Margin, Point3, Tol, Vec3};

fn tol() -> Tol {
    Tol::witness()
}

fn band() -> Band {
    Band::linear(tol()).unwrap()
}

/// `body` as the door reads it.
fn indexed(body: &crate::Body<f64>) -> Indexed<'_, f64> {
    Indexed::fresh(body, band())
}

/// The glue door over `a` and `b`, as a boolean runs it: the pairs it
/// decided, and the index the consuming sites read them through.
fn door(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> (Glue<f64>, GluedPairs<f64>) {
    let none = Glue::none();
    let decls = glue::decided_glue(&indexed(a), &indexed(b), &none, band())
        .unwrap()
        .into_owned();
    let verified = verify_glued_contacts(a, b, &decls, band()).unwrap();
    let declared = GluedPairs::build(&decls, verified, a, b, Default::default(), band()).unwrap();
    (decls, declared)
}

/// **A boolean records a glued pair on the margin the door decided it
/// on.** A brick on a cube (`Rest`) and two cubes side by side
/// (continuations, and `Rest` across their shared wall): each
/// one-carrier pair the door glued has one row in the union's
/// coincidences, whose margin is the face-pair door's own
/// ([`super::carrier_pair::carrier_pair_decided`]) and whose relation is
/// the class's.
#[test]
fn a_glued_pairs_row_carries_the_doors_margin() {
    let cube = |x: (f64, f64), z: (f64, f64)| {
        finished("a block", brick::<f64>(x, (0.0, 1.0), z, tol()), tol())
    };
    for (what, a, b) in [
        ("a brick on a cube", cube((0.0, 1.0), (0.0, 1.0)), {
            finished(
                "the brick",
                brick::<f64>((0.25, 0.75), (0.25, 0.75), (1.0, 2.0), tol()),
                tol(),
            )
        }),
        (
            "two cubes side by side",
            cube((0.0, 1.0), (0.0, 1.0)),
            cube((1.0, 2.0), (0.0, 1.0)),
        ),
    ] {
        let (decls, _) = door(&a, &b);
        let out = super::union(&a, &b, tol()).unwrap();
        let rows = &out.body().expect("the union builds").coincidences;
        let mut read = 0;
        for pair in decls
            .pairs
            .iter()
            .filter(|p| p.class().is_some_and(|class| class.is_one_carrier()))
        {
            let Ok(Ok(super::PairVerdict::One(verdict))) =
                super::carrier_pair::carrier_pair_decided(&a, pair.a, &b, pair.b, band())
            else {
                panic!("{what}: the door glued {pair:?} on a margin");
            };
            let margin = verdict.margin();
            let row: Vec<_> = rows
                .iter()
                .filter(|r| r.face_pair() == Some((pair.a, pair.b)))
                .collect();
            assert!(
                matches!(&row[..], [r] if r.margin == margin && Some(r.relation) == pair.class().map(|class| class.relation())),
                "{what}: {pair:?}'s row: {row:?}, the door's margin {margin:?}"
            );
            read += 1;
        }
        assert!(read > 0, "{what}: a one-carrier pair is glued");
    }
}

/// A point turned by `angle` about the line through `c` along the unit
/// `u` (Rodrigues).
fn turned(p: [f64; 3], c: [f64; 3], u: [f64; 3], angle: f64) -> Point3<f64> {
    let v = Vec3::new(p[0] - c[0], p[1] - c[1], p[2] - c[2]);
    let u = Vec3::new(u[0], u[1], u[2]);
    let (s, k) = angle.sin_cos();
    let r = v * k + u.cross(v) * s + u * (u.dot(v) * (1.0 - k));
    Point3::new(c[0] + r.x, c[1] + r.y, c[2] + r.z)
}

/// **A glued sector whose tilt at its arm is in band.** A prism on a
/// unit equilateral triangle rests on a prism on that triangle scaled by
/// 1.05 about its centroid, so each of the upper prism's bottom corners
/// pierces the lower prism's top, and its two bounds run inside that top
/// to the next corner: the sector's arm is the unit side. The upper
/// prism is turned about the bisector-square line through the centroid
/// by `1.1·ε` over that arm. Over the ball the door reads the pair on
/// (radius ≈ 0.69) the tilt is Zero and the pair glues `Rest`, its
/// bounds each read Zero off the top (`cos 30°` of the tilt, or none),
/// and the normals' cross levered at the unit arm is in band: the lump
/// the corner takes is the glued pair's, which reads no tilt of its own.
/// A corner site that measured the pair again over its arm would refuse
/// in band, so the union building, in both operand orders, is what
/// pins the consuming site to the record.
#[test]
fn a_glued_sector_with_an_in_band_tilt_at_its_arm_lumps_as_glued() {
    let h = 3f64.sqrt() / 2.0;
    let tri = [(0.0, 0.0), (1.0, 0.0), (0.5, h)];
    let c = [0.5, h / 3.0, 0.0];
    let scaled: Vec<(f64, f64)> = tri
        .iter()
        .map(|&(x, y)| (c[0] + 1.05 * (x - c[0]), c[1] + 1.05 * (y - c[1])))
        .collect();
    // Square to the bisector at the first corner, in the plane.
    let axis = [-0.5, h, 0.0];
    unites_as_glued_though_tilted_in_band(&scaled, &tri, (c, axis));
}

/// **A glued sector's divider, its tilt at its arm in band.** The corner
/// of the row above, reflex: a chevron whose notch, a three-quarter-turn
/// corner between two unit sides, stands inside the lower prism's top. The
/// corner is wider than a half turn, so it is divided, and the divider
/// leaves along the steepest line of the tilt: `1.1·ε` off the top at the
/// unit arm, in band, where each side reads Zero (`cos 45°` of it). Inside
/// a sector of the glued face the divider lies in the top by the record;
/// a pierce that measured it would refuse.
#[test]
fn a_glued_sectors_divider_in_band_at_its_arm_lies_in_the_partner() {
    let s = core::f64::consts::FRAC_1_SQRT_2;
    let chevron = [(0.0, 0.0), (-s, -s), (0.2, 0.0), (-s, s)];
    let around = [(-0.72, -0.73), (0.215, -0.03), (0.215, 0.03), (-0.72, 0.73)];
    // The centre of the chevron's box. The lower top's own is 0.87 in
    // half-diagonal, so over it the tilt is under the zero band.
    let c = [(0.2 - s) / 2.0, 0.0, 0.0];
    unites_as_glued_though_tilted_in_band(&around, &chevron, (c, [0.0, 1.0, 0.0]));
}

/// **A glued sector's edge, its tilt at its arm in band.** The first row's
/// two triangles, the upper one turned about the line square to its first
/// side: that side leaves its first corner `1.1·ε` off the lower top at the
/// unit arm, in band, and bounds a face glued to it, so it lies in the top
/// by the record. A pierce that measured the side there would refuse.
#[test]
fn a_glued_sectors_edge_in_band_at_its_arm_lies_in_the_partner() {
    let h = 3f64.sqrt() / 2.0;
    let tri = [(0.0, 0.0), (1.0, 0.0), (0.5, h)];
    let c = [0.5, h / 3.0, 0.0];
    let scaled = tri.map(|(x, y)| (c[0] + 1.05 * (x - c[0]), c[1] + 1.05 * (y - c[1])));
    unites_as_glued_though_tilted_in_band(&scaled, &tri, (c, [0.0, 1.0, 0.0]));
}

/// A unit-high prism on `upper` rests on one on `lower`, turned about the
/// line `about` in its base by `1.1·ε`: the door glues the two, `Rest`,
/// the tilt at a unit arm is in band, and the two unite in either order.
fn unites_as_glued_though_tilted_in_band(
    lower: &[(f64, f64)],
    upper: &[(f64, f64)],
    (c, axis): ([f64; 3], [f64; 3]),
) {
    let lower = finished(
        "the lower prism",
        prism_z::<f64>(lower, -1.0, 0.0, tol()).body,
        tol(),
    );
    let theta = 1.1 * band().zero();
    let mut body = crate::body::Body::<f64>::new();
    prism_ops(
        &mut body,
        upper,
        (0.0, 1.0),
        |x, y, z| turned([x, y, z], c, axis, theta),
        FaceGeometry::Certified,
        tol(),
    );
    describe_as_intersections(&mut body, tol());
    let upper = finished("the tilted prism", body, tol());

    let (decls, _) = door(&lower, &upper);
    let glued = decls
        .pairs
        .iter()
        .find(|p| p.class() == Some(GlueClass::Rest))
        .unwrap_or_else(|| {
            panic!(
                "the door glues the top against the tilted bottom, Rest: {:?}, {:?}",
                decls.pairs,
                super::union(&lower, &upper, tol()).err()
            )
        });
    let (na, nb) = match (
        face_carrier_desc(&lower, glued.a).unwrap(),
        face_carrier_desc(&upper, glued.b).unwrap(),
    ) {
        (
            CarrierDesc::Plane(geom_brep::PlaneDesc { normal: na, .. }),
            CarrierDesc::Plane(geom_brep::PlaneDesc { normal: nb, .. }),
        ) => (na, nb),
        other => panic!("two planes: {other:?}"),
    };
    assert!(
        crate::validate::decide(
            FanRead::SheetsParallel,
            Margin::levered(
                na.cross(nb).norm(),
                geom_core::test_support::fixture_lever(1.0)
            ),
            band()
        )
        .is_err(),
        "the tilt levered at the sector's unit arm is in band"
    );
    for (what, x, y) in [
        ("lower ∪ upper", &lower, &upper),
        ("upper ∪ lower", &upper, &lower),
    ] {
        let out = super::union(x, y, tol());
        assert!(
            out.is_ok(),
            "{what}: the union lumps each corner as the glued pair: {:?}",
            out.err()
        );
    }
}

/// **A fold given two Zeros whose ends stand in band keeps the record
/// that holds all three tops** (`[operations.operators]`: each glued
/// class across the members is decided once, over all of them, before
/// any fold step). Three unit blocks in a row along x: the first's top
/// flat at `z = 1`, the other two's tops one plane falling seven tenths
/// of ε per unit from `(1, 1)`. The outer two never meet, so they are
/// never judged; the first two tops glue on a Zero over both and the
/// last two are one plane, so the three tops are one class. The flat
/// record, listed first, does not hold the third top's far corners
/// (`2s` off it); the falling record holds the first top's corners
/// (`s` off it), so it is kept and the union builds with one top on it.
/// Red where the fold keeps the first step's record and reads the third
/// member against it (the step refused `VertexOnFace` in band there).
///
/// Falling, not rising: a rising top moves the first judgement's merged
/// result past `vol(A ∪ B) ≤ vol(A) + vol(B)`
/// (`reachhold/a-settled-declared-coincidence-crosses-a-tight-volume-bound`),
/// before any step runs.
#[test]
fn a_fold_given_two_zeros_whose_ends_stand_in_band_keeps_the_record_that_holds_all_three() {
    let s = -0.7 * band().zero();
    // A block over `x ∈ [x0, x0 + 1]`, `y ∈ [0, 1]`, its top through
    // `(x, top(x))`: the profile in the x–z plane, extruded along y.
    let block = |x0: f64, top: &dyn Fn(f64) -> f64| {
        let profile = [
            (x0, 0.0),
            (x0 + 1.0, 0.0),
            (x0 + 1.0, top(x0 + 1.0)),
            (x0, top(x0)),
        ];
        let mut body = crate::body::Body::<f64>::new();
        prism_ops(
            &mut body,
            &profile,
            (-1.0, 0.0),
            |u, v, w| Point3::new(u, -w, v),
            FaceGeometry::Certified,
            tol(),
        );
        describe_as_intersections(&mut body, tol());
        finished("a block", body, tol())
    };
    let falling = |x: f64| 1.0 + s * (x - 1.0);
    let blocks = [
        block(0.0, &|_| 1.0),
        block(1.0, &falling),
        block(2.0, &falling),
    ];
    let flat = Vec3::new(0.0, 0.0, 1.0);
    let sloped = Vec3::new(-s, 0.0, 1.0).normalize();
    let ball = 0.5 * 10f64.sqrt();
    assert!(
        crate::validate::decide(
            geom_brep::CarrierEqRead::PlaneReach,
            Margin::of(
                0.5 * s.abs()
                    + Margin::levered(
                        (flat - sloped).norm(),
                        geom_core::test_support::fixture_lever(ball)
                    )
                    .value()
            ),
            band()
        )
        .is_err(),
        "the ends' tops stand in band of each other over the three blocks' ball"
    );
    let members: Vec<crate::NaryMember<'_, f64>> = blocks
        .iter()
        .zip(0..)
        .map(|(body, rank)| crate::NaryMember { body, rank })
        .collect();
    let run = crate::nary_boolean(
        crate::NaryOp::Union,
        &members,
        crate::SweepStrategy::Realized,
        tol(),
    );
    assert_eq!(
        run.judgements
            .iter()
            .map(|j| (j.a, j.b))
            .collect::<Vec<_>>(),
        vec![(0, 1), (1, 2)],
        "the neighbours alone are judged: {:?}",
        run.end
    );
    assert!(
        matches!(run.end, crate::NaryEnd::Built),
        "the class is read once, before the fold: {:?}",
        run.end
    );
    let built = &run.steps.last().expect("the fold built").body.body;
    let tops: Vec<_> = built
        .faces()
        .filter_map(|(k, _)| match face_carrier_desc(built, k) {
            Some(CarrierDesc::Plane(geom_brep::PlaneDesc { normal, .. })) if normal.z > 0.5 => {
                Some(normal)
            }
            _ => None,
        })
        .collect();
    let [normal] = tops[..] else {
        panic!("one top across the three blocks: {tops:?}");
    };
    assert!(
        (normal - sloped).norm() < (normal - flat).norm(),
        "the top wears the falling record, the one that holds all three: {normal:?}"
    );
}

/// **A fold step glues a pair its face-pair door reads in band.** Three
/// blocks in a row along x: the first long (`x ∈ [-10, 1]`) and the
/// second unit, both topped flat at `z = 1`; the third unit, its top
/// falling `s = 0.4·ε` across y (`z = 1 − s·y`), so every corner of every
/// top stands within `s` of every other top's plane, and no vertex reads
/// off a face. The first two tops are one plane exactly; the second and
/// third glue on a Zero over their small ball. The accumulation's merged
/// top against the third top, read by the face-pair door itself, is in
/// band: the tilt levered over their long ball. The step builds: the
/// judgement only proposes the pair, and the step's class reading holds
/// the third top's cells within `s` of the record they land on
/// (`[verdicts.closeness]`, read at the cells, not levered over a ball).
/// Red where the step refuses a class its kept record holds.
#[test]
fn a_fold_step_glues_a_pair_its_door_reads_in_band_today() {
    let s = 0.4 * band().zero();
    let block = |x0: f64, x1: f64, fall: f64| {
        let profile = [(x0, 0.0), (x1, 0.0), (x1, 1.0), (x0, 1.0)];
        let mut body = crate::body::Body::<f64>::new();
        prism_ops(
            &mut body,
            &profile,
            (-1.0, 0.0),
            // y = -w; the top (v = 1) falls `fall` per unit of y.
            |u, v, w| Point3::new(u, -w, if v > 0.5 { v + fall * w } else { v }),
            FaceGeometry::Certified,
            tol(),
        );
        describe_as_intersections(&mut body, tol());
        finished("a block", body, tol())
    };
    let blocks = [
        block(-10.0, 1.0, 0.0),
        block(1.0, 2.0, 0.0),
        block(2.0, 3.0, s),
    ];
    let members: Vec<crate::NaryMember<'_, f64>> = blocks
        .iter()
        .zip(0..)
        .map(|(body, rank)| crate::NaryMember { body, rank })
        .collect();
    let run = crate::nary_boolean(
        crate::NaryOp::Union,
        &members,
        crate::SweepStrategy::Realized,
        tol(),
    );
    assert_eq!(
        run.judgements
            .iter()
            .map(|j| (j.a, j.b))
            .collect::<Vec<_>>(),
        vec![(0, 1), (1, 2)],
        "the neighbours alone are judged: {:?}",
        run.end
    );
    // The face-pair door over the accumulation's top and the third top.
    let acc = &run.steps.first().expect("the first step built").body.body;
    let top_of = |body: &crate::body::Body<f64>| {
        body.faces()
            .map(|(k, _)| k)
            .filter(|&k| {
                matches!(
                    face_carrier_desc(body, k),
                    Some(CarrierDesc::Plane(geom_brep::PlaneDesc { normal, .. })) if normal.z > 0.5
                )
            })
            .collect::<Vec<_>>()
    };
    let acc_tops = top_of(acc);
    let k_tops = top_of(&blocks[2]);
    assert_eq!(
        (acc_tops.len(), k_tops.len()),
        (1, 1),
        "one merged top, one third top"
    );
    let pairwise =
        super::carrier_pair::carrier_pair_decided(acc, acc_tops[0], &blocks[2], k_tops[0], band());
    assert!(
        matches!(pairwise, Ok(Err(_))),
        "the pairwise door refuses the merged top against the third top: {pairwise:?}"
    );
    assert!(
        matches!(run.end, crate::NaryEnd::Built),
        "the fold step glues it on the second judgement's record: {:?}",
        run.end
    );
}

/// **A glued tangency's row is what the glue door certified**, read
/// once. A unit cylinder wall about z and a brick whose face stands
/// `0.3·ε` off it at `x = 1`: the door glues the two `Tangent` on the
/// witness lane, and the declaration door records the touch's margin the
/// door decided, not a second reading. A pair the door decided nothing
/// of is refused there, not read again.
#[test]
fn a_glued_tangency_records_the_margin_the_door_certified() {
    use super::{BooleanError, Glued, GluedPair};
    let mut a = crate::body::Body::<f64>::new();
    let wall = crate::test_support_fixtures::cyl_wall_sheet(
        &mut a,
        crate::test_support_fixtures::CylFrame::canonical(1.0),
        (-0.5, 0.5),
        (0.0, 1.0),
        tol(),
    );
    crate::test_support_fixtures::set_sheet_sense(&mut a, wall, geom_brep::FaceSense::ALONG, tol());
    let x = 1.0 + 0.3 * band().zero();
    let b = brick::<f64>((x, x + 1.0), (-0.5, 0.5), (0.0, 1.0), tol());
    let none = Glue::none();
    let decls = glue::decided_glue(&indexed(&a), &indexed(&b), &none, band())
        .unwrap()
        .into_owned();
    let tangent: Vec<_> = decls
        .pairs
        .iter()
        .filter(|p| p.a == wall && p.class() == Some(GlueClass::Tangent))
        .collect();
    let [pair] = tangent[..] else {
        panic!("the door glues the wall and the brick's face tangent: {tangent:?}");
    };
    let Some(Glued::Tangent(tangency)) = pair.decided() else {
        panic!("a glued tangency carries what the door certified: {pair:?}");
    };
    assert!(
        !tangency.margin.is_invalid() && tangency.margin != geom_core::MarginDiag::value(0.0),
        "the fixture's touch reads a margin: {tangency:?}"
    );
    let verified = verify_glued_contacts(&a, &b, &decls, band()).unwrap();
    let rows: Vec<_> = verified
        .coincidences
        .iter()
        .enumerate()
        .filter(|(_, r)| r.face_pair() == Some((pair.a, pair.b)))
        .collect();
    let [(at, row)] = rows[..] else {
        panic!("one row for the tangency: {rows:?}");
    };
    assert!(
        row.margin == tangency.margin && row.relation == crate::Relation::SurfaceTangent,
        "the row carries the door's margin {:?}: {row:?}",
        tangency.margin
    );
    // The line runs through both faces' interiors, so the touch is a
    // face–face row citing the tangency's, on the door's margin.
    let touches: Vec<_> = verified
        .touches
        .iter()
        .filter(|t| (t.a, t.b) == (pair.a, pair.b))
        .collect();
    assert!(
        matches!(&touches[..], [t] if t.margin == tangency.margin && t.row == at),
        "the face–face row cites the tangency's row {at} on the door's margin: {touches:?}"
    );
    let (Some(crate::rim_wedge::Locus::Line(kept)), Some(crate::rim_wedge::Locus::Line(line))) =
        (verified.loci.get(&(pair.a, pair.b)), tangency.curve)
    else {
        panic!("the line the door decided is handed on: {tangency:?}");
    };
    assert!(
        kept.origin.equals_exactly(line.origin) && kept.dir.get().equals_exactly(line.dir.get()),
        "the line kept is the door's: {kept:?}, {line:?}"
    );
    assert_eq!(
        verified.tangent.get(&(pair.a, pair.b)).copied(),
        Some(super::TangentCert {
            kinds: (geom::SurfaceKind::Cylinder, geom::SurfaceKind::Plane),
            curve: true,
        }),
        "the cover reads the pair's kinds and a line locus"
    );
    let bare = Glue {
        pairs: vec![GluedPair::new(pair.a, pair.b, GlueClass::Tangent)],
        ..Glue::none()
    };
    assert!(
        matches!(
            verify_glued_contacts(&a, &b, &bare, band()),
            Err(BooleanError::ClassificationInvariant { .. })
        ),
        "a glued pair the door decided nothing of is read nowhere again"
    );
}

/// **A glued one-carrier pair's row is the margin the door decided it
/// on**, read once. A brick standing `0.3·ε` over a cube's top: the door
/// glues the top and the bottom `Rest` on a margin the gap reads, and the
/// declaration door records that margin, at the ladder that read it.
#[test]
fn a_glued_rest_pair_records_the_margin_the_door_decided() {
    use super::Glued;
    let lift = 1.0 + 0.3 * band().zero();
    let lower = finished(
        "the cube",
        brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol()),
        tol(),
    );
    let upper = finished(
        "the brick",
        brick::<f64>((0.25, 0.75), (0.25, 0.75), (lift, 2.0), tol()),
        tol(),
    );
    let none = Glue::none();
    let decls = glue::decided_glue(&indexed(&lower), &indexed(&upper), &none, band())
        .unwrap()
        .into_owned();
    let rest: Vec<_> = decls
        .pairs
        .iter()
        .filter(|p| p.class() == Some(GlueClass::Rest))
        .collect();
    let [pair] = rest[..] else {
        panic!(
            "the door glues the top and the bottom Rest: {:?}",
            decls.pairs
        );
    };
    let Some(Glued::OneCarrier { verdict, .. }) = pair.decided() else {
        panic!("a glued Rest pair carries the door's margin: {pair:?}");
    };
    let margin = verdict.margin();
    assert!(
        !margin.is_invalid() && margin != geom_core::MarginDiag::value(0.0),
        "the fixture's gap reads a margin: {margin:?}"
    );
    let verified = verify_glued_contacts(&lower, &upper, &decls, band()).unwrap();
    let rows: Vec<_> = verified
        .coincidences
        .iter()
        .filter(|r| r.face_pair() == Some((pair.a, pair.b)))
        .collect();
    assert!(
        matches!(&rows[..], [r] if r.margin == margin
            && r.relation == crate::Relation::SameOpposite
            && r.site == crate::DecisionSite::PlaneLadder),
        "the row carries the door's margin {margin:?}: {rows:?}"
    );
    assert!(verified.one_carrier.contains_key(&(pair.a, pair.b)));
}

/// **The glue door's exits for a tangency along a line**: two faces
/// whose boxes meet and whose carriers are tangent along a line glue
/// one `Tangent` on that line, and the cover takes both directions from
/// it. The one-sided cover has no other source for such a pair, so these
/// are the poses it rests on. A unit cylinder wall (`z ∈ [0, 1]` about
/// z, around azimuth 0) against a brick face on its tangent plane
/// `x = 1` and against a second cylinder wall touching it along the
/// ruling `x = 1, y = 0` from outside and from inside: each with the
/// faces overlapping along the ruling, and stacked so they meet on it at
/// one point (the rounded stack's corner). Two parallel walls tilted off
/// z, one inside the other, whose extents along the ruling are 0.05 apart
/// while their boxes still meet, stand apart: the pair is glued to nothing.
#[test]
fn a_tangency_along_a_line_glues_with_both_cover_directions() {
    use crate::Operand;
    use crate::test_support_fixtures::{CylFrame, cyl_wall_sheet, set_sheet_sense};
    let sheet = |frame: CylFrame, us: (f64, f64), vs: (f64, f64), sense: geom_brep::FaceSense| {
        let mut body = crate::body::Body::<f64>::new();
        let face = cyl_wall_sheet(&mut body, frame, us, vs, tol());
        set_sheet_sense(&mut body, face, sense, tol());
        (body, face)
    };
    let outside = |origin: Point3<f64>, u_ref: Vec3<f64>, axis: Vec3<f64>| CylFrame {
        origin,
        axis,
        radius: 1.0,
        u_ref,
    };
    let z = Vec3::unit_z();
    let theta = 0.6_f64;
    let tilted = CylFrame::tilted(1.0, theta);
    let fixtures = [
        ("plane, overlapping", (0.0, 1.0), None, (0.0, 1.0)),
        ("plane, meeting at a point", (0.0, 1.0), None, (1.0, 2.0)),
        (
            "cylinder outside, overlapping",
            (0.0, 1.0),
            Some((
                outside(Point3::new(2.0, 0.0, 0.0), -Vec3::unit_x(), z),
                (-0.5, 0.5),
            )),
            (0.0, 1.0),
        ),
        (
            "cylinder outside, meeting at a point",
            (0.0, 1.0),
            Some((
                outside(Point3::new(2.0, 0.0, 0.0), -Vec3::unit_x(), z),
                (-0.5, 0.5),
            )),
            (1.0, 2.0),
        ),
        (
            "cylinder inside, overlapping",
            (0.0, 1.0),
            Some((
                CylFrame {
                    origin: Point3::new(-1.0, 0.0, 0.0),
                    axis: z,
                    radius: 2.0,
                    u_ref: Vec3::unit_x(),
                },
                (-0.3, 0.3),
            )),
            (0.0, 1.0),
        ),
    ];
    let mut cases: Vec<(
        String,
        crate::body::Body<f64>,
        crate::FaceKey,
        crate::body::Body<f64>,
    )> = Vec::new();
    for (what, va, other, vb) in fixtures {
        let (a, wall) = sheet(
            CylFrame::canonical(1.0),
            (-0.5, 0.5),
            va,
            geom_brep::FaceSense::ALONG,
        );
        let b = match other {
            None => brick::<f64>((1.0, 2.0), (-0.5, 0.5), vb, tol()),
            Some((frame, us)) => sheet(frame, us, vb, geom_brep::FaceSense::AGAINST).0,
        };
        cases.push((what.into(), a, wall, b));
    }
    // The tilted pair: a wall of radius 2 about the first's axis shifted
    // back by one along the seam direction, so it holds the first inside
    // and touches it along the seam ruling, standing past it along that
    // ruling. Its azimuth window bends back over the first's end, so the
    // boxes meet where the faces do not.
    let (a, wall) = sheet(tilted, (-0.5, 0.5), (0.0, 1.0), geom_brep::FaceSense::ALONG);
    let (b, other) = sheet(
        CylFrame {
            origin: tilted.origin - tilted.u_ref,
            axis: tilted.axis,
            radius: 2.0,
            u_ref: tilted.u_ref,
        },
        (-0.5, 0.5),
        (1.05, 2.05),
        geom_brep::FaceSense::AGAINST,
    );
    let pad = crate::boxes::sweep_pad(band());
    assert!(
        crate::boxes::face_box(&a, wall, pad, band()).overlaps(&crate::boxes::face_box(
            &b,
            other,
            pad,
            band()
        )),
        "the tilted walls' boxes meet"
    );
    let none = Glue::none();
    let apart = glue::decided_glue(&indexed(&a), &indexed(&b), &none, band()).unwrap();
    assert!(apart.pairs.is_empty(), "walls apart: {:?}", apart.pairs);
    for (what, a, wall, b) in &cases {
        let none = Glue::none();
        let decls = glue::decided_glue(&indexed(a), &indexed(b), &none, band())
            .unwrap()
            .into_owned();
        let tangent: Vec<_> = decls
            .pairs
            .iter()
            .filter(|p| p.a == *wall && p.class() == Some(GlueClass::Tangent))
            .map(|p| p.b)
            .collect();
        assert!(
            !tangent.is_empty(),
            "{what}: the door glues the wall to a face tangent: {:?}",
            decls.pairs
        );
        let verified = verify_glued_contacts(a, b, &decls, band()).unwrap();
        for partner in &tangent {
            assert!(
                verified
                    .tangent
                    .get(&(*wall, *partner))
                    .is_some_and(|c| c.curve),
                "{what}: the tangency with {partner:?} is glued along a line: {:?}",
                verified.tangent
            );
        }
        let pairs = GluedPairs::build(&decls, verified, a, b, Default::default(), band()).unwrap();
        for &partner in &tangent {
            for (o1, f1, o2, f2) in [
                (Operand::A, *wall, Operand::B, partner),
                (Operand::B, partner, Operand::A, *wall),
            ] {
                assert!(
                    pairs.cover(o1, f1, o2, f2).is_some(),
                    "{what}: the cover holds {o1:?} {f1:?} against {o2:?} {f2:?}"
                );
            }
        }
    }
}

/// **A glued pair's verdict is read over every face its glue moves.**
/// A brick's face `y = 0` over `x ∈ [0, 1]`, and
/// a prism whose wall `y = 0` is two faces, over `x ∈ [0, 1]` and
/// `[1, 2]`, left on one surface record (a body below tier 3: its two
/// wall faces are not maximal). The brick's face meets both wall faces,
/// so each pair is decided and neither side's record is worn outside the
/// decided faces (the tops and the bottoms, glued as continuations, are
/// other records): the first-written side's record is kept, and the
/// glue moves the prism's decided face with its same-record neighbour.
/// Each pair's verdict is read over the brick's face on its seat and
/// both wall faces on the prism's, and holds as its region the ball over
/// all three it consumed, wider than the first pair's two faces. Red
/// where the glue uses a verdict read over the decided faces alone (the
/// one-record act's own check on that is
/// [`the_act_takes_no_verdict_read_over_fewer_faces_than_it_moves`]),
/// records the moved faces on the kept seat too, or holds the decided
/// pair's ball as a re-read verdict's region.
#[test]
fn a_glued_verdict_is_read_over_every_face_its_glue_moves() {
    let (brick, face, wall, [w1, w2]) = brick_against_a_wall_on_one_record();
    let b = &wall;
    let decls = glue::decided_glue(&indexed(&brick), &indexed(b), &Glue::none(), band())
        .unwrap()
        .into_owned();
    let decided = decls.one_carrier_faces();
    let mut read = Vec::new();
    let mut wider = false;
    for pair in decls.pairs.iter().filter(|p| p.a == face) {
        let Some(super::Glued::OneCarrier { verdict, .. }) = pair.decided() else {
            panic!("the door glued {pair:?} one carrier");
        };
        let census = pair.census(&brick, b, &decided);
        assert_eq!(census.kept, super::Operand::A, "the brick's record is kept");
        assert_eq!(
            census.moved,
            [w1, w2].into(),
            "the glue moves the decided wall face and its neighbour"
        );
        assert_eq!(
            verdict
                .read_over()
                .map(|faces| faces.iter().copied().collect::<Vec<_>>()),
            [vec![face], vec![w1, w2]],
            "{pair:?}: the verdict is read over the brick's face and both wall faces"
        );
        let consumed = super::carrier_pair::glue_extent(
            &brick,
            face,
            b,
            pair.b,
            (geom_brep::PairSide::Second, &census.moved),
            band(),
        )
        .unwrap()
        .reach;
        let decided_pair = super::carrier_pair::pair_extent(&brick, face, b, pair.b, band())
            .unwrap()
            .reach;
        let region = verdict.region();
        assert!(
            region.center().equals_exactly(consumed.center())
                && region.radius().to_bits() == consumed.radius().to_bits(),
            "{pair:?}: the region held is the ball over the three faces read, {consumed:?}: \
             {region:?}"
        );
        wider |= decided_pair.radius() < consumed.radius();
        read.push((pair.a, pair.b));
    }
    assert_eq!(
        read,
        vec![(face, w1), (face, w2)],
        "the brick's face is glued to both wall faces"
    );
    assert!(
        wider,
        "the ball over the three faces is wider than a decided pair's (the brick's face and the \
         first wall face)"
    );
}

/// The brick and prism of [`a_glued_verdict_is_read_over_every_face_its_glue_moves`]:
/// the brick's face `y = 0`, and the prism's two wall faces on one record.
fn brick_against_a_wall_on_one_record() -> (
    crate::body::Body<f64>,
    crate::entity::FaceKey,
    crate::body::Body<f64>,
    [crate::entity::FaceKey; 2],
) {
    let brick = brick::<f64>((0.0, 1.0), (-1.0, 0.0), (0.0, 1.0), tol());
    let mut prism = prism_z::<f64>(
        &[(0.0, 0.0), (1.0, 0.0), (2.0, 0.0), (2.0, 1.0), (0.0, 1.0)],
        0.0,
        1.0,
        tol(),
    );
    let [w1, w2] = [prism.side_faces[0], prism.side_faces[1]];
    let (key, sense) = prism
        .body
        .get_face(w1)
        .map(|wall| (wall.surface, wall.sense))
        .unwrap();
    prism
        .body
        .set_face_surface_unvouched_for_tests(w2, crate::euler::FaceSurface::Shared { key, sense })
        .unwrap();
    let face = brick
        .faces()
        .map(|(k, _)| k)
        .find(|&k| {
            matches!(face_carrier_desc(&brick, k),
                Some(CarrierDesc::Plane(geom_brep::PlaneDesc { normal, .. })) if normal.y > 0.99)
        })
        .unwrap();
    (brick, face, prism.body, [w1, w2])
}

/// **The one-record act refuses a verdict read over fewer faces than its
/// census moves.** The brick's face against the first wall face alone is
/// one carrier, read over those two faces; the census of that pair moves
/// both wall faces (they wear one record), and a verdict not read over the
/// second is no use on it, which the act's check panics on. Red where the
/// check uses the verdict on the decided pair alone.
#[test]
#[should_panic(expected = "is no use on")]
fn the_act_takes_no_verdict_read_over_fewer_faces_than_it_moves() {
    let (brick, face, wall, [w1, w2]) = brick_against_a_wall_on_one_record();
    let verdict = match super::carrier_pair_decided(&brick, face, &wall, w1, band()) {
        Ok(Ok(super::PairVerdict::One(verdict))) => verdict,
        other => panic!("the brick's face and the wall read one carrier: {other:?}"),
    };
    let decided = [[face].into(), [w1, w2].into()];
    let census = glue::GlueCensus::of((&brick, face), (&wall, w1), &decided, None);
    assert_eq!(
        census.moved,
        [w1, w2].into(),
        "the census moves both wall faces"
    );
    super::ops::used_on_every_moved_face(
        &super::OneCarrierGlue::read(verdict),
        (&brick, &wall),
        (face, w1),
        &census,
    );
}

/// **The one-record act's check, the first operand moving.** As
/// [`the_act_takes_no_verdict_read_over_fewer_faces_than_it_moves`] with
/// the seats turned: the prism is the first operand and its two wall
/// faces move, the brick's record kept, and a verdict read over the brick's
/// face and the first wall face alone is no use on the second. Red where
/// the check's first-operand arm uses the verdict on the decided pair
/// alone.
#[test]
#[should_panic(expected = "is no use on")]
fn the_act_takes_no_verdict_read_over_fewer_faces_than_its_first_operand_moves() {
    let (brick, face, wall, [w1, w2]) = brick_against_a_wall_on_one_record();
    let verdict = match super::carrier_pair_decided(&wall, w1, &brick, face, band()) {
        Ok(Ok(super::PairVerdict::One(verdict))) => verdict,
        other => panic!("the wall and the brick's face read one carrier: {other:?}"),
    };
    let decided = [[w1, w2].into(), [face].into()];
    let census = glue::GlueCensus::of(
        (&wall, w1),
        (&brick, face),
        &decided,
        Some(super::Operand::B),
    );
    assert_eq!(
        (census.moving(), census.moved.clone()),
        (super::Operand::A, [w1, w2].into()),
        "the census moves both wall faces, on the first operand"
    );
    super::ops::used_on_every_moved_face(
        &super::OneCarrierGlue::read(verdict),
        (&wall, &brick),
        (w1, face),
        &census,
    );
}

/// **The Boolean's result lowering makes the one-record act's check.** A
/// glue whose pair holds a verdict read over the prism's first wall face
/// and the brick's face alone, the brick's record kept (so the prism, the
/// first operand, moves both its wall faces), handed to
/// `GluedClasses::of_result` itself: the lowering panics before it
/// lowers a class. The result stands in for a Boolean's: the prism's own
/// faces (an A clone's keys are result keys) and the brick's record
/// bridged to another of its records. Red where the lowering does not
/// make the check, or makes it on the decided pair alone.
#[test]
#[should_panic(expected = "is no use on")]
fn the_result_lowering_takes_no_verdict_read_over_fewer_faces_than_it_moves() {
    let (brick, face, wall, [w1, w2]) = brick_against_a_wall_on_one_record();
    let verdict = match super::carrier_pair_decided(&wall, w1, &brick, face, band()) {
        Ok(Ok(super::PairVerdict::One(verdict))) => verdict,
        other => panic!("the wall and the brick's face read one carrier: {other:?}"),
    };
    assert_eq!(
        verdict
            .read_over()
            .map(|faces| faces.iter().copied().collect::<Vec<_>>()),
        [vec![w1], vec![face]],
        "the verdict is read over the decided pair alone"
    );
    let decls = Glue {
        pairs: vec![super::GluedPair::one_carrier(
            w1,
            face,
            verdict,
            super::Operand::B,
        )],
        ..Glue::none()
    };
    let wall_record = wall.get_face(w1).unwrap().surface;
    let elsewhere = wall
        .faces()
        .map(|(_, f)| f.surface)
        .find(|&k| k != wall_record)
        .unwrap();
    let mut graft = crate::graft::GraftMap::default();
    graft
        .surfaces
        .insert(brick.get_face(face).unwrap().surface, elsewhere);
    assert!(
        wall.get_face(w2).unwrap().surface == wall_record,
        "the second wall face wears the record the census moves"
    );
    let _ = super::ops::GluedClasses::of_result(
        super::BooleanOp::Union,
        &wall,
        (&wall, &brick),
        &decls,
        (&super::ops::Descendants::default(), &graft),
    );
}

/// A brick on a brick and the door's index over them, a copy of the
/// upper whose bottom wears a record of its own, and the `Rest` pair.
struct RestAndARekeyedCopy {
    lower: AtRestBody<f64>,
    upper: AtRestBody<f64>,
    rekeyed: crate::body::Body<f64>,
    declared: GluedPairs<f64>,
    pair: (crate::entity::FaceKey, crate::entity::FaceKey),
}

/// A brick on a brick, glued `Rest` by the door, and a copy of the upper
/// whose bottom wears a record of its own (the same plane).
fn rest_and_a_rekeyed_copy() -> RestAndARekeyedCopy {
    let lower = finished(
        "lower",
        brick::<f64>((0.0, 2.0), (0.0, 2.0), (0.0, 1.0), tol()),
        tol(),
    );
    let upper = finished(
        "upper",
        brick::<f64>((0.0, 1.0), (0.0, 1.0), (1.0, 2.0), tol()),
        tol(),
    );
    let (decls, declared) = door(&lower, &upper);
    let pair = decls
        .pairs
        .iter()
        .find(|p| p.class() == Some(GlueClass::Rest))
        .map(|p| (p.a, p.b))
        .expect("the door glues the top and the bottom Rest");
    let mut rekeyed = (*upper).clone();
    let plane = rekeyed.face(pair.1).unwrap().surface().unwrap().clone();
    let sense = rekeyed.get_face(pair.1).unwrap().sense;
    rekeyed
        .set_face_surface_unvouched_for_tests(
            pair.1,
            crate::euler::FaceSurface::New {
                surface: plane,
                sense,
            },
        )
        .unwrap();
    RestAndARekeyedCopy {
        lower,
        upper,
        rekeyed,
        declared,
        pair,
    }
}

/// **The glue's record is a use only on the faces and records it read,
/// and a failed check is never "not glued".** On the operands the door
/// read, the pair's record is a use; on a copy whose face wears another
/// record it is no use, and `glued_use` panics rather than answer `None`,
/// which its readers (`recl::require_same`, `vtxfac`, `pair_search`'s
/// closure) would take for an unglued pair. Red where `glued_use`
/// restates the orientation without the key check, or answers `None` on
/// a failed one.
#[test]
#[should_panic(expected = "is no use on those faces as they stand")]
fn a_glued_pairs_record_is_no_use_on_a_face_that_wears_another_record() {
    use super::Operand::{A, B};
    let RestAndARekeyedCopy {
        lower,
        upper,
        rekeyed,
        declared,
        pair: (fa, fb),
    } = rest_and_a_rekeyed_copy();
    assert!(
        declared
            .glued_use((A, &lower, fa), (B, &upper, fb))
            .is_some(),
        "a use on the operands read"
    );
    let _ = declared.glued_use((A, &lower, fa), (B, &rekeyed, fb));
}

/// **The settled pairs are uses only on the operands read.** As
/// [`a_glued_pairs_record_is_no_use_on_a_face_that_wears_another_record`],
/// through `settled`. Red where `settled` restates the orientation without
/// the key check.
#[test]
#[should_panic(expected = "is no use on those faces")]
fn the_settled_pairs_are_no_use_on_a_face_that_wears_another_record() {
    let RestAndARekeyedCopy {
        lower,
        upper,
        rekeyed,
        declared,
        ..
    } = rest_and_a_rekeyed_copy();
    assert!(
        declared.settled(&lower, &upper).count() > 0,
        "the settled pairs are uses on the operands read"
    );
    let _ = declared.settled(&lower, &rekeyed).count();
}

/// **A pair on one carrier whose faces are shown apart is a fact and no
/// coincidence** ([`super::Glued::Parted`]). A post stands in the notch of a
/// U, both on one ground plane and equally tall, so their boxes meet and no
/// direction parts their caps. The door holds the two cap pairs. No glue
/// leaves either on one record, so neither turns the side a glue keeps, and
/// neither leaves a row; the declaration door holds both as one carrier,
/// which the crossing layer asks.
#[test]
fn a_parted_pair_holds_its_carrier_and_decides_no_coincidence() {
    let prism = |sides: &[(f64, f64)]| {
        finished(
            "a prism",
            prism_z::<f64>(sides, 0.0, 1.0, tol()).body,
            tol(),
        )
    };
    let u = prism(&[
        (0.0, 0.0),
        (3.0, 0.0),
        (3.0, 3.0),
        (2.0, 3.0),
        (2.0, 1.0),
        (1.0, 1.0),
        (1.0, 3.0),
        (0.0, 3.0),
    ]);
    let post = prism(&[(1.25, 1.25), (1.75, 1.25), (1.75, 1.75), (1.25, 1.75)]);
    let (decls, declared) = door(&u, &post);
    let parted = |p: &&super::GluedPair| matches!(p.decided(), Some(super::Glued::Parted(_)));
    let pairs: Vec<_> = decls.pairs.iter().filter(parted).collect();
    assert_eq!(pairs.len(), 2, "both cap pairs: {:?}", decls.pairs);
    assert!(
        decls
            .one_carrier_faces()
            .iter()
            .all(|faces| faces.is_empty()),
        "no glue leaves a face of a parted pair on another's record"
    );
    let verified = verify_glued_contacts(&u, &post, &decls, band()).unwrap();
    for pair in pairs {
        let faces = Some((pair.a, pair.b));
        assert!(
            (verified.coincidences.iter()).all(|row| row.face_pair() != faces),
            "a parted pair leaves no row"
        );
        assert!(declared.verified_one_carrier(
            super::Operand::A,
            pair.a,
            super::Operand::B,
            pair.b
        ));
    }
}

/// **An edge that leaves a glued wall's carrier at the next wall's vertex is
/// unread against the glued one, and its name says so.** A wedge lies on the
/// unit cylinder along a ruling. The slanted edge of its flat side ends on that
/// ruling past the wall, at a vertex of a second wall there, and runs back over
/// the first. The end is off the first wall. The edge beside it is in the band
/// of the carrier for a stretch, and no reading says that the stretch is off the
/// wall too. Red where the pair goes as clear, which leaves nothing.
#[test]
fn an_edge_off_a_glued_wall_at_anothers_vertex_is_unread() {
    use super::Operand;
    use super::reduce::{ContactAcc, SweepKnobs, SweepStrategy, sweep_direction};
    use crate::test_support_fixtures::{CylFrame, cyl_wall_sheet, set_sheet_sense};
    use geom_core::k_stats::{Bracket, CandidateRead, Mark};
    // The cylinder's axis is `y`, and its highest ruling is `x = 0`, `z = 1`.
    let round = CylFrame {
        axis: Vec3::unit_y(),
        u_ref: Vec3::unit_z(),
        ..CylFrame::canonical(1.0)
    };
    let mut walls = crate::Body::<f64>::new();
    let wall = cyl_wall_sheet(&mut walls, round, (-0.5, 0.5), (0.0, 1.0), tol());
    let next = cyl_wall_sheet(&mut walls, round, (0.0, 0.5), (1.5, 2.5), tol());
    for face in [wall, next] {
        set_sheet_sense(&mut walls, face, geom_brep::FaceSense::ALONG, tol());
    }
    let (on_wall, past_it, off) = ((0.0, 0.2), (0.0, 1.5), (-1.0, 0.2));
    let mut wedge = prism_z::<f64>(&[on_wall, past_it, off], 1.0, 2.0, tol()).body;
    let none = Glue::none();
    let decls = glue::decided_glue(&indexed(&wedge), &indexed(&walls), &none, band())
        .unwrap()
        .into_owned();
    let glued = decls
        .pairs
        .iter()
        .any(|p| p.b == wall && p.class() == Some(GlueClass::Tangent));
    assert!(
        glued,
        "the wedge touches the wall along the ruling: {:?}",
        decls.pairs
    );
    let verified = verify_glued_contacts(&wedge, &walls, &decls, band()).unwrap();
    let declared =
        GluedPairs::build(&decls, verified, &wedge, &walls, Default::default(), band()).unwrap();
    let slanted = wedge.edges().position(|(key, _)| {
        let (u, v) = crate::query::edge_ends(&wedge, key);
        let [u, v] = [u, v].map(|v| wedge.resolve_vertex_point(v, crate::live::Proven));
        let is = |p: Point3<f64>, (x, y): (f64, f64)| (p - Point3::new(x, y, 1.0)).norm() < 1e-12;
        (is(u, past_it) && is(v, off)) || (is(v, past_it) && is(u, off))
    });
    let place = [
        slanted.unwrap(),
        walls.faces().position(|(key, _)| key == wall).unwrap(),
    ];
    let tips = crate::sector_shape::SlitTips::of(&wedge);
    let bracket = Bracket::open();
    sweep_direction(
        (&mut wedge, &tips),
        &mut walls,
        Operand::A,
        &declared,
        &mut ContactAcc::default(),
        band(),
        SweepStrategy::Realized,
        &SweepKnobs::default(),
        None,
        &mut Vec::new(),
        &crate::separating::OperandAxes::new(),
        tol(),
    )
    .unwrap();
    let record = bracket.finish();
    let named: Vec<_> = record.marks.iter().filter_map(Mark::candidate).collect();
    let here = place.map(|k| u32::try_from(k).unwrap());
    let read = named
        .iter()
        .find(|(_, pair)| *pair == here)
        .map(|(read, _)| *read);
    assert_eq!(
        read,
        Some(CandidateRead::Unread),
        "{here:?} among {named:?}"
    );
}

/// **A pair whose pieces touch and do not is one that touches**
/// (`BooleanBody::respell_face_pairs`): the tool is a slab whose top is flush
/// with a cube's and a bar that parts that top beside the cube, so one piece
/// of the slab's top touches the cube's top and the other does not. Read back
/// to the tool's own faces the two pieces are one face, on a row, and no pair
/// shown apart.
#[test]
fn two_pieces_of_a_tools_face_read_back_to_one_pair_and_its_row() {
    let square = |lo: f64, hi: f64| [(lo, lo), (hi, lo), (hi, hi), (lo, hi)];
    let body = |sides: &[(f64, f64)], lo, hi| {
        finished("a prism", prism_z::<f64>(sides, lo, hi, tol()).body, tol())
    };
    let cube = body(&square(0.0, 1.0), 0.0, 1.0);
    let slab = body(&square(-0.5, 3.0), 0.5, 1.0);
    let bar = [(-1.0, 3.4), (4.0, -1.6), (4.0, -1.2), (-1.0, 3.8)];
    let bar = body(&bar, 0.7, 1.5);
    let mut tool = crate::Assembled::<f64>::new();
    for piece in [&slab, &bar] {
        tool.graft_finished(piece, None, tol()).unwrap();
    }
    let tool = crate::finish_assembled(tool, tol()).unwrap().body;
    let crate::BooleanResult::Body(cut) = crate::subtract(&cube, &tool, tol()).unwrap() else {
        unreachable!("half the cube is left")
    };
    let rowed: Vec<_> = cut
        .coincidences
        .iter()
        .filter_map(|r| r.face_pair())
        .collect();
    assert!(
        !rowed.is_empty(),
        "the premise: the flush tops are on a row"
    );
    for pair in &cut.parted {
        assert!(
            tool.get_face(pair.b()).is_some(),
            "{pair:?} names no face of the tool"
        );
        assert!(
            !rowed.contains(&(pair.a(), pair.b())),
            "{pair:?} beside the rows {rowed:?}"
        );
    }
    for v in &cut.verdicts {
        assert!(rowed.contains(&(v.a(), v.b())), "a verdict beside its row");
    }
}
