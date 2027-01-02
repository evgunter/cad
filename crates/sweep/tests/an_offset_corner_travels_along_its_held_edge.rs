//! **As a plane moves, a corner on it goes along its held edge to the first
//! place the moved plane meets**, wherever the edge ends.
//!
//! A section of a lofted wall is stored whole, and its edges are chords of
//! it, so a moved plane can meet the section at places no edge runs through.
//! Each pose here has such a place, and most have it nearer the old corner
//! than the place the corner goes to. A moved body is held to the same body cut
//! at the moved plane in the first place: its volume, its cells and where its
//! corners stand. The cut is that measure only where the moved plane meets no
//! other part of the body, since a moved face takes its own edges with it and
//! cuts nothing else.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Point3, Tol};
use profile::{ProfileLoop, RawLoop, SketchPlane};
use sweep::test_support::{brick, finished, loft_body_construction, prism_at};
use topo::{AtRestBody, Body, FaceKey, ReplaceFaceError};

use crate::common::oracles::volume_slack;

/// The loft through `section(w)` at each `(z, w)`.
fn loft(
    stations: &[(f64, f64)],
    section: impl Fn(f64) -> [(f64, f64); 4],
    degree: usize,
    tol: Tol,
) -> AtRestBody<f64> {
    let sections: Vec<_> = stations.iter().map(|&(z, w)| (z, section(w))).collect();
    loft_through(&sections, degree, tol)
}

/// The loft through each polygon at its `z`.
fn loft_through(sections: &[(f64, [(f64, f64); 4])], degree: usize, tol: Tol) -> AtRestBody<f64> {
    let loops: Vec<_> = sections
        .iter()
        .map(|&(_, ps)| vec![ProfileLoop::polygon(ps.map(|(x, y)| Point2::new(x, y)))])
        .collect();
    let places: Vec<_> = sections
        .iter()
        .map(|&(z, _)| SketchPlane::xy_at(Point3::new(0.0, 0.0, z)))
        .collect();
    let built =
        loft_body_construction::<f64>(&loops, &places, &sweep::LoftMatch::InOrder, degree, tol)
            .expect("the loft builds");
    finished("the loft", built.body, tol)
}

/// A square of half-width `w`.
fn square(w: f64) -> [(f64, f64); 4] {
    [(-w, -w), (w, -w), (w, w), (-w, w)]
}

/// The strip `x` in `[-1, 1]` whose `+y` side stands at `w`: a slab with one
/// spline wall.
fn strip(w: f64) -> [(f64, f64); 4] {
    [(-1.0, -1.0), (1.0, -1.0), (1.0, w), (-1.0, w)]
}

/// The prism over the polygon `ps`, from `z0` up by `height`.
fn prism(ps: [(f64, f64); 4], z0: f64, height: f64, tol: Tol) -> AtRestBody<f64> {
    let ps = ps.map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec();
    finished("the prism", prism_at(ps, z0, height, tol), tol)
}

/// Whether a row stands down on a reading in the band: at an ε away from the
/// default only, where the poses here are met at every one.
fn stands_down(what: &str, tol: Tol) -> bool {
    let away = !(1e-10..1e-7).contains(&tol.eps());
    if away {
        test_utils::vacuity::stood_down(
            "a reading of the pose lies in the band at this ε",
            &format!("{what}, at ε {:e}", tol.eps()),
        );
    }
    away
}

/// Whether an edge's certifier stopped on a reading in the band.
fn uncertified_in_band(e: &topo::EulerOpError) -> bool {
    matches!(
        e,
        topo::EulerOpError::DescriptionUncertified {
            error: geom_brep::CertifyError::Escalated { .. },
            ..
        }
    )
}

/// Whether a Boolean stopped on a reading in the band, its own or that of an
/// edge it makes.
fn cut_in_band(e: &topo::BooleanError) -> bool {
    e.escalated().is_some()
        || matches!(e, topo::BooleanError::Join(j)
            if matches!(j.error(), topo::JoinError::Euler(e) if uncertified_in_band(e)))
}

/// Whether a move did.
fn move_in_band(e: &ReplaceFaceError<f64>) -> bool {
    match e {
        ReplaceFaceError::Escalated { .. } => true,
        ReplaceFaceError::Op { error, .. } => uncertified_in_band(error),
        _ => false,
    }
}

