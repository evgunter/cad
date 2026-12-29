//! **Where the walls beside an opening end when they are asked to end
//! square** (`topo::OpeningMode::Square`): straight in from the edge along
//! the kept face's own normals, or on the opened face where the moved face
//! meets that first.
//!
//! Each row's volume is the drawing's less its hollow's, and the hollow is
//! added up here from the drawing by a road of its own. Each body is meshed
//! as well: an edge through empty space can pass tier 3 and the volume, and
//! cannot be meshed. Metres throughout.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;
use geom_core::{Point2, Point3, RigidMotion, Tol, Vec3};
use profile::SketchPlane;
use sweep::blend::fillet_edges;
use sweep::test_support::{block, finished, prism, prism_on, revolved_about_y};
use topo::test_support::meeting::{Pose, posed_box};
use topo::{
    AtRestBody, Body, EdgeKey, FaceKey, Opening, OpeningMode, ShellError, Shelled, SquareEndBar,
};

fn open(
    body: &AtRestBody<f64>,
    faces: &[FaceKey],
    t: f64,
    mode: OpeningMode,
) -> Result<Shelled<f64>, ShellError<f64>> {
    let opening = Opening::of_list(faces.to_vec(), mode).expect("an opened face");
    topo::shell_open(
        body,
        t,
        &opening,
        Tol::witness(),
        geom_core::WorkAllowance::ONE,
    )
}

fn volume(body: &AtRestBody<f64>, what: &str) -> (f64, f64) {
    let tol = Tol::witness();
    let got = topo::mass_properties(body, tol, topo::test_support::pinned_resolution(tol))
        .unwrap_or_else(|e| panic!("{what}: {e:?}"))
        .enclosure;
    (got.volume, got.volume_pad)
}

/// `body` opens at `faces` with its walls ending square: one valid shell, of
/// its own volume less `hollow`, which meshes.
fn opens(
    what: &str,
    body: &AtRestBody<f64>,
    faces: &[FaceKey],
    t: f64,
    hollow: f64,
) -> Shelled<f64> {
    let tol = Tol::witness();
    let cup =
        open(body, faces, t, OpeningMode::Square).unwrap_or_else(|e| panic!("{what}: {e} {e:?}"));
    assert_eq!(
        topo::validate_geometric(&cup.body, tol),
        Ok(()),
        "{what}: tier 3"
    );
    assert_eq!(cup.body.shells().count(), 1, "{what}: one shell");
    let (got, pad) = volume(&cup.body, what);
    let (whole, _) = volume(body, what);
    let want = whole - hollow;
    assert!(
        (got - want).abs() <= 1e-9 * want + pad,
        "{what}: got {got} (pad {pad}), want {want}",
    );
    let mesh = mesh::tessellate(&cup.body, 1e-3, tol).unwrap_or_else(|e| panic!("{what}: {e:?}"));
    assert_eq!(
        mesh::validate::check_mesh(&mesh),
        Ok(()),
        "{what}: the mesh"
    );
    cup
}

/// The flat face of `body` whose outward normal is `n`, farthest along it.
fn facing(body: &AtRestBody<f64>, n: Vec3<f64>) -> FaceKey {
    let far = |face: FaceKey| match body.face_surface(face) {
        Ok(geom::Surface::Plane { frame }) => {
            let out = body.get_face(face).unwrap().sense.signed(frame.axis());
            (out.dot(n) > 1.0 - 1e-9).then(|| (frame.origin() - Point3::origin()).dot(n))
        }
        _ => None,
    };
    body.faces()
        .filter_map(|(face, _)| Some((face, far(face)?)))
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .expect("a flat face that way")
        .0
}

/// `body` with the edges that `takes` picks by their ends rounded at `r`.
fn rounded(
    body: &AtRestBody<f64>,
    r: f64,
    takes: impl Fn(Point3<f64>, Point3<f64>) -> bool,
) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let at = |v| body.vertex_points().find(|(k, _)| *k == v).unwrap().1;
    let edges: Vec<EdgeKey> = body
        .edges()
        .map(|(k, _)| k)
        .filter(|&e| {
            let (a, b) = body.edge_vertices(e).unwrap();
            takes(at(a), at(b))
        })
        .collect();
    let round = fillet_edges(body, &edges, r, tol).expect("the edges round");
    finished("the rounded body", Body::clone(&round.body), tol)
}

/// The volume of the block `[w, d, h]` with every edge rounded at `r`.
fn all_round([w, d, h]: [f64; 3], r: f64) -> f64 {
    let [a, b, c] = [w, d, h].map(|x| x - 2.0 * r);
    a * b * c
        + 2.0 * r * (a * b + b * c + c * a)
        + PI * r * r * (a + b + c)
        + 4.0 / 3.0 * PI * r.powi(3)
}

