//! **A profile swept along a planar chain of legs is one body of extrude
//! and revolve walls** (`sweep::path_sweep`): one Euler construction from
//! ring to ring, its plane walls one face across the joints, its other
//! joints rows of both their walls, its volume Pappus's, slab by slab.
//!
//! The section lies in the profile's `xy` plane and the path starts along
//! its `+z`. A turn about the section line `x = c` parallel to `y` by a
//! quarter turn bends the path toward `+x` when `c > 0`, the axis then
//! the right-hand `+y` turned through `+π/2`; a section point at `x`
//! sits `c − x` from the axis.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI};

use geom_brep::{CurveSelector, EdgeDescription, PcurveCache, RowContact, Structural, SurfacePair};
use geom_core::{Band, Decide, Interval, Point2, Real, Sym, SymBudget, Tol, Vec2};
use profile::test_support::bulge_loop;
use profile::{Profile, ProfileLoop, RawLoop, SketchPlane, ValidatedProfile};
use sweep::{PathLeg, PathSlab, PathSweepError, PathSwept, RevolveAxis, RevolveError, path_sweep};
use topo::Body;
use topo::readback::{EulerCounts, euler_counts};

fn tol() -> Tol {
    Tol::witness()
}

fn p<T: Real>(x: f64, y: f64) -> Point2<T> {
    Point2::new(T::from_f64(x), T::from_f64(y))
}

fn validated<T: Decide>(loops: Vec<ProfileLoop<T>>) -> ValidatedProfile<T> {
    Profile::new(SketchPlane::<T>::xy(), loops)
        .validate(tol())
        .unwrap()
}

/// The axis `x = c`, along `+y`.
fn axis_at<T: Real>(c: f64) -> RevolveAxis<T> {
    RevolveAxis {
        origin: p(c, 0.0),
        dir: Vec2::new(T::zero(), T::one()),
    }
}

fn line<T: Real>(length: f64) -> PathLeg<T> {
    PathLeg::Line {
        length: T::from_f64(length),
    }
}

fn turn<T: Real>(c: f64, angle: f64) -> PathLeg<T> {
    PathLeg::Turn {
        axis: axis_at(c),
        angle: T::from_f64(angle),
    }
}

/// The square `[x0, x0 + 1] × [−½, ½]`.
fn square<T: Real>(x0: f64) -> ProfileLoop<T> {
    ProfileLoop::polygon([p(x0, -0.5), p(x0 + 1.0, -0.5), p(x0 + 1.0, 0.5), p(x0, 0.5)])
}

/// The D: the unit square about the origin with a half disc of radius
/// ½ on its `−x` side, its top edge running tangent into the arc.
/// Segments: 0 bottom, 1 right, 2 top (each a line, the bottom and top
/// perpendicular to `y`), 3 the arc.
fn d_section<T: Decide>() -> ProfileLoop<T> {
    bulge_loop(vec![
        (p(-0.5, -0.5), T::zero()),
        (p(0.5, -0.5), T::zero()),
        (p(0.5, 0.5), T::zero()),
        (p(-0.5, 0.5), T::one()),
    ])
}

/// The D's area and first moment `∫x dA`.
fn d_moments() -> (f64, f64) {
    let half_disc = PI / 8.0;
    let centroid = -0.5 - 2.0 / (3.0 * PI);
    (1.0 + half_disc, half_disc * centroid)
}

fn counts(body: &Body<f64>) -> (i64, i64, i64) {
    let EulerCounts { v, e, f, .. } = euler_counts(body);
    (v, e, f)
}

fn description<T: Decide>(body: &Body<T>, edge: topo::EdgeKey) -> EdgeDescription<T> {
    let curve = body.get_edge(edge).unwrap().curve;
    body.get_curve_geom(curve)
        .unwrap()
        .certified()
        .unwrap()
        .description()
        .clone()
}

