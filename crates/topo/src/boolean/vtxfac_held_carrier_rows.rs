//! **When a face holding a pierce point is passed over.** `held_reads`
//! passes over a curved face of the piercing body that lies on the
//! carrier of a face at the piercing vertex (`one_carrier`), where that
//! carrier has one sheet at a point (`one_sheeted`). The one-carrier
//! verdict is the face-pair door's, over the ball enclosing both faces.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::{HeldRead, PlannedRun, RingPlan, held_reads};
use crate::boolean::carrier_pair::carrier_pair_decided;
use crate::boolean::sectors::Leaned;
use crate::boolean::{BooleanError, Locus, Operand, VfContact};
use crate::entity::FaceKey;
use crate::euler::FaceSurface;
use crate::null::NewVertexSide;
use crate::test_support_fixtures::{CylFrame, brick, cyl_wall_sheet};
use geom_core::{Band, Point3, Tol, Vec3};

/// **A long wall tilted off a short one's carrier is read, not passed
/// over as its sibling.** One body holds two cylinder sheets of radius
/// `R` = 10 mm meeting at `v = (0, R, 0)`: a short one with `v` its
/// corner, 11 mm along the axis (the faces at the vertex), and a long
/// one, a metre along its axis, tilted by `θ` about the radial line
/// through `v`, which holds `v` inside. `θ` reads Zero at the short
/// sheet's own reach and definite over the long sheet's, so a ball of
/// the pierce's 11 mm arm, or of its runs' corner edges, passes the long
/// wall over as one carrier with the short one; the ball holding both
/// reads them apart, and the long wall is read.
#[test]
fn a_long_wall_tilted_off_a_short_ones_carrier_is_read() {
    const R: f64 = 0.01;
    const SHORT: f64 = 0.011;
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    // Zero at a reach of 30 mm, past the escalation at 0.5 m.
    let theta = band.zero() / 0.03;
    assert!(
        theta * 0.5 > band.escalate(),
        "the tilt must read definite over the long wall: {theta} against {band:?}"
    );
    let mut piercing = crate::Body::<f64>::new();
    let half_pi = core::f64::consts::FRAC_PI_2;
    let short = cyl_wall_sheet(
        &mut piercing,
        CylFrame::canonical(R),
        (half_pi, half_pi + 0.5),
        (0.0, SHORT),
        tol,
    );
    let long = cyl_wall_sheet(
        &mut piercing,
        CylFrame::tilted(R, theta),
        (half_pi - 1.0, half_pi + 1.0),
        (-0.5, 0.5),
        tol,
    );
    let p = Point3::new(0.0, R, 0.0);
    let reads = held_at(&piercing, short, p, (-1.0, 0.0));
    assert!(
        !reads.is_empty(),
        "the long wall {long:?}, tilted {theta} off the short one's carrier, is passed over \
         as its sibling"
    );
}

/// [`held_reads`] of `piercing`'s vertex at `p`, a corner of its face
/// `own`, piercing the top of a brick whose heights are `z`.
fn held_at(
    piercing: &crate::Body<f64>,
    own: FaceKey,
    p: Point3<f64>,
    z: (f64, f64),
) -> Vec<Result<HeldRead<f64>, BooleanError>> {
    let tol = Tol::witness();
    let vertex = piercing
        .vertices()
        .map(|(k, _)| k)
        .find(|&k| (piercing.resolve_vertex_point(k, crate::live::Proven) - p).norm() < 1e-15)
        .expect("a corner stands at the point");
    let pierced = brick::<f64>((-5.0, 5.0), (-5.0, 5.0), z, tol);
    let pierced_face = pierced
        .faces()
        .map(|(k, _)| k)
        .find(|&k| {
            crate::face_normal::face_plane(&pierced, k).is_some_and(|plane| plane.normal.z > 0.5)
        })
        .expect("the brick has a top");
    let line = Leaned::of_line(Vec3::unit_x());
    let cells = (
        (own, pierced_face),
        (Locus::InFace(own), Locus::InFace(pierced_face)),
    );
    let arm = geom_core::test_support::fixture_lever(0.011);
    let plan = RingPlan {
        contact: VfContact {
            vertex,
            face: pierced_face,
        },
        piercing: Operand::A,
        point: p,
        normal: Vec3::unit_z(),
        strut_side: NewVertexSide::Below,
        runs: vec![PlannedRun {
            edge: crate::entity::EdgeKey::default(),
            germs: (
                (cells, line, geom_brep::SectionPick::Only),
                (cells, line.reversed(), geom_brep::SectionPick::Only),
            ),
            order: [(line, arm), (line.reversed(), arm)],
            bends: [None, None],
        }],
    };
    held_reads(
        &super::super::section_table::SectionTable::default(),
        piercing,
        &pierced,
        &|_, _| true,
        &plan,
        Band::linear(tol).unwrap(),
    )
    .expect("the plan has a run")
}

