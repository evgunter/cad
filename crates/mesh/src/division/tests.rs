//! Rows of the one division of the turn (`crate::division`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Tol};
use profile::RawLoop as _;
use std::collections::HashSet;

/// Whether the run's ε is too coarse for the boolean to cut a torus whose
/// tube is a thousandth of its ring (it refuses the cut, a ring's homing
/// undecided at ε 1e-6): the rows on those bodies stand down there.
pub(crate) fn thin_tubes_unbuilt(what: &str) -> bool {
    // The run's ε, read as its band's zero.
    let zero = geom_core::Band::linear(Tol::witness()).unwrap().zero();
    let unbuilt = zero >= 1e-6;
    if unbuilt {
        test_utils::vacuity::stood_down(
            &format!("ε = {zero}"),
            &format!("the boolean does not cut a torus of tube 0.001 at this ε, so {what}"),
        );
    }
    unbuilt
}

/// The clearance's means' verdicts (`trimmed::Verdict`) counted over a
/// test process, for the row that counts each kind.
static KEPT: [std::sync::atomic::AtomicUsize; 5] =
    [const { std::sync::atomic::AtomicUsize::new(0) }; 5];

pub(crate) fn note(v: crate::trimmed::Verdict) {
    KEPT[v as usize].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
}

/// The counts so far, by `trimmed::Verdict` in its order, and zeroed.
fn take_kept() -> [usize; 5] {
    core::array::from_fn(|k| KEPT[k].swap(0, std::sync::atomic::Ordering::Relaxed))
}

/// The torus of ring 1 and tube `r` about `y` (its two halves meeting on
/// the circles `y = ±r`, the rims), less the box `x ∈ (c, 2)`,
/// `y ∈ (ylo, 2)`, `z ∈ (−2, 2)`.
pub(crate) fn torus_less(r: f64, c: f64, ylo: f64) -> topo::AtRestBody<f64> {
    let tol = Tol::witness();
    let torus = sweep::test_support::revolved_about_y(
        vec![(Point2::new(1.0, -r), 1.0), (Point2::new(1.0, r), 1.0)],
        sweep::Revolution::Full,
        tol,
    );
    let torus = sweep::test_support::finished("the torus", torus, tol);
    let x = sweep::test_support::finished(
        "the box",
        sweep::test_support::brick::<f64>((c, 2.0), (ylo, 2.0), (-2.0, 2.0), tol),
        tol,
    );
    let out = topo::boolean::subtract(&torus, &x, tol).unwrap();
    out.body().expect("a body is left").body.clone()
}

/// The torus of tube `r` made of four quarter-tubes (meeting on its rims
/// `y = ±r` and on its equators), less the box `x ∈ (c, 2)`,
/// `y ∈ (ylo, 2)`, `z ∈ (−2, 2)`.
pub(crate) fn quarter_torus_less(r: f64, c: f64, ylo: f64) -> topo::AtRestBody<f64> {
    let tol = Tol::witness();
    let b4 = std::f64::consts::FRAC_PI_8.tan();
    let torus = sweep::test_support::revolved_about_y(
        vec![
            (Point2::new(1.0, -r), b4),
            (Point2::new(1.0 - r, 0.0), b4),
            (Point2::new(1.0, r), b4),
            (Point2::new(1.0 + r, 0.0), b4),
        ],
        sweep::Revolution::Full,
        tol,
    );
    let torus = sweep::test_support::finished("the torus", torus, tol);
    let x = sweep::test_support::finished(
        "the box",
        sweep::test_support::brick::<f64>((c, 2.0), (ylo, 2.0), (-2.0, 2.0), tol),
        tol,
    );
    topo::boolean::subtract(&torus, &x, tol)
        .unwrap()
        .body()
        .expect("a body")
        .body
        .clone()
}

/// Twelve edge keys and six face keys of one body: names for lines'
/// owners and sources in the unit rows.
fn keys() -> (Vec<topo::EdgeKey>, Vec<topo::FaceKey>) {
    let brick: topo::Body<f64> =
        sweep::test_support::brick((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), Tol::witness());
    (
        brick.edges().map(|(k, _)| k).collect(),
        brick.faces().map(|(k, _)| k).collect(),
    )
}

/// A fixed line at `theta`, owned by edge `e` and read on face `f`.
fn fixed(theta: f64, e: topo::EdgeKey, f: topo::FaceKey) -> super::Fixed {
    super::Fixed {
        theta,
        source: (f, theta),
        owner: e,
    }
}

/// The angles of `lines`' fixed lines and of its division points, each
/// ascending.
fn read(lines: &super::Lines) -> (Vec<f64>, Vec<usize>) {
    (
        lines
            .lines
            .iter()
            .filter(|l| l.point.is_none())
            .map(|l| l.theta)
            .collect(),
        lines
            .lines
            .iter()
            .filter_map(|l| l.point.map(|p| p.k))
            .collect(),
    )
}

/// **`LINE_MERGE`, both sides.** At eight points a turn and no rounding
/// to speak of: two rims' ends within `LINE_MERGE` of a step are one
/// line, at the lesser; a hair past it they are two. A division point
/// within it of an end is not laid; a hair past it, it is.
#[test]
fn two_lines_within_line_merge_of_a_step_are_one_and_past_it_two() {
    let (e, f) = keys();
    let step = std::f64::consts::TAU / 8.0;
    let at = super::LINE_MERGE * step;
    let past = at * (1.0 + 1.0 / 64.0);
    let end = 1.0;
    let none = super::Declined::new();
    let one = super::lines_at(
        8,
        0.0,
        &[fixed(end, e[0], f[0]), fixed(end + at, e[1], f[1])],
        f[0],
        &none,
    );
    assert_eq!(
        read(&one).0,
        [end],
        "within LINE_MERGE of a step: one line, at the lesser"
    );
    let two = super::lines_at(
        8,
        0.0,
        &[fixed(end, e[0], f[0]), fixed(end + past, e[1], f[1])],
        f[0],
        &none,
    );
    assert_eq!(read(&two).0, [end, end + past], "past it: two lines");
    let k1 = step;
    let dropped = super::lines_at(8, 0.0, &[fixed(k1 - at, e[0], f[0])], f[0], &none);
    assert_eq!(
        read(&dropped).1,
        [0, 2, 3, 4, 5, 6, 7],
        "a division point within it of an end is not laid"
    );
    let laid = super::lines_at(8, 0.0, &[fixed(k1 - past, e[0], f[0])], f[0], &none);
    assert_eq!(
        read(&laid).1,
        [0, 1, 2, 3, 4, 5, 6, 7],
        "past it, it is laid"
    );
}

