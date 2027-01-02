//! **A crossing names places on the faces it is told of**
//! ([`Candidate::on_face_stations`]): on a spline wall that passes through
//! itself, the walk offers no station of a sheet that lies off the trim,
//! though the point it stands for is in the face by the sheet in it.

use super::{Ask, Candidate, Cell, RegionMemo, Side, Which, Windows};
use crate::cell_region::{is_its_foot, station_on_its_sheet, station_region};
use crate::spline_region::rows::{rect, ruled, sheet, sheet_round_a_point, twisted};
use crate::test_support::{
    barrel_segment, barrel_solid, barrel_solid_windowed, speared_barrel, straight_barrel,
    where_the_spear_meets,
};
use crate::{Body, FaceContainment, FaceKey};
use geom_core::{Band, Interval, Point3, Real as _, Tol, Vec3};

fn band() -> Band {
    Band::linear(Tol::witness()).expect("a band")
}

/// How many stations of a cell about each of the two places that are one
/// point the walk offers for a crossing of the speared wall's face over
/// `cuts` with itself: the first place's, then the second's.
fn offered(cuts: (f64, f64)) -> [usize; 2] {
    let tol = Tol::witness();
    let body = barrel_segment(&speared_barrel(), cuts, tol);
    let of = crate::geometric(&body, tol).expect("tier 3 passes the segment");
    let wall = |k: &crate::FaceKey| {
        body.proven_face(*k)
            .surface()
            .is_ok_and(|s| s.spline_chart().is_some())
    };
    let faces: Vec<_> = body.faces().map(|(k, _)| k).filter(wall).collect();
    let Windows { of } = Side::windows_of(
        &of,
        faces,
        Which::First,
        geom_core::Band::linear(geom_core::Tol::witness()).unwrap(),
    )
    .expect("windows");
    let [w] = of.as_slice() else {
        panic!("the segment's wall is one face");
    };
    let (p, q) = where_the_spear_meets();
    // Cells whose middle stations are the meeting.
    let about = |u: f64| Cell::on(w, (u - 1e-3, u + 1e-3), (0.499, 0.501));
    let (a, b) = Candidate {
        x: w,
        ca: about(p),
        ia: 0,
        y: w,
        cb: about(q),
        ib: 0,
        region: &mut RegionMemo::at(band()),
        meeting: None,
        ask: Ask::Below {
            bound: Interval::from_f64(0.0),
            strict: true,
        },
        box_dependent: &core::cell::Cell::new(None),
    }
    .on_face_stations();
    [a.len(), b.len()]
}

/// **A sheet of the wall off the trim offers the walk no station**, on the
/// face over `[0.5, 0.9]`; on the one over `[0.0625, 0.8]`, which holds both
/// sheets, each offers its nine and the common point the walk seeks.
///
/// *Breaks if* a station is admitted by its point of space: the face over
/// `[0.5, 0.9]` is then offered for a crossing at a `u` of 0.14.
#[test]
fn a_sheet_off_the_trim_offers_no_station() {
    assert_eq!(offered((0.5, 0.9)), [0, 9]);
    assert_eq!(offered((0.0625, 0.8)), [10, 10]);
}

/// **A place on the trim has its point's answer**, an edge or a vertex of the
/// face: a corner of the trim, a place along it, every place of a side that is
/// one point, and the rim of a closed wall at its seam, which the walk's
/// lattice always asks.
///
/// *Breaks if* a place the chart gives no side is dropped: a crossing at a
/// face's corner or on its rim is then offered to nothing.
#[test]
fn a_place_on_the_trim_has_its_points_answer() {
    let (body, face) = sheet(&twisted(0.6), &rect((0.25, 0.75), (0.25, 0.75)));
    on_the_trim(
        "a twisted sheet",
        (&body, face),
        &[(0.25, 0.25), (0.75, 0.25), (0.5, 0.25)],
    );
    let (o, one) = (Point3::new(0.0, 0.0, 0.0), 1.0);
    let line =
        || geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, one, one], 1).expect("knots");
    let ends = [Point3::new(one, 0.0, 0.0), Point3::new(0.0, one, 0.0)];
    let net = vec![o, ends[0], o, ends[1]];
    let fan = geom::NurbsSurface::new(line(), line(), net, vec![one; 4]).expect("a fan");
    let trim = [(0.25, 0.0), (0.25, 0.8), (0.75, 0.8), (0.75, 0.0)];
    let (body, face) = sheet_round_a_point(&fan, &trim);
    on_the_trim(
        "a side that is a point",
        (&body, face),
        &[(0.25, 0.0), (0.5, 0.0), (0.75, 0.0)],
    );
}

