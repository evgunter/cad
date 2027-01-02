//! **A sweep keeps the frame it is handed.** A door is handed its
//! sketch plane as a rigid frame, and every direction it stores is that
//! frame turning a direction decided once in the sketch: a cap is its
//! station's frame, a line wall's normal is the frame turning its
//! segment's right normal, an arc wall's and a rim circle's `u_ref` the
//! frame turning the arc's radial, a strut the sweep's direction, and a
//! revolve's latitude circle the revolve's seam direction. Nothing is
//! fitted to the vertices the door placed, so over a parameter box a
//! datum the geometry holds fixed is stored fixed.
//!
//! Every row builds at `Sym<Interval>`, the scalar a drive replays a
//! leaf in: at a bare `Interval` a boxed input does not build at all,
//! since a vertex and the carrier through it are enclosed apart. A box
//! on a depth or on a frame's angle is macroscopic; a box on a profile
//! vertex is as narrow as a drive's leaves, which is where the profile's
//! own validation decides.
//!
//! Two kinds of row. The first holds the guarantee where the truth is
//! fixed across the box (a depth, a section's size, a profile's width,
//! a vertex's radius): the stored datum is exact to rounding, and a
//! cap's origin carries the depth's width and no other. The second
//! holds that a frame-derived datum is never narrower than the truth
//! where the truth varies (a sketch plane turned by a boxed angle, a
//! profile edge whose direction a boxed vertex sets, an arc whose
//! radial a boxed bulge sets): every member's `f64` build stores a
//! datum the box's enclosure contains.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::FRAC_PI_2;
use core::ops::Deref;

use geom::{Curve3, Surface};
use geom_core::sym::with_session;
use geom_core::test_support::RawEnds as _;
use geom_core::{
    Bounds, Decide, Interval, ParamSymbol, Point2, Point3, Real, RigidMotion, Sym, SymBudget, Tol,
    UnitVec3, Vec2, Vec3,
};
use profile::test_support::bulge_loop;
use profile::{
    ConstructedLoop, ConstructedProfile, Profile, ProfileLoop, RawLoop, SketchPlane,
    ValidatedProfile,
};
use sweep::{
    ExtrudeError, ExtrudeSide, Extruded, Extrusion, Revolution, RevolveAxis, RevolvedKind,
    SideWall, extrude, loft_body, revolve,
};
use topo::{Body, FaceKey};

fn tol() -> Tol {
    Tol::witness()
}

/// The box scalar.
type S = Sym<Interval>;

/// A parameter boxed to `[lo, hi]`.
fn boxed(id: u64, lo: f64, hi: f64) -> S {
    Sym::param(ParamSymbol::new(id), Interval::from_bounds(lo, hi))
}

/// A literal at the box scalar.
fn lit(x: f64) -> S {
    S::from_f64(x)
}

/// `f` inside a symbolic session.
fn in_session(f: impl FnOnce()) {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    with_session(budget, f);
}

/// Rounding, and nothing a box could add: a few ulps at unit scale.
const ROUNDING: f64 = 1e-14;

/// The half-width of a box on a profile vertex: a box the profile's
/// validation decides over (a drive bisects to such boxes), and three
/// orders past rounding, so a datum re-derived from boxed vertices reads
/// its width.
fn vertex_box() -> f64 {
    tol().eps() / 64.0
}

/// A parameter boxed to `centre ± vertex_box()`.
fn about(id: u64, centre: f64) -> S {
    boxed(id, centre - vertex_box(), centre + vertex_box())
}

fn width<T: Bounds>(x: T) -> f64 {
    x.hi() - x.lo()
}

/// Every component of `v` is exact to rounding.
fn assert_exact<T: Bounds>(what: &str, v: Vec3<T>) {
    for (axis, c) in [("x", v.x), ("y", v.y), ("z", v.z)] {
        assert!(
            width(c) <= ROUNDING,
            "{what}.{axis} is exact to rounding: [{}, {}]",
            c.lo(),
            c.hi()
        );
    }
}

/// `v` is a unit vector to rounding: exact, and of length 1.
fn assert_exact_unit<T: Bounds>(what: &str, v: Vec3<T>) {
    assert_exact(what, v);
    let n = v.norm();
    assert!(
        n.lo() >= 1.0 - ROUNDING && n.hi() <= 1.0 + ROUNDING,
        "{what} has length 1: [{}, {}]",
        n.lo(),
        n.hi()
    );
}

/// A face's plane: origin, normal, `u_ref`.
fn plane<T: Real>(body: &Body<T>, face: FaceKey) -> (Point3<T>, Vec3<T>, Vec3<T>) {
    match body.face_surface(face).expect("a live face") {
        Surface::Plane { frame } => {
            let (origin, normal, u_ref) = (frame.origin(), frame.axis(), frame.u_ref());
            (origin, normal, u_ref)
        }
        other => panic!("a plane, got {other:?}"),
    }
}

fn p<T: Real>(x: f64, y: f64) -> Point2<T> {
    Point2::new(T::from_f64(x), T::from_f64(y))
}

/// The unit square, with corner `(1, 1)` at `(1, h)` and the edge
/// leaving it bulged by `bulge` (zero: a line).
fn quad<T: geom_core::Decide>(h: T, bulge: T) -> ProfileLoop<T> {
    let z = T::zero;
    bulge_loop(vec![
        (p(0.0, 0.0), z()),
        (p(1.0, 0.0), z()),
        (Point2::new(T::one(), h), bulge),
        (p(0.0, 1.0), z()),
    ])
}

fn slab<T: Decide + topo::AtRestPolicy>(
    plane: SketchPlane<T>,
    lp: ProfileLoop<T>,
    depth: T,
) -> Extruded<T> {
    let profile = Profile::new(plane, vec![lp]).validate(tol()).unwrap();
    let side = ExtrudeSide::Along;
    extrude(&profile, Extrusion::straight(depth, side), tol()).expect("the slab extrudes")
}

/// **A slab whose depth carries a box stores exact caps and walls**: the
/// caps' normals and `u_ref`s and the walls' normals and `u_ref`s are
/// exact to rounding. The top cap's origin carries the depth's width on
/// its normal coordinate and nothing on the others; a wall's origin, the
/// middle of the wall, carries half of it on the same coordinate (half
/// the sweep) and nothing on the others.
fn the_slab_is_exact<T: Decide + topo::AtRestPolicy + Bounds>(lane: &str, depth: T)
where
    T::Finished: Deref<Target = Body<T>>,
{
    let built = slab(SketchPlane::xy(), quad(T::one(), T::zero()), depth);
    let body: &Body<T> = &built.body;
    for (name, face) in [
        ("top", built.regions[0].top),
        ("bottom", built.regions[0].bottom),
    ] {
        let (origin, normal, u_ref) = plane(body, face);
        assert_exact_unit(&format!("{lane} {name} cap normal"), normal);
        assert_exact_unit(&format!("{lane} {name} cap u_ref"), u_ref);
        assert!(
            width(origin.x) <= ROUNDING && width(origin.y) <= ROUNDING,
            "{lane} {name} cap origin is exact in the plane: {origin:?}"
        );
        let expect = if name == "top" { width(depth) } else { 0.0 };
        assert!(
            (width(origin.z) - expect).abs() <= ROUNDING,
            "{lane} {name} cap origin carries the depth's width ({expect}) and no other: [{}, {}]",
            origin.z.lo(),
            origin.z.hi()
        );
    }
    for wall in &built.walls[0] {
        let (origin, normal, u_ref) = plane(body, wall.face);
        assert_exact_unit(&format!("{lane} wall {:?} normal", wall.face), normal);
        assert_exact_unit(&format!("{lane} wall {:?} u_ref", wall.face), u_ref);
        assert!(
            width(origin.x) <= ROUNDING && width(origin.y) <= ROUNDING,
            "{lane} wall {:?} origin is exact across the sweep: {origin:?}",
            wall.face
        );
        assert!(
            (width(origin.z) - 0.5 * width(depth)).abs() <= ROUNDING,
            "{lane} wall {:?} origin, the wall's middle, carries half the depth's width: [{}, {}]",
            wall.face,
            origin.z.lo(),
            origin.z.hi()
        );
    }
}

#[test]
fn a_slab_over_a_depth_box_stores_exact_caps_and_walls() {
    in_session(|| the_slab_is_exact("Sym<Interval>", boxed(0x5f1a, 0.95, 1.05)));
}

/// A square of half-width `a` about the sketch origin.
fn square<T: geom_core::Decide>(a: T) -> ProfileLoop<T> {
    let z = T::zero;
    let m = T::zero() - a;
    bulge_loop(vec![
        (Point2::new(m, m), z()),
        (Point2::new(a, m), z()),
        (Point2::new(a, a), z()),
        (Point2::new(m, a), z()),
    ])
}

/// **A loft's caps are its end sections' frames**: over a box on the
/// sections' size, both caps' normals and `u_ref`s are exact and their
/// origins are the planes' origins.
#[test]
fn a_lofts_caps_over_a_section_box_are_its_end_frames() {
    in_session(|| {
        let a = about(0x10f7, 1.0);
        let places = [
            SketchPlane::<S>::xy(),
            SketchPlane::xy_at(Point3::new(lit(0.0), lit(0.0), lit(1.0))),
        ];
        let lofted = loft_body(
            &[vec![square(a)], vec![square(a)]],
            &places,
            &sweep::LoftMatch::InOrder,
            1,
            tol(),
        )
        .expect("the boxed prism lofts");
        for (name, face, z) in [("bottom", lofted.bottom, 0.0), ("top", lofted.top, 1.0)] {
            let (origin, normal, u_ref) = plane(&lofted.body, face);
            assert_exact_unit(&format!("loft {name} cap normal"), normal);
            assert_exact_unit(&format!("loft {name} cap u_ref"), u_ref);
            assert_exact(
                &format!("loft {name} cap origin"),
                origin - Point3::origin(),
            );
            assert!(
                origin.z.lo() <= z && z <= origin.z.hi(),
                "loft {name} cap origin is its plane's"
            );
        }
    });
}

/// The rectangle `[1, 1 + a] × [0, 1]`.
fn band<T: geom_core::Decide>(a: T) -> ProfileLoop<T> {
    let z = T::zero;
    let far = T::one() + a;
    bulge_loop(vec![
        (p(1.0, 0.0), z()),
        (Point2::new(far, T::zero()), z()),
        (Point2::new(far, T::one()), z()),
        (p(1.0, 1.0), z()),
    ])
}

/// The sketch's `y` axis.
fn y_axis<T: Real>() -> RevolveAxis<T> {
    RevolveAxis {
        origin: p(0.0, 0.0),
        dir: Vec2::new(T::zero(), T::one()),
    }
}

/// **A partial revolve's caps are its stations' frames, and its
/// latitude circles aim along its seam**: over a box on the profile's
/// width, both caps' normals and `u_ref`s are exact to rounding (the end
/// station's turned by a quarter turn), and every latitude circle's
/// `u_ref` is a unit vector exact to rounding.
#[test]
fn a_partial_revolves_caps_and_latitudes_over_a_width_box_are_exact() {
    in_session(|| {
        let profile = Profile::new(SketchPlane::<S>::xy(), vec![band(about(0x2e1, 0.5))])
            .validate(tol())
            .unwrap();
        let revolved = revolve(
            &profile,
            y_axis(),
            Revolution::Partial(lit(FRAC_PI_2)),
            tol(),
        )
        .expect("the boxed band revolves a quarter turn");
        let RevolvedKind::Partial { caps, .. } = &revolved.kind else {
            panic!("a partial revolve has caps")
        };
        for (name, face) in [("start", caps[0].start), ("end", caps[0].end)] {
            let (_, normal, u_ref) = plane(&revolved.body, face);
            assert_exact_unit(&format!("revolve {name} cap normal"), normal);
            assert_exact_unit(&format!("revolve {name} cap u_ref"), u_ref);
        }
        assert_latitudes_exact("partial revolve", &revolved.body, &revolved.rims);
    });
}

