//! **A section swept along a screw** (`sweep::screw_sweep`): rods, springs
//! and twisted bars as finished bodies, their volume, mesh and file, what a
//! long one costs beside a short one, and what is refused.
//!
//! ITS PROBE-GATED CODE IS NOT EXECUTED BY CI: it is one more scalar in a
//! test whose other scalars run on every merge, and it asks nothing of the
//! constants that the probe's sweep measures.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{PI, TAU};
use std::collections::HashMap;

use geom::Surface;
use geom::surfaces::screw::general_routes_of;
use geom::surfaces::screw_fit::WallHelix;
use geom_core::{Band, Bounds as _, Decide, Interval, Point2, Point3, Real, Sym, Tol, Vec2, Vec3};
use profile::{
    ConstructedProfile, End, PlanarChain, SketchPlane, Start, ValidatedProfile, Via, start,
};
use sweep::{RevolveAxis, ScrewSection, ScrewSweepError, ScrewSwept, screw_sweep};

/// M6 x 1: the major radius, the climb and the depth of the thread.
pub(super) const R: f64 = 3.0e-3;
pub(super) const P: f64 = 1.0e-3;
pub(super) const DEPTH: f64 = 0.541_265_877e-3;

pub(super) fn tol() -> Tol {
    Tol::witness()
}

pub(super) fn p2<T: Decide>(x: f64, y: f64) -> Point2<T> {
    Point2::new(T::from_f64(x), T::from_f64(y))
}

/// The sketch's own `y` axis through `(x, 0)`.
pub(super) fn axis<T: Decide>(x: f64) -> RevolveAxis<T> {
    RevolveAxis {
        origin: p2(x, 0.0),
        dir: Vec2::new(T::zero(), T::one()),
    }
}

pub(super) fn outline<T: Decide>(at: &[(f64, f64)]) -> PlanarChain<T> {
    let mut path = start(p2(at[0].0, at[0].1))
        .line_to(p2(at[1].0, at[1].1), tol())
        .unwrap();
    for &(x, y) in &at[2..] {
        path = path.line_to(p2(x, y), tol()).unwrap();
    }
    path.end(tol()).unwrap().chain
}

/// One climb of an M6 x 1 thread, its crest starting `slide` up the axis.
pub(super) fn m6<T: Decide>(slide: f64) -> PlanarChain<T> {
    let at = |r: f64, h: f64| (r, slide + h * P);
    outline(&[
        at(R, 0.0),
        at(R, 0.125),
        at(R - DEPTH, 0.4375),
        at(R - DEPTH, 0.6875),
        at(R, 1.0),
    ])
}

/// The volume of one climb of it, by Pappus.
pub(super) fn m6_climb() -> f64 {
    let low = R - DEPTH;
    let flank = PI * 0.3125 * (R * R + R * low + low * low) / 3.0;
    P * (PI * (0.125 * R * R + 0.25 * low * low) + 2.0 * flank)
}

fn polygon<T: Decide + geom::StoresFoot>(
    at: &[(f64, f64)],
    plane: SketchPlane<T>,
) -> ValidatedProfile<T> {
    let mut path = start(p2(at[0].0, at[0].1))
        .line_to(p2(at[1].0, at[1].1), tol())
        .unwrap();
    for &(x, y) in &at[2..] {
        path = path.line_to(p2(x, y), tol()).unwrap();
    }
    ConstructedProfile::new(plane, vec![path.line_to(Start, tol()).unwrap().into()])
        .validate(tol())
        .unwrap()
}

/// A rectangle about `(x, 0)`.
pub(super) fn box_at<T: Decide + geom::StoresFoot>(
    x: f64,
    (w, h): (f64, f64),
    plane: SketchPlane<T>,
) -> ValidatedProfile<T> {
    let (a, b) = (0.5 * w, 0.5 * h);
    polygon(&[(x - a, -b), (x + a, -b), (x + a, b), (x - a, b)], plane)
}

fn rod<T: Decide + topo::AtRestPolicy>(
    slide: f64,
    climb: f64,
    turns: f64,
) -> Result<ScrewSwept<T>, ScrewSweepError> {
    let chain = m6(slide);
    let section = ScrewSection::Around {
        outline: &chain,
        plane: SketchPlane::zx(),
        axis: axis(0.0),
    };
    screw_sweep(
        section,
        T::from_f64(climb),
        sweep::ScrewExtent::Turns(T::from_f64(turns)),
        tol(),
    )
}

/// Square wire of a millimetre at five from the axis, two climbed a turn.
fn spring<T: Decide + topo::AtRestPolicy>(turns: f64) -> Result<ScrewSwept<T>, ScrewSweepError> {
    let wire = box_at(5.0e-3, (P, P), SketchPlane::zx());
    let section = ScrewSection::Beside {
        profile: &wire,
        axis: axis(0.0),
    };
    screw_sweep(
        section,
        T::from_f64(2.0e-3),
        sweep::ScrewExtent::Turns(T::from_f64(turns)),
        tol(),
    )
}
const SPRING_TURN: f64 = P * P * TAU * 5.0e-3;

/// Whether a screw's walls were read the general way by the one stage that
/// has no other: a point against a solid holds each spline face's cells, to
/// place a ray's crossings against its trim, and they are listed for the
/// whole wall. The ray itself is read against the wall's section.
pub(super) fn none_but_a_ray(general: &[&str]) -> bool {
    general
        .iter()
        .all(|stage| *stage == "a point against a solid")
}

/// Every stage that a body is put through, on one body: tier 3, its volume
/// against `want` and its mesh, with no stage reading a wall the general
/// way.
fn stages(what: &str, swept: &ScrewSwept<f64>, want: f64) {
    let body = &swept.body;
    let ((), general) = general_routes_of(|| {
        topo::validate_geometric(body, tol()).unwrap_or_else(|e| panic!("{what}: {e:?}"));
        measures(what, swept, want);
        meshed(what, body, want);
    });
    assert!(none_but_a_ray(&general), "{what}: {general:?}");
}

/// The measure bounds the body, whose walls are fits: the sweep that they
/// describe lies within their certificates of them, so its volume is
/// within the stated bounds and the area times the most of those.
fn measures(what: &str, swept: &ScrewSwept<f64>, want: f64) {
    let measured = finest(what, swept);
    let stray = strays(swept);
    assert!(
        stray > 0.0 && stray <= tol().eps() / 4.0,
        "{what}: {stray:e}"
    );
    let by = 1.001 * stray * measured.surface_area;
    let (lo, hi) = measured.volume.expect("a volume").pair();
    assert!(
        lo - by <= want && want <= hi + by,
        "{what}: {measured:?} for {want:e}"
    );
    as_wide_as_charged(what, swept, &measured);
}

/// The body measured to the tolerance, which is the finest that may be asked,
/// whether or not its edges leave that to be met.
pub(super) fn finest(what: &str, swept: &ScrewSwept<f64>) -> topo::VolumeEnclosure {
    let asked = topo::test_support::resolution(tol().eps());
    topo::mass_properties(&swept.body, tol(), asked)
        .unwrap_or_else(|e| panic!("{what}: {e}"))
        .enclosure
        .enclosure()
}