/// The same on a closed wall: its rims at its seam, and at a cut.
#[test]
fn a_place_on_a_closed_walls_rim_at_its_seam_has_its_points_answer() {
    let body = barrel_solid(&straight_barrel(), (0.25, 0.75), Tol::witness());
    let across = across_the_seam(&body);
    let rim = [(0.0, 0.0), (0.0, 1.0), (1.0, 0.0), (1.0, 1.0), (0.75, 1.0)];
    on_the_trim("a closed wall", (&body, across), &rim);
}

/// The same on the rim of a hole.
#[test]
fn a_place_on_a_holes_rim_has_its_points_answer() {
    let (cuts, hole) = ((0.25, 0.75), ((0.875, 1.125), (0.25, 0.75)));
    let (wall, tol) = (straight_barrel(), Tol::witness());
    let body = barrel_solid_windowed(&wall, geom_brep::ChartAxis::U, cuts, hole, tol);
    let ringed = |f: &FaceKey| !body.get_face(*f).expect("live").rings.is_empty();
    let holed = body
        .faces()
        .map(|(k, _)| k)
        .find(ringed)
        .expect("the hole's");
    let rim = [
        (0.875, 0.25),
        (0.875, 0.5),
        (0.125, 0.75),
        (0.0, 0.25),
        (1.0, 0.75),
    ];
    on_the_trim("a hole", (&body, holed), &rim);
}

/// Each of `places` reads by its sheet as by its point, on an edge or a vertex.
fn on_the_trim(what: &str, (body, face): (&Body<f64>, FaceKey), places: &[(f64, f64)]) {
    for &uv in places {
        let read = station_on_its_sheet(body, face, uv, band());
        let on = |at: &FaceContainment| {
            matches!(
                at,
                FaceContainment::OnEdge(_) | FaceContainment::OnVertex(_)
            )
        };
        assert!(read.as_ref().is_some_and(on), "{what}, {uv:?}: {read:?}");
        let by_point = station_region(body, face, uv, band());
        assert_eq!(read, by_point, "{what}, {uv:?}");
    }
}

/// The wall face of a [`barrel_solid`] that holds its wall's seam.
fn across_the_seam(body: &Body<f64>) -> FaceKey {
    let holds = |f: &FaceKey| {
        let on_net = body.proven_face(*f).surface();
        on_net.is_ok_and(|s| s.spline_chart().is_some())
            && station_region(body, *f, (0.1, 0.5), band()) == Some(FaceContainment::In)
    };
    body.faces().map(|(k, _)| k).find(holds).expect("one does")
}

/// **A place off the trim that another sheet's interior passes through is not
/// in the face, however near the trim the chart meters it**: a ruled chart
/// whose profile comes round and crosses its own first side, the face the
/// profile up to short of the crossing on the way back, by just over `K · ε`
/// to four hundred of them. The profile is slow up to a knot `past` short of the
/// crossing, and nearly two hundred times as fast from it on. Where the knot is
/// a few `K · ε` off, the window a place is metered over holds some of the slow
/// stretch, and the chart gives the place no side.
///
/// *Breaks if* the point's `In` is taken for the place's.
#[test]
fn a_place_near_the_trim_is_not_in_the_face_by_another_sheet() {
    let k = band().escalate();
    let mut metered = 0;
    for (past, shorts) in [
        (2.3 * k, &[1.05, 1.2][..]),
        (4.0 * k, &[1.05, 1.5, 2.5]),
        (0.25, &[1.5, 3.0, 50.0, 400.0]),
    ] {
        let profile = [
            (0.0, 0.0),
            (1.0, 0.0),
            (0.5, past + 0.05),
            (0.5, past),
            (0.5, -9.0),
        ];
        let chart = ruled(&profile);
        let speed = 4.0 * (past + 9.0);
        let (back, first) = ((0.5, 0.75 + past / speed), (0.5, 0.125));
        let apart = (chart.eval(back.0, back.1) - chart.eval(first.0, first.1)).norm();
        assert!(apart < 1e-14, "one point: {apart:e}");
        for short in shorts {
            let end = back.1 - short * k / speed;
            let across = [0.05, 0.25, 0.5, 0.75, end];
            let there = across.map(|v| (0.9, v));
            let trim: Vec<_> = [(0.1, 0.05)]
                .into_iter()
                .chain(there)
                .chain(across.into_iter().skip(1).rev().map(|v| (0.1, v)))
                .collect();
            let (body, face) = sheet(&chart, &trim);
            let at = format!("{short} short, the knot {past:e} off");
            assert_eq!(
                station_region(&body, face, back, band()),
                Some(FaceContainment::In),
                "{at}: by the first side"
            );
            let read = station_on_its_sheet(&body, face, back, band());
            assert!(
                matches!(read, None | Some(FaceContainment::Out)),
                "{at}: {read:?}"
            );
            metered += usize::from(read.is_none());
            assert_eq!(
                station_on_its_sheet(&body, face, first, band()),
                Some(FaceContainment::In),
                "{at}: the first side itself"
            );
        }
    }
    assert!(metered > 0, "the chart gives no side to one of them");
}