/// The body a Boolean leaves. `None` where the pose cannot be made at this
/// ε, the Boolean having stopped on a reading in the band ([`stands_down`]).
fn left(
    got: Result<topo::BooleanResult<f64>, topo::BooleanError>,
    what: &str,
    tol: Tol,
) -> Option<AtRestBody<f64>> {
    let got = match got {
        Err(e) if cut_in_band(&e) && stands_down(what, tol) => return None,
        got => got.unwrap_or_else(|e| panic!("{what}: {e:?}")),
    };
    let body = (*got.body().expect("something is left").body).clone();
    Some(finished(what, body, tol))
}

fn less(a: &AtRestBody<f64>, b: &AtRestBody<f64>, tol: Tol) -> Option<AtRestBody<f64>> {
    left(topo::subtract(a, b, tol), "the cut", tol)
}

/// The plane `x = c`'s face.
fn end_face(body: &Body<f64>, c: f64) -> FaceKey {
    plane_face(body, |p, n| (p.x - c).abs() < 1e-9 && n.x.abs() > 0.99)
}

fn plane_face(
    body: &Body<f64>,
    is_it: impl Fn(Point3<f64>, geom_core::Vec3<f64>) -> bool,
) -> FaceKey {
    body.faces()
        .map(|(f, _)| f)
        .find(|&f| {
            matches!(body.face_surface(f), Ok(geom::Surface::Plane { frame, .. })
                if is_it(frame.origin(), frame.axis()))
        })
        .expect("the face is there")
}

fn moved(
    body: &AtRestBody<f64>,
    face: FaceKey,
    d: f64,
    tol: Tol,
) -> Result<AtRestBody<f64>, ReplaceFaceError<f64>> {
    let mut b = (**body).clone();
    topo::replace_face_offset(&mut b, face, d, tol, geom_core::WorkAllowance::ONE)?;
    Ok(finished("the moved body", b, tol))
}

/// `body` with each face named moved by its distance, all at once.
fn moved_together(
    body: &AtRestBody<f64>,
    moves: &[(FaceKey, f64)],
    tol: Tol,
) -> Result<AtRestBody<f64>, ReplaceFaceError<f64>> {
    let along = |f| (moves.iter().find(|(g, _)| *g == f)).map_or(0.0, |&(_, d)| d);
    let charts: Vec<_> = (body.faces())
        .map(|(f, _)| topo::ChartMove {
            faces: vec![f],
            distance: along(f),
        })
        .collect();
    let mut b = (**body).clone();
    let band = geom_core::Band::linear(tol).unwrap();
    topo::offset_surfaces_together(&mut b, &charts, band, tol, geom_core::WorkAllowance::ONE)?;
    Ok(finished("the moved body", b, tol))
}

/// [`is_the_cut`], unless the move or the cut stops on a reading in the band
/// ([`stands_down`]).
fn is_the_cut_or_in_band(
    got: Result<AtRestBody<f64>, ReplaceFaceError<f64>>,
    direct: Option<AtRestBody<f64>>,
    pose: &str,
    tol: Tol,
) {
    if got.as_ref().is_err_and(move_in_band) && stands_down(pose, tol) {
        return;
    }
    let got = got.unwrap_or_else(|e| panic!("{pose}: {e:?}"));
    if let Some(direct) = direct {
        is_the_cut(&got, &direct, pose, tol);
    }
}

/// How far a moved corner may stand from the cut's: both are roots along
/// sections fitted to ε, crossed at the poses' own angles.
fn corner_slack(tol: Tol) -> f64 {
    100.0 * tol.eps().max(1e-9)
}

/// The moved body is the one cut at the moved plane, by its volume, its cells
/// and its corners' places.
fn is_the_cut(moved: &AtRestBody<f64>, direct: &AtRestBody<f64>, pose: &str, tol: Tol) {
    let measure = |b: &AtRestBody<f64>| {
        topo::mass_properties(b, tol, topo::test_support::pinned_resolution(tol))
            .expect("the body measures")
            .enclosure
    };
    let (got, want) = (measure(moved), measure(direct));
    let slack = volume_slack(&got, want.volume) + volume_slack(&want, want.volume);
    assert!(
        (got.volume - want.volume).abs() <= slack,
        "{pose}: volume {} for the cut's {}, slack {slack:e}",
        got.volume,
        want.volume
    );
    let cells = |b: &AtRestBody<f64>| (b.vertices().count(), b.edges().count(), b.faces().count());
    assert_eq!(cells(moved), cells(direct), "{pose}: the cells");
    let places = |b: &AtRestBody<f64>| -> Vec<Point3<f64>> {
        (b.vertices())
            .filter_map(|(_, v)| b.get_point(v.point).copied())
            .collect()
    };
    let stand = places(moved);
    for corner in places(direct) {
        let off = (stand.iter()).fold(f64::INFINITY, |least, p| least.min((*p - corner).norm()));
        assert!(
            off <= corner_slack(tol),
            "{pose}: the cut's corner {corner:?} is {off:e} from the moved body's nearest"
        );
    }
}

