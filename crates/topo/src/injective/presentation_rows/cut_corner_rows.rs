//! **A plane's corner cut into two pieces at a vertex the pair shares
//! alone** ([`present_cut_corner`]): two plane faces that meet at vertex 1,
//! the origin, and nowhere else near it, though a rim of each runs on
//! through it or turns past a straight angle. Every certificate here is
//! also asked of [`Face::holds`], which reads a point against the two arcs
//! in closed form and nothing of the question's.

use core::f64::consts::{FRAC_PI_2, PI};

use super::*;

type V = [f64; 3];

const X: V = [1.0, 0.0, 0.0];

fn dot(a: V, b: V) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

fn along(p: V, d: V, t: f64) -> V {
    core::array::from_fn(|k| t.mul_add(d[k], p[k]))
}

/// An edge at the vertex: its heading in the face's chart, and its bend
/// counter-clockwise there, per metre (a line at zero).
type Arm = (f64, f64);

/// The face of the plane of `u` and `w`, counter-clockwise from the arm
/// `out`, which its loop leaves the vertex on, round to `into`, which it
/// arrives on; moved by `shift`, its vertex still listed at the origin.
#[derive(Clone, Copy, Debug)]
struct Face {
    u: V,
    w: V,
    out: Arm,
    into: Arm,
    shift: V,
}

impl Face {
    /// The face beside a rim running straight through the vertex along
    /// `±t`, on the side `toward`: at the distance `s` along `t` the rim
    /// has bent `ahead·s²/2` along `+x`, and `behind·s²/2` along `−t`.
    fn beside(t: V, toward: f64, (ahead, behind): (f64, f64)) -> Self {
        Self {
            u: t,
            w: X.map(|c| toward * c),
            out: (0.0, toward * ahead),
            into: (PI, -toward * behind),
            shift: [0.0; 3],
        }
    }

    fn moved(self, h: f64) -> Self {
        Self {
            shift: X.map(|c| h * c),
            ..self
        }
    }

    /// The heading `a` of the chart in space, and its left.
    fn heading(&self, a: f64) -> (V, V) {
        let (s, c) = a.sin_cos();
        let mix = |x: f64, y: f64| core::array::from_fn(|k| x.mul_add(self.u[k], y * self.w[k]));
        (mix(c, s), mix(-s, c))
    }

    /// **Whether the face holds `p`**, a point of its plane nearer the
    /// vertex than its arms reach: a circle's point at the distance `r`
    /// from a point of it is `asin(κr/2)` off the tangent there.
    fn holds(&self, p: V) -> bool {
        let q = along(p, self.shift, -1.0);
        let (x, y) = (dot(q, self.u), dot(q, self.w));
        let r = x.hypot(y);
        let at = |(a, k): Arm| a + (0.5 * k * r).asin();
        let turn = |a: f64| a.rem_euclid(2.0 * PI);
        turn(y.atan2(x) - at(self.out)) <= turn(at(self.into) - at(self.out))
    }

    fn normal(&self) -> V {
        let ([a, b, c], [d, e, f]) = (self.u, self.w);
        [b * f - c * e, c * d - a * f, a * e - b * d]
    }

    fn built(&self, keys: (u64, u64)) -> (Surface<Interval>, Boundary) {
        let v3 = |[x, y, z]: V| Vec3::new(iv0(x), iv0(y), iv0(z));
        let point = |p: V| origin() + v3(p);
        let rim = |key: u64, (a, k): Arm, plus: bool| {
            let (t, left) = self.heading(a);
            let arc = if k == 0.0 {
                chord_segment(point(self.shift), point(along(self.shift, t, 0.5)))
            } else {
                let toward = v3(left.map(|c| -c * k.signum()));
                let circle = Curve3::circle(
                    point(along(self.shift, left, k.recip())),
                    toward.cross(v3(t)),
                    geom_core::Size::fixture(iv0(k.recip().abs())),
                    toward,
                );
                (circle, (iv0(0.0), iv0(0.5 * k.abs())))
            };
            Rim {
                stated: None,
                key: edge(key),
                arc: Some(arc),
                ends: [vertex(1), vertex(key + 100)],
                uses: vec![Use {
                    plus,
                    image: None,
                    iso: None,
                    curve: None,
                }],
                ..Rim::bare()
            }
        };
        let edges = vec![rim(keys.0, self.into, false), rim(keys.1, self.out, true)];
        let far = |r: &Rim| {
            let (c, (_, t)) = r.arc.as_ref().unwrap();
            c.eval(*t)
        };
        // A vertex of the face off both arms: its run from a rim that runs
        // straight on is read off its vertices.
        let middle = 0.5 * (self.out.0 + self.into.0);
        let vertices = BTreeMap::from([
            (vertex(1), origin()),
            (vertex(keys.0 + 100), far(&edges[0])),
            (vertex(keys.1 + 100), far(&edges[1])),
            (
                vertex(keys.0 + 200),
                point(along(self.shift, self.heading(middle).0, 0.5)),
            ),
        ]);
        (
            Surface::Plane {
                frame: geom::Frame::new(point(self.shift), v3(self.normal()), v3(self.u)),
            },
            Boundary {
                sense: geom_brep::FaceSense::ALONG,
                edges,
                vertices,
                ..Boundary::default()
            }
            .with_runs()
            .with_vertex_runs(&[vertex(1)]),
        )
    }
}

