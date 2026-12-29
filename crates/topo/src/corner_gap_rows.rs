//! **Two faces that meet at one vertex alone, the ends of their edges there off
//! it toward each other**: a face's two edges at a vertex end within ε of it, and
//! not at one point, so a corner read as standing at one of the two ends leaves
//! out how far the other reaches.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, embedded};
use crate::construction::FaceSurface;
use crate::polyhedron_by_euler_ops::{Built, P, topology};
use crate::test_support_fixtures::{line, plane_every_face};
use geom_brep::{
    CurveSelector, EdgeCurveSpec, EdgeDescriptionSpec, FaceSense, StatedCurve, SurfacePair,
};
use geom_core::{Band, Point3, Tol, Vec3};

/// A slab whose top is cut into `F` and `G` by a trench (`floor`, `tl`, `tr`) and a
/// ridge (`roof`, `bl`, `br`), each running in from one side to a tip, the two tips
/// at `V`: the one point that `F` and `G` share.
const FACES: &[(&str, &[&str])] = &[
    ("bottom", &["b0", "b3", "b2", "b1"]),
    ("F", &["s0", "TL", "V", "BL", "s3"]),
    ("G", &["TR", "s1", "s2", "BR", "V"]),
    ("front", &["b0", "b1", "s1", "TR", "TRd", "TLd", "TL", "s0"]),
    ("back", &["b2", "b3", "s3", "BL", "BLu", "BRu", "BR", "s2"]),
    ("left", &["b0", "s0", "s3", "b3"]),
    ("right", &["b1", "b2", "s2", "s1"]),
    ("floor", &["TLd", "TRd", "Vd"]),
    ("tl", &["TL", "TLd", "Vd", "V"]),
    ("tr", &["V", "Vd", "TRd", "TR"]),
    ("roof", &["Vu", "BRu", "BLu"]),
    ("bl", &["V", "Vu", "BLu", "BL"]),
    ("br", &["BR", "BRu", "Vu", "V"]),
];

/// How the slab is drawn.
#[derive(Clone, Copy, Debug)]
struct Drawn {
    /// Half the width of the trench and of the ridge at the slab's side.
    a: f64,
    /// The curvature of the walls' feet, either way.
    bend: f64,
    /// Whether the ridge's walls are cylinders as the trench's are, so that each of
    /// `F` and `G` has two arcs at `V`; else planes, and each has a line and an arc.
    round: bool,
    /// How many ε the arcs in the top that bound `F` stand off `V` toward `G`, and
    /// those that bound `G` toward `F`.
    slips: [f64; 2],
    /// How many ε the stored vertex `V` stands from the tips, along `x`.
    vertex: f64,
}

/// The circle through the origin and `end` of curvature `bend`, moved by `dx`: its
/// centre and radius.
fn circle_of(end: [f64; 2], bend: f64, dx: f64) -> ([f64; 2], f64) {
    let [x, y] = end;
    let chord = f64::hypot(x, y);
    let r = 1.0 / bend.abs();
    let h = (r * r - chord * chord / 4.0).sqrt() * bend.signum();
    let n = [-y / chord, x / chord];
    ([x / 2.0 + n[0] * h + dx, y / 2.0 + n[1] * h], r)
}