/// **A full revolve's latitude circles aim along its seam**, over the
/// same box.
#[test]
fn a_full_revolves_latitudes_over_a_width_box_are_exact() {
    in_session(|| {
        let profile = Profile::new(SketchPlane::<S>::xy(), vec![band(about(0x2e2, 0.5))])
            .validate(tol())
            .unwrap();
        let revolved = revolve(&profile, y_axis(), Revolution::Full, tol())
            .expect("the boxed band revolves whole");
        assert_latitudes_exact("full revolve", &revolved.body, &revolved.rims);
    });
}

/// **A circle revolved part way has a latitude at its one vertex**,
/// whose `u_ref` is the seam turned to the far station: exact to
/// rounding over a box on the circle's centre.
#[test]
fn a_revolved_circles_latitude_over_a_centre_box_is_exact() {
    in_session(|| {
        let c = about(0x2e3, 2.0);
        let circle: ProfileLoop<S> = RawLoop::new([(
            Point2::new(c + lit(0.5), lit(0.0)),
            profile::Segment::Arc(geom_core::Arc2 {
                centre: Point2::new(c, lit(0.0)),
                radius: lit(0.5),
                sweep: lit(core::f64::consts::TAU),
            }),
        )]);
        let profile = Profile::new(SketchPlane::<S>::xy(), vec![circle])
            .validate(tol())
            .unwrap();
        let revolved = revolve(
            &profile,
            y_axis(),
            Revolution::Partial(lit(FRAC_PI_2)),
            tol(),
        )
        .expect("the boxed circle revolves a quarter turn");
        assert_latitudes_exact("revolved circle", &revolved.body, &revolved.rims);
    });
}

fn assert_latitudes_exact(what: &str, body: &Body<S>, rims: &[Vec<Option<topo::EdgeKey>>]) {
    let mut seen = 0;
    for rim in rims.iter().flatten().flatten() {
        let carrier = body
            .edge(*rim)
            .and_then(topo::EdgeView::certified)
            .expect("a carried rim")
            .carrier();
        let circle = carrier.as_circle().expect("a latitude is a circle");
        assert_exact_unit(
            &format!("{what} latitude {rim:?} u_ref"),
            circle.frame().u_ref(),
        );
        seen += 1;
    }
    assert!(seen > 0, "{what} has latitude circles");
}

/// Samples across `[lo, hi]`: both ends and three points between.
fn members(lo: f64, hi: f64) -> [f64; 5] {
    [0.0, 0.25, 0.5, 0.75, 1.0].map(|s| lo + (hi - lo) * s)
}

/// The stored datum of a face, at either scalar: a plane's normal and
/// `u_ref`, or a cylinder's axis and `u_ref`.
fn datum<T: Real>(body: &Body<T>, face: FaceKey) -> [Vec3<T>; 2] {
    match body.face_surface(face).expect("a live face") {
        Surface::Plane { frame, .. } => {
            let (normal, u_ref) = (frame.axis(), frame.u_ref());
            [normal, u_ref]
        }
        Surface::Cylinder { frame, .. } => {
            let (axis, u_ref) = (frame.axis(), frame.u_ref());
            [axis, u_ref]
        }
        other => panic!("a plane or a cylinder, got {other:?}"),
    }
}

/// The faces of an extrusion: top, bottom, then the walls in order.
fn faces<T: topo::AtRestPolicy>(e: &Extruded<T>) -> Vec<FaceKey> {
    [e.regions[0].top, e.regions[0].bottom]
        .into_iter()
        .chain(e.walls[0].iter().map(|w| w.face))
        .collect()
}

/// Every face of `boxed` (top, bottom, walls in order) against the same
/// face of each member's `f64` build: the box's enclosure contains every
/// member's datum to a few ulps ([`assert_holds`]). Where the truth
/// varies (`tight` is set), somewhere it varies by more than the
/// narrowest box here, and every enclosure is no wider than the truth
/// needs plus today's named width ([`assert_tight`]), so the row goes red
/// when an enclosure degrades as well as when it stops containing.
fn assert_holds_its_members(
    what: &str,
    boxed: &Extruded<S>,
    members: impl IntoIterator<Item = Extruded<f64>>,
    tight: Option<(f64, f64)>,
) {
    let varies = tight.is_some();
    let held: Vec<[Vec3<S>; 2]> = faces(boxed)
        .into_iter()
        .map(|f| datum(&boxed.body, f))
        .collect();
    let mut spread = 0.0_f64;
    let mut first: Option<Vec<[Vec3<f64>; 2]>> = None;
    let mut all: Vec<Vec<[Vec3<f64>; 2]>> = Vec::new();
    for member in members {
        let got: Vec<[Vec3<f64>; 2]> = faces(&member)
            .into_iter()
            .map(|f| datum(&member.body, f))
            .collect();
        assert_eq!(got.len(), held.len(), "{what}: one face per face");
        for (i, (h, m)) in held.iter().zip(&got).enumerate() {
            assert_holds(&format!("{what} face {i} normal"), h[0], m[0]);
            assert_holds(&format!("{what} face {i} u_ref"), h[1], m[1]);
        }
        all.push(got.clone());
        if let Some(f) = &first {
            for (a, b) in f.iter().zip(&got) {
                spread = spread.max((a[0] - b[0]).norm()).max((a[1] - b[1]).norm());
            }
        } else {
            first = Some(got);
        }
    }
    assert!(
        !varies || spread > vertex_box(),
        "{what}: the truth varies across the box ({spread:e}), so the row reads a width"
    );
    if let Some(width_over_truth) = tight {
        for (i, h) in held.iter().enumerate() {
            for (k, name) in [(0, "normal"), (1, "u_ref")] {
                let ms: Vec<Vec3<f64>> = all.iter().map(|m| m[i][k]).collect();
                assert_tight(
                    &format!("{what} face {i} {name}"),
                    h[k],
                    &ms,
                    width_over_truth,
                );
            }
        }
    }
}

fn turned<T: Real>(angle: T) -> SketchPlane<T> {
    SketchPlane::from_frame(RigidMotion::rotation(UnitVec3::exact_x(), angle).unwrap())
}

/// **A sketch plane turned by a boxed angle**: every face's direction
/// turns with it, and the stored enclosure holds every member's.
#[test]
fn a_frame_turned_by_a_boxed_angle_stores_every_members_direction() {
    let (lo, hi) = (0.3, 0.32);
    let members = members(lo, hi).map(|angle| slab(turned(angle), quad(1.0, 0.0), 1.0));
    in_session(|| {
        let boxed_slab = slab(
            turned(boxed(0x7a1, lo, hi)),
            quad(lit(1.0), lit(0.0)),
            lit(1.0),
        );
        assert_holds_its_members("a turned plane", &boxed_slab, members, Some((0.01, 1.25)));
    });
}

/// **A profile edge whose direction a boxed vertex sets**: the wall's
/// normal and chart direction vary with it, and the stored enclosure
/// holds every member's.
#[test]
fn a_wall_whose_edge_turns_with_a_boxed_vertex_stores_every_members_direction() {
    let (lo, hi) = (1.0 - vertex_box(), 1.0 + vertex_box());
    let members = members(lo, hi).map(|h| slab(SketchPlane::xy(), quad(h, 0.0), 1.0));
    in_session(|| {
        let boxed_slab = slab(
            SketchPlane::xy(),
            quad(boxed(0x7a2, lo, hi), lit(0.0)),
            lit(1.0),
        );
        assert_holds_its_members(
            "a turned edge",
            &boxed_slab,
            members,
            Some((vertex_box(), 4.25)),
        );
    });
}

/// **An arc whose radial a boxed bulge sets**: the cylinder's `u_ref`
/// varies with it, and the stored enclosure holds every member's.
#[test]
fn an_arc_wall_whose_radial_turns_with_a_boxed_bulge_stores_every_members_direction() {
    let (lo, hi) = (0.25 - vertex_box(), 0.25 + vertex_box());
    let members = members(lo, hi).map(|b| slab(SketchPlane::xy(), quad(1.0, b), 1.0));
    in_session(|| {
        let boxed_slab = slab(
            SketchPlane::xy(),
            quad(lit(1.0), boxed(0x7a3, lo, hi)),
            lit(1.0),
        );
        assert_holds_its_members(
            "a turned arc",
            &boxed_slab,
            members,
            Some((vertex_box(), 11.0)),
        );
    });
}

/// The rectangle `[0, w] × [0, 1]`.
fn rect<T: geom_core::Decide>(w: T) -> ProfileLoop<T> {
    let z = T::zero;
    bulge_loop(vec![
        (p(0.0, 0.0), z()),
        (Point2::new(w, T::zero()), z()),
        (Point2::new(w, T::one()), z()),
        (p(0.0, 1.0), z()),
    ])
}

/// **A slab whose width carries a box stores every face's frame
/// exact**: the caps, and all four walls' normals and `u_ref`s, exact
/// unit vectors, in an eager session; the enclosure holds every
/// member's normal. The fixture is a table (`bulge_loop`), so every
/// side's stride is the one validation mints: the axis wherever the
/// tier proves the other component zero (`0 − 0` and `1 − 1` as
/// literals, and the moving side `(W, 0) → (W, 1)`'s `W − W` as an
/// identity), and the walls read it through the frame. Red when the
/// line wall reads its chord again (`extrude::side_surface` turned onto
/// `b − a` over its own length): the three walls the box moves then
/// store the box's width in the sketch plane. The box is a leaf's, as
/// for every profile-vertex box here.
#[test]
fn a_slab_over_a_width_box_stores_its_fixed_faces_exact_and_holds_the_moving_walls() {
    let (lo, hi) = (1.0 - vertex_box(), 1.0 + vertex_box());
    let members = members(lo, hi).map(|w| slab(SketchPlane::xy(), rect(w), 1.0));
    in_session(|| {
        let boxed_slab = slab(SketchPlane::xy(), rect(boxed(0x3a1, lo, hi)), lit(1.0));
        let body: &Body<S> = &boxed_slab.body;
        for (name, face) in [
            ("top", boxed_slab.regions[0].top),
            ("bottom", boxed_slab.regions[0].bottom),
        ] {
            let (_, normal, u_ref) = plane(body, face);
            assert_exact_unit(&format!("width box {name} cap normal"), normal);
            assert_exact_unit(&format!("width box {name} cap u_ref"), u_ref);
        }
        let walls = &boxed_slab.walls[0];
        let (_, fixed, _) = plane(body, walls[3].face);
        assert_exact_unit("width box wall x = 0 normal", fixed);
        for (k, wall) in walls[..3].iter().enumerate() {
            let (_, moving, u_ref) = plane(body, wall.face);
            assert_exact_unit(&format!("width box moving wall {k} normal"), moving);
            assert_exact_unit(&format!("width box moving wall {k} u_ref"), u_ref);
        }
        assert_holds_its_members("a width box", &boxed_slab, members, None);
    });
}

// ---- The doors' other boxes, and rows that go red when an enclosure
// degrades. ----

/// How far a member may sit outside the stored enclosure: a few ulps
/// of a unit-scale datum. It is below every spread a row reads (the
/// narrowest, a profile-vertex box at ε = 1e-12, is 1.6e-14), so an
/// enclosure that kept only its middle misses the box's ends and goes
/// red.
const CONTAIN: f64 = 4.0 * f64::EPSILON;