/// The volume's bracket, as [`finest`] measures it, is as wide as what
/// [`charged`] says, to a thousandth, and at most the tolerance over the area
/// wider: that is what the quadrature is asked for. At a tolerance finer than
/// 1e-9 the quadrature's budget ends before it comes to that, and nothing says
/// how wide that leaves it: there only the least width is read.
///
/// *Red where* the edges beside a cylinder are charged less than how far their
/// helix is from the wall's stored column, or ten times that.
/// At 1e-9 alone: at 1e-6 and at 1.37e-12 the quadrature is wider than the charge.
/// `the_envelope_holds_the_stored_column`, of `geom-brep`'s `helix_edge`, is red
/// without the charge at every tolerance.
pub(super) fn as_wide_as_charged(
    what: &str,
    swept: &ScrewSwept<f64>,
    measured: &topo::VolumeEnclosure,
) {
    let (lo, hi) = measured.volume.expect("a volume").pair();
    let (wide, charged) = (hi - lo, charged(swept));
    let asked = tol().eps() * measured.surface_area;
    println!("{what}: {wide:e} wide, {charged:e} charged, {asked:e} asked");
    let spent = tol().eps() < 1.0e-9;
    assert!(
        wide >= 0.999 * charged && (spent || wide <= 1.001 * charged + asked),
        "{what}: {wide:e} wide, {charged:e} charged, {asked:e} asked"
    );
}

/// The walls that are fits, with their faces: all of them but the cylinders
/// that sides along the axis draw.
fn fitted(swept: &ScrewSwept<f64>) -> impl Iterator<Item = (topo::FaceKey, &Surface<f64>)> {
    (swept.walls.iter().flatten().flatten())
        .map(|&face| (face, swept.body.face_surface(face).unwrap()))
        .filter(|(_, wall)| !matches!(wall, Surface::Cylinder { .. }))
}

/// How wide the volume's bracket is for the columns of fitted walls that bound
/// cylinders, which it reads as helices. The flux through a cylinder's face
/// about the shell's reference is the radius `r` by its area, and its vector
/// area by `c`, how far the axis is off that point. A column of length `L`
/// within `e` of its helix leaves the area unsure by `M·e`, `M = r·|Δθ| + |Δz|`
/// its length as the chart bounds it, and the vector area by the ribbon from it
/// to the helix, `L·e/2`, and the one on to where the image is, `3·M·e/2`. The
/// volume is a third of the flux, each way, and `|c|` is taken as the sum of its
/// coordinates' sizes: `2/3·e·(r·M + |c|·(L + 3·M)/2)`.
fn charged(swept: &ScrewSwept<f64>) -> f64 {
    let body = &swept.body;
    let [(_, about)] = topo::test_support::shell_references(body)[..] else {
        panic!("one shell");
    };
    let mut sum = 0.0;
    for edge in body.edge_views() {
        let sides = topo::readback::edge_sides(body, edge.key()).unwrap();
        let faces = [sides.plus.face, sides.minus.face].map(|f| body.face_surface(f).unwrap());
        let round = faces.iter().find_map(|s| match s {
            Surface::Cylinder { frame, radius, .. } => {
                let (from, along) = (frame.origin() - about, frame.axis());
                let off = from - along * from.dot(along);
                let off = off.x.abs() + off.y.abs() + off.z.abs();
                Some((radius.get(), off, along))
            }
            _ => None,
        });
        let curve = edge.certified().unwrap();
        let (Some((radius, lever, along)), geom_brep::EdgeDescription::Chart(column)) =
            (round, curve.description())
        else {
            continue;
        };
        let wall = body.get_surface(column.surface).unwrap();
        let net = wall.approx().unwrap().screw_net().unwrap();
        let (a, b) = curve.params();
        let at = |t: f64| curve.carrier().eval(t);
        let (mut length, mut on_chart) = (0.0, 0.0);
        for k in 0..200_u32 {
            let t = |k: u32| a + (b - a) * f64::from(k) / 200.0;
            let step = at(t(k + 1)) - at(t(k));
            let up = step.dot(along);
            length += step.norm();
            on_chart += up.abs() + (step - along * up).norm();
        }
        // Of the wall's first and last columns, the one at the cylinder's radius.
        let (first, last) = wall.approx().unwrap().fit().knot_values_u().domain();
        let [first, last] = [first, last].map(|u| net.helix(u).unwrap());
        let beside = |helix: &WallHelix| {
            let (x, y) = helix.at;
            let (lo, hi) = (x * x + y * y).sqrt().ends().unwrap().pair();
            (0.5 * (lo + hi) - radius).abs()
        };
        let off = if beside(&first) < beside(&last) {
            first.off
        } else {
            last.off
        };
        let moment = radius * on_chart + 0.5 * lever * (length + 3.0 * on_chart);
        sum += 2.0 / 3.0 * off * moment;
    }
    sum
}

/// The most that any fitted wall stands from its screw, proved again off the
/// finished body.
fn strays(swept: &ScrewSwept<f64>) -> f64 {
    let mut most: f64 = 0.0;
    for (_, surface) in fitted(swept) {
        assert!(surface.screw().is_some(), "a wall knows its screw");
        let wall = surface.approx().unwrap();
        let proof = geom_brep::certify_screw(wall.description(), wall.fit(), wall.window(), tol())
            .expect("a wall keeps to its screw");
        most = most.max(proof.hull_sup);
    }
    most
}

/// Every mesh edge is walked once each way, and the mesh holds the volume.
pub(super) fn meshed(what: &str, body: &topo::AtRestBody<f64>, want: f64) {
    meshed_within(what, body, want, 0.05 * want);
}

/// [`meshed`], for a thin body, whose mesh strays from it by more of what it
/// holds: `by` at the most.
pub(super) fn meshed_within(what: &str, body: &topo::AtRestBody<f64>, want: f64, by: f64) {
    let mesh = mesh::tessellate(body, 1.0e-4, tol()).unwrap_or_else(|e| panic!("{what}: {e}"));
    let mut open: HashMap<(u32, u32), i64> = HashMap::new();
    let mut volume = 0.0;
    for t in mesh.patches.iter().flat_map(|p| &p.triangles) {
        let [a, b, c] = t.map(|i| mesh.positions[i as usize] - Point3::origin());
        volume += a.dot(b.cross(c)) / 6.0;
        for (i, j) in [(0, 1), (1, 2), (2, 0)] {
            *open.entry((t[i], t[j])).or_default() += 1;
            *open.entry((t[j], t[i])).or_default() -= 1;
        }
    }
    assert!(
        !open.is_empty() && open.values().all(|n| *n == 0),
        "{what}: open"
    );
    assert!((volume - want).abs() <= by, "{what}: {volume:e} meshed");
}

/// *Red where* a wall's stage reads its turns and not its section, a wall
/// strays, the walls' normals point in, or the ends do not close.
#[test]
fn a_rod_and_a_spring_of_a_turn_stand_through_every_stage() {
    let (built, general) = general_routes_of(|| (rod::<f64>(0.0, P, 1.0), spring::<f64>(1.0)));
    assert!(none_but_a_ray(&general), "{general:?}");
    let (rod, spring) = (built.0.unwrap(), built.1.unwrap());
    assert_eq!(rod.body.faces().count(), 6);
    stages("rod", &rod, m6_climb());
    stages("spring", &spring, SPRING_TURN);
}

#[test]
fn a_long_rod_stands_through_every_stage() {
    for turns in [3.0, 20.0, 40.0] {
        let (built, general) = general_routes_of(|| rod::<f64>(0.0, P, turns));
        assert!(none_but_a_ray(&general), "{turns}: {general:?}");
        stages("rod", &built.unwrap(), turns * m6_climb());
    }
}

/// The same of a spring.
#[test]
fn a_long_spring_stands_through_every_stage() {
    for turns in [3.0, 20.0, 40.0] {
        let (built, general) = general_routes_of(|| spring::<f64>(turns));
        assert!(none_but_a_ray(&general), "{turns}: {general:?}");
        stages("spring", &built.unwrap(), turns * SPRING_TURN);
    }
}