/// What the pair's cells `±half` about the vertex they share alone are
/// told, first face first and second face first.
fn told_in(f: &Face, g: &Face, half: f64) -> [Outcome; 2] {
    let (f, g) = (f.built((10, 11)), g.built((20, 21)));
    let local = both_rims_and_vertex_1();
    let about = (-half, half);
    let (x, y) = (
        cell_keyed(1, &f, &local, about, about),
        cell_keyed(2, &g, &local, about, about),
    );
    let near = Near {
        edges: Vec::new(),
        vertices: vec![vertex(1)],
    };
    let none = FacePoses::default();
    [(&x, &y), (&y, &x)].map(|(x, y)| departure(x, y, &near, band(), true, (&none, &none)))
}

/// Whether [`told_in`] certifies the pair, alike either way.
fn certified_in(f: &Face, g: &Face, half: f64) -> bool {
    let [a, b] = told_in(f, g, half).map(|got| matches!(got, Outcome::Certified { .. }));
    assert_eq!(a, b, "either face first");
    a
}

/// The least distance from the vertex at which the two faces' planes'
/// common line, sampled to `half`, holds a point of both.
fn meet(f: &Face, g: &Face, half: f64) -> Option<f64> {
    let ([a, b, c], [d, e, h]) = (f.normal(), g.normal());
    let line = [b * h - c * e, c * d - a * h, a * e - b * d];
    let line = line.map(|x| x / dot(line, line).sqrt());
    (1..=500).map(|k| half * f64::from(k) / 500.0).find(|&r| {
        [r, -r].iter().any(|&t| {
            let p = along([0.0; 3], line, t);
            f.holds(p) && g.holds(p)
        })
    })
}

/// [`certified_in`] a 2 cm cell, a certificate held to [`meet`].
fn certified(f: &Face, g: &Face) -> bool {
    let got = certified_in(f, g, 0.01);
    assert!(
        !(got && meet(f, g, 0.01).is_some()),
        "certified, and the faces meet {:?} from the vertex: {f:?} {g:?}",
        meet(f, g, 0.01)
    );
    got
}