/// The slab through `stations`, kept in `x` in `[-0.9, c]` under
/// `y = 1.125 + 0.15 x + rise`, for `z` in `[-0.5, 0.9]`: one arm of the U in
/// which that plane cuts a bump of the wall.
fn one_arm(stations: &[(f64, f64)], c: f64, rise: f64, tol: Tol) -> Option<AtRestBody<f64>> {
    let (whole, keep) = arm_and_keep(stations, 1.0, c, rise, tol);
    left(topo::intersect(&whole, &keep, tol), "the arm", tol)
}

/// [`one_arm`] at `size` times its lengths, in a pose that builds at every ε
/// the rows run at.
fn sure_arm(stations: &[(f64, f64)], size: f64, c: f64, rise: f64, tol: Tol) -> AtRestBody<f64> {
    let (whole, keep) = arm_and_keep(stations, size, c, rise, tol);
    let kept = topo::intersect(&whole, &keep, tol).expect("the arm builds at every ε");
    let body = (*kept.body().expect("something is left").body).clone();
    finished("the arm", body, tol)
}

/// The slab of [`one_arm`] and the prism it is kept in, `size` times as long.
fn arm_and_keep(
    stations: &[(f64, f64)],
    size: f64,
    c: f64,
    rise: f64,
    tol: Tol,
) -> (AtRestBody<f64>, AtRestBody<f64>) {
    let top = |x: f64| 1.125 + 0.15 * x + rise;
    let sized = |ps: [(f64, f64); 4]| ps.map(|(x, y)| (size * x, size * y));
    let keep = [(-0.9, -0.5), (c, -0.5), (c, top(c)), (-0.9, top(-0.9))];
    let keep = prism(sized(keep), -0.5 * size, 1.4 * size, tol);
    let stations: Vec<_> = stations.iter().map(|&(z, w)| (size * z, w)).collect();
    (loft(&stations, |w| sized(strip(w)), 2, tol), keep)
}

/// A flat across the top of a barrel's bulge, moved in: its two corners on
/// the side cut's section each have the other's place on that section too,
/// and at the deeper moves the other's is the nearer.
#[test]
fn a_flat_on_a_bulge_moves_in_to_the_flat_cut_there() {
    let tol = Tol::witness();
    let stations = [
        (-1.0, 0.852),
        (-1.0 / 3.0, 1.19943),
        (1.0 / 3.0, 1.0757),
        (1.0, 1.0141),
    ];
    let whole = loft(&stations, square, 3, tol);
    let side = finished(
        "the side",
        brick::<f64>((0.3, 3.0), (-3.0, 3.0), (-3.0, 3.0), tol),
        tol,
    );
    let flat_at = |d: f64| {
        let y = |x: f64| 1.1982 + d * 1.09_f64.sqrt() - 0.3 * (x - 0.3);
        let over = [(-3.0, y(-3.0)), (3.0, y(3.0)), (3.0, 5.0), (-3.0, 5.0)];
        less(
            &less(&whole, &prism(over, -3.0, 6.0, tol), tol)?,
            &side,
            tol,
        )
    };
    let Some(body) = flat_at(0.0) else { return };
    let flat = plane_face(&body, |_, n| n.x.abs() > 0.05 && n.y.abs() > 0.9);
    for d in [-0.03, -0.10, -0.15] {
        let got = moved(&body, flat, d, tol);
        is_the_cut_or_in_band(got, flat_at(d), &format!("the flat moved {d}"), tol);
    }
}