/// **Points asked of a long body**, by what its section says of them: at a
/// distance from the axis and a height over the climb that the point's own
/// turn brings it to, `holds` says whether the section holds it. `flank` is
/// a place of it on a side of the section, each side of which is asked
/// close by. The points stand two climbs inside the ends, about the axis
/// (the world's `x`), and one that the section does not settle to twenty
/// microns is asked again elsewhere.
///
/// What `holds` says takes up `want` of the volume, so what the body says
/// at every point is that volume too.
fn asked(
    what: &str,
    swept: &ScrewSwept<f64>,
    (climb, turns, reach): (f64, f64, f64),
    holds: impl Fn(f64, f64) -> bool,
    flank: (f64, f64),
    want: f64,
) {
    let mut rng = test_utils::fuzz::start(what);
    let replay = test_utils::fuzz::replay();
    let at = |r: f64, turn: f64, h: f64| {
        Point3::new(h + climb * turn / TAU, -r * turn.sin(), r * turn.cos())
    };
    let settled = |r: f64, h: f64| {
        let d = 2.0e-5;
        let here = holds(r, h);
        let near = [(d, 0.0), (-d, 0.0), (0.0, d), (0.0, -d)];
        near.iter()
            .all(|(a, b)| holds((r + a).abs(), h + b) == here)
            .then_some(here)
    };
    let mut points = Vec::new();
    let whole = |rng: &mut test_utils::fuzz::Rng| climb * (2.0 + rng.below(36) as f64);
    assert!(turns >= 40.0);
    while points.len() < test_utils::fuzz::scaled(12) {
        let (r, h) = (reach * rng.unit().sqrt(), climb * rng.unit());
        if let Some(held) = settled(r, h) {
            points.push((held, at(r, rng.range(0.0, TAU), h + whole(&mut rng))));
        }
    }
    for side in [-1.0, 1.0] {
        let (r, h) = (flank.0, flank.1 + side * 30.0 * tol().eps());
        points.push((holds(r, h), at(r, rng.range(0.0, TAU), h + whole(&mut rng))));
    }
    let filled = (0..200_000)
        .filter(|_| holds(reach * rng.unit().sqrt(), climb * rng.unit()))
        .count() as f64
        / 200_000.0;
    let volume = filled * PI * reach * reach * climb;
    assert!((volume - want).abs() <= 0.02 * want, "{what}: {volume:e}");
    let band = Band::linear(tol()).unwrap();
    let (solid, _) = swept.body.solids().next().expect("one solid");
    let faces = topo::SolidFaces::of(&swept.body, solid).unwrap();
    let ((), general) = general_routes_of(|| {
        for (held, q) in points {
            let says = topo::point_in_solid_faces(&faces, q, band, tol());
            let right = match says {
                Ok(topo::SolidContainment::In) => held,
                Ok(topo::SolidContainment::Out) => !held,
                _ => false,
            };
            assert!(right, "{what}: {q:?} is {says:?}, held {held}, {replay}");
        }
    });
    assert!(none_but_a_ray(&general), "{what}: {general:?}");
}

/// *Red where* a ray misses a crossing of a long thread or finds one that is
/// not there, or no ray settles.
#[test]
fn a_long_rod_says_what_it_holds() {
    let (rod, general) = general_routes_of(|| rod::<f64>(0.0, P, 40.0));
    assert!(none_but_a_ray(&general), "{general:?}");
    let low = R - DEPTH;
    let out = |h: f64| {
        let h = (h / P).rem_euclid(1.0);
        let fall = DEPTH / 0.3125;
        match h {
            h if h < 0.125 => R,
            h if h < 0.4375 => R - fall * (h - 0.125),
            h if h < 0.6875 => low,
            h => low + fall * (h - 0.6875),
        }
    };
    asked(
        "a long rod",
        &rod.unwrap(),
        (P, 40.0, 1.2 * R),
        |r, h| r < out(h),
        (R - 0.5 * DEPTH, 0.281_25 * P),
        m6_climb(),
    );
}

/// The same of a spring.
#[test]
fn a_long_spring_says_what_it_holds() {
    let (spring, general) = general_routes_of(|| spring::<f64>(40.0));
    assert!(none_but_a_ray(&general), "{general:?}");
    let climb = 2.0 * P;
    let holds = |r: f64, h: f64| {
        let h = (h / climb + 0.5).rem_euclid(1.0) - 0.5;
        (r - 5.0e-3).abs() < 0.5 * P && (h * climb).abs() < 0.5 * P
    };
    asked(
        "a long spring",
        &spring.unwrap(),
        (climb, 40.0, 6.5e-3),
        holds,
        (5.2e-3, 0.5 * P),
        SPRING_TURN,
    );
}

/// A point between two turns that lies within the band of the cylinder that
/// every turn's crest is on, and of no crest, is outside: the crest's cylinder
/// goes on between the turns, and its face does not. On a crest itself the
/// same distance is not decided, and at a turn's middle on it the point is on
/// the boundary.
#[test]
fn a_point_between_two_turns_is_beside_their_crests_cylinder() {
    let swept = spring::<f64>(4.0).unwrap();
    let faces = topo::SolidFaces::of(&swept.body, swept.body.solids().next().unwrap().0).unwrap();
    let band = Band::linear(tol()).unwrap();
    let says = |turn: f64, over: f64, off: f64| {
        let r = 5.5e-3 + off * tol().eps();
        let h = 2.0 * P * (turn / TAU + over);
        let q = Point3::new(h, -r * turn.sin(), r * turn.cos());
        topo::point_in_solid_faces(&faces, q, band, tol())
    };
    for turn in [5.0, 7.1, 11.3] {
        for off in [-5.0, -2.0, 0.0, 2.0, 5.0] {
            let between = says(turn, 0.5, off);
            assert!(
                matches!(between, Ok(topo::SolidContainment::Out)),
                "{turn}, {off}: {between:?}"
            );
            let crest = says(turn, 0.0, off);
            // And at the crest's own edge, which is the face's boundary.
            for (where_, says) in [("crest", crest), ("edge", says(turn, 0.25, off))] {
                let on = matches!(says, Ok(topo::SolidContainment::OnBoundary));
                assert!(
                    if off == 0.0 { on } else { says.is_err() },
                    "{turn}, {off} on the {where_}: {says:?}"
                );
            }
        }
    }
}

/// The start angle is where the section stands along the axis: at each of
/// 24 about the turn, eight to a test, a rod of twenty turns builds and
/// measures as the body turned.
fn starts_at(angles: core::ops::Range<u8>) {
    for k in angles {
        let slide = P * f64::from(k) / 24.0;
        let (rod, general) = general_routes_of(|| rod::<f64>(slide, P, 20.0));
        let rod = rod.unwrap_or_else(|e| panic!("{k} of 24: {e}"));
        assert!(none_but_a_ray(&general), "{k}: {general:?}");
        measures(&format!("{k} of 24"), &rod, 20.0 * m6_climb());
    }
}

#[test]
fn a_rod_of_twenty_turns_starts_at_any_angle_of_the_first_third() {
    starts_at(0..8);
}

#[test]
fn a_rod_of_twenty_turns_starts_at_any_angle_of_the_second_third() {
    starts_at(8..16);
}

#[test]
fn a_rod_of_twenty_turns_starts_at_any_angle_of_the_last_third() {
    starts_at(16..24);
}