/// **The pierce and the face-pair door read one carrier alike where the
/// ladder of each datum alone and the door part** ([`super::one_carrier`]
/// against [`carrier_pair_decided`]): two cylinder sheets of one body
/// whose axes and radii are each `0.9` of the zero band apart, so that
/// each datum reads zero, and the two together put their far sides `1.8`
/// of it apart. That the two agree is pinned, and not the answer. On two
/// sheets of one cylinder both read one.
#[test]
fn the_pierce_and_the_face_pair_door_read_one_carrier_alike() {
    const R: f64 = 0.01;
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let off = 0.9 * band.zero();
    let slid = CylFrame {
        origin: Point3::new(0.0, -off, 0.0),
        ..CylFrame::canonical(R + off)
    };
    for (what, frame, one) in [
        ("one cylinder", CylFrame::canonical(R), Some(true)),
        ("both data off", slid, None),
    ] {
        let mut body = crate::Body::<f64>::new();
        let mut sheet =
            |frame, us: (f64, f64)| cyl_wall_sheet(&mut body, frame, us, (0.0, 0.011), tol);
        let first = sheet(CylFrame::canonical(R), (1.0, 2.0));
        let second = sheet(frame, (0.5, 2.5));
        let door = carrier_pair_decided(&body, first, &body, second, band);
        let door_one = matches!(&door, Ok(Ok(verdict)) if verdict.clone().one().is_some());
        let pierce = super::one_carrier(&body, first, second, band);
        assert_eq!(pierce, door_one, "{what}: the door reads {door:?}");
        if let Some(one) = one {
            assert_eq!(pierce, one, "{what}");
        }
    }
}

/// A sheet on `chart` over the chart polygon `uv`, whose sides are
/// straight in space: the face on it, and not its back.
fn spline_sheet(
    body: &mut crate::Body<f64>,
    chart: &geom::NurbsSurface<f64>,
    uv: &[(f64, f64)],
) -> FaceKey {
    use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, FaceSense, Pcurve};
    let at = |(u, v): (f64, f64)| chart.eval(u, v);
    let seed = body.mvfs(at(uv[0]), FaceSense::ALONG).unwrap();
    let key = body
        .set_face_surface(
            seed.face,
            FaceSurface::New {
                surface: geom::Surface::Nurbs(std::sync::Arc::new(chart.clone())),
                sense: FaceSense::ALONG,
            },
        )
        .unwrap();
    let side = |_: &crate::Body<f64>, _, a: (f64, f64), b: (f64, f64)| {
        let line = EdgeCurveSpec::line_between(at(a), at(b));
        let len = line.param_end;
        let image = if a.0 == b.0 {
            Pcurve::iso_line_for_tests([a.0, a.1], [0.0, (b.1 - a.1) / len]).unwrap()
        } else {
            let knots = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, len, len], 1);
            let ends = [a, b].map(|(u, v)| geom_core::Point2::new(u, v));
            let net = geom::NurbsCurve2::new(knots.unwrap(), ends.to_vec(), vec![1.0; 2]);
            Pcurve::General(std::sync::Arc::new(net.unwrap()))
        };
        let description = EdgeDescriptionSpec::chart_image(key, image);
        (
            at(b),
            EdgeCurveSpec {
                description,
                ..line
            },
        )
    };
    let outer = [uv, &uv[..1]].concat();
    let site = crate::euler::MevSite::Lone {
        r#loop: seed.r#loop,
    };
    crate::spline_region::rows::round(body, seed.face, &outer, site, side).0
}