/// **A solid's wall touched at its rim, where the chart's seam crosses it, is
/// told so**: a brick tilted against the barrel's upper rim at `(1, 0, 1)`,
/// one body with it. Tier 3 passes the body, which meets itself there.
///
/// *Breaks if* the rim's stations are dropped: the pair then spends its budget.
#[test]
fn a_walls_rim_on_another_faces_plane_at_the_seam_is_told() {
    let tol = Tol::witness();
    let mut body = barrel_solid(&straight_barrel(), (0.25, 0.75), tol);
    let wall = across_the_seam(&body);
    let brick = crate::test_support_fixtures::brick::<f64>;
    let below = brick((-1.0, 1.0), (-2.0, 2.0), (-1.0, 0.0), tol);
    let up = Vec3::new(0.0, 1.0, 0.0);
    let axis = geom_core::UnitVec3::new(up, geom_core::test_support::StandIn::Reading, band())
        .expect("a direction");
    let tilt = geom_core::RigidMotion::rotation(axis, -0.5).expect("a turn");
    let over = geom_core::RigidMotion::translation(Vec3::new(1.0, 0.0, 0.0)).expect("a step");
    let tilted = [tilt, over].iter().fold(below, |body, by| {
        crate::transform_rigid(&body, by).expect("a rigid copy")
    });
    let own: Vec<_> = body.faces().map(|(k, _)| k).collect();
    crate::graft_disjoint(&mut body, &tilted).expect("grafts");
    let corner = Point3::new(1.0, 0.0, 0.0);
    let through = |f: &FaceKey| {
        let Ok(geom::Surface::Plane { frame, .. }) = body.proven_face(*f).surface() else {
            return false;
        };
        let normal = frame.axis();
        normal.y.abs() < 1e-9 && (corner - frame.origin()).dot(normal).abs() < 1e-9
    };
    let mut others = body.faces().map(|(k, _)| k).filter(|k| !own.contains(k));
    let plane = others.find(through).expect("the brick's top");
    let of = crate::geometric(&body, tol).expect("tier 3 passes the two");
    let budgets = super::Budgets {
        max_cell_depth: super::DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: 4_096,
    };
    let read = super::embedded(&of, vec![wall, plane], band(), budgets).verdict;
    let super::Embedding::Crosses(super::Crossing::Coincidence { faces, .. }) = read else {
        panic!("{read:?}");
    };
    assert_eq!(faces, (wall, plane));
}

/// **A place past the seam of a closed wall is its own foot, as its copy in the
/// domain is**: inside the face over `[0.75, 1.25]`, on either side of the seam
/// and on it.
///
/// *Breaks if* its point is read off the chart run on past its domain, or its
/// foot, which is in the domain, is looked for a lap from it.
#[test]
fn a_place_past_the_seam_is_its_own_foot() {
    let body = barrel_solid(&straight_barrel(), (0.25, 0.75), Tol::witness());
    let across = across_the_seam(&body);
    for u in [0.8, 0.9, 1.0, 1.1, 1.2, -0.1, 0.1] {
        let read = is_its_foot(&body, across, (u, 0.4), band());
        assert_eq!(read, Ok(true), "{u}");
    }
}