/// **A longer screw of fits asks no more questions, and one with a cylinder as
/// many more for each turn**: the verdicts of a finish are as many for eleven
/// turns as for one, where every wall is a fit. Beside a cylinder an edge is in
/// pieces, and each asks its own: five turns more ask the same whatever came
/// before them.
#[test]
fn a_longer_screw_asks_by_its_pieces_and_not_by_its_turns() {
    let sharp = outline::<f64>(&[(R, 0.0), (R - DEPTH, 0.5 * P), (R, P)]);
    let asked = |outline: &PlanarChain<f64>, turns: f64| {
        let section = ScrewSection::Around {
            outline,
            plane: SketchPlane::zx(),
            axis: axis(0.0),
        };
        let bracket = geom_core::k_stats::Bracket::open();
        screw_sweep(section, P, sweep::ScrewExtent::Turns(turns), tol()).unwrap();
        bracket.finish().verdicts.len()
    };
    let (one, eleven) = (asked(&sharp, 1.0), asked(&sharp, 11.0));
    assert!(
        eleven <= one + one / 10,
        "{one} for a turn, {eleven} for eleven"
    );
    let [one, six, eleven] = [1.0, 6.0, 11.0].map(|turns| asked(&m6(0.0), turns));
    assert!(
        eleven - six <= (six - one) + (six - one) / 10,
        "{one} for a turn, {six} for six, {eleven} for eleven"
    );
}

/// Part of a turn, the hand, the side of the axis that the section stands
/// on, and an axis that is no coordinate axis.
#[test]
fn either_hand_and_either_side_of_a_leaning_axis() {
    let plane = sweep::test_support::sketch_from_axes(
        Point3::new(0.11, -0.07, 0.05),
        Vec3::new(2.0, 1.0, -2.0),
        Vec3::new(1.0, 2.0, 2.0),
        tol(),
    );
    for (climb, side) in [(P, 1.0), (P, -1.0), (-P, 1.0), (-P, -1.0)] {
        let wire = box_at(4.0e-3 * side, (P, 0.6 * P), plane);
        let section = ScrewSection::Beside {
            profile: &wire,
            axis: axis(0.0),
        };
        let what = format!("climb {climb}, side {side}");
        let turns = 0.4;
        let swept = screw_sweep(section, climb, sweep::ScrewExtent::Turns(turns), tol())
            .unwrap_or_else(|e| panic!("{what}: {e}"));
        stages(&what, &swept, 0.6 * P * P * TAU * 4.0e-3 * turns);
        // The hand is the wall's own: a point of it a quarter turn on.
        let face = swept.walls[0][0][0];
        let screw = swept
            .body
            .face_surface(face)
            .unwrap()
            .screw()
            .unwrap()
            .screw;
        assert_eq!(screw.climb.to_bits(), climb.to_bits(), "{what}");
    }
}

/// A square bar twisted about an axis that crosses it, off its middle, and
/// with a hole through it.
#[test]
fn a_bar_twists_about_an_axis_across_it() {
    let bar = |loops| {
        ConstructedProfile::new(SketchPlane::xy(), loops)
            .validate(tol())
            .unwrap()
    };
    let ring = |at: &[(f64, f64)]| {
        let mut path = start(p2::<f64>(at[0].0, at[0].1))
            .line_to(p2(at[1].0, at[1].1), tol())
            .unwrap();
        for &(x, y) in &at[2..] {
            path = path.line_to(p2(x, y), tol()).unwrap();
        }
        path.line_to(Start, tol()).unwrap().into()
    };
    let (a, h) = (4.0e-3, 1.0e-3);
    let square = |h: f64| [(-h, -h), (h, -h), (h, h), (-h, h)];
    for (holes, area) in [(false, 4.0 * a * a), (true, 4.0 * (a * a - h * h))] {
        let mut loops = vec![ring(&square(a))];
        if holes {
            loops.push(ring(&square(h)));
        }
        let profile = bar(loops);
        let section = ScrewSection::Across {
            profile: &profile,
            at: p2(1.0e-3, 0.5e-3),
        };
        let swept = screw_sweep(section, 0.08, sweep::ScrewExtent::Turns(0.25), tol()).unwrap();
        stages("bar", &swept, area * 0.02);
    }
}

/// Round wire, whose section is a loop of one segment, and a thread whose
/// root is rounded: an arc that runs smoothly into its flanks.
#[test]
fn a_section_of_arcs_is_swept() {
    let wire = ConstructedProfile::new(
        SketchPlane::zx(),
        vec![
            profile::circle(p2(5.0e-3, 0.0), 0.5e-3, tol())
                .unwrap()
                .loop_,
        ],
    )
    .validate(tol())
    .unwrap();
    let section = ScrewSection::Beside {
        profile: &wire,
        axis: axis(0.0),
    };
    let swept = screw_sweep(section, 2.0e-3, sweep::ScrewExtent::Turns(1.0), tol()).unwrap();
    assert_eq!(swept.walls[0].concat().len(), 2, "one circle, two walls");
    stages("round wire", &swept, PI * 0.25 * P * P * TAU * 5.0e-3);

    let chain = rounded_root();
    let section = ScrewSection::Around {
        outline: &chain,
        plane: SketchPlane::zx(),
        axis: axis(0.0),
    };
    let swept = screw_sweep(section, P, sweep::ScrewExtent::Turns(1.0), tol()).unwrap();
    // The disc of the outline's radius, integrated along one climb.
    let (r, half) = (0.144e-3, 30.0_f64.to_radians());
    let depth = 0.4e-3;
    let ring = |lo: f64, hi: f64, f: &dyn Fn(f64) -> f64| {
        let n = 4000;
        let h = (hi - lo) / f64::from(n);
        let sum: f64 = (0..n)
            .map(|k| f(lo + (f64::from(k) + 0.5) * h).powi(2))
            .sum();
        PI * sum * h
    };
    let end = r * half.cos();
    let up = depth - r + r * half.sin();
    let run = up * half.tan();
    let want = 2.0 * ring(0.0, end, &|z| R - depth + r - (r * r - z * z).sqrt())
        + 2.0 * ring(0.0, run, &|z| R - z / half.tan())
        + PI * R * R * (P - 2.0 * (end + run));
    stages("rounded root", &swept, want);
}

/// One climb with a root of radius 0.144 mm, tangent to flanks that lean
/// thirty degrees.
fn rounded_root() -> PlanarChain<f64> {
    let (r, half, depth) = (0.144e-3, 30.0_f64.to_radians(), 0.4e-3);
    let end = r * half.cos();
    let up = depth - r + r * half.sin();
    let run = up * half.tan();
    let mid = 0.5 * P;
    let foot = R - up;
    start(p2(R, 0.0))
        .line_to(p2(R, mid - end - run), tol())
        .unwrap()
        .line_to(p2(foot, mid - end), tol())
        .unwrap()
        .tangent()
        .arc_to(
            End {
                p: p2(foot, mid + end),
            },
            tol(),
        )
        .unwrap()
        .tangent()
        .line(up / half.cos(), tol())
        .unwrap()
        .line_to(p2(R, P), tol())
        .unwrap()
        .end(tol())
        .unwrap()
        .chain
}

/// The outline may start anywhere on the thread: midway up its crest, so
/// that its last leg runs straight on into its first, or be one leg.
#[test]
fn an_outline_starts_anywhere_on_its_thread() {
    let low = R - DEPTH;
    let split = outline::<f64>(&[
        (R, 0.0),
        (R, 0.0625 * P),
        (low, 0.375 * P),
        (low, 0.625 * P),
        (R, 0.9375 * P),
        (R, P),
    ]);
    let plain = outline::<f64>(&[(R, 0.0), (R, P)]);
    for (what, chain, want) in [
        ("split crest", &split, m6_climb()),
        ("plain", &plain, PI * R * R * P),
    ] {
        let section = ScrewSection::Around {
            outline: chain,
            plane: SketchPlane::zx(),
            axis: axis(0.0),
        };
        let swept = screw_sweep(section, P, sweep::ScrewExtent::Turns(1.0), tol())
            .unwrap_or_else(|e| panic!("{what}: {e}"));
        stages(what, &swept, want);
    }
}