/// **`LINE_RESOLUTION`, both sides.** On a rim of radius 10⁻³ a
/// million metres out, `LINE_RESOLUTION` rounding allowances are far
/// more than `LINE_MERGE` of a step: two ends that far apart in space
/// are one line, and a hair farther two.
#[test]
fn two_lines_within_line_resolution_allowances_in_space_are_one_and_past_it_two() {
    let (e, f) = keys();
    let resolution = super::resolution(1e6, 1e-3);
    let step = std::f64::consts::TAU / 8.0;
    assert!(
        resolution > 1e3 * super::LINE_MERGE * step,
        "the row reads the resolution, not the fraction: {resolution:e}"
    );
    assert_eq!(
        resolution,
        super::LINE_RESOLUTION * crate::validate::rounding_allowance(1e6) / 1e-3,
        "in angle on the least rim radius"
    );
    let none = super::Declined::new();
    let end = 1.0;
    let one = super::lines_at(
        8,
        resolution,
        &[fixed(end, e[0], f[0]), fixed(end + resolution, e[1], f[1])],
        f[0],
        &none,
    );
    assert_eq!(
        read(&one).0,
        [end],
        "within LINE_RESOLUTION allowances: one line"
    );
    let past = resolution * (1.0 + 1.0 / 64.0);
    let two = super::lines_at(
        8,
        resolution,
        &[fixed(end, e[0], f[0]), fixed(end + past, e[1], f[1])],
        f[0],
        &none,
    );
    assert_eq!(read(&two).0, [end, end + past], "past them: two lines");
}

/// **A cluster is read from past the widest gap**, so ends either side
/// of the run's zero angle are one line, at the lesser in that reading:
/// the one just below a whole turn.
#[test]
fn ends_either_side_of_the_turns_start_are_one_line_at_the_lesser_in_the_reading() {
    let (e, f) = keys();
    let tiny = 1e-9;
    let lines = super::lines_at(
        8,
        0.0,
        &[
            fixed(std::f64::consts::TAU - tiny, e[0], f[0]),
            fixed(tiny, e[1], f[1]),
            fixed(2.0, e[2], f[2]),
        ],
        f[0],
        &super::Declined::new(),
    );
    assert_eq!(
        read(&lines).0,
        [2.0, std::f64::consts::TAU - tiny],
        "two lines, one at 2π − 10⁻⁹"
    );
    let both = lines
        .lines
        .iter()
        .find(|l| l.theta == std::f64::consts::TAU - tiny)
        .unwrap();
    assert_eq!(both.owners.len(), 2, "owned by both rims");
    assert_eq!(
        read(&lines).1,
        [1, 2, 3, 4, 5, 6, 7],
        "the zero point is the merged line"
    );
}

/// **A declined division point is not laid**, and the run's others are.
#[test]
fn a_declined_division_point_is_laid_on_no_line() {
    let (_, f) = keys();
    let declined: super::Declined = [super::DivisionPoint { run: f[0], k: 3 }].into();
    let lines = super::lines_at(8, 0.0, &[], f[0], &declined);
    assert_eq!(read(&lines).1, [0, 1, 2, 4, 5, 6, 7]);
}

/// **The lines read no order of their points**: the same lines, bit for
/// bit, from the fixed points met in every rotation and reversed.
#[test]
fn the_lines_read_no_order_of_their_points() {
    let (e, f) = keys();
    let step = std::f64::consts::TAU / 8.0;
    let pts: Vec<super::Fixed> = [
        0.3,
        0.3 + 0.5 * super::LINE_MERGE * step,
        2.0,
        step,
        6.0,
        6.2,
    ]
    .iter()
    .enumerate()
    .map(|(i, &t)| fixed(t, e[i], f[i % f.len()]))
    .collect();
    let none = super::Declined::new();
    let first = super::lines_at(8, 0.0, &pts, f[0], &none).lines;
    for k in 0..pts.len() {
        let mut turned = pts.clone();
        turned.rotate_left(k);
        assert_eq!(
            super::lines_at(8, 0.0, &turned, f[0], &none).lines,
            first,
            "rotated by {k}"
        );
        turned.reverse();
        assert_eq!(
            super::lines_at(8, 0.0, &turned, f[0], &none).lines,
            first,
            "rotated by {k}, reversed"
        );
    }
}