/// An end face moved along one arm of a U: the plane meets the other arm
/// too, and at the deeper moves that is the nearer along the section. In the
/// second slab the long side is the gentler one, and every section through
/// the corner has its nearest place on the wrong arm.
#[test]
fn an_end_face_moves_along_its_own_arm_of_a_section() {
    let tol = Tol::witness();
    let shallow: &[f64] = &[0.02, -0.02, -0.3, -0.4, -0.6];
    // The second arm leaves the slab's side short of the last move.
    let deep: &[f64] = &[0.02, -0.02, -0.3, -0.4, -0.6, -0.8];
    for (widths, moves) in [
        ([0.8, 1.1, 1.2, 1.17, 1.13, 1.07, 1.0], deep),
        ([0.6, 1.05, 1.2, 1.19, 1.17, 1.13, 1.08], shallow),
    ] {
        let zs = [-1.0, -0.8, -0.6, -0.3, 0.0, 0.5, 1.0];
        let stations: Vec<_> = zs.into_iter().zip(widths).collect();
        let Some(body) = one_arm(&stations, 0.4, 0.0, tol) else {
            continue;
        };
        let end = end_face(&body, 0.4);
        for &d in moves {
            let pose = format!("widths {widths:?}, d {d}");
            let direct = one_arm(&stations, 0.4 + d, 0.0, tol);
            is_the_cut_or_in_band(moved(&body, end, d, tol), direct, &pose, tol);
        }
    }
}

/// An end face moved along the gentle side of a valley, with a steep hump on
/// the other: the plane meets the hump nearer, on every section through the
/// corner, and no edge runs backward to it.
#[test]
fn an_end_face_moves_up_its_own_side_of_a_valley() {
    let tol = Tol::witness();
    let stations = [
        (-1.0, 1.15),
        (-0.55, 1.2),
        (-0.42, 1.02),
        (0.2, 1.08),
        (1.0, 1.14),
        (2.0, 1.2),
    ];
    let whole = loft(&stations, strip, 2, tol);
    let level = |x: f64| 1.028 - 0.2 * (x - 0.4);
    let over = [
        (-3.0, level(-3.0)),
        (3.0, level(3.0)),
        (3.0, 5.0),
        (-3.0, 5.0),
    ];
    let Some(under) = less(&whole, &prism(over, -0.42, 4.0, tol), tol) else {
        return;
    };
    let ending_at = |c: f64| {
        let past = brick::<f64>((c, 4.0), (-4.0, 4.0), (-4.0, 4.0), tol);
        less(&under, &finished("past the end", past, tol), tol)
    };
    let Some(body) = ending_at(0.4) else { return };
    let end = end_face(&body, 0.4);
    for d in [-0.4, -0.6, -0.7, -0.8] {
        is_the_cut_or_in_band(
            moved(&body, end, d, tol),
            ending_at(0.4 + d),
            &format!("the end moved {d}"),
            tol,
        );
    }
}

/// **An edge on a closed section holds its own arc of it.** A rod bored
/// through a lofted barrel meets each wall in one loop, and a cut across the
/// bore leaves an arc of each, stored on its whole loop. Moved in or out, the
/// cut's corners go along the loops; past the bore they have nowhere to go.
#[test]
fn a_cut_across_a_bore_moves_along_its_loops() {
    let tol = Tol::witness();
    let whole = loft(&[(-1.0, 1.0), (0.0, 1.2), (1.0, 1.0)], square, 2, tol);
    // The rod along `y` about `(0.05, 0.02)` in `x` and `z`, its two seams
    // in the plane `z = 0.02`.
    let rod = {
        let plane = SketchPlane::zx();
        let ends = [
            (Point2::new(0.02, -0.25), 1.0),
            (Point2::new(0.02, 0.35), 1.0),
        ];
        let long = geom_core::Vec3::new(0.0, -3.0, 0.0);
        let body = sweep::test_support::prism_on(plane, ends.to_vec(), 6.0, tol);
        let pose = geom_core::test_support::rigid(&geom_core::Affine3::translation(long), tol);
        let placed = topo::transform_rigid(&finished("the rod", body, tol), &pose);
        finished("the rod", placed.expect("the rod placed"), tol)
    };
    let Some(bored) = less(&whole, &rod, tol) else {
        return;
    };
    let ending_at = |c: f64| {
        let past = brick::<f64>((c, 4.0), (-4.0, 4.0), (-4.0, 4.0), tol);
        less(&bored, &finished("past the end", past, tol), tol)
    };
    let Some(body) = ending_at(0.12) else { return };
    // The bore parts the cut face in two, which wear one plane.
    let ends: Vec<_> = (body.faces().map(|(f, _)| f))
        .filter(|&f| {
            matches!(body.face_surface(f), Ok(geom::Surface::Plane { frame, .. })
                if (frame.origin().x - 0.12).abs() < 1e-9 && frame.axis().x.abs() > 0.99)
        })
        .collect();
    assert_eq!(ends.len(), 2, "the cut face is in two pieces");
    let moved = |d: f64| {
        let mut b = (*body).clone();
        topo::replace_faces_offset(&mut b, &ends, d, tol, geom_core::WorkAllowance::ONE)
            .map(|_| finished("the moved body", b, tol))
    };
    for d in [-0.05, -0.2, -0.3, 0.02, 0.1] {
        is_the_cut_or_in_band(
            moved(d),
            ending_at(0.12 + d),
            &format!("the cut moved {d}"),
            tol,
        );
    }
    let past = moved(-0.5);
    assert!(
        matches!(
            past,
            Err(ReplaceFaceError::CornerSection {
                verdict: topo::CornerVerdict::ComesBack { offset: -0.5 },
                ..
            })
        ),
        "past the bore: {past:?}"
    );
}