fn a_spring_at<T: Decide + topo::AtRestPolicy>() {
    let swept =
        spring::<T>(0.25).unwrap_or_else(|e| panic!("{}: {e}", core::any::type_name::<T>()));
    assert_eq!(swept.walls[0].len(), 4);
}

/// *Red where* a lane answers for `f64` alone.
#[test]
fn a_spring_builds_at_every_scalar_that_certifies() {
    a_spring_at::<Interval>();
    #[cfg(feature = "probe")]
    a_spring_at::<geom_core::k_stats::Probe>();
    a_spring_at::<Sym<f64>>();
    a_spring_at::<Sym<Interval>>();
}

/// An M6 thread whose sketch is turned by `angle`: 0.6 of a turn of it. The
/// crest and the root are written to lean out by `lean`.
fn a_turned_thread<T: Decide + topo::AtRestPolicy>(
    angle: T,
    lean: f64,
) -> Result<ScrewSwept<T>, ScrewSweepError> {
    let (sin, cos) = angle.sin_cos();
    let at = |(r, h): (f64, f64)| {
        let (r, h) = (T::from_f64(r), T::from_f64(h * P));
        Point2::new(cos * r - sin * h, sin * r + cos * h)
    };
    let low = R - DEPTH;
    let mut path = start(at((R, 0.0)))
        .line_to(at((R + lean, 0.125)), tol())
        .unwrap();
    for to in [(low, 0.4375), (low + lean, 0.6875), (R, 1.0)] {
        path = path.line_to(at(to), tol()).unwrap();
    }
    let outline = path.end(tol()).unwrap().chain;
    let section = ScrewSection::Around {
        outline: &outline,
        plane: SketchPlane::zx(),
        axis: RevolveAxis {
            origin: p2(0.0, 0.0),
            dir: Vec2::new(T::zero() - sin, cos),
        },
    };
    let turns = sweep::ScrewExtent::Turns(T::from_f64(0.6));
    screw_sweep(section, T::from_f64(P), turns, tol())
}

/// **A crest that is a cylinder and one that leans just too much to be one are
/// the one body**: each passes its checks at rest, each is as far as the wall
/// says from what was drawn, and the brackets of their volumes meet. An angle
/// known to an interval, written or added up in a hundred steps, draws the
/// cylinder as a number does.
///
/// *Red where* the walls of either are another shape than the other's.
#[test]
fn a_crest_of_either_form_is_one_body() {
    use topo::test_support::Finishing as _;
    // The finished body of each scalar is a type of its own.
    macro_rules! measured {
        ($what:expr, $swept:expr, $want:expr) => {{
            let (what, swept, want): (&str, _, f64) = ($what, $swept, $want);
            let rounds = (swept.walls.iter().flatten().flatten())
                .filter(|&&face| {
                    let wall = swept.body.face_surface(face).unwrap();
                    matches!(wall, Surface::Cylinder { .. })
                })
                .count();
            let body = swept.body.finished(what, tol());
            let asked = topo::test_support::resolution(tol().eps());
            let found = topo::mass_properties(&body, tol(), asked)
                .unwrap_or_else(|e| panic!("{what}: {e}"))
                .enclosure
                .enclosure();
            let (lo, hi) = found.volume.expect("a volume").pair();
            // A wall is within a quarter of the tolerance of what was drawn.
            let by = 0.25 * tol().eps() * found.surface_area;
            assert!(
                lo - by <= want && want <= hi + by,
                "{what}: [{lo:e}, {hi:e}] for {want:e}"
            );
            (rounds, (lo, hi))
        }};
    }
    let angle = -2.447_000_726_673_077_8;
    let want = 0.6 * m6_climb();
    let (rounds, at) = measured!("f64", a_turned_thread(angle, 0.0).unwrap(), want);
    assert_eq!(rounds, 2, "f64");
    for (share, expected) in [(0.9, 2), (1.1, 0)] {
        let lean = 0.01 * share * tol().eps();
        let (rounds, over) = measured!("leans", a_turned_thread(angle, lean).unwrap(), want);
        assert_eq!(rounds, expected, "{share}");
        assert!(
            at.0 <= over.1 && over.0 <= at.1,
            "{share}: {at:?}, {over:?}"
        );
    }
    let step = Interval::from_f64(0.01 * angle);
    let added = (0..100).fold(Interval::zero(), |sum, _| sum + step);
    for (what, angle) in [("written", Interval::from_f64(angle)), ("added up", added)] {
        let swept = match a_turned_thread(angle, 0.0) {
            Ok(swept) => swept,
            // At the finest tolerance a wall known so widely is not certified.
            Err(ScrewSweepError::Wall { source, .. }) if tol().eps() < 1.0e-11 => {
                assert_eq!(what, "added up", "{source}");
                test_utils::vacuity::clause_not_asked(what, "its volume", "the wall is refused");
                continue;
            }
            Err(why) => panic!("{what}: {why}"),
        };
        let (rounds, over) = measured!(what, swept, want);
        assert_eq!(rounds, 2, "{what}");
        assert!(at.0 <= over.1 && over.0 <= at.1, "{what}: {at:?}, {over:?}");
    }
}

/// The file holds each wall as its fit, or the cylinder that it is, and says
/// how far the fits stand from their screws.
#[test]
fn a_screws_file_states_what_its_walls_approximate() {
    let swept = spring::<f64>(0.25).unwrap();
    let step =
        step_export::step_string(&swept.body, &step_export::StepOptions::default(), tol()).unwrap();
    assert_eq!(step.matches("B_SPLINE_SURFACE_WITH_KNOTS").count(), 2);
    assert_eq!(step.matches("CYLINDRICAL_SURFACE").count(), 2);
    let header = step.split("ENDSEC").next().unwrap();
    assert!(header.contains("screw walls approximated to"), "{header}");
}

/// **A length is the body's own, to the last bit**: the far end stands at
/// it, at a climb that no number of turns multiplies back to it, and has
/// turned as far as that many turns do. A small wire and a part of a turn
/// show both.
#[test]
fn a_screw_is_as_long_as_it_is_written() {
    let wire = box_at::<f64>(1.5e-3, (0.2 * P, 0.2 * P), SketchPlane::zx());
    let section = || ScrewSection::Beside {
        profile: &wire,
        axis: axis(0.0),
    };
    // The axis of a section on the zx plane is the world's x.
    let end = |swept: &ScrewSwept<f64>, cap| match swept.body.face_surface(cap) {
        Ok(geom::Surface::Plane { frame }) => frame.origin().x,
        other => panic!("a flat end, not {other:?}"),
    };
    // The middle of the corners at one height, as its sides along y and z.
    let middle = |swept: &ScrewSwept<f64>, height: f64| {
        let body = &swept.body;
        let points = body
            .vertices()
            .map(|(_, v)| *body.get_point(v.point).unwrap());
        let at: Vec<_> = points.filter(|p| (p.x - height).abs() < 1e-9).collect();
        assert_eq!(at.len(), 4, "the corners at {height}");
        at.iter()
            .fold((0.0, 0.0), |(y, z), p| (y + p.y / 4.0, z + p.z / 4.0))
    };
    let (climb, length) = (-0.7e-3, 5.0e-5);
    let pitch = f64::abs(climb);
    assert_ne!(pitch * (length / pitch), length);
    let long = screw_sweep(section(), climb, sweep::ScrewExtent::Length(length), tol());
    let long = long.unwrap();
    assert_eq!(
        [end(&long, long.bottom), end(&long, long.top)],
        [0.0, length],
        "climb {climb}"
    );
    let ((y, z), at) = (middle(&long, 0.0), middle(&long, length));
    let (sin, cos) = (TAU * length / climb).sin_cos();
    let want = (y * cos - z * sin, y * sin + z * cos);
    let off = f64::hypot(at.0 - want.0, at.1 - want.1);
    assert!(off < 1e-9, "climb {climb}: {at:?} for {want:?}");
    for length in [0.0, -P] {
        let none = screw_sweep(section(), P, sweep::ScrewExtent::Length(length), tol());
        let none = none.map(drop).unwrap_err();
        assert!(matches!(none, ScrewSweepError::NoLength), "{none:?}");
    }
}