/// What one chord pass lays on `body` at `delta`, the members of its runs
/// handed to the division after `turn` (which may reorder them): every
/// edge's chord parameters by bits, and the division.
fn laid_with(
    body: &topo::Body<f64>,
    delta: f64,
    turn: impl Fn(&mut super::Members<'_>),
) -> (
    std::collections::BTreeMap<topo::EdgeKey, Vec<u64>>,
    super::Division,
) {
    let mut positions = Vec::new();
    let mut vids = std::collections::HashMap::new();
    for (vk, p) in body.vertex_points() {
        #[allow(clippy::cast_possible_truncation)]
        vids.insert(vk, positions.len() as u32);
        positions.push(p);
    }
    let mut bounds = crate::nurbs_cert::FaceBounds::new();
    let routes = crate::tessellate::Routes::witness(body);
    let (chains, floors) = crate::chords::chains(
        body,
        delta,
        &HashSet::new(),
        &routes,
        &vids,
        &positions,
        &mut bounds,
    )
    .unwrap();
    let domains: Vec<(topo::FaceKey, topo::pcurves::FaceLift<f64>)> = body
        .faces()
        .filter(|&(fk, _)| matches!(routes.lane(fk), Ok(Some(crate::tessellate::Lane::Trimmed))))
        .filter_map(|(fk, _)| {
            Some((
                fk,
                crate::trimmed::face_domain(body, fk, routes.band()).ok()?,
            ))
        })
        .collect();
    let lifts: super::Lifts<'_> = domains.iter().map(|(fk, l)| (*fk, l)).collect();
    let run = super::Run {
        body,
        routes: &routes,
        lifts: &lifts,
        delta,
        raised: &HashSet::new(),
    };
    let mut members = super::members(&run).unwrap();
    turn(&mut members);
    let mut chains = chains.clone();
    let division = super::divide(
        &run,
        &members,
        &mut chains,
        &floors,
        &super::Declined::new(),
        &[],
    )
    .unwrap();
    let ts = chains
        .iter()
        .map(|(&ek, c)| (ek, c.ts().iter().map(|t| t.to_bits()).collect()))
        .collect();
    (ts, division)
}

/// The full division, the lens cut included ([`super::lay`]), and the
/// chains it leaves.
fn laid(
    body: &topo::Body<f64>,
    delta: f64,
) -> (
    std::collections::BTreeMap<topo::EdgeKey, Vec<f64>>,
    super::Division,
) {
    let mut positions = Vec::new();
    let mut vids = std::collections::HashMap::new();
    for (vk, p) in body.vertex_points() {
        #[allow(clippy::cast_possible_truncation)]
        vids.insert(vk, positions.len() as u32);
        positions.push(p);
    }
    let mut bounds = crate::nurbs_cert::FaceBounds::new();
    let routes = crate::tessellate::Routes::witness(body);
    let (pass, division) = crate::chords::tests::witness_chords(
        body,
        delta,
        &routes,
        &vids,
        &mut positions,
        &mut bounds,
    )
    .unwrap();
    (pass.params.into_iter().collect(), division)
}

/// **The division reads no order of faces or rims**: one-rim, two-rim and
/// quarter-tube cells, and the worked case, laid from their rims met
/// forward and reversed, give the same chord parameters and the same
/// reading of the division on every face, bit for bit.
#[test]
fn the_division_reads_no_order() {
    use std::f64::consts::FRAC_PI_4;
    let mut bodies = vec![torus_less(0.1, 0.85, -2.0), torus_less(0.05, 0.8, 0.0)];
    if !thin_tubes_unbuilt("the worked case's order is not read") {
        bodies.push(torus_less(
            0.001,
            (FRAC_PI_4 - 0.0127 * FRAC_PI_4).cos(),
            -2.0,
        ));
    }
    for (i, body) in bodies.iter().enumerate() {
        for delta in [1e9, 0.1] {
            let (ts, forward) = laid_with(body, delta, |_| {});
            let (ts_back, back) = laid_with(body, delta, |m| m.rims.reverse());
            assert_eq!(ts, ts_back, "body {i} at δ {delta}: the chords");
            for (fk, _) in body.faces() {
                assert_eq!(
                    forward.face(fk),
                    back.face(fk),
                    "body {i} at δ {delta}: face {fk:?}"
                );
            }
            assert!(
                body.faces().any(|(fk, _)| forward.face(fk).is_some()),
                "body {i}: a run"
            );
        }
    }
}

/// **Each run is read from its least face key**, and a face its walk
/// reaches through a second rim that reads the angle otherwise is a
/// defect, asserted: the one-rim cell's two halves share both rims, and
/// one rim's phase moved on the second half contradicts the other's.
#[test]
fn a_run_is_read_from_its_least_face_and_a_second_route_must_agree() {
    let body = torus_less(0.1, 0.85, -2.0);
    let (_, division) = laid_with(&body, 1e9, |_| {});
    let faces: Vec<topo::FaceKey> = body
        .faces()
        .map(|(fk, _)| fk)
        .filter(|&fk| division.face(fk).is_some())
        .collect();
    assert_eq!(faces.len(), 2, "the torus's two halves");
    let least = *faces.iter().min().unwrap();
    for &fk in &faces {
        assert_eq!(
            division.face(fk).unwrap().run,
            least,
            "{fk:?}: the run's name"
        );
    }
    let disagreeing = std::panic::catch_unwind(|| {
        laid_with(&body, 1e9, |m| {
            let second = m.rims.iter().map(|r| r.face).max().unwrap();
            let rim = m
                .rims
                .iter_mut()
                .filter(|r| r.face == second)
                .nth(1)
                .unwrap();
            rim.phase += 0.1;
        })
    });
    let message = disagreeing
        .expect_err("a second route that disagrees panics")
        .downcast::<String>()
        .unwrap();
    assert!(message.contains("reads the run's angle as"), "{message}");
}

/// **An end line stands at its polygon corner's bits** on the face it
/// is read in: each rim end inside its face's window is a column there
/// bitwise, the corner `trimmed::row_ends` gives the polygon. On the
/// two-rim cell the cut rim's ends stand inside the window the whole
/// lower rim spans.
#[test]
fn an_end_line_is_its_polygon_corner_bitwise_on_its_own_face() {
    let body = torus_less(0.05, 0.8, 0.0);
    let (_, division) = laid_with(&body, 1e9, |_| {});
    let routes = crate::tessellate::Routes::witness(&body);
    let mut read = 0;
    for (fk, _) in body.faces() {
        let Some(d) = division.face(fk) else { continue };
        let lift = crate::trimmed::face_domain(&body, fk, routes.band()).unwrap();
        let corners: Vec<f64> = crate::trimmed::every_loop(&lift)
            .flat_map(|l| {
                (0..l.rows().len()).flat_map(move |i| {
                    let (a, b) = crate::trimmed::row_ends(l, i);
                    [a.x, b.x]
                })
            })
            .collect();
        let (lo, hi) = corners
            .iter()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), &u| {
                (lo.min(u), hi.max(u))
            });
        let columns: Vec<u64> = d
            .columns((lo, hi), fk)
            .iter()
            .map(|c| c.u.to_bits())
            .collect();
        for l in &d.lines {
            if let Some((f, u)) = l.source
                && f == fk
                && u > lo + d.merge
                && u < hi - d.merge
            {
                assert!(
                    corners.iter().any(|c| c.to_bits() == u.to_bits()),
                    "a corner"
                );
                assert!(
                    columns.contains(&u.to_bits()),
                    "{fk:?}: the column at {u} is the corner's bits"
                );
                read += 1;
            }
        }
    }
    assert!(read > 0, "an end inside a window was read");
}

/// The ball of radius 1 about `y` less the box over `y > h`.
fn ball_less_above(h: f64) -> topo::AtRestBody<f64> {
    let tol = Tol::witness();
    let ball = sweep::test_support::revolved_about_y(
        vec![(Point2::new(0.0, -1.0), 1.0), (Point2::new(0.0, 1.0), 0.0)],
        sweep::Revolution::Full,
        tol,
    );
    let ball = sweep::test_support::finished("the ball", ball, tol);
    let x = sweep::test_support::finished(
        "the box",
        sweep::test_support::brick::<f64>((-2.0, 2.0), (h, 2.0), (-2.0, 2.0), tol),
        tol,
    );
    topo::boolean::subtract(&ball, &x, tol)
        .unwrap()
        .body()
        .expect("a body")
        .body
        .clone()
}

/// **A planar cap asks nothing of its own**: a ball less the box above
/// `y = 0.3`, whose plane cap shares the sphere face's rim. The run's
/// count is the most the sphere's lattice and the rim's carrier ask over
/// a turn, read here from the rule's own steps; the cap adds nothing.
#[test]
fn a_planar_cap_asks_nothing_of_the_division() {
    let body = ball_less_above(0.3);
    for delta in [1e9, 0.05, 0.01, 0.002] {
        let (_, division) = laid_with(&body, delta, |_| {});
        let (sphere, d) = body
            .faces()
            .find_map(|(fk, _)| division.face(fk).map(|d| (fk, d)))
            .expect("the sphere face is a run");
        let surface = body.face_surface(sphere).unwrap();
        let row = crate::chart_table::AnalyticRow::of(&body, sphere, surface).unwrap();
        let (hu, _) = crate::trimmed::arm_steps(&row, delta);
        let lattice = row
            .axis_count(geom_brep::ChartAxis::U, std::f64::consts::TAU, hu)
            .unwrap();
        let rim = crate::sizing::turn_count(
            std::f64::consts::TAU,
            crate::sizing::sagitta_step(delta, (1.0f64 - 0.09).sqrt()),
        )
        .unwrap();
        #[allow(clippy::cast_precision_loss)]
        let want = std::f64::consts::TAU / lattice.max(rim) as f64;
        assert_eq!(
            d.step, want,
            "δ {delta}: the sphere's and the rim's ask alone"
        );
    }
}