/// **A block with every edge rounded, opened at its flat top**: the top runs
/// smoothly into the rounds all the way round, so no wall comes to it, and
/// every wall ends upright in from the edge of the flat.
#[test]
fn a_block_rounded_all_over_opens_at_its_flat_top() {
    let ([w, d, h], r, t) = ([6.0, 4.0, 3.0], 0.4, 0.2);
    let tol = Tol::witness();
    let sharp = finished("the block", block::<f64>(w, d, h, tol), tol);
    let body = rounded(&sharp, r, |_, _| true);
    let top = facing(&body, Vec3::unit_z());
    let mouth = (w - 2.0 * r) * (d - 2.0 * r) * t;
    let hollow = all_round([w, d, h].map(|x| x - 2.0 * t), r - t) + mouth;
    let cup = opens("the block", &body, &[top], t, hollow);
    // Nothing of the top is left: the four ends come up to its own edges.
    assert!(cup.body.get_face(top).is_none());
    assert_eq!(cup.naming.ends.faces.len(), 4);
    assert!(cup.naming.rims[0].parts.is_empty());
}

/// **A box with its upright edges rounded, opened at a side**: the side runs
/// smoothly into the rounds, and meets the floor and the top at right
/// angles, so its walls end square there and flat here.
#[test]
fn a_box_with_round_uprights_opens_at_a_side() {
    let ([w, d, h], r, t) = ([6.0, 4.0, 3.0], 0.4, 0.2);
    let tol = Tol::witness();
    let sharp = finished("the block", block::<f64>(w, d, h, tol), tol);
    let body = rounded(&sharp, r, |a, b| (a.z - b.z).abs() > 1.0);
    let side = facing(&body, -Vec3::unit_y());
    let (iw, id, ir) = (w - 2.0 * t, d - 2.0 * t, r - t);
    let section = iw * id - (4.0 - PI) * ir * ir + (w - 2.0 * r) * t;
    let cup = opens("the box", &body, &[side], t, section * (h - 2.0 * t));
    assert_eq!(cup.naming.ends.faces.len(), 2);
    assert_eq!(cup.naming.rims[0].parts.len(), 2);
}

/// A tub of four leaning walls on a flat foot: the outline of its foot, how
/// far out each wall leans (the tangent of its draft), and its height.
#[derive(Clone, Copy, Debug)]
struct Tub {
    /// `x` low and high, `y` low and high.
    foot: [f64; 4],
    leans: [f64; 4],
    high: f64,
}

impl Tub {
    fn body(self) -> AtRestBody<f64> {
        let tol = Tol::witness();
        let reach = 100.0;
        let slab = |[low, high]: [f64; 2], [a, b]: [f64; 2], frame, turned: bool| {
            let h = self.high;
            let mut section = vec![[low, 0.0], [high, 0.0], [high + b * h, h], [low - a * h, h]];
            if turned {
                section = section.iter().rev().map(|&[u, v]| [v, u]).collect();
            }
            let section = section
                .iter()
                .map(|&[u, v]| (Point2::new(u, v), 0.0))
                .collect();
            let body = prism_on(SketchPlane::from_frame(frame), section, 2.0 * reach, tol);
            finished("a slab", body, tol)
        };
        let [x0, x1, y0, y1] = self.foot;
        let [a, b, c, d] = self.leans;
        let across = slab(
            [y0, y1],
            [c, d],
            RigidMotion::axes_yz(Point3::new(-reach, 0.0, 0.0)),
            false,
        );
        let along = slab(
            [x0, x1],
            [a, b],
            RigidMotion::axes_zx(Point3::new(0.0, -reach, 0.0)),
            true,
        );
        let met = topo::intersect(&across, &along, tol).expect("the slabs cross");
        let body = Body::clone(&met.body().expect("one tub").body);
        finished("the tub", body, tol)
    }

    /// The volume of the hollow at a wall of `t` with the end of height `at`
    /// (0 or `high`) opened: at each height a rectangle, each side of it
    /// where the wall's inner side is, or where the wall's end is past that.
    fn hollow(self, t: f64, at: f64) -> f64 {
        let h = self.high;
        // How far a wall's material stands in from the foot's line at `z`.
        let stands = |lean: f64, z: f64| {
            let slant = (1.0 + lean * lean).sqrt();
            let inner = t * slant - lean * z;
            // The end is the plane through the edge at the mouth along the
            // wall's normal, which rises `lean` for each metre it goes out.
            let end = if lean.abs() < 1e-15 {
                f64::INFINITY
            } else {
                -lean * at + (z - at) / lean
            };
            // It cuts only where the wall leans in over the mouth.
            let narrows = if at > 0.0 { lean < 0.0 } else { lean > 0.0 };
            if narrows { inner.min(end) } else { inner }
        };
        let area = |z: f64| {
            let [x0, x1, y0, y1] = self.foot;
            let [a, b, c, d] = self.leans.map(|lean| stands(lean, z));
            (x1 - b - x0 - a) * (y1 - d - y0 - c)
        };
        // Quadratic between the heights where a wall's end takes over from
        // its inner side.
        let feet = self.leans.map(|lean: f64| {
            let drop = t * lean.abs() / (1.0 + lean * lean).sqrt();
            (at - drop).abs()
        });
        let (low, high) = if at > 0.0 { (t, h) } else { (0.0, h - t) };
        let mut stops: Vec<f64> = feet
            .into_iter()
            .filter(|z| (low..high).contains(z))
            .collect();
        stops.extend([low, high]);
        stops.sort_by(f64::total_cmp);
        stops
            .windows(2)
            .map(|w| {
                let (a, b) = (w[0], w[1]);
                (b - a) / 6.0 * (area(a) + 4.0 * area(0.5 * (a + b)) + area(b))
            })
            .sum()
    }