/// **Two planes move at one corner**, the wall between them held: the end
/// face along the arm, and the sloping top down or up. No edge holds both
/// the old corner and the new one, and the corner goes along the wall in the
/// plane that the two faces' common line sweeps.
#[test]
fn an_end_face_and_the_top_move_together_along_one_arm() {
    let tol = Tol::witness();
    let zs = [-1.0, -0.8, -0.6, -0.3, 0.0, 0.5, 1.0];
    let widths = [0.8, 1.1, 1.2, 1.17, 1.13, 1.07, 1.0];
    let stations: Vec<_> = zs.into_iter().zip(widths).collect();
    // At half the size the pose answers at every ε the rows run at.
    let arm = |c: f64, rise: f64| sure_arm(&stations, 0.5, c, rise, tol);
    let bodies = [0.4, 0.0].map(|c| (c, arm(c, 0.0)));
    for (at, d, rise) in [
        (0.4, -0.1, -0.01),
        (0.4, -0.4, 0.01),
        (0.4, -0.6, -0.01),
        (0.4, -0.6, 0.01),
        (0.0, 0.2, 0.01),
        (0.0, 0.2, -0.01),
    ] {
        let (_, body) = (bodies.iter().find(|(c, _)| *c == at)).expect("a body made");
        let end = end_face(body, 0.5 * at);
        let top = plane_face(body, |_, n| n.x.abs() > 0.05 && n.y.abs() > 0.9);
        let pose = format!("the end at {at} moved {d}, the top {rise}");
        let moves = [(end, 0.5 * d), (top, 0.5 * rise / 1.0225_f64.sqrt())];
        let got = moved_together(body, &moves, tol).unwrap_or_else(|e| panic!("{pose}: {e:?}"));
        is_the_cut(&got, &arm(at + d, rise), &pose, tol);
    }
    // A face asked to move by less than ε leaves its corners to the other.
    let (at, body) = &bodies[0];
    let end = end_face(body, 0.5 * at);
    let top = plane_face(body, |_, n| n.x.abs() > 0.05 && n.y.abs() > 0.9);
    let eps = tol.eps();
    for (d, rise) in [(0.0, 0.0), (0.3 * eps, -0.3 * eps), (-0.1, 0.3 * eps)] {
        let pose = format!("the end at {at} moved {d:e}, the top {rise:e}");
        let got = moved_together(body, &[(end, 0.5 * d), (top, rise)], tol)
            .unwrap_or_else(|e| panic!("{pose}: {e:?}"));
        is_the_cut(&got, &arm(at + d, 0.0), &pose, tol);
    }
}