/// **A floor's points are lines** (the constructed floor case: no body
/// of the suites holds a rim to more chords than the division gives it,
/// so the floor is handed in). On the one-rim cell, its upper rim held to
/// 40 chords at its own parameters, 40 being more than the division's
/// pieces there: the rim keeps those points, each is a line of the run
/// owned by it, both halves read it, and the lower rim takes a chord
/// point at each inside its arc.
#[test]
fn a_rim_a_floor_holds_past_the_division_keeps_its_points_as_lines() {
    let body = torus_less(0.1, 0.85, -2.0);
    let (_, plain) = laid_with(&body, 1e9, |_| {});
    let mut positions = Vec::new();
    let mut vids = std::collections::HashMap::new();
    for (vk, p) in body.vertex_points() {
        #[allow(clippy::cast_possible_truncation)]
        vids.insert(vk, positions.len() as u32);
        positions.push(p);
    }
    let mut bounds = crate::nurbs_cert::FaceBounds::new();
    let routes = crate::tessellate::Routes::witness(&body);
    let (mut chains, _) = crate::chords::chains(
        &body,
        1e9,
        &HashSet::new(),
        &routes,
        &vids,
        &positions,
        &mut bounds,
    )
    .unwrap();
    let domains: Vec<(topo::FaceKey, topo::pcurves::FaceLift<f64>)> = body
        .faces()
        .filter(|&(fk, _)| matches!(routes.lane(fk), Ok(Some(crate::tessellate::Lane::Trimmed))))
        .filter_map(|(fk, _)| {
            Some((
                fk,
                crate::trimmed::face_domain(&body, fk, routes.band()).ok()?,
            ))
        })
        .collect();
    let lifts: super::Lifts<'_> = domains.iter().map(|(fk, l)| (*fk, l)).collect();
    let run = super::Run {
        body: &body,
        routes: &routes,
        lifts: &lifts,
        delta: 1e9,
        raised: &HashSet::new(),
    };
    let members = super::members(&run).unwrap();
    let upper = members
        .rims
        .iter()
        .find(|r| {
            let p = chains[&r.edge].points()[0];
            p.y > 0.0
        })
        .unwrap()
        .edge;
    let (t0, t1) = {
        let ts = chains[&upper].ts();
        (ts[0], ts[ts.len() - 1])
    };
    #[allow(clippy::cast_precision_loss)]
    let own: Vec<f64> = (1..40)
        .map(|i| t0 + (t1 - t0) * (f64::from(i) / 40.0))
        .collect();
    let held = chains[&upper].at(own.iter().copied());
    chains.insert(upper, held);
    let floors: std::collections::HashMap<topo::EdgeKey, usize> = [(upper, 40)].into();
    let division = super::divide(
        &run,
        &members,
        &mut chains,
        &floors,
        &super::Declined::new(),
        &[],
    )
    .unwrap();
    for &t in &own {
        assert!(
            chains[&upper]
                .ts()
                .iter()
                .any(|x| x.to_bits() == t.to_bits()),
            "the rim keeps its own point at {t}"
        );
    }
    let faces: Vec<topo::FaceKey> = body
        .faces()
        .map(|(fk, _)| fk)
        .filter(|&fk| division.face(fk).is_some())
        .collect();
    let d = division.face(faces[0]).unwrap();
    let owned = d
        .lines
        .iter()
        .filter(|l| l.point.is_none() && l.owners == [upper])
        .count();
    assert!(owned >= 39, "each of its points a line it owns: {owned}");
    assert_eq!(
        division.face(faces[1]).unwrap().lines,
        d.lines,
        "both halves read them"
    );
    let lower = members.rims.iter().find(|r| r.edge != upper).unwrap().edge;
    let before = plain.face(faces[0]).unwrap().carried[&lower].len();
    assert!(
        d.carried[&lower].len() >= before + 30,
        "the lower rim takes chord points at the floor's lines: {} against {before}",
        d.carried[&lower].len()
    );
}

/// **The lattice faces are the lane's own**: a walked cylinder and a cone
/// walked to its apex lay none (`trimmed::lattice_row` answers `None`);
/// a sphere face and a torus face lay one.
#[test]
fn a_face_is_in_a_run_where_its_lane_lays_a_lattice() {
    let tol = Tol::witness();
    let turned = |pts: Vec<(f64, f64, f64)>| {
        sweep::test_support::finished(
            "the turned body",
            sweep::test_support::revolved_about_y(
                pts.into_iter()
                    .map(|(x, y, b)| (Point2::new(x, y), b))
                    .collect(),
                sweep::Revolution::Full,
                tol,
            ),
            tol,
        )
    };
    let routes_of = |b: &topo::Body<f64>| crate::tessellate::Routes::witness(b);
    let kinds = |body: &topo::AtRestBody<f64>| -> Vec<(&'static str, bool)> {
        let routes = routes_of(body);
        body.faces()
            .filter(|&(fk, _)| {
                matches!(routes.lane(fk), Ok(Some(crate::tessellate::Lane::Trimmed)))
            })
            .filter_map(|(fk, _)| {
                let lift = crate::trimmed::face_domain(body, fk, routes.band()).ok()?;
                let surface = body.face_surface(fk).ok()?;
                let kind = match surface {
                    geom::Surface::Cylinder { .. } => "cylinder",
                    geom::Surface::Cone { .. } => "cone",
                    geom::Surface::Sphere { .. } => "sphere",
                    geom::Surface::Torus { .. } => "torus",
                    _ => return None,
                };
                Some((
                    kind,
                    crate::trimmed::lattice_row(body, fk, surface, &lift, routes.band()).is_some(),
                ))
            })
            .collect()
    };
    let can = turned(vec![
        (0.0, 0.0, 0.0),
        (1.0, 0.0, 0.0),
        (1.0, 1.0, 0.0),
        (0.0, 1.0, 0.0),
    ]);
    assert_eq!(
        kinds(&can),
        [("cylinder", false)],
        "the walk takes a can's wall"
    );
    let cone = turned(vec![(0.0, 0.0, 0.0), (1.0, 0.0, 0.0), (0.0, 1.0, 0.0)]);
    assert_eq!(kinds(&cone), [("cone", false)], "and a cone's to its apex");
    assert_eq!(kinds(&ball_less_above(0.3)), [("sphere", true)]);
    let torus = torus_less(0.1, 0.85, -2.0);
    assert!(kinds(&torus).iter().all(|&(k, lays)| k == "torus" && lays));
}