    fn opens(self, what: &str, t: f64, up: bool) -> Shelled<f64> {
        let body = self.body();
        let (n, at) = if up {
            (Vec3::unit_z(), self.high)
        } else {
            (-Vec3::unit_z(), 0.0)
        };
        opens(what, &body, &[facing(&body, n)], t, self.hollow(t, at))
    }
}

/// **An evenly drafted cup, both ways up.** Where the mouth widens every wall
/// comes to it, and ends flat, as the flat mode builds it. Where it narrows
/// every wall ends square to itself, and the four ends meet in four lines.
#[test]
fn an_evenly_drafted_cup_opens_both_ways_up() {
    let cup = Tub {
        foot: [0.0, 6.0, 0.0, 4.0],
        leans: [0.2; 4],
        high: 3.0,
    };
    for t in [0.1, 0.3] {
        let wide = cup.opens("at its wide end", t, true);
        assert_eq!(wide.naming.ends, topo::WallEnds::default());
        let narrow = cup.opens("at its narrow end", t, false);
        assert_eq!(narrow.naming.ends.faces.len(), 4);
        assert!(narrow.naming.ends.risers.is_empty());
    }
}

/// **Walls that lean by different angles over one mouth**: the end that
/// stands lower has its neighbour's inner side run on over it, up to that
/// neighbour's own end.
#[test]
fn unevenly_drafted_tubs_open_both_ways_up() {
    for leans in [
        [0.3, 0.0, 0.0, 0.0],
        [0.3, 0.0, 0.2, 0.0],
        [0.3, 0.1, 0.2, 0.05],
        [0.3, -0.1, 0.2, 0.0],
        [0.3, -0.1, -0.2, 0.3],
        [-0.3, -0.1, 0.0, 0.2],
    ] {
        let tub = Tub {
            foot: [0.0, 6.0, 0.0, 4.0],
            leans,
            high: 3.0,
        };
        for t in [0.1, 0.3] {
            tub.opens(&format!("{leans:?} up at {t}"), t, true);
            tub.opens(&format!("{leans:?} down at {t}"), t, false);
        }
    }
}

/// The volume that an outline of `(r, z)` sweeps round the axis, through
/// `angle`.
fn swept(outline: &[(f64, f64)], angle: f64) -> f64 {
    let next = outline.iter().cycle().skip(1);
    let ring = |(a, b): (&(f64, f64), &(f64, f64))| {
        (a.0 * a.0 + a.0 * b.0 + b.0 * b.0) * (b.1 - a.1) / 6.0
    };
    angle * outline.iter().zip(next).map(ring).sum::<f64>()
}

/// **A tapered cup opens at both ends**: at its narrow one the wall ends on a
/// cone that stands square to it.
#[test]
fn a_tapered_cup_opens_at_both_ends() {
    let tol = Tol::witness();
    let (wide, narrow, h) = (3.0, 2.0, 3.0);
    let outline = [(0.0, 0.0), (wide, 0.0), (narrow, h), (0.0, h)];
    let body = finished(
        "the cone",
        revolved_about_y(
            outline
                .iter()
                .map(|&(x, y)| (Point2::new(x, y), 0.0))
                .collect(),
            sweep::Revolution::Full,
            tol,
        ),
        tol,
    );
    let lean = (wide - narrow) / h;
    let slant = lean.hypot(1.0);
    for t in [0.1, 0.4] {
        // The wall's inner side at each height.
        let inner = |y: f64| wide - lean * y - t * slant;
        let (out, up) = (t / slant, t * lean / slant);
        let square = [
            (0.0, t),
            (inner(t), t),
            (narrow - out, h - up),
            (narrow, h),
            (0.0, h),
        ];
        let top = facing(&body, Vec3::unit_y());
        opens("the narrow end", &body, &[top], t, swept(&square, 2.0 * PI));
        let flat = [
            (0.0, 0.0),
            (inner(0.0), 0.0),
            (inner(h - t), h - t),
            (0.0, h - t),
        ];
        let foot = facing(&body, -Vec3::unit_y());
        opens("the wide end", &body, &[foot], t, swept(&flat, 2.0 * PI));
    }
}