/// What the question says of the slab, of `F` and `G` where `pair`, and else of
/// every face. Tier 3 passes it.
fn asked(drawn: Drawn, pair: bool) -> Embedding {
    let Drawn { a, bend, .. } = drawn;
    let tol = Tol::witness();
    let [f, g] = drawn.slips.map(|s| s * tol.eps());
    let corners: Vec<(&'static str, P)> = vec![
        ("b0", [-2.0, -2.0, -1.0]),
        ("b1", [2.0, -2.0, -1.0]),
        ("b2", [2.0, 2.0, -1.0]),
        ("b3", [-2.0, 2.0, -1.0]),
        ("s0", [-2.0, -2.0, 0.0]),
        ("s1", [2.0, -2.0, 0.0]),
        ("s2", [2.0, 2.0, 0.0]),
        ("s3", [-2.0, 2.0, 0.0]),
        ("TL", [-a, -2.0, 0.0]),
        ("TR", [a, -2.0, 0.0]),
        ("BR", [a, 2.0, 0.0]),
        ("BL", [-a, 2.0, 0.0]),
        ("V", [0.0, 0.0, 0.0]),
        ("Vd", [0.0, 0.0, -0.5]),
        ("TLd", [-a, -2.0, -0.5]),
        ("TRd", [a, -2.0, -0.5]),
        ("Vu", [0.0, 0.0, 0.5]),
        ("BLu", [-a, 2.0, 0.5]),
        ("BRu", [a, 2.0, 0.5]),
    ];
    let place = |n: &str| corners.iter().find(|(m, _)| *m == n).unwrap().1;
    let pt = Point3::from_array;
    // Each round wall by its foot's far end: that end, the foot's curvature, and how
    // far its arc in the top is moved.
    let walls: Vec<(&str, &str, [f64; 2], f64, f64)> = [
        ("tl", "TL", [-a, -2.0], bend, f),
        ("bl", "BL", [-a, 2.0], -bend, f),
        ("tr", "TR", [a, -2.0], -bend, -g),
        ("br", "BR", [a, 2.0], bend, -g),
    ]
    .into_iter()
    .filter(|w| drawn.round || w.2[1] < 0.0)
    .collect();
    // The circle of the edge from `x` to `y`, where it is an arc.
    let arc_of = |x: &str, y: &str| {
        let foot = |n: &str| n.trim_end_matches(['d', 'u']).to_owned();
        let (p, q) = (foot(x), foot(y));
        let far = match (p.as_str(), q.as_str()) {
            ("V", o) | (o, "V") if o != "V" => o.to_owned(),
            _ => return None,
        };
        let &(.., end, k, dx) = walls.iter().find(|w| w.1 == far)?;
        let z = place(x)[2];
        let moved = if z == 0.0 { dx } else { 0.0 };
        (z == place(y)[2]).then(|| circle_of(end, k, moved))
    };
    let spec = |x: &str, y: &str| {
        let (p, q) = (place(x), place(y));
        let Some((c, r)) = arc_of(x, y) else {
            return line(pt(p), pt(q));
        };
        let angle = |p: P| (p[1] - c[1]).atan2(p[0] - c[0]);
        let (from, to) = (angle(p), angle(q));
        let turn = core::f64::consts::TAU;
        let sweep = (to - from + 0.5 * turn).rem_euclid(turn) - 0.5 * turn;
        let up = sweep.signum();
        let circle = geom::Curve3::circle(
            Point3::new(c[0], c[1], p[2]),
            Vec3::new(0.0, 0.0, up),
            geom_core::Size::fixture(r),
            Vec3::new(1.0, 0.0, 0.0),
        );
        let from = up * from;
        EdgeCurveSpec::arc_of_circle(StatedCurve::new(circle), from, from + sweep.abs()).unwrap()
    };
    // The stored vertices, `V` off the tips.
    let mut stored = corners.clone();
    for (_, p) in stored.iter_mut().filter(|(n, _)| *n == "V") {
        p[0] += drawn.vertex * tol.eps();
    }
    let (mut built, edges): (Built<f64>, _) = topology(&stored, FACES, &spec);
    plane_every_face(&mut built.body, tol);
    for &(name, _, end, k, _) in &walls {
        let (c, r) = circle_of(end, k, 0.0);
        let radial = end[0] / 2.0 - c[0];
        let out = if ["tl", "br"].contains(&name) {
            radial
        } else {
            -radial
        };
        let surface = geom::Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::new(c[0], c[1], 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(r, tol),
        };
        let sense = FaceSense::of_same_sense(out > 0.0);
        let to = FaceSurface::New { surface, sense };
        (built.body)
            .lifting_rechart_refusals_for_tests(|body| body.set_face_surface(built.faces[name], to))
            .unwrap();
    }
    for (edge, x, y) in edges {
        let (s1, s2) = crate::readback::edge_sides(&built.body, edge)
            .unwrap()
            .surfaces();
        let (p, q) = (place(x), place(y));
        let mut middle: P = core::array::from_fn(|i| f64::midpoint(p[i], q[i]));
        if let Some((c, r)) = arc_of(x, y) {
            let m = [middle[0] - c[0], middle[1] - c[1]];
            let l = f64::hypot(m[0], m[1]);
            middle = [c[0] + m[0] / l * r, c[1] + m[1] / l * r, p[2]];
        }
        let mut spec = spec(x, y);
        spec.description = EdgeDescriptionSpec::Intersection {
            pair: SurfacePair::new(s1, s2),
            selector: CurveSelector::Witness(pt(middle)),
        };
        (built.body)
            .lifting_rechart_refusals_for_tests(|body| body.set_edge_curve(edge, spec, tol))
            .unwrap();
    }
    crate::pcurves::mint_pcurves(&mut built.body, tol).expect("pcurves");
    let of = crate::geometric(&built.body, tol).expect("tier 3 passes it");
    let budgets = Budgets {
        max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: 4096,
    };
    let faces = if pair {
        ["F", "G"].map(|n| built.faces[n]).to_vec()
    } else {
        built.body.faces().map(|(k, _)| k).collect()
    };
    embedded(&of, faces, Band::linear(tol).unwrap(), budgets).verdict
}