#[test]
fn what_is_no_screw_is_refused() {
    let wire = |x: f64, h: f64| box_at::<f64>(x, (P, h), SketchPlane::zx());
    let ask = |profile: &ValidatedProfile<f64>, climb: f64, turns: f64| {
        let section = ScrewSection::Beside {
            profile,
            axis: axis(0.0),
        };
        screw_sweep(section, climb, sweep::ScrewExtent::Turns(turns), tol())
            .map(drop)
            .unwrap_err()
    };
    let (good, tall) = (wire(5.0e-3, P), wire(5.0e-3, 2.5 * P));
    assert!(matches!(ask(&good, 0.0, 1.0), ScrewSweepError::NoClimb));
    assert!(matches!(ask(&good, 2.0 * P, 0.0), ScrewSweepError::NoRise));
    assert!(matches!(ask(&good, 2.0 * P, -1.0), ScrewSweepError::NoRise));
    for x in [0.0, 0.5 * P] {
        assert!(matches!(
            ask(&wire(x, P), 2.0 * P, 1.0),
            ScrewSweepError::MeetsAxis
        ));
    }
    // The wire is as tall as its climb, and taller: the next turn, and for
    // the tall one at a third of the climb the turn after it.
    for (profile, climb) in [(&good, P), (&good, 0.9 * P), (&tall, 2.0 * P), (&tall, P)] {
        let e = ask(profile, climb, 3.0);
        assert!(
            matches!(e, ScrewSweepError::TurnsMeet { turns: 1.., .. }),
            "{climb}: {e:?}"
        );
    }
    // Clear of the next turn by a tenth of the climb, it is built.
    let section = ScrewSection::Beside {
        profile: &good,
        axis: axis(0.0),
    };
    assert!(screw_sweep(section, 1.1 * P, sweep::ScrewExtent::Turns(0.1), tol()).is_ok());

    let around = |chain: &PlanarChain<f64>, climb: f64| {
        let section = ScrewSection::Around {
            outline: chain,
            plane: SketchPlane::zx(),
            axis: axis(0.0),
        };
        screw_sweep(section, climb, sweep::ScrewExtent::Turns(1.0), tol())
            .map(drop)
            .unwrap_err()
    };
    assert!(matches!(
        around(&m6(0.0), 1.1 * P),
        ScrewSweepError::OutlineOpen
    ));
    // An overhang that reaches the next turn's.
    let hook = outline(&[
        (R, 0.0),
        (R, 0.2 * P),
        (1.5 * R, 0.2 * P),
        (1.5 * R, 1.5 * P),
        (1.2 * R, 1.5 * P),
        (1.2 * R, 0.4 * P),
        (R, 0.4 * P),
        (R, P),
    ]);
    assert!(matches!(
        around(&hook, P),
        ScrewSweepError::TurnsMeet { .. }
    ));
}

/// A dual certifies nothing, so it is told that and builds no wall.
#[test]
fn a_dual_is_told_that_it_certifies_nothing() {
    assert!(matches!(
        spring::<geom_core::Dual64>(1.0),
        Err(ScrewSweepError::NotCertifying)
    ));
}

/// A diamond at `r` that stands `gap` short of a climb tall, its foot and
/// its head a quarter of `r` out from that by `ends`.
fn diamond(r: f64, climb: f64, gap: f64, ends: (f64, f64)) -> ValidatedProfile<f64> {
    let (w, h) = (0.25 * r, 0.5 * (climb - gap));
    polygon(
        &[
            (r + ends.0 * w, -h),
            (r + 1.2 * w, 0.0),
            (r + ends.1 * w, h),
            (r - 1.2 * w, 0.0),
        ],
        SketchPlane::zx(),
    )
}

fn beside(
    profile: &ValidatedProfile<f64>,
    climb: f64,
    turns: f64,
) -> Result<ScrewSwept<f64>, ScrewSweepError> {
    let section = ScrewSection::Beside {
        profile,
        axis: axis(0.0),
    };
    screw_sweep(section, climb, sweep::ScrewExtent::Turns(turns), tol())
}

/// **A steep screw leans its walls through the section's plane**, and two
/// turns stand nearer than the section and its copy do, by the climb over
/// `2πr`: here by 160 and by 16 000. A gap of many tolerances in the
/// section is no gap between the walls, and is refused as turns that meet
/// or nearly do.
#[test]
fn turns_that_stand_nearer_than_the_section_shows_are_refused() {
    let eps = tol().eps();
    let near = |what: &str, made: Result<ScrewSwept<f64>, ScrewSweepError>| match made {
        Err(
            ScrewSweepError::TurnsMeet { turns: 1, .. }
            | ScrewSweepError::TurnsUndecided { turns: 1, .. },
        ) => {}
        Err(other) => panic!("{what}: {other}"),
        Ok(_) => panic!("{what}: served"),
    };
    for turns in [0.05, 1.0] {
        for gap in [20.0, 100.0, 1.0e3] {
            for end in [-1.0, 0.0, 1.0] {
                let what = format!("{turns} turns, a gap of {gap} ε, ends at {end}");
                let section = diamond(1.0e-3, 1.0, gap * eps, (end, end));
                near(&what, beside(&section, 1.0, turns));
            }
            let plain = box_at(1.0e-3, (0.5e-3, 1.0 - gap * eps), SketchPlane::zx());
            near(&format!("a plain box, {gap} ε"), beside(&plain, 1.0, turns));
        }
    }
    let section = diamond(5.0e-4, 50.0, 3.0e3 * eps, (1.0, 1.0));
    near("fifty metres a turn", beside(&section, 50.0, 0.05));
    // The same section clear of its next turn is a sliver of a bar, and stands.
    let section = diamond(5.0e-4, 50.0, 5.0, (1.0, 1.0));
    no_contact(&beside(&section, 50.0, 0.05).unwrap());
    // The head stands a millimetre's half from the next foot, and the walls
    // do too.
    for ends in [(-1.0, 1.0), (1.0, -1.0)] {
        let section = diamond(1.0e-3, 1.0, 20.0 * eps, ends);
        let swept = beside(&section, 1.0, 0.05).unwrap();
        no_contact(&swept);
    }
}

/// No two walls of the body are found to meet. The check may give up on a
/// screw's walls, which is no finding, and it may not call how far apart
/// two edges run from the corner that they share: a rim and a strut leave
/// it no further apart than the screw climbs.
fn no_contact(swept: &ScrewSwept<f64>) {
    let found = topo::validate_pseudomanifold(&swept.body, &topo::ContactRecords::default(), tol());
    for e in found.err().into_iter().flatten() {
        let given_up = match e {
            topo::ValidationError::CensusUnsupported { .. } => true,
            topo::ValidationError::CensusEscalated {
                a: topo::EntityId::Edge(a),
                b: topo::EntityId::Edge(b),
                ..
            } => {
                let ends = |k| <[_; 2]>::from(swept.body.edge_vertices(k).unwrap());
                ends(a).iter().any(|v| ends(b).contains(v))
            }
            _ => false,
        };
        assert!(given_up, "{e:?}");
    }
}