/// `body` less the cube of side 0.004 centred at `c`.
fn pocketed(body: &topo::AtRestBody<f64>, c: geom_core::Point3<f64>) -> topo::AtRestBody<f64> {
    let tol = Tol::witness();
    let h = 0.002;
    let x = sweep::test_support::finished(
        "the pocket",
        sweep::test_support::brick::<f64>(
            (c.x - h, c.x + h),
            (c.y - h, c.y + h),
            (c.z - h, c.z + h),
            tol,
        ),
        tol,
    );
    topo::boolean_op_with(
        topo::BooleanOp::Subtract,
        body,
        &x,
        topo::SweepStrategy::Realized,
        tol,
    )
    .unwrap_or_else(|e| panic!("the pocket at {c:?} subtracts: {e:?}"))
    .body()
    .expect("a body")
    .body
    .clone()
}

/// The middle of the first chord, at δ 1e9, of `body`'s rim on the circle
/// of radius `rho` about `y` at height `y`, and that circle's point
/// beyond it.
fn first_chord(
    body: &topo::AtRestBody<f64>,
    y: f64,
    rho: f64,
) -> (geom_core::Point3<f64>, geom_core::Point3<f64>) {
    let mesh = crate::tessellate(body, 1e9, Tol::witness()).unwrap();
    let rim: Vec<geom_core::Point3<f64>> = mesh
        .boundaries
        .iter()
        .map(|b| {
            b.points
                .iter()
                .map(|&i| mesh.positions[i as usize])
                .collect::<Vec<_>>()
        })
        .find(|pts| {
            pts.len() > 2
                && pts
                    .iter()
                    .all(|p| (p.y - y).abs() < 1e-9 && (p.x.hypot(p.z) - rho).abs() < 1e-6)
        })
        .expect("the rim's polyline");
    let m = rim[0] + (rim[1] - rim[0]) * 0.5;
    let out = geom_core::Vec3::new(m.x, 0.0, m.z);
    (
        m,
        geom_core::Point3::new(0.0, y, 0.0) + out * (rho / out.norm()),
    )
}

/// The lines of a run's face that its rim `edge` owns past its ends:
/// the points the lens cut added to it.
fn cut_lines(d: &super::FaceDivision, edge: topo::EdgeKey, ends: &[f64]) -> Vec<usize> {
    (0..d.lines.len())
        .filter(|&l| {
            let line = &d.lines[l];
            line.point.is_none()
                && line.owners == [edge]
                && ends
                    .iter()
                    .all(|&e| super::round_turn(line.theta, e) > d.merge)
        })
        .collect()
}

/// **A point the lens cut adds to a rim is a line, as the rim's ends
/// are**, on two bodies. The cone of base 0.5 and height 1.5 about `y`,
/// less a pocket 0.005 up the slant from the middle of its rim's first
/// chord: the pocket stands in that chord's lens, the cut adds the
/// rim a point at its foot, and that point is a line of the cone face's
/// run, a column of its lattice. The puck rounded by a quarter-torus, less
/// a pocket in the lens of its top cap's rim chord beside the torus: the
/// point the cut adds to that rim is a line of the torus face's run, and
/// its other rim, which the cut does not touch, takes a chord point
/// there. Both mesh closed.
#[test]
fn a_point_the_lens_cut_adds_to_a_rim_is_a_line_of_its_run() {
    let tol = Tol::witness();
    let turned = |pts: Vec<(f64, f64, f64)>| {
        sweep::test_support::finished(
            "the turned body",
            sweep::test_support::revolved_about_y(
                pts.into_iter()
                    .map(|(x, y, b)| (Point2::new(x, y), b))
                    .collect(),
                sweep::Revolution::Full,
                tol,
            ),
            tol,
        )
    };
    // The cone, about an axis oblique to the pocket's faces so that they
    // cut it in ellipses.
    let k = 1.0 / 3f64.sqrt();
    let axis = geom_core::Vec3::new(k, k, k);
    let across = geom_core::Vec3::new(
        std::f64::consts::FRAC_1_SQRT_2,
        -std::f64::consts::FRAC_1_SQRT_2,
        0.0,
    );
    let frame =
        geom_core::RigidMotion::squared(geom_core::Point3::origin(), across.cross(axis), across);
    let lp = profile::ProfileLoop::polygon(
        [(0.0, 0.0), (0.5, 0.0), (0.0, 1.5)].map(|(x, y)| Point2::new(x, y)),
    );
    let vp = profile::Profile::new(profile::SketchPlane::from_frame(frame), vec![lp])
        .validate(tol)
        .unwrap();
    let about = sweep::RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: geom_core::Vec2::new(0.0, 1.0),
    };
    let cone = sweep::revolve(&vp, about, sweep::Revolution::Full, tol)
        .unwrap()
        .body;
    let cone = sweep::test_support::finished("the cone", cone, tol);
    let mesh = crate::tessellate(&cone, 1e9, tol).unwrap();
    let height = |p: geom_core::Point3<f64>| (p - geom_core::Point3::origin()).dot(axis);
    let rim: Vec<geom_core::Point3<f64>> = mesh
        .boundaries
        .iter()
        .map(|b| {
            b.points
                .iter()
                .map(|&i| mesh.positions[i as usize])
                .collect::<Vec<_>>()
        })
        .find(|pts| pts.len() > 2 && pts.iter().all(|p| height(*p).abs() < 1e-9))
        .expect("the cone's rim");
    let m = rim[0] + (rim[1] - rim[0]) * 0.5;
    let out = m - (geom_core::Point3::origin() + axis * height(m));
    let on_rim = geom_core::Point3::origin() + axis * height(m) + out * (0.5 / out.norm());
    let apex = geom_core::Point3::origin() + axis * 1.5;
    let slant = (0.5f64 * 0.5 + 1.5 * 1.5).sqrt();
    let body = pocketed(&cone, on_rim + (apex - on_rim) * (0.005 / slant));
    let (_, division) = laid(&body, 1e9);
    let (fk, d) = body
        .faces()
        .find_map(|(fk, _)| division.face(fk).map(|d| (fk, d)))
        .expect("the pocketed cone face lays a lattice");
    let (&rim, _) = d.carried.iter().next().expect("its rim");
    // Its rim is a full circle, its one vertex at the run's first line.
    let cut = cut_lines(d, rim, &[d.lines[0].theta]);
    assert!(
        !cut.is_empty(),
        "the cut added the rim a point, a line of the run"
    );
    let columns = d.columns((-10.0, 10.0), fk);
    for &l in &cut {
        assert!(
            columns.iter().any(|c| c.line == l),
            "a column of the cone's lattice"
        );
    }
    crate::tessellate(&body, 1e9, tol).unwrap();
    // The puck.
    let round = std::f64::consts::FRAC_PI_8.tan();
    let puck = turned(vec![
        (0.0, 0.0, 0.0),
        (0.9, 0.0, round),
        (1.0, 0.1, 0.0),
        (1.0, 0.3, round),
        (0.9, 0.4, 0.0),
        (0.0, 0.4, 0.0),
    ]);
    let (m, on_rim) = first_chord(&puck, 0.4, 0.9);
    let body = pocketed(&puck, m + (on_rim - m) * 0.3);
    let (ts, division) = laid(&body, 1e9);
    let top = body
        .faces()
        .filter_map(|(fk, _)| division.face(fk))
        .find(|d| d.carried.len() == 2)
        .expect("the top torus face, with its two rims");
    let height = |edge: topo::EdgeKey| {
        crate::boundary::edge_curve(&body, edge)
            .unwrap()
            .carrier()
            .eval(ts[&edge][0])
            .y
    };
    let cap_rim = *top
        .carried
        .keys()
        .find(|&&e| (height(e) - 0.4).abs() < 1e-9)
        .unwrap();
    let (_, carried) = top.carried.iter().find(|(e, _)| **e != cap_rim).unwrap();
    // The rims' ends: each a full circle, its one vertex where the profile
    // turned from, both at the run's first line.
    let ends = [top.lines[0].theta];
    let cut = cut_lines(top, cap_rim, &ends);
    assert!(
        !cut.is_empty(),
        "the cut added the cap's rim a point, a line of the run"
    );
    for l in &cut {
        assert!(
            carried.contains(l),
            "the torus face's other rim takes a chord point there"
        );
    }
    crate::tessellate(&body, 1e9, tol).unwrap();
}