/// **A dome is opened, and the wall under it ends flat across**, however near
/// the two are to running smoothly together: tangent, off by a ten-thousandth
/// of a degree either way, and at a plain crease.
#[test]
fn a_tube_opens_at_its_dome_with_a_flat_ring() {
    let tol = Tol::witness();
    let (r, h, t) = (0.5_f64, 1.0, 0.05);
    // A coarse band reads no tube and dome this near to tangent.
    let near = if tol.eps() > 1e-8 { 0.6 } else { 1e-4 };
    for degrees in [0.0_f64, near, -near, 1.0, -1.0, 30.0] {
        // The dome's centre is this far below the edge.
        let low = r * degrees.to_radians().tan();
        let radius = r.hypot(low);
        let bulge = (r.atan2(low) / 4.0).tan();
        let outline = [
            (0.0, 0.0, 0.0),
            (r, 0.0, 0.0),
            (r, h, bulge),
            (0.0, h - low + radius, 0.0),
        ];
        let body = finished(
            "the domed tube",
            revolved_about_y(
                outline
                    .iter()
                    .map(|&(x, y, b)| (Point2::new(x, y), b))
                    .collect(),
                sweep::Revolution::Full,
                tol,
            ),
            tol,
        );
        let dome: Vec<FaceKey> = body
            .faces()
            .map(|(face, _)| face)
            .filter(|&f| matches!(body.face_surface(f), Ok(geom::Surface::Sphere { .. })))
            .collect();
        // The dome is gone whole, and the tube's bore runs up to the edge.
        let depth = radius - low;
        let over = PI * depth * depth * (radius - depth / 3.0);
        let bore = PI * (r - t).powi(2) * (h - t);
        let what = format!("{degrees}° off");
        opens(&what, &body, &dome, t, over + bore);
    }
}

/// **A box with one round edge, opened at the round.** Both walls beside it
/// run smoothly into it, so each ends square to itself, and the corner between
/// them is open.
#[test]
fn a_box_opens_at_its_round() {
    let ([w, d, h], t) = ([6.0, 4.0, 3.0], 0.2);
    let tol = Tol::witness();
    let sharp = finished("the block", block::<f64>(w, d, h, tol), tol);
    let quarter = 1.0 - PI / 4.0;
    for r in [0.21, 0.4, 1.0] {
        let body = rounded(&sharp, r, |a, b| a.x + b.x + a.y + b.y < 1e-9);
        let round: Vec<FaceKey> = body
            .faces()
            .map(|(face, _)| face)
            .filter(|&f| matches!(body.face_surface(f), Ok(geom::Surface::Cylinder { .. })))
            .collect();
        let [iw, id] = [w, d].map(|x| x - 2.0 * t);
        // The hollow's own corner, and what lies between it and the round.
        let round_in = iw * id - quarter * (r - t).powi(2);
        let between = PI / 4.0 * (r * r - (r - t).powi(2));
        opens(
            &format!("round {r}"),
            &body,
            &round,
            t,
            (round_in + between) * (h - 2.0 * t),
        );
    }
}

/// `outline` of `(r, y)` and bulges, turned once round `y`.
fn turned(outline: &[(f64, f64, f64)]) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let outline = outline.iter().map(|&(x, y, b)| (Point2::new(x, y), b));
    let body = revolved_about_y(outline.collect(), sweep::Revolution::Full, tol);
    finished("the turned body", body, tol)
}

/// **A ring opens at its top, whichever way its bore leans, and with the
/// bore's rim rounded.** The end beside a bore stands out from the axis.
#[test]
fn a_ring_opens_round_its_bore() {
    let (b, h, t) = (3.0, 2.0, 0.2);
    for (low, high) in [(1.0, 1.5), (1.5, 1.0)] {
        let body = turned(&[(low, 0.0, 0.0), (b, 0.0, 0.0), (b, h, 0.0), (high, h, 0.0)]);
        let lean = (high - low) / h;
        let slant = lean.hypot(1.0);
        let inner = |y: f64| low + lean * y + t * slant;
        let mut hollow = vec![(inner(t), t), (b - t, t), (b - t, h)];
        if lean > 0.0 {
            hollow.extend([(high, h), (high + t / slant, h - t * lean / slant)]);
        } else {
            hollow.push((inner(h), h));
        }
        let top = facing(&body, Vec3::unit_y());
        opens(
            &format!("bore {low} to {high}"),
            &body,
            &[top],
            t,
            swept(&hollow, 2.0 * PI),
        );
    }
    let (a, r) = (1.0, 0.5);
    let bulge = -(PI / 8.0).tan();
    let body = turned(&[
        (a, 0.0, 0.0),
        (b, 0.0, 0.0),
        (b, h, 0.0),
        (a + r, h, -bulge),
        (a, h - r, 0.0),
    ]);
    let q = r - t;
    let hollow = [
        (a + t, t),
        (b - t, t),
        (b - t, h),
        (a + r, h),
        (a + r, h - r),
        (a + t, h - r),
    ];
    let round = 2.0 * PI * (PI / 4.0 * q * q * (a + r) - q.powi(3) / 3.0);
    let top = facing(&body, Vec3::unit_y());
    opens(
        "a round rim",
        &body,
        &[top],
        t,
        swept(&hollow, 2.0 * PI) + round,
    );
}