/// A looped profile drawn along `z` from 0 to 1, five smooth quadratic
/// pieces of a unit of `u` each, which crosses itself on the line `x = 1`,
/// `y = 0`, at `u = 0.5` and at `u = 4.5`.
fn looped_chart() -> geom::NurbsSurface<f64> {
    let profile = [
        (0., 0.),
        (1., 0.),
        (2., 0.),
        (3., 0.),
        (3., 1.),
        (3., 2.),
        (2., 2.),
        (1., 2.),
        (1., 1.),
        (1., 0.),
        (1., -1.),
    ];
    let mut knots = vec![0.0; 3];
    knots.extend((1..5).flat_map(|i| [f64::from(i); 2]));
    knots.extend([5.0; 3]);
    let net: Vec<_> = profile
        .iter()
        .flat_map(|&(x, y)| [0.0, 1.0].map(|z| Point3::new(x, y, z)))
        .collect();
    let weights = vec![1.0; net.len()];
    let clamped = |knots, p| geom_core::spline::KnotVector::clamped(knots, p).unwrap();
    geom::NurbsSurface::new(
        clamped(knots, 2),
        clamped(vec![0.0, 0.0, 1.0, 1.0], 1),
        net,
        weights,
    )
    .unwrap()
}

/// **A wall on a spline surface that crosses itself is read where it
/// holds the point on another sheet.** Two walls lie on
/// the surface of [`looped_chart`]: the first has a corner on its crossing line, at the pierce
/// point, and the second holds the point inside, on the other sheet. The
/// two are one carrier, and the second wall still holds the point, so it
/// refuses by name, and is not passed over as the first's sibling.
#[test]
fn a_wall_holding_the_point_on_a_splines_other_sheet_is_read() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let chart = looped_chart();
    let mut piercing = crate::Body::<f64>::new();
    let rect = crate::spline_region::rows::rect;
    let cornered = spline_sheet(&mut piercing, &chart, &rect((4.1, 4.5), (0.5, 0.8)));
    let holding = spline_sheet(&mut piercing, &chart, &rect((0.1, 0.9), (0.1, 0.9)));
    crate::pcurves::mint_pcurves(&mut piercing, tol).unwrap();
    assert!(
        super::one_carrier(&piercing, cornered, holding, band),
        "the two walls are one carrier"
    );
    let p = chart.eval(4.5, 0.5);
    let reads = held_at(&piercing, cornered, p, (-1.0, 0.5));
    // The sheet's back holds the point too, so the wall is looked for.
    let refused = reads.iter().any(|read| {
        matches!(
            read,
            Err(BooleanError::HeldPierceUnbuilt {
                face,
                kind: geom::SurfaceKind::Nurbs,
                placed: true,
                ..
            }) if *face == holding
        )
    });
    let seen: Vec<_> = reads.iter().map(|r| r.as_ref().map(|h| h.face)).collect();
    assert!(
        refused,
        "the wall {holding:?} holding the point is not refused by name: {seen:?}"
    );
}

#[test]
fn zz_probe_glue() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let chart = looped_chart();
    let none = crate::boolean::Glue::none();
    let rect = crate::spline_region::rows::rect;
    let mk = |u, v| {
        let mut b = crate::Body::<f64>::new();
        let f = spline_sheet(&mut b, &chart, &rect(u, v));
        crate::pcurves::mint_pcurves(&mut b, tol).unwrap();
        (b, f)
    };
    let (a, fa) = mk((0.1, 0.9), (0.1, 0.9));
    let far = mk((4.1, 4.9), (0.2, 0.8));
    let tall = mk((4.1, 4.9), (0.0, 1.0));
    let same = mk((0.2, 0.8), (0.2, 0.8));
    let away = mk((2.1, 2.9), (0.2, 0.8));
    for (what, (b, fb)) in [
        ("far", &far),
        ("tall", &tall),
        ("same", &same),
        ("away", &away),
    ] {
        let s = crate::census::one_carrier::stand((&a, fa), (b, *fb), band);
        let g = crate::boolean::glue::decided_glue(&a, b, &none, band);
        println!(
            "ZZ {what}: {s:?} glued {:?}",
            g.map(|g| g
                .pairs
                .iter()
                .map(|p| (p.class(), p.one_carrier_glue().is_some()))
                .collect::<Vec<_>>())
        );
    }
    panic!("printed");
}