/// The contact class of the shared row `edge` is stated as, read by the
/// edge certificate's own reading over each wall's certified image at
/// the certificate's own lever.
fn contact<T: geom_core::Certifies>(body: &Body<T>, edge: topo::EdgeKey) -> RowContact {
    let EdgeDescription::Intersection {
        selector: CurveSelector::Structural(Structural::SharedRow(shared)),
        ..
    } = description(body, edge)
    else {
        panic!("{edge:?} is no shared row")
    };
    let [f1, f2] = topo::edge_faces(body, edge);
    let keys = [f1, f2].map(|f| body.get_face(f).unwrap().surface);
    let pair = SurfacePair::new(keys[0], keys[1]);
    let spec = body
        .edge(edge)
        .and_then(topo::EdgeView::certified)
        .unwrap()
        .restated_spec();
    let (t0, t1) = (spec.param_start, spec.param_end);
    let band = Band::linear(tol()).unwrap();
    let [ka, kb] = pair.keys();
    let cache = |k| {
        PcurveCache::certify(
            shared.image_on(pair, k).unwrap().clone(),
            t0,
            t1,
            &spec.carrier,
            body.get_surface(k).unwrap(),
            band,
        )
        .unwrap_or_else(|e| panic!("{edge:?}'s image on {k:?} certifies: {e:?}"))
    };
    let (ca, cb) = (cache(ka), cache(kb));
    geom_brep::analytic_row_contact(
        [
            (ka, body.get_surface(ka).unwrap(), &ca),
            (kb, body.get_surface(kb).unwrap(), &cb),
        ],
        geom_brep::edge_extent_inf(&spec.carrier, t0, t1),
        band,
    )
    .unwrap_or_else(|e| panic!("{edge:?}'s contact reads: {e:?}"))
}

/// The body's volume against `expected`, closed form: the measured
/// value within its own quadrature pad and a rounding allowance.
fn assert_volume(label: &str, t: &PathSwept<f64>, expected: f64) {
    let m = topo::mass_properties(&t.body, tol(), topo::test_support::pinned_resolution(tol()))
        .unwrap_or_else(|e| panic!("{label}: the body does not measure: {e:?}"))
        .enclosure;
    let off = (m.volume - expected).abs();
    assert!(
        off <= m.volume_pad + 1e-9 * expected,
        "{label}: volume {} (pad {}) is not Pappus's {expected}: off by {off}",
        m.volume,
        m.volume_pad
    );
}

/// Every joint ring edge between two slabs is the shared row of its two
/// walls, touching along it (the path is G1, so every joint is), a
/// slab's far rims are its next slab's walls' near edges, and a run
/// whose far rim is absent is one face with the next slab's.
fn assert_joints<T: geom_core::Certifies>(label: &str, body: &Body<T>, slabs: &[PathSlab]) {
    for (s, pair) in slabs.windows(2).enumerate() {
        let (slab, next) = (&pair[0], &pair[1]);
        for (li, rims) in slab.far_rims.iter().enumerate() {
            for (j, rim) in rims.iter().enumerate() {
                let (here, there) = (&slab.walls[li][j], &next.walls[li][j]);
                match rim {
                    None => assert_eq!(
                        here.face, there.face,
                        "{label}: slab {s} loop {li} run {j} runs on, one face"
                    ),
                    Some(edge) => {
                        assert_ne!(
                            here.face, there.face,
                            "{label}: slab {s} loop {li} run {j} ends at a joint"
                        );
                        assert_eq!(
                            topo::edge_faces(body, *edge)
                                .into_iter()
                                .collect::<std::collections::BTreeSet<_>>(),
                            [here.face, there.face].into_iter().collect(),
                            "{label}: slab {s} loop {li} run {j}'s joint joins its two walls"
                        );
                        assert!(
                            matches!(
                                description(body, *edge),
                                EdgeDescription::Intersection {
                                    selector: CurveSelector::Structural(Structural::SharedRow(_)),
                                    ..
                                }
                            ),
                            "{label}: slab {s} loop {li} run {j}'s joint is a shared row, not {:?}",
                            description(body, *edge)
                        );
                        assert_eq!(
                            contact(body, *edge),
                            RowContact::Touching,
                            "{label}: slab {s} loop {li} run {j}'s joint is tangent"
                        );
                    }
                }
            }
        }
    }
    let last = slabs.last().unwrap();
    assert!(
        last.far_rims.iter().flatten().all(Option::is_some),
        "{label}: every wall of the last slab ends at the end cap"
    );
}