/// The same lean the other way up: across the axis, a bar's slot is
/// narrowed by `2πR` over the climb.
#[test]
fn a_slot_across_the_axis_is_as_narrow_as_its_walls() {
    let slotted = |slot: f64| {
        let (a, b) = (25.0e-3, 5.0e-3);
        polygon::<f64>(
            &[
                (-a, -b),
                (a, -b),
                (a, -slot),
                (0.5 * a, -slot),
                (0.5 * a, slot),
                (a, slot),
                (a, b),
                (-a, b),
            ],
            SketchPlane::xy(),
        )
    };
    let twist = |slot: f64, climb: f64| {
        let profile = slotted(0.5 * slot);
        let section = ScrewSection::Across {
            profile: &profile,
            at: p2(0.0, 0.0),
        };
        screw_sweep(section, climb, sweep::ScrewExtent::Turns(0.05), tol()).map(|_| ())
    };
    let slot = 1.0e3 * tol().eps();
    assert!(
        matches!(
            twist(slot, 1.0e-3),
            Err(ScrewSweepError::TurnsMeet { turns: 0, .. }
                | ScrewSweepError::TurnsUndecided { turns: 0, .. })
        ),
        "{:?}",
        twist(slot, 1.0e-3)
    );
    // Drawn out to a gentle twist, the same slot is a slot.
    twist(slot, 1.0).unwrap();
}

/// **An ordinary thread loses nothing**: turns that stand a few dozen
/// tolerances apart in the section stand so in space.
#[test]
fn close_turns_of_a_shallow_screw_are_served() {
    let gap = 40.0 * tol().eps();
    let wire = box_at(5.0e-3, (P, P - gap), SketchPlane::zx());
    let swept = beside(&wire, P, 1.1).unwrap();
    no_contact(&swept);
}

/// **Two turns that touch at a corner alone meet**: a head on the next
/// foot, both corners of lines, and a head where two arcs end.
#[test]
fn turns_that_touch_at_a_corner_meet() {
    let (x, a, h) = (5.0e-3, 0.4e-3, 0.5 * P);
    let start = || start(p2(x, -h)).line_to(p2(x + a, 0.0), tol()).unwrap();
    let lines = start()
        .line_to(p2(x, h), tol())
        .unwrap()
        .line_to(p2(x - a, 0.0), tol())
        .unwrap();
    // Each arc bows out a little, and stays under its head.
    let bow = |side: f64| p2(x + side * 0.6 * a, 0.6 * h);
    let arcs = start()
        .arc_to(
            Via {
                q: bow(1.0),
                p: p2(x, h),
            },
            tol(),
        )
        .unwrap()
        .arc_to(
            Via {
                q: bow(-1.0),
                p: p2(x - a, 0.0),
            },
            tol(),
        )
        .unwrap();
    for (what, path) in [("lines", lines), ("arcs", arcs)] {
        let profile = ConstructedProfile::new(
            SketchPlane::zx(),
            vec![path.line_to(Start, tol()).unwrap().into()],
        )
        .validate(tol())
        .unwrap();
        for hand in [1.0, -1.0] {
            let e = beside(&profile, hand * P, 1.5).map(drop).unwrap_err();
            assert!(
                matches!(&e, ScrewSweepError::TurnsMeet { turns: 1, segments: [x, y], .. } if x != y),
                "{what}: {e:?}"
            );
            beside(&profile, hand * 1.05 * P, 0.1).unwrap_or_else(|e| panic!("{what}: {e}"));
        }
    }
}

/// **An outline that crosses itself in one climb is refused for that**: its
/// copies stand clear of it.
#[test]
fn an_outline_that_crosses_itself_is_refused() {
    let knot = outline(&[
        (R, 0.0),
        (1.2 * R, 0.6 * P),
        (1.2 * R, 0.2 * P),
        (1.05 * R, 0.5 * P),
        (R, P),
    ]);
    let section = ScrewSection::Around {
        outline: &knot,
        plane: SketchPlane::zx(),
        axis: axis(0.0),
    };
    let e = screw_sweep(section, P, sweep::ScrewExtent::Turns(1.0), tol())
        .map(drop)
        .unwrap_err();
    assert!(
        matches!(e, ScrewSweepError::TurnsMeet { turns: 0, .. }),
        "{e:?}"
    );
}

/// **An outline whose last leg runs back over its copy's first is refused
/// for the two**, though they share the corner where the copy starts.
#[test]
fn an_outline_that_runs_back_over_its_copy_is_refused() {
    let folded = outline(&[
        (R, 0.0),
        (1.1 * R, -0.05 * P),
        (1.3 * R, 0.4 * P),
        (1.2 * R, 0.9 * P),
        (R, P),
    ]);
    let section = ScrewSection::Around {
        outline: &folded,
        plane: SketchPlane::zx(),
        axis: axis(0.0),
    };
    let e = screw_sweep(section, P, sweep::ScrewExtent::Turns(1.0), tol())
        .map(drop)
        .unwrap_err();
    assert!(
        matches!(e, ScrewSweepError::TurnsMeet { turns: 1, segments: [x, y], .. }
            if (x.segment, y.segment) == (3, 0)),
        "{e:?}"
    );
}

/// **A hole's wall is held off the wall round it** as two turns are: a gap
/// up the axis that a steep screw leans to nothing.
#[test]
fn a_hole_too_near_its_section_is_refused() {
    let ring = |(x, y): (f64, f64), (a, b): (f64, f64)| {
        start(p2(x - a, y - b))
            .line_to(p2(x + a, y - b), tol())
            .unwrap()
            .line_to(p2(x + a, y + b), tol())
            .unwrap()
            .line_to(p2(x - a, y + b), tol())
            .unwrap()
            .line_to(Start, tol())
            .unwrap()
            .into()
    };
    let gap = 100.0 * tol().eps();
    let made = |off: f64, climb: f64| {
        let profile = ConstructedProfile::new(
            SketchPlane::zx(),
            vec![
                ring((5.0e-3, 0.0), (2.0e-3, 2.0e-3)),
                ring((5.0e-3, 1.0e-3 - off), (1.0e-3, 1.0e-3)),
            ],
        )
        .validate(tol())
        .unwrap();
        beside(&profile, climb, 1.0e-3 / climb.abs()).map(drop)
    };
    assert!(
        matches!(
            made(gap, 0.8),
            Err(ScrewSweepError::TurnsMeet { turns: 0, segments: [x, y], .. }) if x.loop_index != y.loop_index
        ),
        "{:?}",
        made(gap, 0.8)
    );
    made(gap, 5.0e-3).unwrap();
    made(0.8e-3, 0.8).unwrap();
}

/// **Two walls hold their strut as one column**, to the bit, though each
/// fits its own section: at the ends of arcs too, whose own points for a
/// corner are rounded apart.
#[test]
fn the_walls_beside_a_strut_hold_one_column() {
    let chain = rounded_root();
    let section = ScrewSection::Around {
        outline: &chain,
        plane: SketchPlane::zx(),
        axis: axis(0.0),
    };
    let swept = screw_sweep(section, P, sweep::ScrewExtent::Turns(0.3), tol()).unwrap();
    let column = |face, last: bool| -> Vec<[u64; 3]> {
        let fit = swept
            .body
            .face_surface(face)
            .unwrap()
            .approx()
            .unwrap()
            .fit();
        let (nu, nv) = fit.control_counts();
        let row = if last { nu - 1 } else { 0 };
        fit.control()[row * nv..(row + 1) * nv]
            .iter()
            .map(|p| [p.x, p.y, p.z].map(f64::to_bits))
            .collect()
    };
    // The outline starts in the middle of its crest, whose halves are fits.
    let walls: Vec<_> = fitted(&swept).map(|(face, _)| face).collect();
    assert_eq!(walls.len(), 5);
    for &face in &walls {
        let shares = |g: &&topo::FaceKey| column(face, true) == column(**g, false);
        assert_eq!(walls.iter().filter(shares).count(), 1);
    }
}

