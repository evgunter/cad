//! Rows of the one division of the turn (`crate::division`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Tol};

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

/// What a mesh says of itself in one line.
pub(crate) fn outcome(body: &topo::AtRestBody<f64>, delta: f64) -> String {
    match crate::tessellate(body, delta, Tol::witness()) {
        Ok(m) => {
            let tris: usize = m.patches.iter().map(|p| p.triangles.len()).sum();
            format!(
                "meshes {tris} check_mesh {:?}",
                crate::validate::check_mesh(&m)
            )
        }
        Err(e) => format!("{e:?}"),
    }
}

/// Scratch: `CELLS="r,c,ylo;..." DELTAS="1e9,..."`.
#[test]
#[ignore = "scratch: run by hand"]
fn scratch_cells() {
    let cells: Vec<(f64, f64, f64)> = std::env::var("CELLS")
        .unwrap()
        .split(';')
        .map(|p| {
            let v: Vec<f64> = p.split(',').map(|x| x.parse().unwrap()).collect();
            (v[0], v[1], v[2])
        })
        .collect();
    let deltas: Vec<f64> = std::env::var("DELTAS")
        .map(|d| d.split(',').map(|x| x.parse().unwrap()).collect())
        .unwrap_or_else(|_| vec![1e9]);
    for (r, c, ylo) in cells {
        let body = torus_less(r, c, ylo);
        for &d in &deltas {
            println!("CELL r {r} c {c} ylo {ylo} δ {d:e}: {}", outcome(&body, d));
        }
    }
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
    let step = super::TAU / 8.0;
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
    let step = super::TAU / 8.0;
    assert!(
        resolution > 1e3 * super::LINE_MERGE * step,
        "the row reads the resolution, not the fraction: {resolution:e}"
    );
    assert_eq!(
        resolution,
        super::LINE_RESOLUTION * crate::cert::rounding_allowance(1e6) / 1e-3,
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
            fixed(super::TAU - tiny, e[0], f[0]),
            fixed(tiny, e[1], f[1]),
            fixed(2.0, e[2], f[2]),
        ],
        f[0],
        &super::Declined::new(),
    );
    assert_eq!(
        read(&lines).0,
        [2.0, super::TAU - tiny],
        "two lines, one at 2π − 10⁻⁹"
    );
    let both = lines
        .lines
        .iter()
        .find(|l| l.theta == super::TAU - tiny)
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
    let step = super::TAU / 8.0;
    let pts: Vec<super::Fixed> = [
        0.3,
        0.3 + 0.5 * super::LINE_MERGE * step,
        2.0,
        step,
        6.0,
        6.2830,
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
    let (chains, floors) =
        crate::chords::chains(body, delta, &routes, &vids, &positions, &mut bounds).unwrap();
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
    let bodies = [
        torus_less(0.1, 0.85, -2.0),
        torus_less(0.05, 0.8, 0.0),
        torus_less(0.001, (FRAC_PI_4 - 0.0127 * FRAC_PI_4).cos(), -2.0),
    ];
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
            .axis_count(geom_brep::ChartAxis::U, super::TAU, hu)
            .unwrap();
        let rim = crate::sizing::turn_count(
            super::TAU,
            crate::sizing::sagitta_step(delta, (1.0f64 - 0.09).sqrt()),
        )
        .unwrap();
        #[allow(clippy::cast_precision_loss)]
        let want = super::TAU / lattice.max(rim) as f64;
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
    let (mut chains, _) =
        crate::chords::chains(&body, 1e9, &routes, &vids, &positions, &mut bounds).unwrap();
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