/// The shapes the rows are asked on.
const SHAPES: [(f64, f64); 4] = [(0.3, 0.2), (0.6, 0.2), (0.6, -0.2), (1.0, -0.2)];

fn drawn((a, bend): (f64, f64), round: bool, slips: [f64; 2]) -> Drawn {
    Drawn {
        a,
        bend,
        round,
        slips,
        vertex: 0.0,
    }
}

/// The first shape of the rows below, each of `F` and `G` with a line and an arc at
/// `V`: refused with the arcs 0.95 ε past `V` onto the other face, and embedded at
/// 0.45 ε each and with `V` itself 0.95 ε off.
#[test]
fn a_corner_reaches_to_where_each_of_its_edges_ends() {
    for (slip, vertex, within) in [(0.45, 0.0, true), (0.95, 0.0, false), (0.0, 0.95, true)] {
        let drawn = Drawn {
            vertex,
            ..drawn(SHAPES[0], false, [slip; 2])
        };
        let got = asked(drawn, true);
        let embedded = matches!(got, Embedding::Embedded);
        assert_eq!(embedded, within, "{slip} and {vertex}: {got:?}");
    }
}

/// **Two faces at a vertex they share alone are refused where their edges' ends
/// there reach past each other by more than ε**: `F` and `G`, each arc moved past
/// `V` onto the other face by 0.95 ε, their lines left at `V`. The two overlap by
/// 1.9 ε beside `V` and tier 3 passes the body. Within ε together, or moved apart,
/// the pair is embedded, and so is the pair of one moved face and one that is not.
/// With the ridge's walls round too, each corner is two moved arcs. Red if a corner
/// is taken to stand at one of its two edges' ends alone
/// ([`crate::injective`]'s `EdgeEnds`).
#[test]
fn two_corners_whose_edges_end_past_each_other_are_held_to_one_eps() {
    for shape in SHAPES {
        for round in [false, true] {
            for (x, y, within) in [
                (0.0, 0.0, true),
                (0.45, 0.45, true),
                (0.9, 0.0, true),
                (0.0, 0.9, true),
                (-0.9, -0.9, true),
                (0.95, 0.95, false),
            ] {
                let got = asked(drawn(shape, round, [x, y]), true);
                assert_eq!(
                    matches!(got, Embedding::Embedded),
                    within,
                    "{shape:?}, round {round}, {x} and {y}: {got:?}"
                );
            }
        }
    }
}

/// The body of [`two_corners_whose_edges_end_past_each_other_are_held_to_one_eps`]
/// asked whole.
#[test]
fn a_slab_whose_corners_reach_past_each_other_is_refused_whole() {
    for shape in SHAPES {
        for (slip, within) in [(0.45, true), (0.95, false)] {
            let got = asked(drawn(shape, false, [slip; 2]), false);
            let embedded = matches!(got, Embedding::Embedded);
            assert_eq!(embedded, within, "{shape:?}, {slip}: {got:?}");
        }
    }
}

/// **The vertex's own error is not what is held**: `V` stored 0.95 ε from where
/// every edge there ends, either way, and nothing slipped. The ends are one point,
/// so the two faces overlap by nothing.
#[test]
fn a_vertex_stored_off_the_point_its_edges_end_at_is_embedded() {
    for shape in SHAPES {
        for round in [false, true] {
            for vertex in [0.95, -0.95] {
                let drawn = Drawn {
                    vertex,
                    ..drawn(shape, round, [0.0; 2])
                };
                let got = asked(drawn, true);
                let embedded = matches!(got, Embedding::Embedded);
                assert!(embedded, "{shape:?}, round {round}, {vertex}: {got:?}");
            }
        }
    }
}