/// The integral of `f` over `[a, b]`, by Simpson's rule.
fn integral(f: impl Fn(f64) -> f64, a: f64, b: f64) -> f64 {
    const N: u32 = 2_000;
    let h = (b - a) / f64::from(N);
    let weight = |i| match i {
        0 | N => 1.0,
        i if i % 2 == 1 => 4.0,
        _ => 2.0,
    };
    let sum: f64 = (0..=N).map(|i| weight(i) * f(a + h * f64::from(i))).sum();
    sum * h / 3.0
}

/// **A wedge of a cone opens at its small end and at its round.** Its two flat
/// sides cut each strip along a hyperbola, and cut the cone along a line. At
/// the coarsest band the hyperbola is within a zero of its chord, and its face
/// is measured all the same.
#[test]
fn a_wedge_of_a_cone_opens_at_its_small_end_and_at_its_round() {
    let tol = Tol::witness();
    let (narrow, wide, h, angle): (f64, f64, f64, f64) = (0.020, 0.032, 0.030, 1.2);
    let outline = [(0.0, 0.0), (narrow, 0.0), (wide, h), (0.0, h)];
    let outline = outline.iter().map(|&(x, y)| (Point2::new(x, y), 0.0));
    let turn = sweep::Revolution::Partial(angle);
    let body = finished(
        "the wedge",
        revolved_about_y(outline.collect(), turn, tol),
        tol,
    );
    let lean = (wide - narrow) / h;
    let slant = lean.hypot(1.0);
    let small = facing(&body, -Vec3::unit_y());
    let cone = |&f: &FaceKey| matches!(body.face_surface(f), Ok(geom::Surface::Cone(_)));
    let cone = body.faces().map(|(f, _)| f).find(cone).expect("the round");
    for t in [0.001, 0.002] {
        // What is `t` in from both flat sides, out to the radius `r`.
        let sector = |r: f64| {
            let a = (t / r).asin();
            r * r * (angle / 2.0 - a) - t * (r * a.cos() - t / (angle / 2.0).tan())
        };
        let round = |y: f64| narrow + lean * y;
        let foot = t * lean / slant;
        let hollow = integral(|y| sector(narrow - y / lean), 0.0, foot)
            + integral(|y| sector(round(y) - t * slant), foot, h - t);
        opens("the small end", &body, &[small], t, hollow);
        let hollow = integral(|y| sector(round(y)) - sector(narrow), 0.0, t)
            + integral(|y| sector(round(y)), t, h - t);
        opens("the round", &body, &[cone], t, hollow);
    }
}

/// An L-shaped tray, 6 by 4 at the mouth less the quarter where `x` and `y`
/// are positive, whose walls that face `x`, `-x`, `y` and `-y`, and the two of
/// the quarter that face `x` and `y`, lean in by `leans` going down.
fn ell_tray(leans: [f64; 6], h: f64) -> AtRestBody<f64> {
    let tol = Tol::witness();
    // The box on one side of the wall that faces `(x, y)`, `off` from the
    // middle at the mouth.
    let beside = |(x, y): (f64, f64), off: f64, k: f64, out: bool| {
        let deep = if out { (0.0, 20.0) } else { (-20.0, 0.0) };
        let pose = Pose::turn(
            "a wall",
            [-y, x, 0.0],
            PI / 2.0 + k.atan(),
            [x * off, y * off, h],
        );
        let sides = [(-20.0, 20.0), (-20.0, 20.0), deep];
        posed_box("beside the wall", sides, &pose, tol)
    };
    let kept = |body: topo::BooleanResult<f64>| {
        finished("the tray", Body::clone(&body.body().unwrap().body), tol)
    };
    let sides = [(-10.0, 10.0), (-10.0, 10.0), (0.0, h)];
    let slab = posed_box("the slab", sides, &Pose::rest(), tol);
    let ways = [
        ((1., 0.), 3.0),
        ((-1., 0.), 3.0),
        ((0., 1.), 2.0),
        ((0., -1.), 2.0),
    ];
    let block = ways
        .into_iter()
        .zip(leans)
        .fold(slab, |body, ((way, off), k)| {
            kept(topo::intersect(&body, &beside(way, off, k, false), tol).unwrap())
        });
    let right = beside((1., 0.), 0.0, leans[4], true);
    let back = beside((0., 1.), 0.0, leans[5], true);
    let notch = kept(topo::intersect(&right, &back, tol).unwrap());
    kept(topo::subtract(&block, &notch, tol).unwrap())
}