/// **Each way the clearance's means keeps a line, counted** (the
/// `trimmed::Verdict` of every node it left out on a division point's
/// line, against each edge whose side met the node's box, read on each
/// first attempt). Over the fork's control runs (one-rim, two-rim and
/// quarter-tube cells, each at δ 1e9, 1, 0.3, 0.2 and 0.1), but the three
/// whose booleans take seconds (tube 0.1 at 0.95, the quarter-tube cells
/// of tube 0.05 at 0.9062 and 0.9238, which read two no-fold records
/// between them and nothing else): an edge crossing the line 28 times, an
/// edge meeting no rim that carries it 10, no fold of the side's point
/// and the line 38, the bound forbidding never, and no decline. On the five cells that
/// fold under the division alone each declines its two points, and keeps
/// no line by a crossing, a missed rim or the bound (the other half's
/// records there hold no fold).
#[test]
fn the_means_keeps_its_line_in_each_way_it_names_and_counts_them() {
    use std::f64::consts::FRAC_PI_4;
    if thin_tubes_unbuilt(
        "nor some of the controls, and this row asserts NOTHING about the counts here",
    ) {
        return;
    }
    let controls: Vec<(bool, f64, f64, f64, usize)> = vec![
        (false, 0.1, 0.54, -2.0, 0),
        (false, 0.1, 0.55, -2.0, 0),
        (false, 0.1, 0.56, -2.0, 0),
        (false, 0.1, 0.58, -2.0, 0),
        (false, 0.1, 0.8, -2.0, 0),
        (false, 0.1, 0.85, -2.0, 0),
        (false, 0.05, 0.58, -2.0, 0),
        (false, 0.05, 0.85, -2.0, 0),
        (false, 0.02, 0.95, -2.0, 0),
        (false, 0.1, 0.8, 0.0, 1),
        (false, 0.1, 0.85, 0.0, 1),
        (false, 0.05, 0.8, 0.0, 1),
        (false, 0.05, 0.85, 0.0, 1),
        (true, 0.05, 0.8798, 0.015, 2),
        (true, 0.02, 0.9238, 0.006, 2),
        (true, 0.02, 0.8798, 0.006, 2),
        (true, 0.02, 0.9062, 0.006, 2),
    ];
    let mut by_group = [[0usize; 5]; 3];
    let _ = take_kept();
    for (quarters, r, c, ylo, group) in controls {
        let body = if quarters {
            quarter_torus_less(r, c, ylo)
        } else {
            torus_less(r, c, ylo)
        };
        for delta in [1e9, 1.0, 0.3, 0.2, 0.1] {
            crate::tessellate(&body, delta, Tol::witness())
                .unwrap_or_else(|e| panic!("r {r} c {c} δ {delta}: {e:?}"));
        }
        for (k, n) in take_kept().into_iter().enumerate() {
            by_group[group][k] += n;
        }
    }
    // [crosses, meets no carrier, no fold, the bound forbids, declines]
    assert_eq!(by_group[0], [10, 0, 26, 0, 0], "the one-rim cells");
    assert_eq!(by_group[1], [18, 8, 10, 0, 0], "the two-rim cells");
    assert_eq!(by_group[2], [0, 2, 2, 0, 0], "the quarter-tube cells");
    for (r, frac) in [
        (0.001, 0.0127),
        (0.001, 0.03),
        (0.001, 0.063),
        (0.01, 0.04),
        (0.01, 0.076),
    ] {
        let body = torus_less(r, (FRAC_PI_4 - frac * FRAC_PI_4).cos(), -2.0);
        crate::tessellate(&body, 1e9, Tol::witness()).unwrap();
        let counts = take_kept();
        assert_eq!(
            [counts[0], counts[1], counts[3]],
            [0, 0, 0],
            "tube {r}, {frac} of a step: no line kept by a crossing, a missed rim or the bound: {counts:?}"
        );
        assert!(
            counts[4] >= 2,
            "tube {r}, {frac} of a step: its two points declined: {counts:?}"
        );
    }
}