/// **Two moves together ask for no body between them.** The corner stays near
/// where it stood when the end face comes in and the top goes up together.
/// Either move alone takes it off its arm of the section, so neither can be
/// made before the other.
#[test]
fn two_moves_together_need_no_body_between_them() {
    let tol = Tol::witness();
    let stations = [
        (-1.0, 0.97),
        (-0.655, 0.898),
        (-0.139, 1.012),
        (0.221, 1.214),
        (0.5, 1.165),
        (0.814, 1.119),
    ];
    let whole = loft(&stations, strip, 3, tol);
    let arm = |c: f64, rise: f64| {
        let top = |x: f64| 0.665 + 0.344 * x + rise;
        let keep = [(-0.9, -0.5), (c, -0.5), (c, top(c)), (-0.9, top(-0.9))];
        let keep = prism(keep, -0.917, 1.226, tol);
        left(topo::intersect(&whole, &keep, tol), "the arm", tol)
    };
    let Some(body) = arm(0.675, 0.0) else { return };
    let end = end_face(&body, 0.675);
    let top = plane_face(&body, |_, n| n.x.abs() > 0.05 && n.y.abs() > 0.9);
    let up = |rise: f64| rise / 0.344_f64.hypot(1.0);
    for share in [1.0, 0.8, 0.4] {
        let (d, rise) = (-0.267 * share, 0.112 * share);
        let got = moved_together(&body, &[(end, d), (top, up(rise))], tol);
        let pose = format!("both by {share}");
        is_the_cut_or_in_band(got, arm(0.675 + d, rise), &pose, tol);
    }
    // Either one alone leaves the arm.
    for (what, face, d) in [("the end", end, -0.267), ("the top", top, up(0.112))] {
        let alone = moved(&body, face, d, tol);
        assert!(alone.is_err(), "{what} alone has the corner's arm");
    }
}

/// **A twisted wall changes nothing**: its two sides rise and fall apart, so
/// the curve the two planes' line sweeps on it is no straight cut of a
/// profile. The corner goes along it to its place, with one plane in and the
/// other out each way round. Where the line rises clear of the wall before it
/// comes to its new place, the curve turns back, the moved body has no such
/// corner, and the move refuses and names it.
#[test]
fn two_moves_together_on_a_twisted_wall() {
    let tol = Tol::witness();
    let twisted = |sides: [(f64, f64); 5], degree: usize| {
        let sections: Vec<_> = (sides.into_iter().zip([-1.0, -0.5, 0.0, 0.5, 1.0]))
            .map(|((a, b), z)| (z, [(-1.0, -1.0), (1.0, -1.0), (1.0, b), (-1.0, a)]))
            .collect();
        loft_through(&sections, degree, tol)
    };
    // The slab under `y = high + slope x`, for `x` in `[-0.95, c]`.
    let arm = |whole: &AtRestBody<f64>, (slope, high): (f64, f64), (z0, z1): (f64, f64), c: f64| {
        let top = |x: f64| high + slope * x;
        let keep = [(-0.95, -0.5), (c, -0.5), (c, top(c)), (-0.95, top(-0.95))];
        let keep = prism(keep, z0, z1 - z0, tol);
        left(topo::intersect(whole, &keep, tol), "the arm", tol)
    };
    let both = |body: &AtRestBody<f64>, slope: f64, c: f64, (d, rise): (f64, f64)| {
        let end = end_face(body, c);
        let top = plane_face(body, |p, n| {
            p.y > 0.0 && n.x.abs() > 0.05 && n.y.abs() > 0.9
        });
        let up = rise / slope.hypot(1.0);
        moved_together(body, &[(end, d), (top, up)], tol)
    };

    let sides = [
        (1.223, 0.808),
        (0.998, 1.107),
        (0.778, 0.769),
        (0.908, 1.35),
        (1.095, 0.729),
    ];
    let (whole, slope, high) = (twisted(sides, 3), 0.287, 0.968);
    let (zs, c) = ((-0.602, 0.829), 0.334);
    if let Some(body) = arm(&whole, (slope, high), zs, c) {
        for (d, rise) in [(0.107, -0.082), (-0.12, 0.021), (-0.402, 0.002)] {
            let direct = arm(&whole, (slope, high + rise), zs, c + d);
            let pose = format!("the end moved {d}, the top {rise}");
            is_the_cut_or_in_band(both(&body, slope, c, (d, rise)), direct, &pose, tol);
        }
    }

    let sides = [
        (0.876, 1.281),
        (1.274, 0.935),
        (1.156, 1.044),
        (1.385, 1.038),
        (1.123, 0.998),
    ];
    let (whole, slope, high) = (twisted(sides, 2), 0.167, 1.073);
    let Some(body) = arm(&whole, (slope, high), (-0.437, 0.777), 0.245) else {
        return;
    };
    let off = both(&body, slope, 0.245, (0.26, 0.032));
    assert!(
        matches!(
            off,
            Err(ReplaceFaceError::CornerSection {
                verdict: topo::CornerVerdict::NoRoot,
                ..
            })
        ),
        "the line clear of the wall: {off:?}"
    );
}