/// A body moved, and mirrored, is a screw's still: each wall keeps to the
/// screw that it states, whose hand a mirror turns over and a motion does
/// not, and the body holds its volume.
#[test]
fn a_screw_body_moves_and_mirrors() {
    let point = Point3::new(0.1, -0.2, 0.4);
    let across = topo::Reflection::across(point, Vec3::new(1.0, 2.0, 3.0), tol()).unwrap();
    let motion =
        geom_core::RigidMotion::squared(point, Vec3::new(2.0, -1.0, 2.0), Vec3::new(1.0, 1.0, 0.0));
    for (climb, mirrored) in [
        (2.0 * P, false),
        (-2.0 * P, false),
        (2.0 * P, true),
        (-2.0 * P, true),
    ] {
        let wire = box_at(5.0e-3, (P, P), SketchPlane::zx());
        let swept = beside(&wire, climb, 0.7).unwrap();
        let (what, body, hand) = if mirrored {
            let body = topo::mirror_body(&swept.body, &across, tol());
            ("mirrored", body.unwrap(), -1.0)
        } else {
            let body = topo::transform_rigid(&swept.body, &motion);
            ("moved", body.unwrap(), 1.0)
        };
        let image = ScrewSwept {
            body: topo::test_support::finished(what, body, tol()),
            ..swept
        };
        // Each wall is certified again here, off its own description.
        measures(what, &image, SPRING_TURN * 0.7);
        for (_, wall) in fitted(&image) {
            let screw = wall.screw().unwrap();
            assert_eq!(
                screw.screw.climb.to_bits(),
                (hand * climb).to_bits(),
                "{what}"
            );
        }
        topo::validate_geometric(&image.body, tol()).unwrap_or_else(|e| panic!("{what}: {e:?}"));
    }
}

/// **A chart's stretch is its walls' own**: no point of a wall runs faster
/// than its bound, and the bound is not far above the fastest.
#[test]
fn a_walls_stretch_bounds_its_partials() {
    let swept = spring::<f64>(1.0).unwrap();
    for (_, surface) in fitted(&swept) {
        let fit = surface.approx().unwrap().fit();
        let end = fit.knot_values_v().domain().1;
        let (mut u, mut v) = (0.0_f64, 0.0_f64);
        for i in 0..=30 {
            for j in 0..=60 {
                let jet = fit.ders(f64::from(i) / 30.0, end * f64::from(j) / 60.0);
                (u, v) = (u.max(jet.du.norm()), v.max(jet.dv.norm()));
            }
        }
        let read = geom_brep::chart_stretch_inf(surface);
        for (most, sup, inf) in [(u, read.sup_u, read.inf_u), (v, read.sup_v, read.inf_v)] {
            assert!(
                most <= sup * (1.0 + 1e-12) && sup <= 1.1 * most && inf <= most,
                "{most:e} in {inf:e}..{sup:e}"
            );
        }
    }
}

/// **The guard that the stages stand under fires**: a point against a solid
/// lists every cell of its walls, a screw's too.
#[test]
fn a_reader_of_a_screws_turns_is_seen() {
    let swept = spring::<f64>(1.0).unwrap();
    let band = geom_core::Band::linear(tol()).unwrap();
    let (read, general) = general_routes_of(|| {
        topo::point_in_solid(&swept.body, Point3::new(5.0, 5.0, 5.0), band, tol())
    });
    assert_eq!(read.unwrap(), topo::SolidContainment::Out);
    assert!(general.contains(&"a point against a solid"), "{general:?}");
}

/// **A section must itself be as wide as its walls need**: across the
/// circle of an arc that is most of one, and between the two corners of a
/// bead whose other arc is a short one, on a climb steep enough to lean the
/// gap away. No other pair of segments reads either.
#[test]
fn a_section_too_narrow_for_its_screw_is_refused() {
    let eps = tol().eps();
    let x = 2.0e-3;
    // Two arcs between two corners.
    let between = |a: Point2<f64>, over: Point2<f64>, b: Point2<f64>, back: Point2<f64>| {
        start(a)
            .arc_to(Via { q: over, p: b }, tol())
            .unwrap()
            .arc_to(Via { q: back, p: Start }, tol())
            .unwrap()
            .into()
    };
    // Neither arc of this one is half of its circle, and its corners stand
    // `tall` apart up the axis.
    let lens = |tall: f64| {
        let (half, bow) = (0.5 * tall, 0.3 * tall);
        between(
            p2(x, half),
            p2(x - bow, 0.0),
            p2(x, -half),
            p2(x + bow, 0.0),
        )
    };
    // Most of a circle of radius `r`, closed by an arc bowed into it between
    // corners `apart` side by side.
    let bead = |r: f64, apart: f64| {
        let half = 0.5 * apart;
        let foot = (r * r - half * half).sqrt();
        let sag = apart - (apart * apart - half * half).sqrt();
        between(
            p2(x - half, foot),
            p2(x, -r),
            p2(x + half, foot),
            p2(x, foot - sag),
        )
    };
    let made = |lp, climb: f64| {
        let profile = ConstructedProfile::new(SketchPlane::zx(), vec![lp])
            .validate(tol())
            .unwrap();
        beside(&profile, climb, 1.5e-3 / climb).map(drop)
    };
    // On this climb a gap up the axis leans to about an eightieth, which
    // takes both to under what the walls may stray by. The corners of the
    // second stand clear, as nothing leans a gap across the axis away.
    for (what, narrow) in [
        ("corners", lens(135.0 * eps)),
        ("circle", bead(65.0 * eps, 125.0 * eps)),
    ] {
        let e = made(narrow, 1.0).unwrap_err();
        assert!(
            matches!(
                &e,
                ScrewSweepError::TurnsMeet { turns: 0, segments: [x, y], .. } if x == y
            ),
            "{what}: {e:?}"
        );
    }
    made(lens(1.4e-3), 0.05).unwrap();
    made(bead(1.0e-3, 1.4e-3), 0.05).unwrap();
}

/// **What the walls stray by is taken off the gap**: turns apart by what
/// says "apart" of the screw's own walls, and by no more than one of the
/// two may stray, are not told apart, and past what both may they are.
#[test]
fn what_the_walls_stray_by_is_taken_off_the_gap() {
    let (eps, says) = (
        tol().eps(),
        geom_core::Band::linear(tol()).unwrap().escalate(),
    );
    let climb = 2.0 * P;
    // The walls stand nearer than the section by this, or a little less.
    let nearer = (1.0 + (climb / (TAU * 4.5e-3)).powi(2)).sqrt();
    let made = |gap: f64| {
        let wire = box_at(5.0e-3, (P, climb - gap), SketchPlane::zx());
        beside(&wire, climb, 1.2).map(drop)
    };
    let e = made((says + eps) * nearer).unwrap_err();
    assert!(
        matches!(
            e,
            ScrewSweepError::TurnsMeet { turns: 1, .. }
                | ScrewSweepError::TurnsUndecided { turns: 1, .. }
        ),
        "{e:?}"
    );
    made((says + 3.0 * eps) * nearer).unwrap();
}