/// **An L — line, quarter turn, line — of the D is one body**, Pappus's
/// volume: the top and bottom of the D run in planes parallel to the
/// path's, so each is one face across all three legs; the right side and
/// the arc are a wall per leg, joined by shared rows (plane to cylinder,
/// cylinder to torus along its meridian).
#[test]
fn an_l_of_a_d_is_one_body_of_pappus_volume() {
    let t = path_sweep::<f64>(
        &validated(vec![d_section()]),
        &[line(2.0), turn(3.0, FRAC_PI_2), line(2.0)],
        tol(),
    )
    .unwrap_or_else(|e| panic!("the L builds: {e}"));
    assert_eq!(t.slabs.len(), 3, "three legs, three slabs");
    let runs = &t.slabs[0].walls[0];
    assert_eq!(runs.len(), 4, "the D has four runs");
    // Runs 0 (bottom) and 2 (top) run on; 1 (right) and 3 (arc) meet at
    // each joint.
    for slab in &t.slabs[..2] {
        let ends: Vec<bool> = slab.far_rims[0].iter().map(Option::is_some).collect();
        assert_eq!(ends, [false, true, false, true], "which runs meet a joint");
    }
    assert_joints("L", &*t.body, &t.slabs);
    // V: 4 per station; E: 4 per station ring less the 2·2 plane runs'
    // joints, plus 4 struts a slab; F: two caps, two planes, 2·3 walls.
    assert_eq!(counts(&t.body), (16, 16 - 4 + 12, 10));
    let (area, mx) = d_moments();
    let turned = FRAC_PI_2 * (3.0 * area - mx);
    assert_volume("L", &t, area * 4.0 + turned);
}

/// **An S of two quarter turns, one each way, of the square**: both
/// turns' walls of the top and bottom are plane annuli in one plane, one
/// face across the joint; the sides are cylinders about the two axes,
/// tangent across it. Pappus: `θ·A·(c − x̄) + θ·A·(c + x̄)`.
#[test]
fn an_s_of_two_turns_is_one_body_of_pappus_volume() {
    let t = path_sweep::<f64>(
        &validated(vec![square(-0.5)]),
        &[turn(3.0, FRAC_PI_2), turn(-3.0, -FRAC_PI_2)],
        tol(),
    )
    .unwrap_or_else(|e| panic!("the S builds: {e}"));
    assert_eq!(t.slabs.len(), 2, "two turns about two axes, two slabs");
    assert_joints("S", &*t.body, &t.slabs);
    assert_eq!(counts(&t.body), (12, 12 - 2 + 8, 8));
    assert_volume("S", &t, 2.0 * FRAC_PI_2 * 3.0);
}

/// **Consecutive line legs are one slab, and so are consecutive turns
/// about one axis**: no joint between them, each wall one face.
#[test]
fn collinear_legs_and_one_axis_turns_are_one_slab() {
    let t = path_sweep::<f64>(
        &validated(vec![square(-0.5)]),
        &[line(1.0), line(0.5), turn(3.0, 0.5), turn(3.0, 0.75)],
        tol(),
    )
    .unwrap_or_else(|e| panic!("the chain builds: {e}"));
    assert_eq!(t.slabs.len(), 2);
    assert_eq!(t.slabs[0].legs, [0, 1]);
    assert_eq!(t.slabs[1].legs, [2, 3]);
    assert_eq!(
        (t.slab_of(1), t.slab_of(3), t.slab_of(4)),
        (Some(0), Some(1), None)
    );
    assert_joints("collinear", &*t.body, &t.slabs);
    assert_volume("collinear", &t, 1.5 + 1.25 * 3.0);
}

/// **A corner pivots the section about the axis through the path**: with
/// the section wholly outside the bend it builds, the corner's walls
/// joining both lines' tangentially.
#[test]
fn a_corner_with_the_section_outside_the_bend_builds() {
    let t = path_sweep::<f64>(
        &validated(vec![square(-1.25)]),
        &[line(1.0), turn(0.0, FRAC_PI_2), line(1.0)],
        tol(),
    )
    .unwrap_or_else(|e| panic!("the corner builds: {e}"));
    assert_eq!(t.slabs.len(), 3);
    assert_joints("corner", &*t.body, &t.slabs);
    assert_volume("corner", &t, 2.0 + FRAC_PI_2 * 0.75);
}