/// **An L-shaped tray with drafted walls, both ways**: at the inner corner
/// the walls' ends run on until they meet, and one that is lower than the
/// other runs on under the other's wall.
#[test]
fn an_l_shaped_tray_with_drafted_walls_opens() {
    let (h, t) = (2.0, 0.2);
    let [a, b] = [5_f64, 12.0].map(|k| k.to_radians().tan());
    for leans in [
        [a; 6],
        [-a; 6],
        [0.0, 0.0, 0.0, 0.0, -a, 0.0],
        [0.0, 0.0, 0.0, 0.0, 0.0, -a],
        [0.0, 0.0, 0.0, 0.0, -a, -b],
        [0.0, 0.0, 0.0, 0.0, -b, -a],
        [0.0, 0.0, 0.0, 0.0, -b, a],
        [-b, 0.0, -a, a, a, -a],
    ] {
        let body = ell_tray(leans, h);
        // How far from the middle a wall's inner side stands at `z`, or its
        // end where that is farther in.
        let stands = |k: f64, off: f64, z: f64| {
            let inner = off - k * (h - z) - t * k.hypot(1.0);
            if k < 0.0 {
                inner.max(off - (h - z) / -k)
            } else {
                inner
            }
        };
        let area = |z: f64| {
            let [x, nx, y, ny] =
                [(0, 3.0), (1, 3.0), (2, 2.0), (3, 2.0)].map(|(i, off)| stands(leans[i], off, z));
            let [mx, my] = [4, 5].map(|i| stands(leans[i], 0.0, z));
            (x + nx) * (y + ny) - (x - mx) * (y - my)
        };
        // A stretch between every two heights where an end takes over.
        let mut stops = vec![t, h];
        stops.extend(
            leans
                .iter()
                .filter(|&&k| k < 0.0)
                .map(|k| h + t * k / k.hypot(1.0)),
        );
        stops.sort_by(f64::total_cmp);
        let hollow = stops.windows(2).map(|w| integral(area, w[0], w[1])).sum();
        let top = facing(&body, Vec3::unit_z());
        opens(&format!("L, {leans:?}"), &body, &[top], t, hollow);
    }
}

/// `body` refuses to open square at `faces`, for `why`.
fn refuses(what: &str, body: &AtRestBody<f64>, faces: &[FaceKey], t: f64, why: SquareEndBar) {
    match open(body, faces, t, OpeningMode::Square) {
        Err(ShellError::NoSquareEnd { why: said, .. }) => assert_eq!(said, why, "{what}"),
        other => panic!("{what}: {other:?}"),
    }
}

/// **A tube cut on a slant** has a mouth along an ellipse. Where its wall
/// narrows the mouth, the end is a surface of no kind the kernel has, and the
/// square mode says so. The flat mode opens it.
#[test]
fn a_tube_cut_on_a_slant_has_no_square_end() {
    let tol = Tol::witness();
    let round = prism(
        vec![(Point2::new(1.0, 0.0), 1.0), (Point2::new(-1.0, 0.0), 1.0)],
        6.0,
        tol,
    );
    let pose = Pose::turn("slanted", [0.0, 1.0, 0.0], 0.3, [0.0, 0.0, 3.0]);
    let under = posed_box(
        "below the cut",
        [(-9.0, 9.0), (-9.0, 9.0), (-9.0, 0.0)],
        &pose,
        tol,
    );
    let cut = topo::intersect(&finished("the bar", round, tol), &under, tol).expect("the cut");
    let body = finished(
        "the bar",
        Body::clone(&cut.body().expect("one body").body),
        tol,
    );
    let mouth = facing(&body, Vec3::new(0.3_f64.sin(), 0.0, 0.3_f64.cos()));
    refuses("slanted", &body, &[mouth], 0.2, SquareEndBar::Edge);
    open(&body, &[mouth], 0.2, OpeningMode::Flat).expect("the flat rim");
}