/// **No two chord points of a rim stand within the merge of each other**:
/// every line is one, so a rim that owns a member of a line keeps its own
/// point and takes none at the line. On the cells of the order row and
/// the worked case, at a coarse and a fine δ, every rim's consecutive
/// chord parameters (its angle at unit rate) stand more than the merge
/// apart; and on a constructed case where a rim's own end is a member of a
/// line inside its arc.
#[test]
fn a_rims_chord_points_stand_more_than_the_merge_apart() {
    use std::f64::consts::FRAC_PI_4;
    let mut bodies = vec![
        torus_less(0.1, 0.85, -2.0),
        torus_less(0.05, 0.8, 0.0),
        quarter_torus_less(0.05, 0.8798, 0.015),
        torus_less(0.1, 0.7071067811865493, -2.0),
    ];
    if !thin_tubes_unbuilt("the worked case's chord points are not read") {
        bodies.push(torus_less(
            0.001,
            (FRAC_PI_4 - 0.0127 * FRAC_PI_4).cos(),
            -2.0,
        ));
    }
    // And the one-rim cell with one rim's end moved a quarter of the merge
    // below the other rim's end at the same angle: the two are one line, at
    // the moved end, inside the other rim's arc, which owns the line's other
    // member and so takes no point there.
    let moved = |m: &mut super::Members<'_>| {
        let rim = &mut m.rims[0];
        let upper = usize::from(rim.at[1] > rim.at[0]);
        rim.at[upper] -= 0.25 * super::LINE_MERGE * std::f64::consts::TAU / 8.0;
    };
    let cases: Vec<(usize, &topo::AtRestBody<f64>, bool)> = bodies
        .iter()
        .enumerate()
        .map(|(i, b)| (i, b, false))
        .chain(std::iter::once((0, &bodies[0], true)))
        .collect();
    for (i, body, move_one) in cases {
        for delta in [1e9, 0.1] {
            let (ts, division) = if move_one {
                laid_with(body, delta, moved)
            } else {
                laid_with(body, delta, |_| {})
            };
            let mut read = 0;
            for (fk, _) in body.faces() {
                let Some(d) = division.face(fk) else { continue };
                for edge in d.carried.keys() {
                    let t: Vec<f64> = ts[edge].iter().map(|&b| f64::from_bits(b)).collect();
                    for w in t.windows(2) {
                        assert!(
                            (w[1] - w[0]).abs() > d.merge,
                            "body {i} δ {delta}: rim {edge:?} has chord points {} apart, within the merge {}",
                            (w[1] - w[0]).abs(),
                            d.merge
                        );
                    }
                    read += 1;
                }
            }
            assert!(read > 0, "body {i}: rims read");
        }
    }
}

/// **A column within the merge of the window's end is that end**
/// ([`super::FaceDivision::columns`]): a line half the merge inside the
/// window's end is not laid, and one twice the merge inside is.
#[test]
fn a_line_within_the_merge_of_the_windows_end_is_not_laid() {
    let (_, f) = keys();
    let merge = 1e-6;
    let line = |theta: f64| super::Line {
        theta,
        source: None,
        point: None,
        owners: Vec::new(),
        declinable: false,
    };
    let d = super::FaceDivision {
        run: f[0],
        map: super::Map {
            sign: 1.0,
            offset: 0.0,
        },
        step: 0.5,
        merge,
        lines: vec![line(1.0 + 0.5 * merge), line(1.5), line(2.0 - 2.0 * merge)],
        carried: std::collections::BTreeMap::new(),
    };
    let us: Vec<f64> = d.columns((1.0, 2.0), f[0]).iter().map(|c| c.u).collect();
    assert_eq!(us, [1.5, 2.0 - 2.0 * merge]);
}

/// **A face beside a rim that chords its boundary to a lattice and lays
/// none asks the rim's count too**: a cone frustum walked between its
/// rims, rounded at its top by a quarter-torus whose face lays a lattice.
/// At δ 10⁻⁴ the cone's lattice asks more pieces a turn than the torus's
/// lattice or either rim's carrier, and the torus's run is divided at the
/// cone's count.
#[test]
fn a_walked_face_beside_a_rim_asks_the_rims_count() {
    let tol = Tol::witness();
    let round = std::f64::consts::FRAC_PI_8.tan();
    let body = sweep::test_support::finished(
        "the rounded frustum",
        sweep::test_support::revolved_about_y(
            vec![
                (Point2::new(0.0, 0.0), 0.0),
                (Point2::new(10.0, 0.0), 0.0),
                (Point2::new(1.0, 50.0), round),
                (Point2::new(0.8, 50.2), 0.0),
                (Point2::new(0.0, 50.2), 0.0),
            ],
            sweep::Revolution::Full,
            tol,
        ),
        tol,
    );
    let delta = 1e-4;
    let (_, division) = laid_with(&body, delta, |_| {});
    let (torus, d) = body
        .faces()
        .find_map(|(fk, _)| division.face(fk).map(|d| (fk, d)))
        .expect("the torus face is a run");
    let ask = |fk: topo::FaceKey| {
        let surface = body.face_surface(fk).unwrap();
        let row = crate::chart_table::AnalyticRow::of(&body, fk, surface).unwrap();
        let (hu, _) = crate::trimmed::arm_steps(&row, delta);
        row.axis_count(geom_brep::ChartAxis::U, std::f64::consts::TAU, hu)
            .unwrap()
    };
    let cone = body
        .faces()
        .map(|(fk, _)| fk)
        .find(|&fk| matches!(body.face_surface(fk), Ok(geom::Surface::Cone { .. })))
        .unwrap();
    let rims = [1.0f64, 0.8].map(|rho| {
        crate::sizing::turn_count(
            std::f64::consts::TAU,
            crate::sizing::sagitta_step(delta, rho),
        )
        .unwrap()
    });
    let (cone_ask, torus_ask) = (ask(cone), ask(torus));
    assert!(
        cone_ask > torus_ask.max(rims[0]).max(rims[1]),
        "the cone asks the most: {cone_ask} against {torus_ask} and {rims:?}"
    );
    #[allow(clippy::cast_precision_loss)]
    let want = std::f64::consts::TAU / cone_ask as f64;
    assert_eq!(d.step, want, "the torus's run at the cone's count");
}

/// **A division point is declinable only where every rim that takes it
/// keeps its pieces within the sizing's bound** (`Line::declinable`): at a
/// coarse δ the bound is the angular cap, 9/8 of a step. With the rim's
/// end 0.0127 of a step inside the point at 45° (the worked case) the
/// piece left is inside it, and the point can be declined; with the end
/// 0.2 of a step inside, the piece left, 1.2 steps, is past it, and the
/// point cannot.
#[test]
fn a_division_point_is_declinable_only_within_the_sizings_bound() {
    use std::f64::consts::FRAC_PI_4;
    if thin_tubes_unbuilt("this row asserts NOTHING about the decline's bound here") {
        return;
    }
    let at_45 = |frac: f64| {
        let body = torus_less(0.001, (FRAC_PI_4 - frac * FRAC_PI_4).cos(), -2.0);
        let (_, division) = laid_with(&body, 1e9, |_| {});
        let d = body.faces().find_map(|(fk, _)| division.face(fk)).unwrap();
        assert_eq!(d.step, FRAC_PI_4, "eight a turn");
        d.lines
            .iter()
            .find(|l| l.point.is_some_and(|p| p.k == 1))
            .expect("the point at 45° is laid")
            .declinable
    };
    assert!(at_45(0.0127), "1.0127 steps left: within the cap");
    assert!(!at_45(0.2), "1.2 steps left: past it");
}