/// **A corner refuses a section that reaches across its axis**, with the
/// revolve's own refusal labelled with the leg, and one wholly inside the
/// bend, which it would turn back over the path.
#[test]
fn a_corner_refuses_a_section_across_or_inside_its_axis() {
    let legs: [PathLeg<f64>; 3] = [line(1.0), turn(0.0, FRAC_PI_2), line(1.0)];
    match path_sweep(&validated(vec![square(-0.5)]), &legs, tol()) {
        Err(PathSweepError::Turn {
            leg: 1,
            source: RevolveError::VertexCrossesAxis { .. },
        }) => {}
        other => panic!("a centred section crosses the corner's axis: {other:?}"),
    }
    match path_sweep(&validated(vec![square(0.25)]), &legs, tol()) {
        Err(PathSweepError::TurnsBack { leg: 1 }) => {}
        other => panic!("a section inside the bend turns back: {other:?}"),
    }
}

/// **A body whose distant legs meet is refused at its finish**: three
/// quarters of a turn of radius 1 bring the path back across its own
/// first leg, and the last leg runs through it.
///
/// Pinned red at what main produces, a body that finishes: no tier reads
/// a solid crossing itself yet,
/// work/lathe/self-overlapping-spines-build-and-validate.md. The pin goes
/// red the day the finish refuses.
#[test]
fn a_chain_whose_legs_meet_refuses_at_its_finish() {
    test_utils::pinned_red::row(
        tol().eps(),
        &test_utils::pinned_red::EVERY_ROW,
        "a chain whose legs meet",
        &["legs that meet do not finish: Ok(PathSwept"],
        || match path_sweep::<f64>(
            &validated(vec![square(-0.5)]),
            &[line(4.0), turn(1.0, 1.5 * PI), line(2.0)],
            tol(),
        ) {
            Err(PathSweepError::NotFinished { .. }) => {}
            other => panic!("legs that meet do not finish: {other:?}"),
        },
    );
}

/// The axis through `origin` along `dir`.
fn axis_through<T: Real>(origin: (f64, f64), dir: (f64, f64)) -> RevolveAxis<T> {
    RevolveAxis {
        origin: p(origin.0, origin.1),
        dir: Vec2::new(T::from_f64(dir.0), T::from_f64(dir.1)),
    }
}

fn turn_about<T: Real>(axis: RevolveAxis<T>, angle: f64) -> PathLeg<T> {
    PathLeg::Turn {
        axis,
        angle: T::from_f64(angle),
    }
}

/// **A square with a square hole along an L is one body**: the hole's
/// walls sweep with the outer ones, its plane walls one face along the
/// path as the outer's are. Pappus about the centroid at the origin.
#[test]
fn an_l_of_a_holed_square_is_one_body_of_pappus_volume() {
    let outer = ProfileLoop::polygon([p(-1.0, -1.0), p(1.0, -1.0), p(1.0, 1.0), p(-1.0, 1.0)]);
    let hole = ProfileLoop::polygon([p(-0.5, -0.5), p(0.5, -0.5), p(0.5, 0.5), p(-0.5, 0.5)]);
    let t = path_sweep::<f64>(
        &validated(vec![outer, hole]),
        &[line(2.0), turn(3.0, FRAC_PI_2), line(2.0)],
        tol(),
    )
    .unwrap_or_else(|e| panic!("the holed L builds: {e}"));
    assert_eq!(t.slabs.len(), 3);
    assert_eq!(t.start_rims.len(), 2, "two loops, two rims a cap");
    assert_joints("holed L", &*t.body, &t.slabs);
    // V: 8 per station; F: two caps, per loop two planes along the whole
    // path and two walls a slab; E closes Euler with the caps' two hole
    // rings on a body of genus one: V − E + F − R = 0.
    assert_eq!(counts(&t.body), (32, 32 + 18 - 2, 2 + 2 * (2 + 2 * 3)));
    let area = 4.0 - 1.0;
    assert_volume("holed L", &t, area * 4.0 + FRAC_PI_2 * 3.0 * area);
}

