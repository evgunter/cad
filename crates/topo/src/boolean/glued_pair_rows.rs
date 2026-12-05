//! **A glued pair is read through its record** (`[coincidence.booleans]`:
//! nothing is decided twice). The glue door decides a pair once, on its
//! margin over both faces, and records it; these rows pin what the
//! consuming sites read of such a pair, and the n-ary fold step that is
//! given one.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::{Glue, GluedPairs, glue, verify_glued_contacts};
use crate::AtRestBody;
use crate::body::Body;
use crate::contact::GlueClass;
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

/// The glue door over `a` and `b`, as a boolean runs it: the pairs it
/// decided, the index the consuming sites read them through, and the
/// operands as its act left them.
fn door(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> (Glue<f64>, GluedPairs<f64>, [Body<f64>; 2]) {
    let none = Glue::none();
    let (decls, [a, b]) = glue::decided_glue(a, b, &none, band(), tol())
        .unwrap()
        .into_parts();
    let verified = verify_glued_contacts(&a, &b, &decls, band()).unwrap();
    let declared = GluedPairs::build(&decls, verified, &a, &b, Default::default(), band()).unwrap();
    (decls, declared, [a, b])
}

/// **A boolean records a glued pair on the margin the door decided it
/// on.** A brick on a cube (`Rest`) and two cubes side by side
/// (continuations, and `Rest` across their shared wall): each
/// one-carrier pair the door glued has one row in the union's
/// coincidences, whose margin is the reading that kept A's record: B's
/// face read against it over itself
/// ([`super::carrier_pair::zero_against`]), and whose relation is the
/// class's.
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
        let (decls, ..) = door(&a, &b);
        let out = super::union(&a, &b, tol()).unwrap();
        let rows = &out.body().expect("the union builds").coincidences;
        let mut read = 0;
        for pair in decls.pairs.iter().filter(|p| p.class().is_one_carrier()) {
            let Ok(verdict) = super::carrier_pair::zero_against((&b, pair.b), (&a, pair.a), band())
            else {
                panic!("{what}: the door glued {pair:?} on a margin");
            };
            let margin = verdict.margin();
            let row: Vec<_> = rows
                .iter()
                .filter(|r| r.face_pair() == Some((pair.a, pair.b)))
                .collect();
            assert!(
                matches!(&row[..], [r] if r.margin == margin && r.relation == pair.class().relation()),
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
    let lower = finished(
        "the lower prism",
        prism_z::<f64>(&scaled, -1.0, 0.0, tol()).body,
        tol(),
    );
    // Square to the bisector at the first corner, in the plane.
    let axis = [-0.5, h, 0.0];
    let theta = 1.1 * band().zero();
    let mut body = crate::body::Body::<f64>::new();
    prism_ops(
        &mut body,
        &tri,
        (0.0, 1.0),
        |x, y, z| turned([x, y, z], c, axis, theta),
        FaceGeometry::Certified,
        tol(),
    );
    describe_as_intersections(&mut body, tol());
    let upper = finished("the tilted prism", body, tol());

    let (decls, ..) = door(&lower, &upper);
    let glued = decls
        .pairs
        .iter()
        .find(|p| p.class() == GlueClass::Rest)
        .expect("the door glues the top against the tilted bottom, Rest");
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
            "bool_faces_parallel",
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

/// **A fold step given two Zeros whose ends stand in band reads the
/// third member's vertices off the merged face by value, and refuses
/// there**: no ladder meets the ends' gap. Three unit blocks in a row
/// along x: the first's top flat at `z = 1`, the other two's tops one
/// plane falling seven tenths of ε per unit from `(1, 1)`. The outer two
/// never meet, so they are never judged; the first two tops glue on a
/// Zero over both (the fall over their ball is under ε), and the last
/// two are one plane. The first and last tops stand in band over the
/// three blocks' ball. The second step joins the third block to the
/// accumulation whose top is the first two merged on the flat plane,
/// given the second pair's continuation, and the third block's far top
/// corners read `2s` off that plane: `VertexOnFace` in band. A fall
/// whose corners stay inside the zero band builds instead
/// (`a_fold_step_glues_a_pair_its_door_reads_in_band_today`).
///
/// Falling, not rising: a rising top moves the first judgement's merged
/// result past `vol(A ∪ B) ≤ vol(A) + vol(B)`
/// (`reachhold/a-settled-declared-coincidence-crosses-a-tight-volume-bound`),
/// before any step runs.
#[test]
fn a_fold_step_given_two_zeros_whose_ends_stand_in_band_refuses_at_a_vertex() {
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
            "carrier_plane_reach",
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
    let inputs: Vec<crate::MemberInputs> = (0..3)
        .map(|rank| crate::MemberInputs {
            rank,
            ..crate::MemberInputs::default()
        })
        .collect();
    let members: Vec<crate::NaryMember<'_, f64>> = blocks
        .iter()
        .zip(&inputs)
        .map(|(body, inputs)| crate::NaryMember { body, inputs })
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
    let crate::NaryEnd::Refused(crate::NaryRefusal::Step { member: 2, error }) = &run.end else {
        panic!("the second step refuses: {:?}", run.end);
    };
    let super::BooleanError::Escalated { decision, diag } = **error else {
        panic!("a vertex on the merged top, in band: {error:?}");
    };
    assert_eq!(
        format!("{decision:?}"),
        "Coincidence(VertexOnFace, Spent(Continuation))",
        "the vertex on the glued top, read by value"
    );
    assert_eq!(
        diag.predicate,
        Some("bool_vertex_face_side"),
        "the far corners' side of the flat top: {diag:?}"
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
/// band: the tilt levered over their long ball. The step builds on the
/// second judgement's record alone. This pins today's Built while
/// `work/topo/a-fold-step-glues-a-pair-its-door-reads-in-band`
/// asks whether `[verdicts.closeness]`'s topology or D10's band governs
/// the pair.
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
    let inputs: Vec<crate::MemberInputs> = (0..3)
        .map(|rank| crate::MemberInputs {
            rank,
            ..crate::MemberInputs::default()
        })
        .collect();
    let members: Vec<crate::NaryMember<'_, f64>> = blocks
        .iter()
        .zip(&inputs)
        .map(|(body, inputs)| crate::NaryMember { body, inputs })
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
    crate::test_support_fixtures::set_sheet_sense(&mut a, wall, true, tol());
    let x = 1.0 + 0.3 * band().zero();
    let b = brick::<f64>((x, x + 1.0), (-0.5, 0.5), (0.0, 1.0), tol());
    let none = Glue::none();
    let decls = glue::decided_glue(&a, &b, &none, band(), tol())
        .unwrap()
        .into_parts()
        .0;
    let tangent: Vec<_> = decls
        .pairs
        .iter()
        .filter(|p| p.a == wall && p.class() == GlueClass::Tangent)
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
    let decls = glue::decided_glue(&lower, &upper, &none, band(), tol())
        .unwrap()
        .into_parts()
        .0;
    let rest: Vec<_> = decls
        .pairs
        .iter()
        .filter(|p| p.class() == GlueClass::Rest)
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
/// z, one inside the other, whose extents along the ruling are disjoint
/// while their boxes still meet, glue it too.
#[test]
fn a_tangency_along_a_line_glues_with_both_cover_directions() {
    use crate::Operand;
    use crate::test_support_fixtures::{CylFrame, cyl_wall_sheet, set_sheet_sense};
    let sheet = |frame: CylFrame, us: (f64, f64), vs: (f64, f64), sense: bool| {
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
        let (a, wall) = sheet(CylFrame::canonical(1.0), (-0.5, 0.5), va, true);
        let b = match other {
            None => brick::<f64>((1.0, 2.0), (-0.5, 0.5), vb, tol()),
            Some((frame, us)) => sheet(frame, us, vb, false).0,
        };
        cases.push((what.into(), a, wall, b));
    }
    // The tilted pair: a wall of radius 2 about the first's axis shifted
    // back by one along the seam direction, so it holds the first inside
    // and touches it along the seam ruling, standing past it along that
    // ruling. Its azimuth window bends back over the first's end, so the
    // boxes meet where the faces do not.
    let (a, wall) = sheet(tilted, (-0.5, 0.5), (0.0, 1.0), true);
    let (b, other) = sheet(
        CylFrame {
            origin: tilted.origin - tilted.u_ref,
            axis: tilted.axis,
            radius: 2.0,
            u_ref: tilted.u_ref,
        },
        (-0.5, 0.5),
        (1.05, 2.05),
        false,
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
    cases.push((
        "tilted cylinders, disjoint along the ruling".into(),
        a,
        wall,
        b,
    ));
    for (what, a, wall, b) in &cases {
        let none = Glue::none();
        let decls = glue::decided_glue(a, b, &none, band(), tol())
            .unwrap()
            .into_parts()
            .0;
        let tangent: Vec<_> = decls
            .pairs
            .iter()
            .filter(|p| p.a == *wall && p.class() == GlueClass::Tangent)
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

/// **The glue door reads each face that moves against the kept
/// record, over that face alone.** A brick's face `y = 0` against a
/// prism whose wall `y = 0` is two faces, over `x ∈ [0, 1]` and
/// `[1, 2]`, left on one surface record (a body below tier 3: its two
/// wall faces are not maximal). The brick's face meets both wall faces,
/// so the two pairs chain into one set; the brick's record, written
/// first, holds both wall faces, so it is kept, and the act leaves both
/// wall faces on the brick's description, cloned into the prism's arena.
/// Each pair's verdict holds as its region the ball over its own wall
/// face, the face it read, and as its records the brick's and the copy's.
/// Red where a pair's verdict is read over both faces of the pair, or
/// where the wall's second face is left on its record.
#[test]
fn a_glued_verdict_is_read_over_each_face_it_moves() {
    let (brick, face, wall, [w1, w2]) = brick_against_a_wall_on_one_record();
    let (decls, [a, b]) = glue::decided_glue(&brick, &wall, &Glue::none(), band(), tol())
        .unwrap()
        .into_parts();
    let kept = brick.get_face(face).unwrap().surface;
    let copy = b.get_face(w1).unwrap().surface;
    assert_eq!(
        a.get_face(face).unwrap().surface,
        kept,
        "the brick keeps its record"
    );
    assert_eq!(
        b.get_face(w2).unwrap().surface,
        copy,
        "both wall faces wear one record"
    );
    assert_ne!(
        copy,
        wall.get_face(w1).unwrap().surface,
        "the wall's faces left their own record"
    );
    assert!(
        format!("{:?}", b.get_surface(copy).unwrap())
            == format!("{:?}", brick.get_surface(kept).unwrap()),
        "the wall's record is the brick's description, bit for bit"
    );
    let mut read = Vec::new();
    for pair in decls.pairs.iter().filter(|p| p.a == face) {
        let Some(super::Glued::OneCarrier { verdict }) = pair.decided() else {
            panic!("the door glued {pair:?} one carrier");
        };
        assert_eq!(
            verdict.records(),
            [kept, copy],
            "{pair:?}: the records the act left"
        );
        let own = super::carrier_pair::zero_against((&wall, pair.b), (&brick, face), band())
            .unwrap()
            .region();
        let region = verdict.region();
        assert!(
            region.center().equals_exactly(own.center())
                && region.radius().to_bits() == own.radius().to_bits(),
            "{pair:?}: the region held is the ball over its wall face, {own:?}: {region:?}"
        );
        read.push((pair.a, pair.b));
    }
    assert_eq!(
        read,
        vec![(face, w1), (face, w2)],
        "the brick's face is glued to both wall faces"
    );
}

/// The brick and prism of [`a_glued_verdict_is_read_over_each_face_it_moves`]:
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

/// A brick on a brick and the door's index over them, a copy of the
/// upper whose bottom wears a record of its own, and the `Rest` pair.
struct RestAndARekeyedCopy {
    lower: Body<f64>,
    upper: Body<f64>,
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
    let (decls, declared, [lower, upper]) = door(&lower, &upper);
    let pair = decls
        .pairs
        .iter()
        .find(|p| p.class() == GlueClass::Rest)
        .map(|p| (p.a, p.b))
        .expect("the door glues the top and the bottom Rest");
    let mut rekeyed = upper.clone();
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

/// **A glued pair's margin is the worst of its faces' readings.** A base
/// with two posts, their tops `A1` at `z = 2` and `A2` `0.5 ε` above it,
/// and a slab across both whose bottom `B1` stands `0.2 ε` above `A1`.
/// The two pairs chain into one set, which keeps the record of the post
/// top first in A's face order (each other face reads within the band of
/// it, over itself), so the pair of the other post top and `B1` moves
/// both its faces, each read against the kept record over itself. Its
/// recorded margin is the worse of the two readings. Red where the pair
/// holds the better one.
#[test]
fn a_glued_pairs_margin_is_its_worst_reading() {
    let eps = tol().eps();
    let block = |what, x: (f64, f64), z: (f64, f64)| {
        finished(what, brick::<f64>(x, (0.0, 1.0), z, tol()), tol())
    };
    let base = block("base", (0.0, 5.0), (0.0, 1.0));
    let a = super::union(&base, &block("post", (0.0, 1.0), (1.0, 2.0)), tol()).unwrap();
    let a = finished("one post", (*a.body().unwrap().body).clone(), tol());
    let a = super::union(
        &a,
        &block("post", (4.0, 5.0), (1.0, 2.0 + 0.5 * eps)),
        tol(),
    )
    .unwrap();
    let a = finished("two posts", (*a.body().unwrap().body).clone(), tol());
    let b = block("slab", (0.5, 4.5), (2.0 + 0.2 * eps, 2.5));
    let (decls, ..) = door(&a, &b);
    let top = |x0: f64| {
        a.faces()
            .map(|(f, _)| f)
            .find(|&f| {
                crate::record_reading::face_witnesses(&a, f)
                    .is_some_and(|ps| ps.iter().all(|p| p.z > 1.5 && p.x >= x0 && p.x <= x0 + 1.0))
            })
            .unwrap()
    };
    let tops = [top(0.0), top(4.0)];
    let kept = a
        .faces()
        .map(|(f, _)| f)
        .find(|f| tops.contains(f))
        .unwrap();
    let other = if kept == tops[0] { tops[1] } else { tops[0] };
    let pair = decls
        .pairs
        .iter()
        .find(|p| p.a == other && p.class() == GlueClass::Rest)
        .expect("the other post top and B1 are glued Rest");
    let Some(super::Glued::OneCarrier { verdict }) = pair.decided() else {
        panic!("one carrier: {pair:?}");
    };
    let read = |m: (&Body<f64>, crate::entity::FaceKey)| {
        super::carrier_pair::zero_against(m, (&a, kept), band())
            .unwrap()
            .margin()
    };
    let (on_a, on_b) = (read((&a, other)), read((&b, pair.b)));
    assert_ne!(on_a, on_b, "the two readings differ: {on_a:?}");
    assert_eq!(
        verdict.margin(),
        on_a.worst(on_b),
        "the worse of the two: {on_a:?} and {on_b:?}"
    );
    assert!(
        verdict.margin() == on_a || verdict.margin() == on_b,
        "one of the two readings"
    );
}

/// **The act leaves every row of every face it moves, on the chart the
/// face is left on.** The door re-points each moved face onto its set's
/// kept record, and the re-chart drops the rows it held on its own and
/// those of each neighbour's half whose edge it re-describes; the cover
/// of a face reads its chart window off its rows, so each is minted
/// again before the Boolean reads it. Two drums on one axis, so every
/// set has curved halves to mint: one inside the other from the same
/// base (their walls on one cylinder, a curved kept chart, and their
/// bottoms on one plane facing one way), and one standing on the other
/// (top and bottom on one plane facing against each other, the kept
/// chart a plane, which stores no row, with the walls' halves round
/// it). Every half-edge of both operands stores after the door the row
/// and the joint it stored before it. Red where the act leaves a moved
/// face, or a neighbour's half, without its row or its joint.
#[test]
fn the_act_leaves_every_moved_face_with_its_rows() {
    // The rows a body stores: each half-edge's row and its joint.
    let stored = |body: &Body<f64>| {
        body.half_edges()
            .map(|(h, _)| (h, body.pcurve(h).is_some(), body.joint(h).is_some()))
            .collect::<Vec<_>>()
    };
    let drum = |z0: f64, z1: f64| {
        finished(
            "a drum",
            crate::test_support_fixtures::seamless_drum_between::<f64>(1.0, z0, z1, tol()),
            tol(),
        )
    };
    for (what, a, b) in [
        ("a drum inside a drum", drum(0.0, 2.0), drum(0.0, 1.0)),
        ("a drum on a drum", drum(0.0, 1.0), drum(1.0, 2.0)),
    ] {
        let (decls, _, [a2, b2]) = door(&a, &b);
        let moved = b2
            .faces()
            .filter(|(f, face)| {
                b.get_face(*f)
                    .is_some_and(|before| before.surface != face.surface)
            })
            .count();
        assert!(
            moved > 0 && !decls.seeds.is_empty(),
            "{what}: the door acts on a face of B"
        );
        for (side, before, after) in [("A", &*a, &a2), ("B", &*b, &b2)] {
            let before = stored(before);
            assert!(
                before.iter().any(|&(_, row, _)| row),
                "{what}: {side} arrives minted"
            );
            assert_eq!(
                stored(after),
                before,
                "{what}: every row of {side} after the act"
            );
        }
    }
}

/// **Two sets that share a face of their closures are one set**
/// (`[topo.one-record.boolean]`: each face that would move moves with
/// the faces that move with it). B is a prism whose front wall is two
/// faces on one record, `W1` (`x ∈ [0, 1]`) and `W2` (`x ∈ [1, 2]`). A
/// is a U: two posts joined below, whose fronts `F1` (`x ∈ [0, 0.9]`)
/// and `F2` (`x ∈ [1.1, 2]`) lie in the wall's plane on two records,
/// each against one wall face. The pairs `(F1, W1)` and `(F2, W2)` share
/// no face, but moving `W1` carries `W2` and the other way, so the door
/// chains them into one set and keeps one record for all four faces (the
/// first written, `F1`'s). Red where sets chain only on a shared face:
/// the two sets' acts each move both wall faces, onto two records.
#[test]
fn two_sets_sharing_a_closure_face_are_one_set() {
    let (_, _, wall, [w1, w2]) = brick_against_a_wall_on_one_record();
    let post = |x: (f64, f64)| {
        finished(
            "post",
            brick::<f64>(x, (-2.0, 0.0), (0.0, 1.0), tol()),
            tol(),
        )
    };
    let base = finished(
        "base",
        brick::<f64>((0.0, 2.0), (-3.0, -1.5), (0.0, 1.0), tol()),
        tol(),
    );
    let union = |p: &AtRestBody<f64>, q: &AtRestBody<f64>| match super::union(p, q, tol()) {
        Ok(super::BooleanResult::Body(bb)) => finished("u", bb.body.clone(), tol()),
        other => panic!("the U unites: {:?}", other.map(|_| ())),
    };
    let u = union(&union(&post((0.0, 0.9)), &base), &post((1.1, 2.0)));
    let fronts: Vec<crate::entity::FaceKey> = u
        .faces()
        .map(|(f, _)| f)
        .filter(|&f| {
            matches!(face_carrier_desc(&u, f),
                Some(CarrierDesc::Plane(geom_brep::PlaneDesc { normal, .. })) if normal.y > 0.99)
                && crate::record_reading::face_witnesses(&u, f)
                    .is_some_and(|ps| ps.iter().all(|p| p.y.abs() < 1e-12))
        })
        .collect();
    assert_eq!(fronts.len(), 2, "the U's two fronts at y = 0: {fronts:?}");
    let record = |body: &Body<f64>, f: crate::entity::FaceKey| body.get_face(f).unwrap().surface;
    assert_ne!(
        record(&u, fronts[0]),
        record(&u, fronts[1]),
        "the fronts are two records"
    );
    let none = Glue::none();
    let door = glue::decided_glue(&u, &wall, &none, band(), tol())
        .unwrap_or_else(|e| panic!("the door decides: {e:?}"));
    let (decls, [a, b]) = door.into_parts();
    let front = record(&a, fronts[0]);
    assert_eq!(
        decls.seeds.iter().filter(|s| s.a == front).count(),
        1,
        "the fronts' set is one: {:?}",
        decls.seeds
    );
    assert_eq!(
        record(&a, fronts[0]),
        record(&a, fronts[1]),
        "A's fronts wear one record"
    );
    assert_eq!(
        record(&b, w1),
        record(&b, w2),
        "B's wall faces wear one record"
    );
}