/// `member` lies in `held`, componentwise, to [`CONTAIN`].
fn assert_holds(what: &str, held: Vec3<S>, member: Vec3<f64>) {
    for (axis, h, m) in [
        ("x", held.x, member.x),
        ("y", held.y, member.y),
        ("z", held.z, member.z),
    ] {
        assert!(
            h.lo() - CONTAIN <= m && m <= h.hi() + CONTAIN,
            "{what}.{axis}: the member's {m} lies in the stored [{}, {}]",
            h.lo(),
            h.hi()
        );
    }
}

/// How much wider than the truth's spread an enclosure may be before a
/// row calls it degraded, before any width the row names.
const SLACK: f64 = 2.0;

/// One component of a held vector: its name, its enclosure, and how a
/// member's `f64` value reads it.
type Component = (&'static str, S, fn(&Vec3<f64>) -> f64);

/// **The enclosure is no wider than the truth needs, or than today's
/// named width**: componentwise, the stored width is at most [`SLACK`]
/// times the members' spread, plus `width_over_truth.1` half-widths of
/// the box (`width_over_truth.0`), plus rounding. So a row goes red when
/// an enclosure widens, not only when it stops containing.
///
/// The second term is what a row measures today beyond its truth, as a
/// multiple of its box's half-width, which is the same at every ε row.
/// Two mechanisms put it there, neither this unit's:
/// - a sketch plane turned by a boxed angle stores its first axis
///   `[0.99, 1.01]`, though a rotation about `x` fixes `x`
///   (`work/scalar/a-rotation-about-an-exact-axis-widens-the-axis-it-turns-about.md`):
///   1.22 half-widths on the turned plane, 0.44 on the tilted loft;
/// - a profile edge or arc whose direction a boxed vertex sets divides
///   that vertex's difference by its own length in the sketch, once
///   (`swept::sketch_vector` and `sketch_chord`, which read the
///   segment's points, not the direction its kind records): 4.0
///   half-widths on the edge, 10.7 on the arc.
///
/// Each row's factor is that measurement rounded up by a few percent.
fn assert_tight(what: &str, held: Vec3<S>, members: &[Vec3<f64>], width_over_truth: (f64, f64)) {
    let comps: [Component; 3] = [
        ("x", held.x, |v| v.x),
        ("y", held.y, |v| v.y),
        ("z", held.z, |v| v.z),
    ];
    for (axis, h, pick) in comps {
        let (lo, hi) = members
            .iter()
            .map(pick)
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| {
                (lo.min(v), hi.max(v))
            });
        let truth = hi - lo;
        let ceiling = SLACK * truth + width_over_truth.0 * width_over_truth.1 + ROUNDING;
        assert!(
            width(h) <= ceiling,
            "{what}.{axis}: the stored width {:e} is within {SLACK}× the truth's spread \
             {truth:e} plus {} box half-widths ({:e}): the enclosure degraded",
            width(h),
            width_over_truth.1,
            width_over_truth.0
        );
    }
}

/// [`assert_holds`] and [`assert_tight`] over one stored direction and
/// its members.
fn assert_encloses(what: &str, held: Vec3<S>, members: &[Vec3<f64>], width_over_truth: (f64, f64)) {
    for m in members {
        assert_holds(what, held, *m);
    }
    assert_tight(what, held, members, width_over_truth);
}

/// A quarter turn about the sketch `y` axis by `angle`, partial.
fn quarter<T: Decide + topo::AtRestPolicy>(
    plane: SketchPlane<T>,
    lp: ProfileLoop<T>,
    angle: T,
) -> Result<sweep::Revolved<T>, sweep::RevolveError> {
    let profile = Profile::new(plane, vec![lp]).validate(tol()).unwrap();
    revolve(&profile, y_axis(), Revolution::Partial(angle), tol())
}

/// A partial revolve's end cap and its latitudes' `u_ref`s, in order.
fn far_station<T: Real + topo::AtRestPolicy>(r: &sweep::Revolved<T>) -> Vec<Vec3<T>>
where
    T::Finished: Deref<Target = Body<T>>,
{
    let RevolvedKind::Partial { caps, .. } = &r.kind else {
        panic!("a partial revolve has caps")
    };
    let body: &Body<T> = &r.body;
    let (_, normal, u_ref) = plane(body, caps[0].end);
    let mut out = vec![normal, u_ref];
    for rim in r.rims.iter().flatten().flatten() {
        let carrier = body
            .edge(*rim)
            .and_then(topo::EdgeView::certified)
            .expect("a carried rim")
            .carrier();
        out.push(
            carrier
                .as_circle()
                .expect("a latitude is a circle")
                .frame()
                .u_ref(),
        );
    }
    out
}

/// **A revolve's angle carries a box: the far station turns with it.**
/// Over a leaf-narrow box on the angle the end cap's normal and `u_ref`
/// and every latitude's `u_ref` hold every member's and are no wider
/// than the truth's spread allows. Over a macroscopic box the revolve
/// refuses at the far rims' endpoint pin (check 3): a rim's carrier end
/// and its far vertex reach the turned point by two routes through the
/// box's angle, so their distance reads the angle's width, today's
/// truth (`work/onehome/an-arc-on-a-turned-plane-misses-its-own-vertex-at-check-3-over-the-box.md`
/// is the same class on a turned plane).
#[test]
fn a_revolves_far_station_turns_with_a_boxed_angle() {
    let (lo, hi) = (1.0 - vertex_box(), 1.0 + vertex_box());
    let members: Vec<Vec<Vec3<f64>>> = members(lo, hi)
        .iter()
        .map(|&a| far_station(&quarter(SketchPlane::xy(), band(0.5), a).unwrap()))
        .collect();
    in_session(|| {
        let r = quarter(SketchPlane::<S>::xy(), band(lit(0.5)), boxed(0x9a1, lo, hi))
            .expect("a leaf-narrow angle box revolves");
        let held = far_station(&r);
        assert_eq!(held.len(), members[0].len(), "one datum per datum");
        for (i, h) in held.iter().enumerate() {
            let ms: Vec<Vec3<f64>> = members.iter().map(|m| m[i]).collect();
            assert_encloses(
                &format!("far station datum {i}"),
                *h,
                &ms,
                (vertex_box(), 0.0),
            );
        }
        let wide = quarter(
            SketchPlane::<S>::xy(),
            band(lit(0.5)),
            boxed(0x9a2, 1.0, 1.02),
        );
        let err = format!("{:?}", wide.expect_err("a macroscopic angle box refuses"));
        assert!(
            err.contains("EndpointEnd") || err.contains("EndpointStart"),
            "it refuses at check 3's endpoint pin: {err}"
        );
    });
}

/// A loft from a square on the floor to a smaller one on a plane tilted
/// by `tilt` about `x` and raised 1.5.
fn tilted_loft<T: Decide + topo::AtRestPolicy>(tilt: T) -> sweep::Lofted<T> {
    let lit = T::from_f64;
    let top = SketchPlane::from_frame(
        RigidMotion::rotation(UnitVec3::exact_x(), tilt)
            .unwrap()
            .translated(Vec3::new(T::zero(), T::zero(), lit(1.5)))
            .unwrap(),
    );
    loft_body(
        &[vec![square(T::one())], vec![square(lit(0.6))]],
        &[SketchPlane::xy(), top],
        &sweep::LoftMatch::InOrder,
        1,
        tol(),
    )
    .expect("the tilted loft builds")
}

/// **A loft's placement carries a box: its top cap is that frame.** Over
/// a box on the top section's tilt, the bottom cap stays exact and the
/// top cap's normal and `u_ref` hold every member's and are no wider
/// than the truth's spread allows.
#[test]
fn a_lofts_top_cap_turns_with_a_boxed_placement() {
    let (lo, hi) = (0.10, 0.12);
    let members: Vec<[Vec3<f64>; 2]> = members(lo, hi)
        .iter()
        .map(|&t| {
            let l = tilted_loft(t);
            let (_, n, u) = plane(&l.body, l.top);
            [n, u]
        })
        .collect();
    in_session(|| {
        let l = tilted_loft(boxed(0x9b1, lo, hi));
        let (_, n, u) = plane(&l.body, l.bottom);
        assert_exact_unit("boxed loft bottom cap normal", n);
        assert_exact_unit("boxed loft bottom cap u_ref", u);
        let (_, n, u) = plane(&l.body, l.top);
        let ns: Vec<Vec3<f64>> = members.iter().map(|m| m[0]).collect();
        let us: Vec<Vec3<f64>> = members.iter().map(|m| m[1]).collect();
        assert_encloses("boxed loft top cap normal", n, &ns, (0.01, 0.5));
        assert_encloses("boxed loft top cap u_ref", u, &us, (0.01, 0.5));
        assert!(
            width(n.y).max(width(n.z)) > 1e-3,
            "the tilt's box turns the top cap"
        );
    });
}

/// **Two parameters at once**: a slab on a plane turned by a boxed angle,
/// extruded a boxed depth. Every face's normal and `u_ref` hold every
/// member's on a 3 × 3 grid of the box and are no wider than the truth
/// needs, and the top cap's origin holds every member's.
#[test]
fn a_slab_over_a_two_parameter_box_holds_every_member() {
    let ((alo, ahi), (dlo, dhi)) = ((0.3, 0.32), (0.95, 1.05));
    let grid: Vec<(f64, f64)> = [alo, 0.5 * (alo + ahi), ahi]
        .into_iter()
        .flat_map(|a| [dlo, 1.0, dhi].map(|d| (a, d)))
        .collect();
    let members: Vec<Extruded<f64>> = grid
        .iter()
        .map(|&(a, d)| slab(turned(a), quad(1.0, 0.0), d))
        .collect();
    in_session(|| {
        let b = slab(
            turned(boxed(0x9c1, alo, ahi)),
            quad(lit(1.0), lit(0.0)),
            boxed(0x9c2, dlo, dhi),
        );
        let held: Vec<[Vec3<S>; 2]> = faces(&b).into_iter().map(|f| datum(&b.body, f)).collect();
        for (i, h) in held.iter().enumerate() {
            for (k, hk) in h.iter().enumerate() {
                let ms: Vec<Vec3<f64>> = members
                    .iter()
                    .map(|m| datum(&m.body, faces(m)[i])[k])
                    .collect();
                assert_encloses(
                    &format!("two-parameter face {i} datum {k}"),
                    *hk,
                    &ms,
                    (0.01, 1.25),
                );
            }
        }
        let (origin, _, _) = plane(&b.body, b.regions[0].top);
        for m in &members {
            let (o, _, _) = plane(&m.body, m.regions[0].top);
            assert_holds(
                "two-parameter top origin",
                origin - Point3::origin(),
                o - Point3::origin(),
            );
        }
    });
}

/// A unit-square slab extruded along `v`, at either scalar.
fn along_vector<T: Decide + topo::AtRestPolicy>(v: Vec3<T>) -> Extruded<T> {
    let profile = Profile::new(SketchPlane::<T>::xy(), vec![quad(T::one(), T::zero())])
        .validate(tol())
        .unwrap();
    extrude(&profile, Extrusion::Vector(v), tol()).expect("an admitted vector extrudes")
}