/// **An S of the D, its arc a torus on both turns**: the joint between
/// the two turns' arc walls is a torus to a torus about another axis.
/// Pappus: `θ·(c·A − M) + θ·(c·A + M)`.
#[test]
fn an_s_of_a_d_joins_two_tori() {
    let t = path_sweep::<f64>(
        &validated(vec![d_section()]),
        &[turn(3.0, FRAC_PI_2), turn(-3.0, -FRAC_PI_2)],
        tol(),
    )
    .unwrap_or_else(|e| panic!("the S of the D builds: {e}"));
    assert_eq!(t.slabs.len(), 2);
    assert!(
        t.slabs[0].far_rims[0][3].is_some(),
        "the arc's two tori meet at a joint"
    );
    assert_joints("S of the D", &*t.body, &t.slabs);
    let (area, _) = d_moments();
    assert_volume("S of the D", &t, 2.0 * FRAC_PI_2 * 3.0 * area);
}

/// **A turn as the first leg, of a section whose arc is centred on the
/// turn's axis**: the arc sweeps a sphere on the turn and a cylinder on
/// the line after it, tangent at the joint. The section lies between
/// `x = 1` and the circle of radius 3 about `(3, 0)`, for `|y| ≤ 1`.
#[test]
fn a_first_turn_sweeps_a_sphere_wall() {
    let x0 = 3.0 - 8f64.sqrt();
    let half = (1.0f64 / 3.0).asin();
    let section = bulge_loop(vec![
        (Point2::new(x0, -1.0), 0.0),
        (Point2::new(1.0, -1.0), 0.0),
        (Point2::new(1.0, 1.0), 0.0),
        (Point2::new(x0, 1.0), (half / 2.0).tan()),
    ]);
    let t = path_sweep::<f64>(
        &validated(vec![section]),
        &[turn(3.0, FRAC_PI_2), line(1.0)],
        tol(),
    )
    .unwrap_or_else(|e| panic!("the sphere-walled turn builds: {e}"));
    assert_eq!(t.slabs.len(), 2);
    assert_eq!(t.slab_of(0), Some(0), "the first leg is the first slab");
    assert_joints("sphere", &*t.body, &t.slabs);
    // ∫√(9 − y²) dy over [−1, 1]; A = ∫(1 − x_arc) dy, M = ∫(1 − x_arc²)/2 dy.
    let root = 8f64.sqrt() + 9.0 * half;
    let area = 2.0 - 6.0 + root;
    let mx = -17.0 + 3.0 * root + 1.0 / 3.0;
    assert_volume("sphere", &t, FRAC_PI_2 * (3.0 * area - mx) + area);
}

/// **An oblique side sweeps a cone on the turn**, a plane on the lines
/// either side, tangent at both joints. The trapezoid
/// `(0, −½), (1, −½), (1, ½), (½, ½)`: `A = ¾`, `M = 11/24`.
#[test]
fn an_oblique_side_sweeps_a_cone_wall() {
    let section = ProfileLoop::polygon([p(0.0, -0.5), p(1.0, -0.5), p(1.0, 0.5), p(0.5, 0.5)]);
    let t = path_sweep::<f64>(
        &validated(vec![section]),
        &[line(2.0), turn(3.0, FRAC_PI_2), line(2.0)],
        tol(),
    )
    .unwrap_or_else(|e| panic!("the trapezoid's L builds: {e}"));
    assert_eq!(t.slabs.len(), 3);
    assert_joints("cone", &*t.body, &t.slabs);
    let (area, mx) = (0.75, 11.0 / 24.0);
    assert_volume("cone", &t, 4.0 * area + FRAC_PI_2 * (3.0 * area - mx));
}

/// **A pipe, the section an annulus of two circles each cut into two
/// arcs, along an L**: no wall is a plane, every joint a cylinder
/// against a torus, and the turn's two arcs of one circle stay one wall.
#[test]
fn a_pipe_of_cut_circles_sweeps_along_an_l() {
    let cut = |r: f64| {
        bulge_loop(vec![
            (Point2::new(r, 0.0), 1.0),
            (Point2::new(-r, 0.0), 1.0),
        ])
    };
    let t = path_sweep::<f64>(
        &validated(vec![cut(0.5), cut(0.25)]),
        &[line(1.0), turn(3.0, FRAC_PI_2), line(1.0)],
        tol(),
    )
    .unwrap_or_else(|e| panic!("the pipe builds: {e}"));
    assert_eq!(t.slabs.len(), 3);
    assert_joints("pipe", &*t.body, &t.slabs);
    let area = PI * (0.25 - 0.0625);
    assert_volume("pipe", &t, 2.0 * area + FRAC_PI_2 * 3.0 * area);
}