/// **A vertex met at two `u` with one line between them raises the run's
/// count** (`trimmed::repeat_columns`' shape, composed in the division):
/// the sphere wedge of 1 rad below `y = 0.5` meets the pole at both ends
/// of its window, which its latitude rim spans, where eight a turn leaves
/// the one point at 45° between them; the run's count is raised, and no such span of its face
/// holds one line alone.
#[test]
fn a_span_between_a_vertexs_two_copies_never_holds_one_line_alone() {
    let tol = Tol::witness();
    let wedge = sweep::test_support::finished(
        "the wedge",
        sweep::test_support::revolved_about_y(
            vec![(Point2::new(0.0, -1.0), 1.0), (Point2::new(0.0, 1.0), 0.0)],
            sweep::Revolution::Partial(1.0),
            tol,
        ),
        tol,
    );
    let brick = sweep::test_support::finished(
        "the brick",
        sweep::test_support::brick::<f64>((-2.0, 2.0), (-2.0, 0.5), (-2.0, 2.0), tol),
        tol,
    );
    let body = topo::boolean_op_with(
        topo::BooleanOp::Intersect,
        &wedge,
        &brick,
        topo::SweepStrategy::Realized,
        tol,
    )
    .unwrap()
    .body()
    .unwrap()
    .body
    .clone();
    let (_, division) = laid_with(&body, 0.2, |_| {});
    let routes = crate::tessellate::Routes::witness(&body);
    let mut read = 0;
    for (fk, _) in body.faces() {
        let Some(d) = division.face(fk) else { continue };
        assert!(
            d.step < std::f64::consts::TAU / 8.0,
            "the run's count is raised past eight: {}",
            std::f64::consts::TAU / d.step
        );
        let lift = crate::trimmed::face_domain(&body, fk, routes.band()).unwrap();
        let mut corners: std::collections::BTreeMap<topo::VertexKey, Vec<f64>> =
            std::collections::BTreeMap::new();
        for l in crate::trimmed::every_loop(&lift) {
            for (i, row) in l.rows().iter().enumerate() {
                let he = body.get_half_edge(row.half_edge).unwrap();
                let (a, b) = body.edge_vertices(he.edge).unwrap();
                let forward = body.get_edge(he.edge).unwrap().he_plus == row.half_edge;
                let (first, last) = if forward { (a, b) } else { (b, a) };
                let (entry, exit) = crate::trimmed::row_ends(l, i);
                corners.entry(first).or_default().push(entry.x);
                corners.entry(last).or_default().push(exit.x);
            }
        }
        for us in corners.values() {
            for &a in us {
                for &b in us {
                    if a < b {
                        let lines = d.columns((a, b), fk).len();
                        assert_ne!(
                            lines, 1,
                            "{fk:?}: one line alone between copies at {a} and {b}"
                        );
                        read += 1;
                    }
                }
            }
        }
    }
    assert!(read > 0, "a vertex met at two u");
}

/// Chord parameters and the division of `body` at `delta`, the faces in
/// `raised` read again finer (`crate::tessellate`'s re-read).
fn laid_raised(
    body: &topo::Body<f64>,
    delta: f64,
    raised: &HashSet<topo::FaceKey>,
) -> (
    std::collections::BTreeMap<topo::EdgeKey, Vec<f64>>,
    super::Division,
) {
    let mut positions = Vec::new();
    let mut vids = std::collections::HashMap::new();
    for (vk, p) in body.vertex_points() {
        #[allow(clippy::cast_possible_truncation)]
        vids.insert(vk, positions.len() as u32);
        positions.push(p);
    }
    let mut bounds = crate::nurbs_cert::FaceBounds::new();
    let routes = crate::tessellate::Routes::witness(body);
    let (pass, division) = crate::chords::tests::witness_chords_raised(
        body,
        delta,
        raised,
        &routes,
        &vids,
        &mut positions,
        &mut bounds,
    )
    .unwrap();
    (pass.params.into_iter().collect(), division)
}

/// **A raised face's run is divided one step finer, every face and rim
/// of it together** (`crates/mesh/README.md` `[mesh.sizing]`, the
/// re-read). On the one-rim and the two-rim cells at δ 0.1, each face
/// of the run raised in turn: every face of the run reads one division,
/// its count one more than the unraised reading's; and every rim of the
/// run, the raised face's and the others', takes a chord point at
/// exactly the lines it carries and nowhere else, so no rim holds a
/// chord its run's other faces do not read as a line.
///
/// *Breaks if* the re-read gives a rim of a run its edge's own chord
/// more (the rim then holds a point at no line), if the division reads
/// no raised face (the count stays), or if it raises only the raised
/// face's reading (the run's faces then read two divisions).
#[test]
fn a_raised_faces_run_is_divided_one_step_finer_on_every_face_and_rim() {
    let turn = super::turn();
    for body in [torus_less(0.1, 0.85, -2.0), torus_less(0.05, 0.8, 0.0)] {
        let delta = 0.1;
        let (_, plain) = laid_raised(&body, delta, &HashSet::new());
        let members: Vec<topo::FaceKey> = {
            let mut m: Vec<_> = plain.faces.keys().copied().collect();
            m.sort();
            m
        };
        assert!(!members.is_empty(), "the cell lays a run");
        for &f in &members {
            let (ts, raised) = laid_raised(&body, delta, &HashSet::from([f]));
            let was = &plain.faces[&f];
            let now = &raised.faces[&f];
            let count = |step: f64| (turn / step).round();
            assert_eq!(
                count(now.step),
                count(was.step) + 1.0,
                "raised {f:?}: one step finer"
            );
            for g in members.iter().filter(|g| plain.faces[g].run == was.run) {
                let d = &raised.faces[g];
                assert_eq!(d.step.to_bits(), now.step.to_bits(), "{g:?}: one count");
                let thetas = |d: &super::FaceDivision| -> Vec<u64> {
                    d.lines.iter().map(|l| l.theta.to_bits()).collect()
                };
                assert_eq!(thetas(d), thetas(now), "{g:?}: the run's one set of lines");
                for (edge, carried) in &d.carried {
                    assert_eq!(
                        ts[edge].len(),
                        carried.len() + 2,
                        "raised {f:?}: rim {edge:?} of {g:?} takes a chord point at \
                         each line it carries and at none else"
                    );
                }
            }
        }
    }
}