/// **A slab along a boxed vector normal to its sketch stores exact caps
/// and exact walls.** Along `(0, 0, [0.95, 1.05])` the vector's length
/// moves and nothing else: the door sweeps along the signed sketch
/// normal leaned by the vector's in-plane part per unit of its rise,
/// which is zero here, so every wall is the sketch frame turned, as on
/// the depth arm, and every member's wall lies in it.
#[test]
fn a_slab_along_a_boxed_vector_stores_exact_caps_and_walls() {
    let (lo, hi) = (0.95, 1.05);
    let members: Vec<Extruded<f64>> = members(lo, hi)
        .iter()
        .map(|&z| along_vector(Vec3::new(0.0, 0.0, z)))
        .collect();
    in_session(|| {
        let b = along_vector(Vec3::new(lit(0.0), lit(0.0), boxed(0x9d1, lo, hi)));
        for (name, face) in [("top", b.regions[0].top), ("bottom", b.regions[0].bottom)] {
            let (_, n, u) = plane(&b.body, face);
            assert_exact_unit(&format!("vector {name} cap normal"), n);
            assert_exact_unit(&format!("vector {name} cap u_ref"), u);
        }
        for (i, wall) in b.walls[0].iter().enumerate() {
            let (_, n, u) = plane(&b.body, wall.face);
            assert_exact_unit(&format!("vector wall {i} normal"), n);
            assert_exact_unit(&format!("vector wall {i} u_ref"), u);
            for m in &members {
                let (_, mn, _) = plane(&m.body, m.walls[0][i].face);
                assert_holds(&format!("vector wall {i} normal"), n, mn);
            }
        }
    });
}

/// **A slab along a boxed vector that leans stores the lean's own width
/// on the walls it tilts, and no more.** Along `(ε/2, 0, [0.95, 1.05])`
/// (admitted: its in-plane part is under ε) the lean per unit of rise is
/// `ε/(2z)`, so the two walls whose normal is `±x` tilt about their own
/// direction by an angle that moves with `z`: their normals' `z`
/// component spans about `ε/2 · (1/0.95 − 1/1.05)` over the box, the
/// truth's own spread, and the stored enclosure holds every member's
/// within [`SLACK`] of it. The two walls whose normal is `±y` hold the
/// lean in their plane, so they are exact, and every wall's `u_ref`, the
/// axis the tilt turns about, is exact.
#[test]
fn a_slab_along_a_boxed_leaning_vector_stores_its_tilt_and_no_more() {
    let (lo, hi) = (0.95, 1.05);
    let lean = 0.5 * tol().eps();
    let members: Vec<Extruded<f64>> = members(lo, hi)
        .iter()
        .map(|&z| along_vector(Vec3::new(lean, 0.0, z)))
        .collect();
    in_session(|| {
        let b = along_vector(Vec3::new(lit(lean), lit(0.0), boxed(0x9d2, lo, hi)));
        for (name, face) in [("top", b.regions[0].top), ("bottom", b.regions[0].bottom)] {
            let (_, n, u) = plane(&b.body, face);
            assert_exact_unit(&format!("leaning {name} cap normal"), n);
            assert_exact_unit(&format!("leaning {name} cap u_ref"), u);
        }
        let mut tilted = 0;
        for (i, wall) in b.walls[0].iter().enumerate() {
            let (_, n, u) = plane(&b.body, wall.face);
            assert_exact_unit(&format!("leaning wall {i} u_ref"), u);
            let ms: Vec<Vec3<f64>> = members
                .iter()
                .map(|m| plane(&m.body, m.walls[0][i].face).1)
                .collect();
            if ms[0].x.abs() > 0.5 {
                tilted += 1;
                assert_encloses(&format!("leaning wall {i} normal"), n, &ms, (0.0, 0.0));
                let spread = ms.iter().map(|m| m.z).fold(f64::NEG_INFINITY, f64::max)
                    - ms.iter().map(|m| m.z).fold(f64::INFINITY, f64::min);
                assert!(
                    spread > 0.0,
                    "leaning wall {i}: the members' tilt moves with the rise, or the row \
                     reads nothing"
                );
            } else {
                assert_exact_unit(&format!("leaning wall {i} normal"), n);
                for m in &ms {
                    assert_holds(&format!("leaning wall {i} normal"), n, *m);
                }
            }
        }
        assert_eq!(tilted, 2, "the lean tilts the two walls facing along it");
    });
}

// ---- The vector arm off the unit square (the review of PR 9690): a
// profile with no edge along a sketch axis and a loop of each winding,
// a vector on either side of the plane leaning in both sketch
// coordinates, the struts, and a plane no axis of which is a world
// axis. ----

/// A quad and a hole in it, neither with an edge along a sketch axis,
/// so a lean in either coordinate tilts every wall; the hole is wound
/// against the quad.
const SKEW: [[(f64, f64); 4]; 2] = [
    [(0.0, 0.0), (2.0, 0.0), (2.5, 1.5), (0.3, 2.0)],
    [(0.8, 0.6), (0.9, 1.1), (1.3, 1.2), (1.4, 0.7)],
];

/// The holed skew quad on `plane`. `flipped` writes both loops the other
/// way round.
fn skew<T: geom::StoresFoot>(plane: SketchPlane<T>, flipped: bool) -> ValidatedProfile<T> {
    let loops = SKEW
        .iter()
        .map(|corners| {
            let mut chain: Vec<_> = corners.iter().map(|&(x, y)| (p(x, y), T::zero())).collect();
            if flipped {
                chain.reverse();
            }
            bulge_loop(chain)
        })
        .collect();
    Profile::new(plane, loops).validate(tol()).unwrap()
}

/// [`skew`] extruded along the plane's frame turning `local`: a vector
/// written in sketch coordinates.
fn skew_along<T: Decide + topo::AtRestPolicy>(
    plane: SketchPlane<T>,
    flipped: bool,
    local: Vec3<T>,
) -> Result<Extruded<T>, ExtrudeError> {
    let v = plane.frame().transform_vec(local);
    extrude(&skew(plane, flipped), Extrusion::Vector(v), tol())
}

/// A disc of two arcs on `plane`, extruded as [`skew_along`]'s quad.
fn disc_along<T: Decide + topo::AtRestPolicy>(
    plane: SketchPlane<T>,
    local: Vec3<T>,
) -> Result<Extruded<T>, ExtrudeError> {
    let v = plane.frame().transform_vec(local);
    let disc = bulge_loop(vec![(p(-1.0, 0.0), T::one()), (p(1.0, 0.0), T::one())]);
    let profile = Profile::new(plane, vec![disc]).validate(tol()).unwrap();
    extrude(&profile, Extrusion::Vector(v), tol())
}

/// A wall's stored normal and `u_ref`, and the stored direction of the
/// strut it begins at.
fn wall_and_strut<T: Real>(body: &Body<T>, wall: &SideWall) -> [Vec3<T>; 3] {
    let (_, normal, u_ref) = plane(body, wall.face);
    let edge = body.get_edge(wall.strut).expect("a live strut");
    let curve = body
        .get_curve_geom(edge.curve)
        .and_then(|g| g.certified())
        .expect("a certified strut");
    let Curve3::Line(line) = curve.carrier() else {
        panic!("a strut is a line")
    };
    [normal, u_ref, line.dir.get()]
}