/// **Two turns about one axis line merge however the second is
/// written**: an antiparallel direction with the angle negated, or an
/// axis point elsewhere on the line, is one slab turning by the sum.
#[test]
fn one_axis_line_written_two_ways_is_one_slab() {
    for (label, second) in [
        (
            "antiparallel",
            turn_about(axis_through((3.0, 0.0), (0.0, -1.0)), -0.75),
        ),
        (
            "elsewhere",
            turn_about(axis_through((3.0, 7.0), (0.0, 1.0)), 0.75),
        ),
    ] {
        let t = path_sweep::<f64>(
            &validated(vec![square(-0.5)]),
            &[turn(3.0, 0.5), second],
            tol(),
        )
        .unwrap_or_else(|e| panic!("{label}: the turns build: {e}"));
        assert_eq!(t.slabs.len(), 1, "{label}: one axis line, one slab");
        assert_eq!(t.slabs[0].legs, [0, 1], "{label}");
        assert_volume(label, &t, 1.25 * 3.0);
    }
}

/// **An axis written far from the section is read where the section
/// is**: the second axis passes the first one's point `(3, 1000)` with a
/// tilt whose sine, read at the section's reach about the first axis,
/// lies inside the coincidence threshold, yet at the section it stands
/// a hundred thresholds off. It is not the first turn continued.
#[test]
fn a_far_written_axis_is_not_merged_on_its_tilt() {
    let eps = tol().eps();
    // The section's reach: 3.5 about the axis, ½ either way along it.
    let tilt = eps / (2.0 * (3.5 + 1.0));
    let far = 100.0 * tol().k();
    let second = turn_about(axis_through((3.0, far), (tilt.sin(), tilt.cos())), 0.75);
    match path_sweep::<f64>(
        &validated(vec![square(-0.5)]),
        &[turn(3.0, 0.5), second],
        tol(),
    ) {
        Ok(t) => assert_eq!(t.slabs.len(), 2, "two axes apart at the section, two slabs"),
        Err(e) => assert!(
            !matches!(e, PathSweepError::NotPlanar { .. }),
            "the axes are parallel within the threshold: {e}"
        ),
    }
}

/// **A path is planar**: a turn whose axis is not parallel to the first
/// turn's refuses, naming its leg.
#[test]
fn a_turn_out_of_the_plane_refuses() {
    let tilted = turn_about(axis_through((3.0, 0.0), (0.1f64.sin(), 0.1f64.cos())), 0.5);
    match path_sweep::<f64>(
        &validated(vec![square(-0.5)]),
        &[turn(3.0, 0.5), line(1.0), tilted],
        tol(),
    ) {
        Err(PathSweepError::NotPlanar { leg: 2 }) => {}
        other => panic!("a tilted axis leaves the plane: {other:?}"),
    }
}

/// **Two parallel axes inside the band of each other are undecided**,
/// not merged and not split: the offset lies between the coincidence
/// and escalation thresholds at both ends of the section.
#[test]
fn an_axis_in_band_of_the_last_is_undecided() {
    let off = tol().eps() * tol().k().sqrt() / 2.0;
    let second = turn_about(axis_through((3.0 + off, 0.0), (0.0, 1.0)), 0.75);
    match path_sweep::<f64>(
        &validated(vec![square(-0.5)]),
        &[turn(3.0, 0.5), second],
        tol(),
    ) {
        Err(PathSweepError::CoaxialUndecided { leg: 1, .. }) => {}
        other => panic!("an offset in band is undecided: {other:?}"),
    }
}