/// **A round bar's end beside a chamfer that narrows it**, with a seam of the
/// bar 0.4° inside the corner between the two. The corner stands at
/// `asin(0.6/1) = 36.87°` on the bar and at `asin(0.5293/0.9) = 36.02°` on the
/// hollow, at the foot of the chamfer's end, so the seam at 36.45° comes to
/// the end's arc outside and to the chamfer within. The square mode says so.
/// With the seam elsewhere it opens, and the flat mode opens both.
#[test]
fn a_seam_that_slides_past_a_corner_of_a_narrowing_mouth_refuses() {
    let (tol, t, h) = (Tol::witness(), 0.1, 2.0);
    for (seam, opens_there) in [(36.45, false), (0.0, true)] {
        let bar = sweep::test_support::crossed_run::rod_of_arcs(1.0, (0.0, h), 2, seam, tol);
        // Below `y + z = h + 0.6`.
        let half = core::f64::consts::FRAC_PI_4;
        let at = [0.0, 0.6 - 3.0, h - 3.0];
        let pose = Pose::turn("chamfer", [1.0, 0.0, 0.0], -half, at);
        let reach = 3.0 * 2.0_f64.sqrt();
        let under = posed_box(
            "below",
            [(-9.0, 9.0), (-9.0, 9.0), (-9.0, reach)],
            &pose,
            tol,
        );
        let cut = topo::intersect(&finished("the bar", bar, tol), &under, tol).expect("the cut");
        let body = Body::clone(&cut.body().expect("one body").body);
        let body = finished("the bar", body, tol);
        let end = facing(&body, Vec3::unit_z());
        let made = open(&body, &[end], t, OpeningMode::Flat).expect("the flat rim");
        let mesh = mesh::tessellate(&made.body, 1e-3, tol).expect("the flat rim meshes");
        assert_eq!(mesh::validate::check_mesh(&mesh), Ok(()));
        if opens_there {
            // The hollow is the bar of 0.9 over the floor and under the moved
            // chamfer, and what is over the chamfer's end, which runs at 45°
            // from the edge down to the foot.
            let (r, foot) = (1.0 - t, 0.6 - t * half.sin());
            let height = |y: f64| {
                let chamfer = h + 0.6 - t * 2.0_f64.sqrt() - y;
                let over = (0.6 - y).max(0.0);
                (if y > foot { chamfer + over } else { h }) - t
            };
            // `y = 0.9·sin a` takes the root off the hollow's ends.
            let slice = |a: f64| 2.0 * (r * a.cos()).powi(2) * height(r * a.sin());
            let stops = [-r, foot, 0.6, r].map(|y| (y / r).asin());
            let hollow = stops.windows(2).map(|w| integral(slice, w[0], w[1])).sum();
            opens("the seam elsewhere", &body, &[end], t, hollow);
        } else {
            refuses("the slid seam", &body, &[end], t, SquareEndBar::Slid);
        }
    }
}

/// **A tray no deeper than two walls, with one edge of its mouth rounded**:
/// the end along the round would reach under the floor's inner side, which is
/// not built. Deeper, it opens.
#[test]
fn a_shallow_tray_with_a_round_edge_refuses() {
    let (w, d, r, t) = (6.0, 4.0, 0.25, 0.2);
    let tol = Tol::witness();
    for (h, opens_there) in [(0.35, false), (0.5, true)] {
        let sharp = finished("the tray", block::<f64>(w, d, h, tol), tol);
        let body = rounded(&sharp, r, |a, b| {
            a.z.min(b.z) > h - 1e-9 && a.x.max(b.x) < 1e-9
        });
        let top = facing(&body, Vec3::unit_z());
        if opens_there {
            let q = r - t;
            let section =
                (w - 2.0 * t) * (h - r - t) + (w - t - r) * q + PI / 4.0 * q * q + (w - t - r) * t;
            opens("the deeper", &body, &[top], t, section * (d - 2.0 * t));
        } else {
            let said = open(&body, &[top], t, OpeningMode::Square).expect_err("the shallow");
            assert!(
                matches!(said, ShellError::OpeningShallow { .. }),
                "{said:?}"
            );
            assert!(said.to_string().contains("0.35 m deep"), "{said}");
        }
    }
}

/// **A square end within a zero of the flat one is the flat one, and one that
/// the band cannot tell from it refuses.** Of the ends it builds, the body is
/// the same to within what the two stand apart. A wall that leans away from
/// the opening ends flat, however little. Flat opens them all.
#[test]
fn a_lean_that_the_band_cannot_read_refuses() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let (w, h, l, t) = (6.0, 3.0, 4.0, 0.2);
    for units in [
        -300.0, -30.0, -3.0, -0.5, 0.0, 0.5, 1.5, 3.0, 9.0, 30.0, 300.0,
    ] {
        // The foot of the wall's strip stands this far under the mouth.
        let deep: f64 = units * eps;
        let lean = deep / t;
        let outline = [(0.0, 0.0), (w, 0.0), (w - lean * h, h), (0.0, h)];
        let outline = outline.map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec();
        let body = finished("the bar", prism(outline, l, tol), tol);
        let top = facing(&body, Vec3::unit_y());
        let made = open(&body, &[top], t, OpeningMode::Square);
        // Ten of the band's zeros are where it reads a length for certain.
        if (1.0..10.0).contains(&units) {
            open(&body, &[top], t, OpeningMode::Flat).expect("flat opens it");
            let said = made.expect_err("undecided");
            let ShellError::SquareEndUndecided { face, .. } = said else {
                panic!("{units}: {said:?}")
            };
            assert_eq!(face, top);
            let said = said.to_string();
            assert!(
                said.contains("Recourse: open it with the walls ending flat"),
                "{said}"
            );
            continue;
        }
        let cup = made.unwrap_or_else(|e| panic!("{units}: {e} {e:?}"));
        let hollow = (w - lean * (h + t) / 2.0 - 2.0 * t) * (h - t) * (l - 2.0 * t);
        assert_eq!(topo::validate_geometric(&cup.body, tol), Ok(()), "{units}");
        let (got, pad) = volume(&cup.body, "the bar");
        let want = volume(&body, "the bar").0 - hollow;
        let apart = deep.abs() * t * l + 1e-9;
        assert_eq!(cup.naming.ends.faces.len(), usize::from(units > 1.0));
        assert!((got - want).abs() <= apart + pad, "{units}: {got}, {want}");
        let mesh =
            mesh::tessellate(&cup.body, 1e-3, tol).unwrap_or_else(|e| panic!("{units}: {e:?}"));
        assert_eq!(
            mesh::validate::check_mesh(&mesh),
            Ok(()),
            "{units}: the mesh"
        );
    }
}

