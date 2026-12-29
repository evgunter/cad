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
use sweep::test_support::{block, finished, prism_on};
use topo::{AtRestBody, Body, EdgeKey, FaceKey, Opening, OpeningMode, ShellError, Shelled};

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
        sweep::test_support::revolved_about_y(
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
    for degrees in [0.0_f64, 1e-4, -1e-4, 1.0, -1.0, 30.0] {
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
            sweep::test_support::revolved_about_y(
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
