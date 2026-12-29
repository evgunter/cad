//! **Two faces on one straight edge, each one's surface slipped off the edge
//! into the other**: each slip is within ε and tier 3 passes the body, while
//! the faces cross past the edge as deep as the two slips together. Two planes,
//! and a plane beside a cylinder's or a cone's wall on a ruling.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::body::Body;
use crate::clearance::{
    Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, EngineRefusal, SharedCell, embedded,
};
use crate::construction::FaceSurface;
use crate::entity::FaceKey;
use crate::polyhedron_by_euler_ops::{Built, P, topology};
use crate::poses::Pose;
use crate::test_support_fixtures::{describe_as_intersections, line, plane_every_face};
use geom_brep::{
    CurveSelector, EdgeCurveSpec, EdgeDescriptionSpec, FaceSense, StatedCurve, SurfacePair,
};
use geom_core::{Band, Interval, Point3, Tol, Vec3};

/// The scalars the rows are asked at.
trait Scalar: geom_core::Decide + crate::AtRestPolicy {
    /// What the question says of `pair` in `body`, which tier 3 passes, on a
    /// budget of `pairs` pairs of cells.
    fn says(body: &Body<Self>, pair: Vec<FaceKey>, pairs: usize) -> Embedding;
}

impl Scalar for f64 {
    fn says(body: &Body<Self>, pair: Vec<FaceKey>, pairs: usize) -> Embedding {
        let of = crate::geometric(body, Tol::witness()).expect("tier 3 passes it");
        embedded(&of, pair, band(), budgets(pairs)).verdict
    }
}

impl Scalar for Interval {
    fn says(body: &Body<Self>, pair: Vec<FaceKey>, pairs: usize) -> Embedding {
        let of = crate::geometric(body, Tol::witness()).expect("tier 3 passes it");
        embedded(&of, pair, band(), budgets(pairs)).verdict
    }
}

fn budgets(max_cell_pairs: usize) -> Budgets {
    Budgets {
        max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs,
    }
}

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

type Corners = Vec<(&'static str, P)>;
type Faces = &'static [(&'static str, &'static [&'static str])];

/// A wedge on a hinge a metre long, a metre wide, its top rising `rise`.
fn wedge(rise: f64) -> (Corners, Faces) {
    let corners = vec![
        ("H0", [0.0, 0.0, 0.0]),
        ("H1", [0.0, 1.0, 0.0]),
        ("B0", [1.0, 0.0, 0.0]),
        ("B1", [1.0, 1.0, 0.0]),
        ("T0", [1.0, 0.0, rise]),
        ("T1", [1.0, 1.0, rise]),
    ];
    let faces: Faces = &[
        ("bottom", &["H0", "H1", "B1", "B0"]),
        ("top", &["H0", "T0", "T1", "H1"]),
        ("back", &["B0", "B1", "T1", "T0"]),
        ("front", &["H0", "B0", "T0"]),
        ("behind", &["H1", "T1", "B1"]),
    ];
    (corners, faces)
}

/// A slab whose top is cut by a groove of triangular section `w` across,
/// closed at its inner end by the wall `End`, which rises `lean` for each
/// unit it runs back under the top.
fn grooved(w: f64, lean: f64) -> (Corners, Faces) {
    let back = -w / lean;
    let corners = vec![
        ("L0", [-20.0, -20.0, -5.0]),
        ("L1", [20.0, -20.0, -5.0]),
        ("L2", [20.0, 20.0, -5.0]),
        ("L3", [-20.0, 20.0, -5.0]),
        ("U0", [-20.0, -20.0, 0.0]),
        ("U1", [20.0, -20.0, 0.0]),
        ("U2", [20.0, 20.0, 0.0]),
        ("U3", [-20.0, 20.0, 0.0]),
        ("a0", [0.0, 0.0, 0.0]),
        ("a1", [back, 0.0, -w]),
        ("a2", [0.0, w, 0.0]),
        ("b0", [20.0, 0.0, 0.0]),
        ("b1", [20.0, 0.0, -w]),
        ("b2", [20.0, w, 0.0]),
    ];
    let faces: Faces = &[
        ("bottom", &["L0", "L3", "L2", "L1"]),
        ("front", &["L0", "L1", "U1", "U0"]),
        ("back", &["L2", "L3", "U3", "U2"]),
        ("left", &["L3", "L0", "U0", "U3"]),
        ("top", &["U0", "U1", "b0", "a0", "a2", "b2", "U2", "U3"]),
        ("End", &["a0", "a1", "a2"]),
        ("right", &["L1", "L2", "U2", "b2", "b1", "b0", "U1"]),
        ("s0", &["a0", "b0", "b1", "a1"]),
        ("s1", &["a1", "b1", "b2", "a2"]),
    ];
    (corners, faces)
}