/// **A tube whose outside is two faces of one surface opens at one of them.**
/// The kept one runs smoothly into it, so its wall ends square to itself along
/// both seams. The flat mode has no end there.
#[test]
fn half_of_a_round_wall_opens() {
    let tol = Tol::witness();
    let (r, h, t) = (1.0, 3.0, 0.2);
    let round = vec![(Point2::new(r, 0.0), 1.0), (Point2::new(-r, 0.0), 1.0)];
    let body = finished("the bar", prism(round, h, tol), tol);
    let half = |&f: &FaceKey| matches!(body.face_surface(f), Ok(geom::Surface::Cylinder { .. }));
    let half = body.faces().map(|(f, _)| f).find(half).expect("a wall");
    let section = PI / 2.0 * (r * r + (r - t) * (r - t));
    opens("half a wall", &body, &[half], t, section * (h - 2.0 * t));
    let flat = open(&body, &[half], t, OpeningMode::Flat);
    assert!(matches!(flat, Err(ShellError::OpenFaceChartPartial { .. })));
}

/// **An opened body goes on being modelled**: cut in two on a slant, its
/// halves add up to it, and shelled once more its walls are hollow. Two of
/// the four do not shell again: a corner of an end is where four planes meet,
/// or two that run smoothly together, and the closed shell moves neither in.
#[test]
fn an_opened_body_is_cut_and_shelled_again() {
    let tol = Tol::witness();
    let sharp = finished("the block", block::<f64>(6.0, 4.0, 3.0, tol), tol);
    let tub = |leans| Tub {
        foot: [0.0, 6.0, 0.0, 4.0],
        leans,
        high: 3.0,
    };
    let (y, z) = (Vec3::unit_y(), Vec3::unit_z());
    let tapered = turned(&[
        (0.0, 0.0, 0.0),
        (2.0, 0.0, 0.0),
        (1.4, 3.0, 0.0),
        (0.0, 3.0, 0.0),
    ]);
    for (what, body, way, middle, again) in [
        (
            "a block rounded all over",
            rounded(&sharp, 0.4, |_, _| true),
            z,
            [3.0, 2.0, 1.5],
            false,
        ),
        (
            "an even cup",
            tub([-0.2; 4]).body(),
            z,
            [3.0, 2.0, 1.5],
            true,
        ),
        (
            "an uneven cup",
            tub([-0.3, -0.1, 0.2, 0.0]).body(),
            z,
            [3.0, 2.0, 1.5],
            false,
        ),
        ("a tapered cup", tapered, y, [0.0, 1.5, 0.0], true),
    ] {
        let opening = [facing(&body, way)];
        let made = open(&body, &opening, 0.3, OpeningMode::Square)
            .unwrap()
            .body;
        let (whole, _) = volume(&made, what);
        // A box of which one side runs on a slant through the middle.
        let slant = Pose::turn("slanted", [0.3, 1.0, 0.2], 1.1, middle);
        let sides = [(0.0, 20.0), (-20.0, 20.0), (-20.0, 20.0)];
        let knife = posed_box("the knife", sides, &slant, tol);
        let halves = [
            topo::subtract(&made, &knife, tol),
            topo::intersect(&made, &knife, tol),
        ]
        .map(|half| {
            let half = half.unwrap_or_else(|e| panic!("{what}: {e}"));
            let half = Body::clone(&half.body().expect("a half").body);
            volume(&finished("a half", half, tol), what).0
        });
        assert!(halves.iter().all(|&half| half > 0.3 * whole), "{what}");
        let sum: f64 = halves.iter().sum();
        assert!((sum - whole).abs() < 1e-8 * whole, "{what}: {sum}, {whole}");

        let thin = 0.05;
        match topo::shell(&made, thin, tol, geom_core::WorkAllowance::ONE) {
            Ok(hollow) if again => {
                let mass =
                    topo::mass_properties(&made, tol, topo::test_support::pinned_resolution(tol))
                        .unwrap()
                        .enclosure;
                let (got, _) = volume(&hollow.body, what);
                let skin = mass.surface_area * thin;
                assert!(got < skin && got > 0.9 * skin, "{what}: {got}, {skin}");
            }
            Err(ShellError::Face { .. }) if !again => {}
            other => panic!("{what}: {:?}", other.map(|_| ()).map_err(|e| e.to_string())),
        }
    }
}