/// The four poses of ordinary bodies whose rims both run on through the
/// vertex: `F` toward `+x`, `G` toward `−x`, on planes 7.77°, 36.87°, 90°
/// and 26.57° apart, a rim of each pose bending across `x = 0`.
fn poses() -> [(&'static str, Face, Face); 4] {
    let r = |c: f64, s: f64| {
        let l = c.hypot(s);
        [0.0, c / l, s / l]
    };
    let pose = |f: V, a: (f64, f64), g: V, b: (f64, f64)| {
        (Face::beside(f, 1.0, a), Face::beside(g, -1.0, b))
    };
    let (f1, g1) = pose(r(5.0, 2.0), (0.862, 0.138), r(4.0, 1.0), (0.059, 0.941));
    let (f2, g2) = pose(r(2.0, 1.0), (0.2, 0.8), r(1.0, 2.0), (0.2, 0.2));
    let (f3, g3) = pose(r(1.0, 0.0), (0.0, -1.0), r(0.0, 1.0), (-1.0, -1.0));
    let (f4, g4) = pose(r(1.0, 0.0), (0.0, -1.0), r(2.0, 1.0), (-0.2, -0.2));
    [
        ("a trace between two edges", f1, g1),
        ("a steep foot off a node", f2, g2),
        ("a rod's foot on a plate", f3, g3),
        ("a square mouth and a foot", f4, g4),
    ]
}

/// **Two faces whose rims both run on through a vertex they share alone
/// are parted there**, whichever way a rim bends across the plane that
/// holds both tangents. Red if a corner not under a straight angle is
/// read whole: that plane is then the only one, and a rim crosses it.
#[test]
fn rims_running_on_through_a_vertex_shared_alone_are_parted() {
    for (what, f, g) in poses() {
        assert!(certified(&f, &g), "{what}");
    }
}

/// **A cell too wide to cut a corner in splits**: over half a metre, the
/// first pose's rims bend out of their quadrants, though each face is read
/// there as a run through the vertex, which no smaller cell parts from
/// another run. Red if such a pair is refused at once.
#[test]
fn a_cell_too_wide_to_cut_a_corner_splits() {
    let [(_, f, g), ..] = poses();
    for got in told_in(&f, &g, 0.25) {
        assert!(matches!(got, Outcome::Split { .. }), "{got:?}");
    }
}

/// **The same faces on one side of the vertex cross, and are not
/// parted**: `G` turned onto `F`'s side of the common line, or `F` onto
/// `G`'s, so the two share the line from the vertex on. The control the
/// poses above are certified beside: the line is on both faces' cuts, in
/// both pieces of each.
#[test]
fn rims_running_on_through_a_vertex_on_one_side_of_it_are_not_parted() {
    for (what, f, g) in poses() {
        let turned = |f: &Face| Face {
            w: f.w.map(|c| -c),
            ..*f
        };
        assert!(meet(&f, &turned(&g), 0.01).is_some(), "{what}: a crossing");
        assert!(!certified(&f, &turned(&g)), "{what}: G on F's side");
        assert!(!certified(&turned(&f), &g), "{what}: F on G's side");
    }
}

/// **A corner's slide along its face off the vertex is held within ε.** `G`
/// moved by `h` along the planes' common line onto `F`, the vertex still
/// listed: the move is a slide, and the two overlap along the line by `h`.
/// At `0.5ε` that is the shared vertex's own error, and the pair is parted;
/// from `1.2ε` on it is not. Red if the corner is read by its part across
/// the separator alone, which for the 7.77° pose is a fifteenth of `h`.
#[test]
fn a_corner_moved_past_eps_off_its_vertex_is_not_parted() {
    let eps = Tol::witness().eps();
    for (what, f, g) in poses() {
        assert!(certified_in(&f, &g.moved(0.5 * eps), 0.01), "{what}: 0.5ε");
        for h in [1.2 * eps, 2.0 * eps, 1e-3] {
            assert!(!certified_in(&f, &g.moved(h), 0.01), "{what}: {h:e}");
            assert!(!certified_in(&f.moved(-h), &g, 0.01), "{what}: F by {h:e}");
        }
    }
}

/// **What is granted: the slide and the offset off the face, each within
/// ε**, as tier 3 decides them. On the 90° pose, `G` slid `0.9ε` and lifted
/// `0.6ε` off its plane stands `1.08ε` from the vertex and is parted, its
/// part across each separator within ε too; slid `1.2ε` and not lifted, it
/// is not. The most the two leave is about `1.41ε`.
#[test]
fn a_corner_slid_and_lifted_each_within_eps_is_parted() {
    let eps = Tol::witness().eps();
    let [_, _, (_, f, g), _] = poses();
    let at = |slide: f64, lift: f64| {
        let n = g.normal();
        let shift = core::array::from_fn(|k| eps * slide.mul_add(X[k], lift * n[k]));
        certified_in(&f, &Face { shift, ..g }, 0.01)
    };
    assert!(at(0.9, 0.6) && at(0.9, -0.6), "1.08ε from the vertex");
    assert!(!at(1.2, 0.0), "a slide of 1.2ε");
}

/// **Tier 3 passes no body with an edge's end that far off its vertex**, so
/// the question is never asked of one: a cube with a corner stored `h`
/// along its edge on `x`, off the point that edge ends at. Valid at `0.6ε`;
/// at `1.2ε` refused, naming that edge, which the slide leaves on its own
/// line. Red if an end is read by its distance off the edge's line.
#[test]
fn an_edges_end_past_eps_off_its_vertex_is_no_valid_body() {
    let tol = Tol::witness();
    let unit = (0.0, 1.0);
    let cube = crate::test_support_fixtures::brick::<f64>(unit, unit, unit, tol);
    let at = |v: VertexKey| {
        let (_, p) = cube.vertex_points().find(|&(w, _)| w == v).unwrap();
        [p.x, p.y, p.z]
    };
    let on_x = |&e: &EdgeKey| {
        let (a, b) = crate::query::edge_ends(&cube, e);
        [a, b].iter().all(|&v| at(v)[1..] == [0.0, 0.0])
    };
    let edge = cube.edges().map(|(e, _)| e).find(on_x).unwrap();
    let corner = cube.vertices.keys().find(|&v| at(v) == [0.0; 3]).unwrap();
    let moved = |h: f64| {
        let mut body = cube.clone();
        let key = body.vertices[corner].point;
        body.points[key].x += h;
        crate::geometric(&body, tol).map(|_| ())
    };
    let eps = tol.eps();
    assert!(moved(0.6 * eps).is_ok(), "0.6ε");
    let found = moved(1.2 * eps).expect_err("1.2ε");
    assert!(
        found
            .iter()
            .any(|f| format!("{f:?}").contains(&format!("{edge:?}"))),
        "the edge along the slide: {edge:?} in {found:?}"
    );
}

/// **A reflex corner of two arcs is parted from a face leaving into the
/// sector it leaves open, and from none that runs into it.** The corner
/// is the floor less the 80° sector about `−x`; the partner a wall
/// standing on a chord of that sector. Red if the corner is read by one
/// quadrant, or its two pieces leave out part of it.
#[test]
fn a_reflex_corner_of_two_arcs_is_parted_from_a_face_in_the_open_sector() {
    let (y, z) = ([0.0, 1.0, 0.0], [0.0, 0.0, 1.0]);
    let open = 40.0_f64.to_radians();
    for bend in [-0.8, 0.0, 0.8] {
        let floor = Face {
            u: X,
            w: y,
            out: (PI + open, bend),
            into: (3.0 * PI - open, 0.5),
            shift: [0.0; 3],
        };
        let wall = |heading: f64| {
            let (s, c) = heading.to_radians().sin_cos();
            // Upright on the heading, its lower rim 10° under the floor.
            Face {
                u: [c, s, 0.0],
                w: z,
                out: (-10.0_f64.to_radians(), 0.3),
                into: (FRAC_PI_2, -0.3),
                shift: [0.0; 3],
            }
        };
        for heading in [150.0, 180.0, 205.0] {
            assert!(certified(&floor, &wall(heading)), "{bend}: {heading}°");
        }
        for heading in [0.0, 60.0, 135.0, 225.0, 300.0] {
            assert!(
                meet(&floor, &wall(heading), 0.01).is_some(),
                "{bend}: {heading}° crosses"
            );
            assert!(!certified(&floor, &wall(heading)), "{bend}: {heading}°");
        }
    }
}

/// **The planes' angle closes on a sign, not on a length**: the 90° pose
/// turned until its planes are `angle` apart is parted while its signs
/// are decided past the band, and is not at `1e-9` rad, nor in one plane.
#[test]
fn rims_through_a_vertex_on_planes_closing_together_stop_parting() {
    let at = |angle: f64| {
        let (s, c) = angle.sin_cos();
        let f = Face::beside([0.0, 1.0, 0.0], 1.0, (0.2, 0.8));
        let g = Face::beside([0.0, c, s], -1.0, (0.2, 0.2));
        certified_in(&f, &g, 0.01)
    };
    assert!(at(1e-3), "a milliradian");
    assert!(!at(1e-9), "a nanoradian");
    assert!(!at(0.0), "one plane");
}

/// **No certificate over drawn faces holds a common point**: each face's
/// plane, its two headings (0.2 to 6.1 rad apart) and bends drawn at
/// random, the pair asked at a vertex shared alone and each certificate
/// held to [`meet`]. The count keeps the row from passing on nothing.
#[test]
fn no_drawn_pair_certified_at_a_vertex_alone_meets_off_it() {
    let mut state = 0x9e37_79b9_7f4a_7c15_u64;
    let mut draw = |lo: f64, hi: f64| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        #[allow(clippy::cast_precision_loss)]
        let t = (state >> 11) as f64 / (1_u64 << 53) as f64;
        (hi - lo).mul_add(t, lo)
    };
    let mut wide = 0;
    let (mut apart, mut parted) = (0, 0);
    for _ in 0..60 {
        let mut face = || {
            let (a, b, c) = (draw(-PI, PI), draw(-1.4, 1.4), draw(-PI, PI));
            let ((sa, ca), (sb, cb), (sc, cc)) = (a.sin_cos(), b.sin_cos(), c.sin_cos());
            // Two unit directions square to a drawn one.
            let (n, up) = ([-sa, ca, 0.0], [-ca * sb, -sa * sb, cb]);
            let mix = |x: f64, y: f64| core::array::from_fn(|k| x.mul_add(n[k], y * up[k]));
            let start = draw(0.0, 2.0 * PI);
            Face {
                u: mix(cc, sc),
                w: mix(-sc, cc),
                out: (start, draw(-1.0, 1.0)),
                into: (start + draw(0.2, 6.1), draw(-1.0, 1.0)),
                shift: [0.0; 3],
            }
        };
        let (f, g) = (face(), face());
        let clear = meet(&f, &g, 0.01).is_none();
        let got = certified(&f, &g);
        apart += usize::from(clear);
        parted += usize::from(got);
        wide += usize::from(got && f.into.0 - f.out.0 > PI);
    }
    assert!(
        parted * 10 >= apart * 7 && wide >= 5,
        "{parted} parted of {apart} apart, {wide} past a straight angle"
    );
}