/// **A section that dips on its way keeps its first place on the moved
/// plane**, moved in over the dip and out over it. The wall falls along `z`
/// with one hump in the fall, which stays clear of both end planes, so all of
/// the section between the two is on one side of the plane moved to.
#[test]
fn a_corner_goes_over_a_dip_that_stays_off_the_old_plane() {
    let tol = Tol::witness();
    // Poses that answer at every ε the rows run at.
    let stations = [
        (-1.0, 0.8),
        (-0.8, 1.1),
        (-0.6, 1.2),
        (-0.3, 1.13),
        (0.0, 1.15),
        (0.5, 1.05),
        (1.0, 1.0),
    ];
    for (from, to) in [(0.4, -0.4), (-0.4, 0.4)] {
        let body = sure_arm(&stations, 1.0, from, 0.0, tol);
        let pose = format!("from {from} to {to}");
        let got = moved(&body, end_face(&body, from), to - from, tol)
            .unwrap_or_else(|e| panic!("{pose}: {e:?}"));
        is_the_cut(&got, &sure_arm(&stations, 1.0, to, 0.0, tol), &pose, tol);
    }
}

/// **Moved in, a section that comes back to the old plane has no place for
/// its corner**, though its next branch meets the moved plane. The wall has a
/// notch at the end face, which the section enters and leaves; moved in past
/// the notch, the face has no such corners, and the door refuses them.
#[test]
fn a_corner_whose_section_comes_back_refuses_and_takes_no_next_branch() {
    let tol = Tol::witness();
    let stations = [
        (-1.0, 0.9),
        (-0.7, 1.25),
        (-0.5, 1.21),
        (-0.35, 1.15),
        (-0.2, 1.2),
        (-0.05, 1.17),
        (0.1, 1.1),
        (0.25, 1.02),
        (0.4, 0.95),
        (1.0, 0.9),
    ];
    let Some(body) = one_arm(&stations, 0.4, 0.0, tol) else {
        return;
    };
    let end = end_face(&body, 0.4);
    // Within the notch the corners move.
    is_the_cut_or_in_band(
        moved(&body, end, -0.05, tol),
        one_arm(&stations, 0.35, 0.0, tol),
        "in the notch",
        tol,
    );
    let refused = moved(&body, end, -0.5, tol);
    assert!(
        matches!(
            refused,
            Err(ReplaceFaceError::CornerSection {
                verdict: topo::CornerVerdict::ComesBack { offset: -0.5 },
                ..
            })
        ),
        "{refused:?}"
    );
}

/// Which part of a prism the wall of a lofted slab leaves.
#[derive(Clone, Copy, Debug)]
enum Side {
    /// The part inside the slab: a trough of the section is a notch in it.
    Under,
    /// The part over the wall: a trough of the section is filled by it.
    Over,
}

/// The part on `side` of the slab through `stations`, for `x` in
/// `[-1.9, c]` under `y = 1.125 + 0.15 x`, for `z` in `[-0.5, 0.9]`.
fn beside_the_wall(
    stations: &[(f64, f64)],
    side: Side,
    c: f64,
    tol: Tol,
) -> Option<AtRestBody<f64>> {
    let top = |x: f64| 1.125 + 0.15 * x;
    let whole = loft(
        stations,
        |w| [(-2.5, -1.0), (1.5, -1.0), (1.5, w), (-2.5, w)],
        2,
        tol,
    );
    let keep = [(-1.9, -0.5), (c, -0.5), (c, top(c)), (-1.9, top(-1.9))];
    let keep = prism(keep, -0.5, 1.4, tol);
    match side {
        Side::Under => left(topo::intersect(&whole, &keep, tol), "the slab's part", tol),
        Side::Over => less(&keep, &whole, tol),
    }
}

/// The end face at `from` moved to `to`. `None` where it stops on a reading
/// in the band ([`stands_down`]).
fn stepped(body: &AtRestBody<f64>, from: f64, to: f64, tol: Tol) -> Option<AtRestBody<f64>> {
    let pose = format!("from {from} to {to}");
    match moved(body, end_face(body, from), to - from, tol) {
        Err(e) if move_in_band(&e) && stands_down(&pose, tol) => None,
        got => Some(got.unwrap_or_else(|e| panic!("{pose}: {e:?}"))),
    }
}

/// A wall whose section under `y = 1.125 + 0.15 x` stands at these `x`: a
/// trough down to `x = -1` between two arms.
fn deep_trough() -> [(f64, f64); 7] {
    [
        (-1.0, 1.2),
        (-0.7, 1.0),
        (-0.45, 0.35),
        (0.0, -1.0),
        (0.4, 0.35),
        (0.8, -1.35),
        (1.2, -1.8),
    ]
    .map(|(z, x)| (z, 1.125 + 0.15 * x))
}