/// The body with each named face's plane moved by its own number of ε along
/// the unit vector given, and what the question says of that pair on a budget of
/// `pairs` pairs of cells.
fn asked<T: Scalar>(
    (corners, faces): (Corners, Faces),
    pair: [(&'static str, P, f64); 2],
    pairs: usize,
) -> Embedding {
    let tol = Tol::witness();
    let k = T::from_f64;
    let at = |name: &str| {
        let p = corners.iter().find(|(n, _)| *n == name).unwrap().1;
        Point3::from_array(p.map(k))
    };
    let (mut built, _): (Built<T>, _) = topology(&corners, faces, &|a, b| line(at(a), at(b)));
    plane_every_face(&mut built.body, tol);
    for (name, way, slip) in pair {
        let face = built.faces[name];
        let of = built.body.get_face(face).unwrap();
        let (surface, sense) = (of.surface, of.sense);
        let &geom::Surface::Plane { frame } = built.body.get_surface(surface).unwrap() else {
            unreachable!("a plane")
        };
        let [x, y, z] = way.map(|c| k(c * slip * tol.eps()));
        let origin = frame.origin() + Vec3::new(x, y, z);
        let surface = geom::Surface::Plane {
            frame: geom::Frame::new(origin, frame.axis(), frame.u_ref()),
        };
        let to = FaceSurface::New { surface, sense };
        built.body.set_face_surface(face, to).unwrap();
    }
    describe_as_intersections(&mut built.body, tol);
    let pair = pair.map(|(name, ..)| built.faces[name]).to_vec();
    T::says(&built.body, pair, pairs)
}

/// What the question says of a wedge rising `rise`, its two planes
/// slipped `slip` ε into each other.
fn slipped_wedge<T: Scalar>(rise: f64, slip: f64) -> Embedding {
    let n = f64::hypot(rise, 1.0);
    let into = [
        ("bottom", [0.0, 0.0, 1.0], slip),
        ("top", [rise / n, 0.0, -1.0 / n], slip),
    ];
    asked::<T>(wedge(rise), into, 65_536)
}

/// What it says of a groove's leaning end wall and the top it runs
/// under, slipped alike.
fn slipped_wall<T: Scalar>(w: f64, lean: f64, slip: f64) -> Embedding {
    let n = f64::hypot(1.0, lean);
    let into = [
        ("End", [-lean / n, 0.0, 1.0 / n], slip),
        ("top", [0.0, 0.0, -1.0], slip),
    ];
    asked::<T>(grooved(w, lean), into, 65_536)
}

/// That a pair holds with neither slipped, with each slipped three tenths of ε
/// in and with each slipped 0.95 ε out; and what it says at 0.95 ε in.
fn held(what: &str, of: impl Fn(f64) -> Embedding) -> Embedding {
    for slip in [0.0, 0.3, -0.95] {
        let got = of(slip);
        assert!(
            matches!(got, Embedding::Embedded),
            "{what}, {slip}: {got:?}"
        );
    }
    of(0.95)
}

/// [`held`], and at 0.95 ε in refused at the edge.
fn held_and_refused_there(what: &str, of: impl Fn(f64) -> Embedding) {
    let got = held(what, of);
    assert!(
        matches!(
            got,
            Embedding::Refused(EngineRefusal::Uncertified {
                shared: SharedCell::Edge(_),
                ..
            })
        ),
        "{what}, slipped in: {got:?}"
    );
}

/// **Two planes slipped off their shared edge into each other by more than ε
/// together are refused, at that edge and at once** ([`held_and_refused_there`]): a wedge a metre
/// long rising a tenth. Tier 3 passes the body, each plane being within ε of the
/// edge. Red if a side on the edge a separator is built through is taken to be
/// on it, or the edge's graph is not read as that plane is.
#[test]
fn two_planes_slipped_into_each_other_are_refused_past_one_eps() {
    held_and_refused_there("a wedge", |slip| slipped_wedge::<f64>(0.1, slip));
}

/// [`two_planes_slipped_into_each_other_are_refused_past_one_eps`] for a wedge
/// rising 30 ε, and at slopes of a hundredth to a half, and for an end wall
/// leaning back under a top, a metre across and 500 ε.
fn planes_at_every_slope<T: Scalar>() {
    let eps = Tol::witness().eps();
    for rise in [30.0 * eps, 0.01, 0.1, 0.5] {
        held_and_refused_there(&format!("a wedge of {rise}"), |slip| {
            slipped_wedge::<T>(rise, slip)
        });
    }
    for w in [500.0 * eps, 1.0] {
        for lean in [2.0, 0.5, 0.1] {
            held_and_refused_there(&format!("a wall {w} across, {lean}"), |slip| {
                slipped_wall::<T>(w, lean, slip)
            });
        }
    }
}

#[test]
fn two_planes_slipped_at_every_slope_are_held_to_one_eps() {
    planes_at_every_slope::<f64>();
}

#[test]
fn two_planes_slipped_at_every_slope_are_held_to_one_eps_at_interval() {
    planes_at_every_slope::<Interval>();
}

/// A slab with a boss on its top whose front `Y` climbs out over the top `X`
/// from their shared edge, a metre long, `rise` for each unit it runs. `X` goes
/// on past both ends of that edge, round its own reflex corners there.
fn overhung(rise: f64) -> (Corners, Faces) {
    let corners = vec![
        ("B0", [-2.0, -1.0, -1.0]),
        ("B1", [3.0, -1.0, -1.0]),
        ("B2", [3.0, 3.0, -1.0]),
        ("B3", [-2.0, 3.0, -1.0]),
        ("S0", [-2.0, -1.0, 0.0]),
        ("S1", [3.0, -1.0, 0.0]),
        ("S2", [3.0, 3.0, 0.0]),
        ("S3", [-2.0, 3.0, 0.0]),
        ("E0", [0.0, 0.0, 0.0]),
        ("E1", [1.0, 0.0, 0.0]),
        ("K0", [0.0, -1.0, 0.0]),
        ("K1", [1.0, -1.0, 0.0]),
        ("T0", [0.0, 1.0, rise]),
        ("T1", [1.0, 1.0, rise]),
        ("U0", [0.0, -1.0, rise]),
        ("U1", [1.0, -1.0, rise]),
    ];
    let faces: Faces = &[
        ("bottom", &["B0", "B3", "B2", "B1"]),
        ("back", &["B0", "B1", "S1", "K1", "U1", "U0", "K0", "S0"]),
        ("left", &["B0", "S0", "S3", "B3"]),
        ("right", &["B1", "B2", "S2", "S1"]),
        ("front", &["B2", "B3", "S3", "S2"]),
        ("X", &["S0", "K0", "E0", "E1", "K1", "S1", "S2", "S3"]),
        ("Y", &["E0", "T0", "T1", "E1"]),
        ("boss left", &["K0", "U0", "T0", "E0"]),
        ("boss right", &["K1", "E1", "T1", "U1"]),
        ("boss top", &["U0", "U1", "T1", "T0"]),
    ];
    (corners, faces)
}

/// What the question says of [`overhung`]'s `X` and `Y`, slipped `x` and `y`
/// ε into each other, `Y` the pair's first where `turned`.
fn slipped_boss<T: Scalar>(turned: bool, rise: f64, x: f64, y: f64) -> Embedding {
    let n = f64::hypot(rise, 1.0);
    let mut into = [
        ("X", [0.0, 0.0, 1.0], x),
        ("Y", [0.0, rise / n, -1.0 / n], y),
    ];
    if turned {
        into.reverse();
    }
    asked::<T>(overhung(rise), into, 4096)
}

/// **Two planes slipped unlike amounts off a shared edge are held to what they
/// overlap by, read the way it is least, and not by which of the two slipped the
/// further** ([`overhung`]): the overlap is how far the one lies past the other
/// along either one's normal, the less of the two, and each of these pairs is
/// within ε so, though past it along the normal between them. Either face may
/// slip the further. Red if no plane that leans onto a face is asked
/// ([`crate::injective`]'s `leaning_planes`), or one is asked for one face alone.
#[test]
fn two_planes_slipped_unlike_amounts_are_embedded_either_way_about() {
    for (x, y) in [(0.95, 0.3), (0.3, 0.95)] {
        let got = slipped_boss::<f64>(false, 1.0, x, y);
        assert!(matches!(got, Embedding::Embedded), "{x} and {y}: {got:?}");
    }
}

/// [`two_planes_slipped_unlike_amounts_are_embedded_either_way_about`] at more
/// slopes and with either face the pair's first. Past ε along both normals the
/// pair is refused, as with 0.95 ε each.
fn unlike_slips<T: Scalar>() {
    for turned in [false, true] {
        for (rise, a, b) in [
            (1.0, 0.95, 0.3),
            (4.0, 0.95, 0.5),
            (0.5, 0.8, 0.27),
            (1.0, -0.95, -0.95),
        ] {
            for (x, y) in [(a, b), (b, a)] {
                let got = slipped_boss::<T>(turned, rise, x, y);
                assert!(
                    matches!(got, Embedding::Embedded),
                    "rising {rise}, {x} and {y}, turned {turned}: {got:?}"
                );
            }
        }
        for rise in [0.5, 1.0] {
            let got = slipped_boss::<T>(turned, rise, 0.95, 0.95);
            let refused = matches!(got, Embedding::Refused(_));
            assert!(refused, "rising {rise}, turned {turned}: {got:?}");
        }
    }
}

#[test]
fn two_planes_slipped_unlike_amounts_are_held_alike_either_way_about() {
    unlike_slips::<f64>();
}

#[test]
fn two_planes_slipped_unlike_amounts_are_held_alike_either_way_about_at_interval() {
    unlike_slips::<Interval>();
}

/// [`overhung`], its boss 2 high at one end and 0.7 at the other, so its front
/// is two triangles: `Y`, on `X`'s corner `E0` alone, and `Z` beside it.
fn split_front() -> (Corners, Faces) {
    let (mut corners, _) = overhung(1.0);
    for (name, p) in &mut corners {
        match *name {
            "T0" | "U0" => p[2] = 2.0,
            "T1" | "U1" => p[2] = 0.7,
            _ => {}
        }
    }
    let faces: Faces = &[
        ("bottom", &["B0", "B3", "B2", "B1"]),
        ("back", &["B0", "B1", "S1", "K1", "U1", "U0", "K0", "S0"]),
        ("left", &["B0", "S0", "S3", "B3"]),
        ("right", &["B1", "B2", "S2", "S1"]),
        ("front", &["B2", "B3", "S3", "S2"]),
        ("X", &["S0", "K0", "E0", "E1", "K1", "S1", "S2", "S3"]),
        ("Y", &["E0", "T0", "T1"]),
        ("Z", &["E0", "T1", "E1"]),
        ("boss left", &["K0", "U0", "T0", "E0"]),
        ("boss right", &["K1", "E1", "T1", "U1"]),
        ("boss top", &["U0", "U1", "T1", "T0"]),
    ];
    (corners, faces)
}

/// **Two planes at a vertex they share alone are held along the one plane
/// between their corners, so by which of them slipped the further**
/// ([`split_front`]): each pair here is 1.07 ε past the other along one face's
/// normal and 0.67 ε along the other's, and is within ε. It is embedded where
/// the front slipped the further, and refused where the top did. *Not yet* held
/// alike: no plane that leans onto a face is asked at a vertex
/// (`work/embedgate/two-planes-at-a-vertex-alone-are-held-by-which-one-slipped-further.md`).
#[test]
fn two_planes_slipped_unlike_amounts_at_a_vertex_alone_are_held_by_which_slipped_further() {
    let of = |x: f64, y: f64| {
        let n = f64::sqrt(1.3 * 1.3 + 2.0 * 2.0 + 1.0);
        let into = [
            ("X", [0.0, 0.0, 1.0], x),
            ("Y", [-1.3 / n, 2.0 / n, -1.0 / n], y),
        ];
        asked::<f64>(split_front(), into, 256)
    };
    let (front, top) = (of(0.3, 0.95), of(0.95, 0.3));
    assert!(matches!(front, Embedding::Embedded), "the front: {front:?}");
    assert!(matches!(top, Embedding::Refused(_)), "the top: {top:?}");
}

/// The bar of [`slipped_round`]: its faces, each a cycle about its outward
/// normal.
const BAR: Faces = &[
    ("bottom", &["A0", "D0", "C0", "B0"]),
    ("top", &["A1", "B1", "C1", "D1"]),
    ("flat", &["A0", "B0", "B1", "A1"]),
    ("round", &["B0", "C0", "C1", "B1"]),
    ("back", &["C0", "D0", "D1", "C1"]),
    ("left", &["D0", "A0", "A1", "D1"]),
];

/// **A bar with a hollow round wall**, placed in `pose`: its bottom the unit
/// square with the side `x = 1` an arc about `(1.5, 0.5)`, its top the same drawn
/// in toward that axis by `taper` of it. So the wall is a cylinder's where
/// `taper` is 0, and else a cone's, and it meets the plane `flat` on one of its
/// rulings, at half a right angle or so inside the bar. The plane is slipped
/// `slip` ε into the bar and the wall as far out from its axis, so each into the
/// other: what the question says of the two.
fn slipped_round<T: Scalar>(taper: f64, pose: &Pose, slip: f64) -> Embedding {
    let tol = Tol::witness();
    let k = T::from_f64;
    let pt = |p: P| Point3::from_array((pose.place)(p).map(k));
    let vec = |v: P| {
        let [x, y, z] = (pose.turn)(v).map(k);
        Vec3::new(x, y, z)
    };
    let (z_axis, x_axis) = ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    let r = 0.5_f64.sqrt();
    // Each corner of the bottom, and the top's over it.
    let place = |name: &str| -> P {
        let y = if name.starts_with(['A', 'B']) {
            0.0
        } else {
            1.0
        };
        let round = name.starts_with(['B', 'C']);
        let z: f64 = name[1..].parse().unwrap();
        let near = z * taper;
        let y = y + (0.5 - y) * near;
        [if round { 1.0 + 0.5 * near } else { 0.0 }, y, z]
    };
    let corners: Corners = ["A0", "B0", "C0", "D0", "A1", "B1", "C1", "D1"]
        .map(|name| (name, (pose.place)(place(name))))
        .to_vec();
    let on_the_arc = |a: &str, b: &str| {
        let round = |c: &str| c.starts_with(['B', 'C']);
        round(a) && round(b) && a[1..] == b[1..]
    };
    // From `C` to `B` the arc runs counterclockwise about the axis.
    let spec = |a: &str, b: &str| {
        if !on_the_arc(a, b) {
            return line(pt(place(a)), pt(place(b)));
        }
        let turn = core::f64::consts::FRAC_PI_4;
        let (up, from) = if a.starts_with('C') {
            (1.0, 3.0 * turn)
        } else {
            (-1.0, -5.0 * turn)
        };
        let z = place(a)[2];
        let circle = geom::Curve3::circle(
            pt([1.5, 0.5, z]),
            vec([0.0, 0.0, up]),
            geom_core::Size::fixture(k(r * (1.0 - taper * z))),
            vec(x_axis),
        );
        EdgeCurveSpec::arc_of_circle(StatedCurve::new(circle), k(from), k(from + 2.0 * turn))
            .unwrap()
    };
    let (mut built, edges) = topology(&corners, BAR, &spec);
    plane_every_face(&mut built.body, tol);
    let off = slip * tol.eps();
    let frame = |at: P, axis: P| geom::Frame::new(pt(at), vec(axis), vec(x_axis));
    // `flat` leans in with the taper; its normal out of the bar.
    let long = f64::hypot(1.0, 0.5 * taper);
    let out = [0.0, -1.0 / long, 0.5 * taper / long];
    let flat = geom::Surface::Plane {
        frame: frame(out.map(|c| -off * c), out),
    };
    let round = if taper == 0.0 {
        geom::Surface::Cylinder {
            frame: frame([1.5, 0.5, 0.0], z_axis),
            radius: geom::Radius::fixture(k(r + off), tol),
        }
    } else {
        let half = (r * taper).atan();
        let apex = [1.5, 0.5, 1.0 / taper + off / half.sin()];
        geom::Surface::Cone(geom::Cone::at_apex(
            frame(apex, [0.0, 0.0, -1.0]),
            geom::ConeSlope::fixture_half_angle(k(half)),
        ))
    };
    for (name, surface, out) in [("flat", flat, true), ("round", round, false)] {
        let sense = FaceSense::of_same_sense(out);
        let (face, to) = (built.faces[name], FaceSurface::New { surface, sense });
        (built.body)
            .lifting_rechart_refusals_for_tests(|body| body.set_face_surface(face, to))
            .unwrap();
    }
    for (edge, a, b) in edges {
        let (s1, s2) = crate::readback::edge_sides(&built.body, edge)
            .unwrap()
            .surfaces();
        let (p, q) = (place(a), place(b));
        let middle = if on_the_arc(a, b) {
            [1.5 - r * (1.0 - taper * p[2]), 0.5, p[2]]
        } else {
            core::array::from_fn(|i| f64::midpoint(p[i], q[i]))
        };
        let mut spec = spec(a, b);
        spec.description = EdgeDescriptionSpec::Intersection {
            pair: SurfacePair::new(s1, s2),
            selector: CurveSelector::Witness(pt(middle)),
        };
        (built.body)
            .lifting_rechart_refusals_for_tests(|body| body.set_edge_curve(edge, spec, tol))
            .unwrap();
    }
    crate::pcurves::mint_pcurves(&mut built.body, tol).expect("pcurves");
    let pair = ["flat", "round"].map(|name| built.faces[name]).to_vec();
    T::says(&built.body, pair, 1024)
}

/// **A plane and a round wall slipped off the ruling they share into each other
/// by more than ε together are refused** ([`held`]), here on a budget of cells
/// that the pair within ε is held in: a cylinder's wall and a cone's, as built
/// and turned off every axis. Red if the wall's side is not read
/// off the straight edge's graph ([`crate::injective`]'s `off_graph`), under
/// which the pair is asked again once the planes through the edge refuse it.
fn walls_on_a_ruling<T: Scalar>() {
    for taper in [0.0, 0.25] {
        for pose in &crate::poses::POSES[..2] {
            let what = format!("tapered {taper}, {}", pose.name);
            let got = held(&what, |slip| slipped_round::<T>(taper, pose, slip));
            assert!(matches!(got, Embedding::Refused(_)), "{what}: {got:?}");
        }
    }
}

#[test]
fn a_plane_and_a_wall_slipped_off_their_ruling_are_held_to_one_eps() {
    walls_on_a_ruling::<f64>();
}

#[test]
fn a_plane_and_a_wall_slipped_off_their_ruling_are_held_to_one_eps_at_interval() {
    walls_on_a_ruling::<Interval>();
}