/// **What the door does not build refuses, typed**: no legs, a loop of
/// one whole circle, and a section touching a turn's axis.
#[test]
fn the_unbuilt_cases_refuse_typed() {
    match path_sweep::<f64>(&validated(vec![square(-0.5)]), &[], tol()) {
        Err(PathSweepError::NoLegs) => {}
        other => panic!("no legs: {other:?}"),
    }
    let circle = ProfileLoop::new([(
        Point2::new(0.5, 0.0),
        profile::Segment::Arc(geom_core::Arc2 {
            centre: Point2::new(0.0, 0.0),
            radius: 0.5,
            sweep: core::f64::consts::TAU,
        }),
    )]);
    match path_sweep(&validated(vec![circle]), &[line(1.0)], tol()) {
        Err(PathSweepError::FullTurnLoop { loop_index: 0 }) => {}
        other => panic!("a whole circle: {other:?}"),
    }
    match path_sweep::<f64>(
        &validated(vec![square(-0.5)]),
        &[line(1.0), turn(0.5, FRAC_PI_2), line(1.0)],
        tol(),
    ) {
        Err(PathSweepError::TouchesAxis { leg: 1, .. }) => {}
        other => panic!("a side on the axis: {other:?}"),
    }
}

/// **An arc's joints at `Interval`**: the unit square with its `−x`
/// side bowed out into an arc meeting its neighbours at corners, along
/// the L. The arc's cylinder-to-torus joints and the right side's
/// plane-to-cylinder ones state the same shared rows, touching, as at
/// `f64`.
///
/// Pinned red at what main produces at ε = 1e-12 alone, where the build
/// refuses, work/pydoor/a-path-swept-arc-wall-does-not-build-at-interval.md.
/// The pin goes red the day it builds there; at the default ε and 1e-6
/// the row runs as written.
#[test]
fn an_l_of_a_bowed_square_states_its_joints_at_interval() {
    test_utils::pinned_red::row(
        tol().eps(),
        &[1e-12],
        "the bowed square's L at Interval",
        &["Interval: the L of the bowed square builds: "],
        bowed_l_at_interval,
    );
}

fn bowed_l_at_interval() {
    let bowed = bulge_loop(vec![
        (p::<Interval>(-0.5, -0.5), Interval::zero()),
        (p(0.5, -0.5), Interval::zero()),
        (p(0.5, 0.5), Interval::zero()),
        (p(-0.5, 0.5), Interval::from_f64(0.5)),
    ]);
    let t = path_sweep(
        &validated::<Interval>(vec![bowed]),
        &[line(2.0), turn(3.0, FRAC_PI_2), line(2.0)],
        tol(),
    )
    .unwrap_or_else(|e| panic!("Interval: the L of the bowed square builds: {e}"));
    assert_eq!(t.slabs.len(), 3);
    let ends: Vec<bool> = t.slabs[0].far_rims[0].iter().map(Option::is_some).collect();
    assert_eq!(
        ends,
        [false, true, false, true],
        "the right side and the arc meet a joint"
    );
    assert_joints("Interval L of the bowed square", &*t.body, &t.slabs);
}

const BUDGET: SymBudget = SymBudget {
    max_terms: 64,
    max_degree: 8,
};

/// The L of a square at a box scalar: it builds, tier 2 its leaf, the
/// same slabs and faces as at `f64`.
fn an_l_at<T: Decide + topo::AtRestPolicy>(label: &str)
where
    T::Leaf: core::ops::Deref<Target = Body<T>>,
{
    let t = path_sweep(
        &validated::<T>(vec![square(-0.5)]),
        &[line(2.0), turn(3.0, FRAC_PI_2), line(2.0)],
        tol(),
    )
    .unwrap_or_else(|e| panic!("{label}: the L builds: {e}"));
    assert_eq!(t.slabs.len(), 3, "{label}");
    let EulerCounts { v, e, f, .. } = euler_counts(&t.body);
    // The two walls of the square along y are plane on every leg (a line
    // leg, and an annulus ⊥ the turn's axis), each one face along the
    // whole path; the two along x are three faces each.
    assert_eq!((v, e, f), (16, 24, 2 + 2 + 2 * 3), "{label}");
}

#[test]
fn an_l_builds_at_interval() {
    an_l_at::<Interval>("Interval");
}

#[test]
fn an_l_builds_at_sym_interval() {
    geom_core::sym::with_session(BUDGET, || an_l_at::<Sym<Interval>>("Sym<Interval>"));
}