/// **Moved out, a corner goes on through a section that comes back to the old
/// plane.** The end face stands at the first arm it was moved to, with the
/// section's trough behind its plane, by a little and by much. Moved out past
/// the trough it is the body cut there: under the wall the trough is a notch,
/// where the last place had filled it, and over the wall it is filled, where
/// the last place had left it out.
#[test]
fn a_corner_moved_out_goes_on_through_the_old_plane() {
    let tol = Tol::witness();
    let shallow = [
        (-1.0, 0.8),
        (-0.8, 1.1),
        (-0.6, 1.2),
        (-0.3, 1.13),
        (0.0, 1.15),
        (0.5, 1.05),
        (1.0, 1.0),
    ];
    // The first trough stands at `x = 0.0076`.
    let poses = [
        (&shallow, [-0.4, 0.0086, 0.4]),
        (&deep_trough(), [-1.2, -0.1, 0.5]),
    ];
    for (stations, [first, at, to]) in poses {
        for side in [Side::Under, Side::Over] {
            let Some(body) = beside_the_wall(stations, side, first, tol)
                .and_then(|b| stepped(&b, first, at, tol))
            else {
                continue;
            };
            is_the_cut_or_in_band(
                moved(&body, end_face(&body, at), to - at, tol),
                beside_the_wall(stations, side, to, tol),
                &format!("{side:?}, from {at} to {to}"),
                tol,
            );
        }
    }
}

/// The same with the held edge a short one, `0.03` long in `z`: the slab is
/// cut off there past the corner, and the trough goes far deeper than what is
/// left of the edge.
#[test]
fn a_short_edge_moved_out_goes_on_through_a_deep_trough() {
    let tol = Tol::witness();
    for side in [Side::Under, Side::Over] {
        let Some(long) = beside_the_wall(&deep_trough(), side, -1.2, tol)
            .and_then(|b| stepped(&b, -1.2, -0.1, tol))
        else {
            continue;
        };
        // The corner is the end face's one vertex between the slab's sides.
        let corners: Vec<f64> = (long.vertices())
            .filter_map(|(_, v)| long.get_point(v.point).copied())
            .filter(|p| (p.x + 0.1).abs() < 1e-5 && p.z > -0.49 && p.z < 0.89)
            .map(|p| p.z)
            .collect();
        let &[corner] = corners.as_slice() else {
            panic!("{side:?}: one corner on the wall, {corners:?}");
        };
        let past = brick::<f64>((-4.0, 4.0), (-4.0, 4.0), (corner + 0.03, 4.0), tol);
        let past = finished("past the edge", past, tol);
        let Some(body) = less(&long, &past, tol) else {
            continue;
        };
        let direct =
            beside_the_wall(&deep_trough(), side, 0.5, tol).and_then(|b| less(&b, &past, tol));
        is_the_cut_or_in_band(
            moved(&body, end_face(&body, -0.1), 0.6, tol),
            direct,
            &format!("{side:?}, the short edge"),
            tol,
        );
    }
}

/// **A trough that runs through another face refuses**: the opposite end, and
/// the side of a bore. The cut there has faces the body does not, and the
/// moved edge meets an edge of the face it crosses.
#[test]
fn a_corner_moved_out_refuses_a_trough_through_another_face() {
    let tol = Tol::witness();
    let Some(body) = beside_the_wall(&deep_trough(), Side::Under, -1.2, tol)
        .and_then(|b| stepped(&b, -1.2, -0.1, tol))
    else {
        return;
    };
    let all = (-4.0, 4.0);
    for (what, tool) in [
        (
            "the opposite end",
            brick::<f64>((-4.0, -0.7), all, all, tol),
        ),
        (
            "a bore",
            brick::<f64>((-0.75, -0.45), all, (-0.4, -0.02), tol),
        ),
    ] {
        let Some(body) = less(&body, &finished(what, tool, tol), tol) else {
            continue;
        };
        let refused = moved(&body, end_face(&body, -0.1), 0.6, tol);
        if refused.as_ref().is_err_and(move_in_band) && stands_down(what, tol) {
            continue;
        }
        assert!(
            matches!(refused, Err(ReplaceFaceError::MovedEdgesMeet { .. })),
            "{what}: {refused:?}"
        );
    }
}