/// The vectors the rows below extrude along, in sketch coordinates:
/// the in-plane part in ε, and the rise's box. A rise of a few `Kε`
/// under an in-plane part near ε leans by about `1/(2K)`, where every
/// length but the profile's is at the band; a macroscopic in-plane part
/// leans the walls by about 40° at a rise of 1.
fn skew_vectors() -> [(&'static str, [f64; 2], (f64, f64)); 8] {
    let low = tol().k() * tol().eps();
    let far = [0.7 / tol().eps(), -0.45 / tol().eps()];
    [
        ("up", [0.0, 0.0], (0.95, 1.05)),
        ("down", [0.0, 0.0], (-1.05, -0.95)),
        ("leaning up", [0.55, -0.45], (0.95, 1.05)),
        ("leaning down", [0.55, -0.45], (-1.05, -0.95)),
        ("leaning steeply up", [0.55, -0.45], (1.5 * low, 2.5 * low)),
        (
            "leaning steeply down",
            [0.55, -0.45],
            (-2.5 * low, -1.5 * low),
        ),
        ("leaning far up", far, (0.95, 1.05)),
        ("leaning far down", far, (-1.05, -0.95)),
    ]
}

/// **A vector slab's walls hold its vector and face out of the
/// material, and its struts run along it**, at `f64`, against a truth
/// the door did not compute: the vector as written, and the side of each
/// wall its loop's material lies on. On `xy` and on a tilted plane, with
/// the loops written either way round, for a vector on either side of
/// the plane, normal to it or leaning in both sketch coordinates.
///
/// The rows that compare a box's enclosure with its members' `f64`
/// builds cannot see a wall that is wrong the same way in both. This one
/// is red where the wall's spin about its segment has the wrong sign,
/// where the wall drops the lean, and where the lean is read per unit of
/// the signed normal component rather than of the rise (a downward
/// vector then leans the other way).
#[test]
fn a_vector_slabs_walls_hold_the_vector_and_face_out_of_the_material() {
    /// A wall's normal against its vector, both unit: rounding.
    const ACROSS: f64 = 5e-14;
    let e = tol().eps();
    for on in ["xy", "tilted"] {
        let sketch = || match on {
            "xy" => SketchPlane::<f64>::xy(),
            _ => tilted(),
        };
        for flipped in [false, true] {
            let profile = skew(sketch(), flipped);
            for (name, [a, b], (lo, _)) in skew_vectors() {
                let what = format!("{name} on {on}, flipped {flipped}");
                let frame = sketch().frame();
                let v = frame.transform_vec(Vec3::new(a * e, b * e, lo));
                let along = v * (1.0 / v.norm());
                let slab = skew_along(sketch(), flipped, Vec3::new(a * e, b * e, lo))
                    .unwrap_or_else(|err| panic!("{what}: {err:?}"));
                assert_eq!(slab.walls.len(), 2, "{what}: the quad and its hole");
                for (l, walls) in slab.walls.iter().enumerate() {
                    let (cx, cy) = SKEW[l]
                        .iter()
                        .fold((0.0, 0.0), |(x, y), c| (x + c.0 / 4.0, y + c.1 / 4.0));
                    let centre = frame.transform_point(Point3::new(cx, cy, 0.0)) + v * 0.5;
                    for (i, wall) in walls.iter().enumerate() {
                        let (origin, _, _) = plane(&slab.body, wall.face);
                        let [n, u, strut] = wall_and_strut(&slab.body, wall);
                        let tag = format!("{what}, loop {l} wall {i}");
                        assert!((n.norm() - 1.0).abs() <= ROUNDING, "{tag}: a unit normal");
                        assert!(
                            n.dot(along).abs() <= ACROSS,
                            "{tag}: the wall holds the vector, its normal across it: {:e}",
                            n.dot(along)
                        );
                        assert!(n.dot(u).abs() <= ACROSS, "{tag}: u_ref lies in the wall");
                        let [c] = wall.segments[..] else {
                            panic!("{tag}: one segment per wall, got {:?}", wall.segments)
                        };
                        let segment = &profile.loops().nth(l).expect("the loop").segments()[c];
                        let side = segment.end - segment.start;
                        let side = frame.transform_vec(Vec3::new(side.x, side.y, 0.0));
                        assert!(
                            u.cross(side * (1.0 / side.norm())).norm() <= ACROSS,
                            "{tag}: u_ref runs along the wall's own segment {c}"
                        );
                        // Out of the material: away from the quad's
                        // middle, and into the hole's.
                        let out = n.dot(origin - centre);
                        assert!(
                            if l == 0 { out > 0.05 } else { out < -0.05 },
                            "{tag}: the normal faces out of the material ({out})"
                        );
                        assert!(
                            strut.cross(along).norm() <= ACROSS && strut.dot(along) > 0.0,
                            "{tag}: the strut runs along the vector: {:e}",
                            strut.cross(along).norm()
                        );
                    }
                }
            }
        }
    }
}

/// **A holed slab along a boxed vector holds every member's walls and
/// struts, and no more than the truth's spread.** On `xy`, over a box on
/// the rise, for each of [`skew_vectors`]: every wall's `u_ref` is exact;
/// a vector normal to the sketch stores exact normals and exact strut
/// directions; a leaning one stores normals and strut directions that
/// hold every member's and are within [`SLACK`] of the members' spread,
/// at the lean an ε in-plane part gives a unit rise and at one of about
/// `1/(2K)` (measured: 1.77× on a normal, 1.00× on a strut, at both). A
/// macroscopic lean is within that and `FAR` of the box.
///
/// Red where a strut's direction is the vector over its boxed length
/// (the box then refuses at the strut's `geom_brep::CertifyRead::EndpointEnd`), and
/// where a wall or a strut widens past the truth.
#[test]
fn a_holed_slab_along_a_boxed_vector_holds_every_members_walls_and_struts() {
    /// What a far lean adds past [`SLACK`], per half-width of the box: a
    /// strut's direction reads the lean and divides by its own length,
    /// which the lean sets too (measured: 0.249 on a strut's `x`).
    const FAR: f64 = 0.26;
    let e = tol().eps();
    for (k, (name, [a, b], (lo, hi))) in skew_vectors().into_iter().enumerate() {
        let leans = a != 0.0 || b != 0.0;
        let far = a.hypot(b) > 1.0;
        let builds: Vec<Extruded<f64>> = members(lo, hi)
            .iter()
            .map(|&z| {
                skew_along(SketchPlane::xy(), false, Vec3::new(a * e, b * e, z))
                    .unwrap_or_else(|err| panic!("{name} at {z}: {err:?}"))
            })
            .collect();
        in_session(|| {
            let rise = boxed(0x9e0 + k as u64, lo, hi);
            let slab = skew_along(
                SketchPlane::<S>::xy(),
                false,
                Vec3::new(lit(a * e), lit(b * e), rise),
            )
            .unwrap_or_else(|err| panic!("{name} over its box: {err:?}"));
            let mut spread = 0.0_f64;
            for (l, walls) in slab.walls.iter().enumerate() {
                for (i, wall) in walls.iter().enumerate() {
                    let what = format!("{name}, loop {l} wall {i}");
                    let [n, u, strut] = wall_and_strut(&slab.body, wall);
                    let of: Vec<[Vec3<f64>; 3]> = builds
                        .iter()
                        .map(|m| wall_and_strut(&m.body, &m.walls[l][i]))
                        .collect();
                    let pick = |j: usize| -> Vec<Vec3<f64>> { of.iter().map(|m| m[j]).collect() };
                    assert_exact_unit(&format!("{what} u_ref"), u);
                    for m in pick(1) {
                        assert_holds(&format!("{what} u_ref"), u, m);
                    }
                    if leans {
                        let box_width = (0.5 * (hi - lo), if far { FAR } else { 0.0 });
                        assert_encloses(&format!("{what} normal"), n, &pick(0), box_width);
                        assert_encloses(&format!("{what} strut"), strut, &pick(2), box_width);
                        spread = spread.max((of[0][0] - of[4][0]).norm());
                    } else {
                        assert_exact_unit(&format!("{what} normal"), n);
                        assert_exact_unit(&format!("{what} strut"), strut);
                        for m in &of {
                            assert_holds(&format!("{what} normal"), n, m[0]);
                            assert_holds(&format!("{what} strut"), strut, m[2]);
                        }
                    }
                }
            }
            assert!(
                !leans || spread > 0.0,
                "{name}: the members' walls move with the rise, or the row reads nothing"
            );
        });
    }
}

/// **Off `SketchPlane::xy()` a slab along a boxed vector normal to its
/// sketch stores exact walls.** On the [`tilted`] plane, along
/// `n · [0.95, 1.05]`, the vector's sketch coordinates `v · u` and
/// `v · v` are products of the boxed rise with frame components that
/// cancel in the expression and not in the value (an enclosure of zero
/// about 0.07 wide), so the door spells a coordinate its expression
/// proves zero as zero, and every wall is the sketch frame turned:
/// exact, and holding every member's.
#[test]
fn a_slab_along_a_boxed_vector_normal_to_a_tilted_plane_stores_exact_walls() {
    let (lo, hi) = (0.95, 1.05);
    let builds: Vec<Extruded<f64>> = members(lo, hi)
        .iter()
        .map(|&z| skew_along(tilted(), false, Vec3::new(0.0, 0.0, z)).unwrap())
        .collect();
    in_session(|| {
        let slab = skew_along(
            tilted::<S>(),
            false,
            Vec3::new(lit(0.0), lit(0.0), boxed(0x9f1, lo, hi)),
        )
        .expect("a boxed vector normal to the tilted plane extrudes");
        for (l, walls) in slab.walls.iter().enumerate() {
            for (i, wall) in walls.iter().enumerate() {
                let what = format!("tilted loop {l} wall {i}");
                let [n, u, strut] = wall_and_strut(&slab.body, wall);
                assert_exact_unit(&format!("{what} normal"), n);
                assert_exact_unit(&format!("{what} u_ref"), u);
                assert_exact_unit(&format!("{what} strut"), strut);
                for m in &builds {
                    let [mn, mu, ms] = wall_and_strut(&m.body, &m.walls[l][i]);
                    assert_holds(&format!("{what} normal"), n, mn);
                    assert_holds(&format!("{what} u_ref"), u, mu);
                    assert_holds(&format!("{what} strut"), strut, ms);
                }
            }
        }
    });
}

/// **Off `SketchPlane::xy()` a leaning vector over a boxed rise builds
/// and stores its tilt and no more**: on the [`tilted`] plane,
/// `(ε/2, 0, [0.95, 1.05])` in sketch coordinates builds (the uncancelled
/// product in `v · v` is proved zero and spelled so), every wall's `u_ref`
/// is exact, and every wall's normal and strut hold every member's within
/// [`SLACK`] of the members' spread.
///
/// At ε 1e-6, and at no smaller ε that the suites run, it is also the
/// guard on what a line's end against a plane is decided by
/// (`geom_brep`'s `within_band`): a strut's height over its wall is proved
/// zero, and its magnitude is not, so the box is refused where the
/// magnitude is what is decided.
#[test]
fn a_leaning_vector_over_a_boxed_rise_on_a_tilted_plane_stores_its_tilt_and_no_more() {
    let (lo, hi) = (0.95, 1.05);
    let lean = 0.5 * tol().eps();
    let builds: Vec<Extruded<f64>> = members(lo, hi)
        .iter()
        .map(|&z| skew_along(tilted(), false, Vec3::new(lean, 0.0, z)).expect("a member builds"))
        .collect();
    in_session(|| {
        let slab = skew_along(
            tilted::<S>(),
            false,
            Vec3::new(lit(lean), lit(0.0), boxed(0x9f2, lo, hi)),
        )
        .expect("the box builds");
        for (l, walls) in slab.walls.iter().enumerate() {
            for (i, wall) in walls.iter().enumerate() {
                let what = format!("tilted leaning loop {l} wall {i}");
                let [n, u, strut] = wall_and_strut(&slab.body, wall);
                let of: Vec<[Vec3<f64>; 3]> = builds
                    .iter()
                    .map(|m| wall_and_strut(&m.body, &m.walls[l][i]))
                    .collect();
                let pick = |j: usize| -> Vec<Vec3<f64>> { of.iter().map(|m| m[j]).collect() };
                assert_exact_unit(&format!("{what} u_ref"), u);
                for m in pick(1) {
                    assert_holds(&format!("{what} u_ref"), u, m);
                }
                assert_encloses(&format!("{what} normal"), n, &pick(0), (0.0, 0.0));
                assert_encloses(&format!("{what} strut"), strut, &pick(2), (0.0, 0.0));
            }
        }
    });
}

/// **A slab along that vector finishes**: each corner and each edge is
/// read on its own flat faces. A strut's height over its wall is proved
/// zero, and its size is not. Red at ε 1e-6, and at no smaller ε that the
/// suites run, where a corner or an edge is decided by the size
/// (`geom_brep`'s `distance_from_plane`).
#[test]
fn a_slab_leaning_over_a_boxed_rise_on_a_tilted_plane_finishes() {
    in_session(|| {
        let v = Vec3::new(lit(0.5 * tol().eps()), lit(0.0), boxed(0x9f2, 0.999, 1.001));
        let plane = tilted::<S>();
        let v = plane.frame().transform_vec(v);
        // The skew quad's hole, wound as an outline. The size is decided at the
        // outer quad's own corners, and not at these.
        let corners = SKEW[1].iter().rev().map(|&(x, y)| (p(x, y), S::zero()));
        let profile = Profile::new(plane, vec![bulge_loop(corners.collect())]);
        let profile = profile.validate(tol()).expect("a quad");
        extrude(&profile, Extrusion::Vector(v), tol())
            .unwrap_or_else(|e| panic!("every corner and edge stands on its faces: {e:?}"));
    });
}

/// **A vector leaning across the tilted plane's turning axis, over a
/// boxed rise, builds from lines at the box's own width, and from an arc
/// is refused.** The row above leans along sketch `x`,
/// which on the [`tilted`] plane is the world axis it was turned about,
/// so that coordinate is the lean itself and the other is proved zero.
/// A lean along sketch `y`, `(0, ε/2, [0.95, 1.05])`, reads `v · v` as
/// the lean plus the same uncancelled products of the boxed rise: not
/// zero, so not spelled, and its enclosure is as wide as before
/// (measured: `[0, 3.6e-2]`; the same for a lean in both coordinates,
/// and for either coordinate on a plane turned about a generic axis).
/// Lines ask nothing of the lean's size, so the holed quad is constructed
/// and each normal and strut holds every member's, as wide as that
/// enclosure. The door's finish then refuses it: over walls that wide the
/// volume's enclosure holds zero, and no aimed ray reads the side.
/// A disc's wall and the strut on it each carry the lean's width, and
/// nothing shows the one on the other, so its strut is not certified, where
/// every member builds at `f64`. Today's truth
/// (`work/boxwidth/a-leaned-arcs-wall-over-a-boxed-lean-is-not-shown-to-hold-its-strut.md`):
/// the disc's half goes red when it is, and is then re-cut to hold its
/// members.
#[test]
fn a_vector_leaning_across_a_tilted_planes_turning_axis_over_a_boxed_rise_builds_from_lines_alone()
{
    /// The uncancelled products' width, per half-width of the box
    /// (measured: 1.82 on a strut).
    const UNCANCELLED: f64 = 1.9;
    let (lo, hi) = (0.95, 1.05);
    let lean = 0.5 * tol().eps();
    let builds: Vec<Extruded<f64>> = members(lo, hi)
        .iter()
        .map(|&z| {
            disc_along(tilted(), Vec3::new(0.0, lean, z)).expect("every member of the disc builds");
            skew_along(tilted(), false, Vec3::new(0.0, lean, z)).expect("every member builds")
        })
        .collect();
    in_session(|| {
        let local = || Vec3::new(lit(0.0), lit(lean), boxed(0x9f3, lo, hi));
        let slab = sweep::test_support::extrude_construction(
            &skew(tilted::<S>(), false),
            Extrusion::Vector(tilted::<S>().frame().transform_vec(local())),
            tol(),
        )
        .expect("lines take any lean");
        for (l, walls) in slab.walls.iter().enumerate() {
            for (i, wall) in walls.iter().enumerate() {
                let held = wall_and_strut(&slab.body, wall);
                for (k, name) in [(0, "normal"), (2, "strut")] {
                    let of: Vec<Vec3<f64>> = builds
                        .iter()
                        .map(|m| wall_and_strut(&m.body, &m.walls[l][i])[k])
                        .collect();
                    assert_encloses(
                        &format!("across loop {l} wall {i} {name}"),
                        held[k],
                        &of,
                        (0.5 * (hi - lo), UNCANCELLED),
                    );
                }
            }
        }
        let unfinished = skew_along(tilted::<S>(), false, local())
            .expect_err("today the finish reads no volume's sign over the box");
        let ExtrudeError::NotFinished { findings } = unfinished else {
            panic!("the finish refuses: {unfinished:?}")
        };
        let findings = findings.into_findings();
        assert!(
            matches!(
                findings[..],
                [topo::ValidationError::OrientationUndecided { .. }]
            ),
            "the side alone is undecided: {findings:?}"
        );
        let refused = disc_along(tilted::<S>(), local()).expect_err("today the box is refused");
        assert!(
            matches!(
                refused,
                ExtrudeError::Op {
                    source: topo::EulerOpError::DescriptionUncertified { .. }
                }
            ),
            "{refused:?}"
        );
        let up = Vec3::new(lit(0.0), lit(0.0), boxed(0x9f4, lo, hi));
        disc_along(tilted::<S>(), up).expect("an upright vector's disc builds over the box");
    });
}

/// The largest distance of a planar face's loop vertices from its
/// stored plane, over every planar face.
fn worst_vertex_off_plane(body: &Body<f64>) -> f64 {
    let mut worst = 0.0_f64;
    for (fk, _) in body.faces() {
        let Ok(Surface::Plane {
            frame: carrier_frame,
            ..
        }) = body.face_surface(fk)
        else {
            continue;
        };
        let (origin, normal) = (carrier_frame.origin(), carrier_frame.axis());
        for (_, lp, _) in body.face(fk).expect("a live face").loops() {
            if let topo::entity::LoopBoundary::Cycle { first } = lp.boundary {
                for he in body.loop_cycle(first).expect("a cycle") {
                    let q = body.half_edge_start_point(he).expect("a placed vertex");
                    worst = worst.max(((q - origin).dot(normal)).abs());
                }
            }
        }
    }
    worst
}

/// **A sketch origin far from its profile costs rounding, and the ε
/// budget holds it inside the session box.** The sketch plane is turned
/// and set 1e3 from the world origin (the session box's edge), and the
/// profile is drawn about the sketch point that lands at the world
/// origin, so the body is small and near the origin while its sketch
/// coordinates are 1e3. Every cap and wall carrier is the frame and
/// every vertex is the frame placing a sketch point, so a vertex misses
/// its plane by the placement's rounding of a 1e3 coordinate: at most a
/// few ulps of 1e3, measured 3.4e-13, where a profile at its sketch
/// origin reads 3e-15. The body builds at every ε row; at ε = 1e-12 that
/// residual spends a third of ε, and a sketch origin past the box
/// (4.2e3) refuses there
/// (`work/onehome/a-sketch-origin-far-from-its-profile-spends-the-placements-rounding.md`).
#[test]
fn a_slab_far_from_its_sketch_origin_holds_its_vertices_to_the_placements_rounding() {
    let far = 1.0e3;
    let frame = RigidMotion::rotation(UnitVec3::exact_x(), 0.3)
        .unwrap()
        .translated(Vec3::new(-far, 0.0, 0.0))
        .unwrap();
    let plane = SketchPlane::from_frame(frame);
    // The sketch point the frame places at the world origin.
    let centre = Point2::new(far, 0.0);
    let lp = bulge_loop(vec![
        (Point2::new(centre.x - 0.5, centre.y - 0.5), 0.0),
        (Point2::new(centre.x + 0.5, centre.y - 0.5), 0.0),
        (Point2::new(centre.x + 0.5, centre.y + 0.5), 0.0),
        (Point2::new(centre.x - 0.5, centre.y + 0.5), 0.0),
    ]);
    let built = slab(plane, lp, 1.0);
    let off = worst_vertex_off_plane(&built.body);
    let bound = 8.0 * f64::EPSILON * far;
    assert!(
        off <= bound,
        "every vertex lies on its plane to the placement's rounding of a {far:e} coordinate: \
         {off:e} against {bound:e}"
    );
    assert!(
        off < tol().eps() / 2.0,
        "and inside the session box that rounding fits the ε budget: {off:e} at ε {:e}",
        tol().eps()
    );
}

/// The washer `[r0, 2] × [0, 1]` about the sketch `y` axis, `r0` a
/// leaf-narrow box about 1, revolved whole or by one radian, in a
/// session under the shipped rules: whether it builds, and the
/// session's decision counts.
fn washer_counts(full: bool) -> (bool, u64, u64) {
    use geom_core::SymRules;
    use geom_core::sym::with_session_rules;
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let (ok, counts) = with_session_rules(budget, SymRules::shipped(), || {
        let r0 = about(0x9e1, 1.0);
        let profile = Profile::new(
            SketchPlane::<S>::xy(),
            vec![bulge_loop(vec![
                (Point2::new(r0, lit(0.0)), lit(0.0)),
                (p(2.0, 0.0), lit(0.0)),
                (p(2.0, 1.0), lit(0.0)),
                (Point2::new(r0, lit(1.0)), lit(0.0)),
            ])],
        )
        .validate(tol())
        .expect("the washer validates over its box");
        let r = if full {
            Revolution::Full
        } else {
            Revolution::Partial(lit(1.0))
        };
        revolve(&profile, y_axis(), r, tol()).is_ok()
    });
    (ok, counts.symbolic, counts.numeric)
}

/// **A latitude's endpoint identity is decided symbolically, with
/// nothing registered.** The washer's latitudes take their `u_ref` from
/// the revolve's frame, so a latitude through its point is
/// `centre + r·u₃ = q`, which the plain form proves; the registration
/// that used to state it (`register_rim_identity`, deleted) bought
/// nothing the tier does not now reach. Pinned as the session's
/// counts: a build that decided those endpoints numerically would move
/// decisions from the first count to the second. The full revolve reads
/// 501 / 462 and the partial 493 / 612, each numeric count holding the
/// revolve's one reading of the side of its axis the profile lies on.
/// Validation then stopped reading the four corners' shared vertices
/// (`profile::seg`'s `line_line`), six decisions a corner, 20 symbolic
/// and 4 numeric: 481 / 458 and 473 / 608. The profile's direction mint
/// then asks the chord's expression whether it is zero
/// (`geom_core::Expression::proves_zero`, no decision) where it read a
/// proved Zero: four symbolic fewer, 477 / 458 and 469 / 608. Of the
/// full washer's decisions, nine that read a carrier's distance from
/// the wall of radius `r0` and nine that rest on a ruling's phase there
/// are then theorems (`geom_core::radius_gap`; the phase read off the
/// offset over the radius), where a measured norm less the radius and
/// the angle of the offset at its length left them to the numeric
/// count: 495 / 440. The partial washer's eight are all the distance's:
/// 477 / 600. A full revolve's curved wall is one band closed on its
/// wrap edge, which is certified once more, restated from what it stores
/// so its certificate is a fresh run's (`revolve/upgrade.rs`,
/// `upgrade_meridian_wrap`): the full washer reads 503 / 442. Each edge
/// certificate then reads the within-band reader, whose first stage
/// decides a rim's closed form on its wall and its plane
/// (`within_band_*`) before limb 2's enclosure, symbolic and numeric
/// alike: 527 / 466, and 489 / 612. A partial turn then ends with the
/// closing merge (`revolve/partial.rs`, `closing_merge`; Ev's PR 7891
/// ruling), whose adjacency scan reads the turn's pairs: four numeric
/// decisions more, all on the partial washer, 489 / 616. A cylinder's
/// rim is then read on the chart's axial class gate whatever its axial
/// terms (`geom_brep::ChartClass::CylinderAxial`), where terms exactly zero
/// skipped the decision, so the family a rim lies on stands on the
/// gate's Zero: eight readings on each washer's rims, each a theorem,
/// 535 / 466 and 497 / 616. Each edge's certification then asks the
/// session box of the edge first, numeric only: the full washer
/// 466 → 502, the partial 616 → 640. A full revolve then mints each
/// copied vertex on its original's stored point (`Construct::mev_copy`)
/// and spells its three joints through `Construct::fuse`, whose move
/// decides nothing with the copy already on the key (PR 9413): the full
/// washer reads 291 / 394, symbolic and numeric both lower, none moved
/// from the first count to the second; the partial is unchanged. The
/// faces' contact along each edge is then read once over the whole
/// edge (C7, `geom_brep::contact`), by the joint's wedge fold
/// (`edge_wedge::fold`) and again by the certificate's crease check
/// (`certify::edge_contact`): signs of definite crease margins, numeric
/// only, the full washer 394 → 570 and the partial 640 → 872. Each
/// certification of an edge then asks the stored extent of the edge's
/// carrier once, after its box (`geom_brep::SessionBoxRead::StoredReach`),
/// numeric only: a line's axis point or a circle's centre. An edge is
/// certified where it is minted and again where it is restated, so the
/// count is of certifications and not of edges. The full washer
/// mints twelve (its profile's four lines, their four swept copies and
/// four latitudes) and restates eight (the latitudes and the wraps'
/// meridians), 570 → 590; the partial certifies 24 times, 872 → 896.
/// Whether a line lies on a plane is then asked at the line's two ends,
/// each a theorem, where limb 2 asked once at a free parameter: 24
/// decisions for 12 on the partial washer, 497 → 509, and the full asks
/// none. An edge that is a row of both its walls' charts is then stored as
/// that row where the walls run on from it or cross, and certified by its
/// incidence alone. Both washers read which charts it is a row of and
/// whether its walls run on, 291 → 309 and 590 → 654 on the full one. On the
/// partial, the four meridians between a cap and a cylinder were witnesses:
/// their residuals and crossings at the stations leave, and the row's image
/// comes, proved over the whole line (`geom_brep::RowChannel`), 509 → 595
/// and 896 → 928.
/// The door then finishes its body at this scalar as at `f64`, and the
/// finish asks tier 3 of it: 291 / 590 → 538 / 2055 and 509 / 896 →
/// 1033 / 2189. The session counts what a reading takes off the node's
/// record too, so most of the numeric rise is the readings of which edges
/// meet (`geom_brep::ContactRead`, `geom_brep::EndRunRead`,
/// `geom_brep::SpanRead`, `geom_core::PeriodRow`).
/// A point's side then read off the faces and loops near it, and an
/// undecided height leaving nothing where the pair is clear, main's own
/// changes between `073347959b` and `4e34dc8ad8` that a finish reads by
/// (PRs 10657 and 10922; which moved what is not measured), take the full
/// washer's to 532 / 1791. Main's changes up to `19e6194f885`, among them
/// the face pair's one question (PR 11902), take it to 546 / 1750 and the
/// partial washer's to 1001 / 2227.
#[test]
fn a_revolves_latitude_identity_is_symbolic_without_a_registration() {
    assert_eq!(washer_counts(true), (true, 546, 1750), "the full washer");
    assert_eq!(
        washer_counts(false),
        (true, 1001, 2227),
        "the partial washer"
    );
}

/// A plane turned 0.4 about `x` and lifted 2: no axis of it is a world
/// axis.
fn tilted<T: Real>() -> SketchPlane<T> {
    SketchPlane::from_frame(
        RigidMotion::rotation(UnitVec3::exact_x(), T::from_f64(0.4))
            .unwrap()
            .translated(Vec3::new(T::zero(), T::zero(), T::from_f64(2.0)))
            .unwrap(),
    )
}

/// **Off `SketchPlane::xy()`**: a partial revolve on a tilted plane,
/// over a box on the profile's width. Its caps' normals and `u_ref`s and
/// its latitudes' `u_ref`s are its frames' turned axes, exact to
/// rounding though no component is 0 or 1, and equal to the `f64`
/// build's.
#[test]
fn a_partial_revolve_on_a_tilted_plane_stores_its_frames_exactly() {
    let exact = far_station(&quarter(tilted(), band(0.5), FRAC_PI_2).unwrap());
    in_session(|| {
        let r = quarter(tilted::<S>(), band(about(0x9f1, 0.5)), lit(FRAC_PI_2))
            .expect("the tilted band revolves a quarter turn");
        let held = far_station(&r);
        assert_eq!(held.len(), exact.len());
        for (i, (h, m)) in held.iter().zip(&exact).enumerate() {
            assert_exact(&format!("tilted far station datum {i}"), *h);
            assert_holds(&format!("tilted far station datum {i}"), *h, *m);
        }
        let RevolvedKind::Partial { caps, .. } = &r.kind else {
            panic!("a partial revolve has caps")
        };
        let (_, n, u) = plane(&r.body, caps[0].start);
        assert_exact_unit("tilted start cap normal", n);
        assert_exact_unit("tilted start cap u_ref", u);
    });
}

/// A disc of radius 5e-3 on the sketch plane turned about `y` by
/// `theta`, extruded its radius.
fn turned_disc<T: Decide + topo::AtRestPolicy>(
    theta: T,
) -> Result<Extruded<T>, sweep::ExtrudeError> {
    let c = T::from_f64;
    let radius = 5e-3;
    let turn = RigidMotion::rotation(UnitVec3::exact_y(), theta).unwrap();
    let rim = RawLoop::new([(
        Point2::new(c(radius), c(0.0)),
        profile::Segment::Arc(geom_core::Arc2 {
            centre: Point2::new(c(0.0), c(0.0)),
            radius: c(radius),
            sweep: c(core::f64::consts::TAU),
        }),
    )]);
    let profile = Profile::new(SketchPlane::from_frame(turn), vec![rim])
        .validate(tol())
        .expect("the disc validates on its turned plane");
    let side = ExtrudeSide::Along;
    extrude(&profile, Extrusion::straight(c(radius), side), tol())
}

/// **A disc on a plane turned by a boxed angle refuses at check 3**
/// (`work/onehome/an-arc-on-a-turned-plane-misses-its-own-vertex-at-check-3-over-the-box.md`):
/// the circle's carrier and its one vertex reach the same point through
/// the turned frame by two routes, so their distance reads the frame's
/// width, first order in the box. Today's truth on both box scalars,
/// with the `f64` member building; it goes red when either builds.
#[test]
fn a_disc_on_a_turned_plane_refuses_at_check_3_over_the_box() {
    let (lo, hi) = (29f64.to_radians(), 31f64.to_radians());
    turned_disc(30f64.to_radians()).expect("the f64 disc builds");
    let plain = format!(
        "{:?}",
        turned_disc(Interval::from_bounds(lo, hi)).expect_err("the Interval disc refuses")
    );
    assert!(
        plain.contains(geom_brep::CertifyRead::EndpointStart.key()),
        "at Interval it refuses at check 3's start pin: {plain}"
    );
    in_session(|| {
        let sym = format!(
            "{:?}",
            turned_disc(boxed(0x9f2, lo, hi)).expect_err("the Sym<Interval> disc refuses")
        );
        assert!(
            sym.contains(geom_brep::CertifyRead::EndpointEnd.key()),
            "at Sym<Interval> it refuses at check 3's end pin: {sym}"
        );
    });
}

/// How far one arc verb's slab gets over a box of `half` either way on
/// the quantity that fixes its arc's radius: `"finished"`, or the stage
/// that refused (`validation`, `door`, or the door's `finish`) and its
/// refusal's text. A slab the door finished is handed to `built`.
fn verb_slab_stage(verb: &str, c: f64, half: f64, built: impl FnOnce(&Extruded<S>)) -> String {
    let q = boxed(0x9b0, c - half, c + half);
    let lp = profile::test_support::arc_verb_loop::<S>(verb, q, tol());
    let profile = match ConstructedProfile::new(SketchPlane::xy(), vec![lp]).validate(tol()) {
        Ok(profile) => profile,
        Err(e) => return format!("validation: {e:?}"),
    };
    let side = ExtrudeSide::Along;
    let depth = lit(1.0);
    match extrude(&profile, Extrusion::straight(depth, side), tol()) {
        Err(ExtrudeError::NotFinished { findings }) => format!("finish: {findings:?}"),
        Err(e) => format!("door: {e:?}"),
        Ok(slab) => {
            built(&slab);
            "finished".to_owned()
        }
    }
}

/// **At a far pose a bulge arc read as a table validates and its door
/// refuses typed**: a clockwise bulge of radius about `6e5` drawn `5e6`
/// from the origin (`profile`'s
/// `a_far_poses_table_validates_with_its_radials_minted`), read back as
/// a table. Validation mints its radials from its points and passes it;
/// the extrude's first edge then reaches some 6e6 m past the session
/// box, and certification's ask of the box refuses it there
/// (`OutsideSessionBox`), before the carrier-end check reads the placed
/// arc's end against its vertex at one rounding of a coordinate there
/// (`EndpointEnd`, where it refused before the ask;
/// `work/boxfinish/a-recorded-radial-walked-the-radius-misses-its-vertex-by-a-rounding-at-far-poses.md`).
/// Measured at the default tolerance only.
#[test]
fn a_far_poses_table_bulge_is_refused_typed_at_the_door() {
    if tol().eps().to_bits() != 1.0e-9_f64.to_bits() {
        test_utils::vacuity::stood_down(
            "a_far_poses_table_bulge_is_refused_typed_at_the_door",
            "the far table's door, measured at the default tolerance only",
        );
        return;
    }
    let w = tol();
    let p = |x: f64, y: f64| Point2::new(5.0e6 + 2.0e5 * x, 5.0e6 + 2.0e5 * y);
    let lp: ProfileLoop<f64> = profile::start(p(0.0, 0.0))
        .line_to(p(4.0, 0.0), w)
        .unwrap()
        .arc_to(
            profile::Bulge {
                p: p(4.0, 4.0),
                b: -3.891_660_468_318_744_5e-1,
            },
            w,
        )
        .unwrap()
        .line_to(p(0.0, 4.0), w)
        .unwrap()
        .line_to(profile::Start, w)
        .unwrap()
        .into();
    let validated = Profile::new(SketchPlane::xy(), vec![lp])
        .validate(w)
        .expect("the far table validates");
    let (side, depth) = (ExtrudeSide::Along, 1.0);
    let got = extrude(&validated, Extrusion::straight(depth, side), w)
        .map(|_| ())
        .map_err(|e| format!("{e:?}"));
    let refusal = got.expect_err("the door refuses the far arc's end");
    assert!(
        refusal.contains("DescriptionUncertified") && refusal.contains("OutsideSessionBox"),
        "{refusal}"
    );
}

/// How far one arc verb's slab gets over a box when its loop is read as
/// a TABLE (`into_loop`, then `Profile::new`): its directions given up and
/// minted at validation from the box's points, where
/// [`verb_slab_stage`] validates the loop as the verb constructed it.
fn verb_table_stage(verb: &str, c: f64, half: f64) -> String {
    let q = boxed(0x9b0, c - half, c + half);
    let lp = profile::test_support::arc_verb_loop::<S>(verb, q, tol()).into_loop();
    let profile = match Profile::new(SketchPlane::xy(), vec![lp]).validate(tol()) {
        Ok(profile) => profile,
        Err(e) => return format!("validation: {e:?}"),
    };
    let side = ExtrudeSide::Along;
    let depth = lit(1.0);
    match extrude(&profile, Extrusion::straight(depth, side), tol()) {
        Err(ExtrudeError::NotFinished { findings }) => format!("finish: {findings:?}"),
        Err(e) => format!("door: {e:?}"),
        Ok(_) => "finished".to_owned(),
    }
}

/// **The table route over a box, where it parts from the verbs' own**:
/// the cells of [`VERB_SLABS`] whose stage a verb's loop read as a table
/// reached differently once a table carried no directions (a table kept
/// its verb's directions before, and each of these cells reached what
/// the constructed route reaches now). Minted from points that share the
/// box's parameter, a radial is the offset over its own length, a unit
/// to the box and not through the tier, so the door's mapped-source and
/// endpoint readings stop where the verb's radial passed; and the onto
/// arc stops in validation's span reader, the `segment_direction`
/// reading it stopped in being gone. The design is the ruling's (a
/// table's directions are minted); this is its cost, as a row.
#[test]
fn an_arc_verbs_loop_read_as_a_table_over_a_box_reaches_its_pinned_stage() {
    let pins: [(&str, f64, [&str; 2]); 4] = [
        ("split circle", wide_box(), ["door", "EndpointStart"]),
        ("bulge cw", vertex_box(), ["door", "EndpointEnd"]),
        ("via cw", vertex_box(), ["door", "MappedSource"]),
        ("onto", wide_box(), ["validation", "gate: LineSpan"]),
    ];
    let mut moved = Vec::new();
    for (verb, half, [stage, word]) in pins {
        let (_, c, _) = profile::test_support::ARC_VERBS
            .into_iter()
            .find(|(v, _, _)| *v == verb)
            .expect("a listed verb");
        let mut got = String::new();
        in_session(|| got = verb_table_stage(verb, c, half));
        let short: String = got.chars().take(200).collect();
        println!("{verb} ±{half:e} as a table: {short}");
        if !(got.starts_with(stage) && got.contains(word)) {
            moved.push(format!(
                "{verb} ±{half:e}: pinned {stage} {word:?}, got {short}"
            ));
        }
    }
    assert!(
        moved.is_empty(),
        "a verb's loop read as a table reaches a different stage over its box:\n{}",
        moved.join("\n")
    );
}

/// A box three orders past the band or wider: `1e-6`, and `1e3·ε` where
/// that is wider.
fn wide_box() -> f64 {
    1e-6_f64.max(1e3 * tol().eps())
}

/// Each arc verb, what its slab does over a box validation decides
/// ([`vertex_box`]) and what it does over a wide one ([`wide_box`]): a
/// stage and a word its refusal carries.
const VERB_SLABS: [(&str, [&str; 2], [&str; 2]); 15] = [
    ("circle", ["finished", ""], ["finish", "VolumeUncomputable"]),
    ("split circle", ["finished", ""], ["door", "ChartResidual"]),
    ("bulge", ["finished", ""], ["validation", "gate: ArcSpan"]),
    (
        "bulge cw",
        ["finished", ""],
        ["validation", "gate: ArcSpan"],
    ),
    ("via", ["finished", ""], ["validation", "gate: ArcSpan"]),
    ("via cw", ["finished", ""], ["validation", "gate: ArcSpan"]),
    (
        "tangent",
        ["finished", ""],
        ["validation", "gate: LineSpan"],
    ),
    (
        "tangent cw",
        ["finished", ""],
        ["validation", "gate: LineSpan"],
    ),
    ("onto", ["finished", ""], ["validation", "gate: LineSpan"]),
    ("sweep", ["finished", ""], ["validation", "gate: LineSpan"]),
    (
        "sweep cw",
        ["finished", ""],
        ["validation", "gate: LineSpan"],
    ),
    (
        "fillet",
        ["validation", "gate: CanonicalOrderX"],
        ["validation", "gate: LineSpan"],
    ),
    (
        "arc len",
        ["finished", ""],
        ["validation", "gate: LineSpan"],
    ),
    (
        "arc len cw",
        ["finished", ""],
        ["validation", "gate: LineSpan"],
    ),
    (
        "radius",
        ["validation", "gate: ArcSpan"],
        ["validation", "gate: CarrierCirclesInternal"],
    ),
];

/// **Each arc verb's slab over a box on the quantity that fixes its
/// arc's radius**, its loop validated as the verb constructed it. Over a
/// box validation decides, the door builds the
/// slab and its consumer finishes it: every cylinder wall's `u_ref` and
/// every rim circle's is a unit through the tier (its squared length
/// less one is the zero form, a theorem and not an enclosure inside the
/// band), and every member's `f64` build lies in the stored enclosures.
/// Two fixtures stop short there: the fillet's four-fold loop ties its
/// canonical order over any box, and the `Radius` arrival's fillet
/// leaves a tangent point validation's span reader cannot place
/// (`work/boxfinish/the-fillet-reads-two-signs-off-numbers-into-what-it-stores.md`).
/// The clockwise bulge's mapped-source residual read a hair over the band
/// at the door until the symbolic tier kept its forms in lowest terms
/// (PR 8960); it now decides there, and the slab finishes.
///
/// Over a wide box the circle alone passes the door, and its finish
/// stops at the volume reading's rim premise
/// (`work/boxfinish/the-volume-readings-interval-re-derivation-re-asks-a-closed-forms-premises-on-the-value-channel.md`).
/// Tier 3 reads its caps' loops against themselves before that (`topo`'s
/// `loop_crossing`), and decides them: the two arcs of a cap's rim are
/// one circle whatever its radius (`geom_brep`'s `pose::one_curve`).
/// The split circle's door refuses (its recorded radials are rounded
/// sines and cosines, a unit to rounding and not through the tier): at
/// its mapped-source residual until PR 8960's lowest terms, and since
/// then at an edge's description, whose chart residual escalates
/// in band. Every verb drawn beside a line stops in validation's span
/// readers
/// (`work/boxwidth/a-bulge-arc-beside-a-line-stops-in-validations-span-readers-over-a-box.md`).
/// That includes the fillet, which since PR 8960 escalates at its first
/// line's span where it was refused at its line and circle's carrier
/// reading. The `Radius` arrival stops in its two circles' internal
/// reading.
///
/// Red under the circle verb storing `radius.abs()`
/// (`profile::path::circle_loop`): the circle's door refuses over the
/// wide box, at its mapped-source residual. Red under the door's arc
/// arm turned onto the start vertex's normalized offset in place of the
/// recorded radial (`sweep::swept::sketch_direction`): both circles'
/// doors refuse over the wide box at the carrier's start, and over the
/// narrow one the clockwise via arc's door refuses. Red under
/// `Arc2::register_radials` without its turned pair (the start radial
/// turned by the sweep lands on the far vertex): the split circle's door
/// refuses over the wide box at its far end.
#[test]
fn each_arc_verbs_slab_over_a_box_reaches_its_pinned_stage() {
    let band = geom_core::Band::linear(tol()).unwrap();
    // A unit as a theorem: the squared length less one is the zero
    // form. An enclosure inside the band reads Zero too, and is not one.
    let unit = |what: &str, u: Vec3<S>| {
        let miss = u.norm_squared() - lit(1.0);
        let read = miss.sign_within(band).ok();
        assert_eq!(
            read.map(|d| (d.sign, d.margin.marked_proven())),
            Some((geom_core::Sign::Zero, true)),
            "{what} is a unit through the tier, as a theorem"
        );
    };
    let mut moved = Vec::new();
    for ((verb, c, _), (name, narrow, wide)) in
        profile::test_support::ARC_VERBS.into_iter().zip(VERB_SLABS)
    {
        assert_eq!(verb, name, "the two tables list the verbs in one order");
        for (half, [stage, word]) in [(vertex_box(), narrow), (wide_box(), wide)] {
            let mut got = String::new();
            in_session(|| {
                got = verb_slab_stage(verb, c, half, |slab| {
                    if stage != "finished" {
                        return;
                    }
                    let body: &Body<S> = &slab.body;
                    let mut curved = 0;
                    for wall in &slab.walls[0] {
                        if let Surface::Cylinder { frame, .. } =
                            body.face_surface(wall.face).expect("a live face")
                        {
                            unit(&format!("{verb} wall {:?} u_ref", wall.face), frame.u_ref());
                            curved += 1;
                        }
                    }
                    assert!(curved > 0, "{verb} sweeps a cylinder wall");
                    let mut rims = 0;
                    for (edge, _) in body.edges() {
                        let circle = body
                            .edge(edge)
                            .and_then(topo::EdgeView::certified)
                            .and_then(|c| c.carrier().as_circle());
                        if let Some(circle) = circle {
                            unit(
                                &format!("{verb} rim {edge:?} u_ref"),
                                circle.frame().u_ref(),
                            );
                            rims += 1;
                        }
                    }
                    assert!(rims > 0, "{verb} has rim circles");
                    let members = members(c - half, c + half).map(|q| {
                        constructed_slab(profile::test_support::arc_verb_loop::<f64>(
                            verb,
                            q,
                            tol(),
                        ))
                    });
                    assert_holds_its_members(verb, slab, members, None);
                });
            });
            let short: String = got.chars().take(200).collect();
            println!("{verb} ±{half:e}: {short}");
            if !(got.starts_with(stage) && got.contains(word)) {
                moved.push(format!(
                    "{verb} ±{half:e}: pinned {stage} {word:?}, got {short}"
                ));
            }
        }
    }
    assert!(
        moved.is_empty(),
        "an arc verb's slab reaches a different stage over its box:\n{}",
        moved.join("\n")
    );
}

/// A unit slab of the constructed loop `lp` on the sketch plane `xy`.
fn constructed_slab(lp: ConstructedLoop<f64>) -> Extruded<f64> {
    let profile = ConstructedProfile::new(SketchPlane::xy(), vec![lp])
        .validate(tol())
        .unwrap();
    let (side, depth) = (ExtrudeSide::Along, 1.0);
    extrude(&profile, Extrusion::straight(depth, side), tol()).expect("the slab extrudes")
}

/// A three-arc circle of radius `r` about the origin, its first vertex
/// a quarter of a radian round: radials that are rounded sines and
/// cosines, a unit to rounding.
fn split_circle<T: profile::ArcCarrierScalar>(r: f64) -> ProfileLoop<T> {
    let l = T::from_f64;
    profile::circle_split(Point2::new(l(0.0), l(0.0)), l(r), 3, l(0.25), tol())
        .expect("the split circle draws")
        .loop_
        .into_loop()
}

/// **An `f64` loft of arc sections held at `Interval` turns its rims
/// onto radials that enclose a unit.** Two three-arc circles lofted at
/// `f64` and held at `Interval` as points
/// (`sweep::test_support::f64_body_held_as_points_construction`, a test
/// door, the one caller of `ValidatedProfile::lift_onto`): the caps'
/// rims are built from the `f64` canonical form lifted onto the held
/// placements. A lifted radial's two numbers are a unit to rounding, and
/// an arc's rim frame is turned onto its radial with no normalization,
/// so the lift normalizes them at `Interval`: every rim circle's `u_ref`
/// has a width (it is an enclosure, not the `f64` point) and its length
/// holds one.
///
/// Red under the lift carrying an arc's radials through `from_f64`
/// alone (`ValidatedSegment::lift` without its `normalize`): each rim's
/// `u_ref` is a point.
#[test]
fn a_loft_of_arc_sections_at_interval_turns_its_rims_onto_enclosed_units() {
    let top = SketchPlane::<f64>::xy_at(Point3::new(0.0, 0.0, 1.5));
    let lofted = sweep::test_support::f64_body_held_as_points_construction::<Interval>(
        &[
            vec![split_circle::<f64>(1.0)],
            vec![split_circle::<f64>(0.6)],
        ],
        &[SketchPlane::xy(), top],
        1,
        tol(),
    )
    .expect("the f64 loft of arc sections is held at Interval");
    let body: &Body<Interval> = &lofted.body;
    let mut rims = 0;
    for (edge, _) in body.edges() {
        let circle = body
            .edge(edge)
            .and_then(topo::EdgeView::certified)
            .and_then(|c| c.carrier().as_circle());
        let Some(circle) = circle else {
            continue;
        };
        rims += 1;
        let u = circle.frame().u_ref();
        let n = u.norm();
        assert!(
            n.lo() <= 1.0 && 1.0 <= n.hi(),
            "rim {edge:?}: the u_ref's length holds one: [{}, {}]",
            n.lo(),
            n.hi()
        );
        assert!(
            width(u.x) > 0.0 || width(u.y) > 0.0,
            "rim {edge:?}: the u_ref is an enclosure, not the f64 radial's point: {u:?}"
        );
        // And a tight one: a normalization's rounding, not a width the
        // lift made up.
        assert!(
            n.hi() - n.lo() <= ROUNDING,
            "rim {edge:?}: the u_ref's length is one to rounding: [{}, {}]",
            n.lo(),
            n.hi()
        );
    }
    assert!(rims > 0, "the loft's caps have circle rims");
}

/// The half-width of a box on a profile vertex that reads as a box: past
/// every ε row and the band, so a datum fitted to the vertices would
/// store it.
const WIDE_VERTEX_BOX: f64 = 1e-4;

/// **A slab on a turned sketch plane keeps every plane's unit relations
/// as identities, whatever its profile.** The plane is turned about `x`
/// by an angle whose sine and cosine are full-precision `f64` numbers,
/// so the caps and walls stand off every axis. Two readings:
///
/// - Over a box of [`WIDE_VERTEX_BOX`] on a profile corner, eagerly, the
///   caps' normals and `u_ref`s are exact unit vectors: a cap is its
///   station's frame and no profile variable enters it. A cap fitted to
///   its rim (Newell's sum) stores the box, at ±8e-4 here.
/// - In a deferring session at the coincidence door's term budget (the
///   replay's own), every plane's `n·n − 1`, `u·u − 1` and `n·u` decide
///   Zero and discharge, the corner a free symbol: a reading that rests
///   on a cap's or a wall's normal being a unit is a theorem there.
#[test]
fn a_turned_slabs_planes_keep_their_unit_relations_as_identities() {
    use geom_core::predicate::{Band, Sign};
    use geom_core::sym::deferred::{discharge_or_why, with_deferred_session};
    use geom_core::{SymRetry, SymRules};

    fn turned_slab<T: Decide + topo::AtRestPolicy>(corner: T) -> Extruded<T> {
        let frame = RigidMotion::rotation(UnitVec3::exact_x(), T::from_f64(0.7)).unwrap();
        slab(
            SketchPlane::from_frame(frame),
            quad(corner, T::zero()),
            T::one(),
        )
    }

    in_session(|| {
        let built = turned_slab(about_by(0x7c1, 1.0, WIDE_VERTEX_BOX));
        for (name, face) in [
            ("top", built.regions[0].top),
            ("bottom", built.regions[0].bottom),
        ] {
            let (_, normal, u_ref) = plane(&built.body, face);
            assert_exact_unit(&format!("turned slab {name} cap normal"), normal);
            assert_exact_unit(&format!("turned slab {name} cap u_ref"), u_ref);
        }
    });

    let budget = SymBudget {
        max_terms: 256,
        max_degree: 128,
    };
    let band = Band::linear(tol()).unwrap();
    let ((), _) = with_deferred_session(budget, SymRules::shipped(), SymRetry::none(), || {
        let built = turned_slab(Sym::<f64>::param(ParamSymbol::new(0x7c2), 1.0));
        for (name, face) in faces(&built).into_iter().enumerate() {
            let (_, n, u) = plane(&built.body, face);
            for (relation, margin) in [
                ("n·n − 1", n.dot(n) - Sym::one()),
                ("u·u − 1", u.dot(u) - Sym::one()),
                ("n·u", n.dot(u)),
            ] {
                let decided = margin
                    .sign_within(band)
                    .unwrap_or_else(|e| panic!("face {name} {relation} decides: {e:?}"));
                assert_eq!(decided.sign, Sign::Zero, "face {name} {relation} is Zero");
                assert_eq!(
                    discharge_or_why(decided.margin),
                    Ok(()),
                    "face {name} {relation} discharges at the door's budget"
                );
            }
        }
    });
}

/// A parameter boxed to `centre ± half`.
fn about_by(id: u64, centre: f64, half: f64) -> S {
    boxed(id, centre - half, centre + half)
}
