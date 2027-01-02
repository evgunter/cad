//! **A piece cut out of the middle of a curved face goes back without a
//! trace.** The face round the piece and the piece meet round one whole ring
//! of edges, which `merge_coplanar_faces` kills one by one, the last with
//! its ring, whatever surface the two lie on. What is left is the body that
//! was never cut: its faces, edges and vertices, its volume, and valid at
//! rest.
//!
//! The surfaces are a ball's sphere and a lemon's spindle sheet, each one
//! face with a pole-to-pole seam, and the half-turn walls of a cylinder and
//! a ring, whose surfaces hold a closed curve that winds.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{PI, TAU};
use std::collections::BTreeSet;

use geom::{Curve3, Surface};
use geom_brep::{EdgeCurveSpec, StatedCurve};
use geom_core::{Point2, Point3, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{ball_poled_y, revolved_about_y};
use topo::construction::{Construct, FaceSurface, MefSite, MevSite};
use topo::{Body, Cell, EdgeKey, FaceKey, HalfEdgeKey, LoopBoundary};

/// A surface turned about its frame's axis, its points named by a turn `u`
/// and a place `v` on its profile.
struct Turned {
    frame: geom::Frame<f64>,
    /// The profile at `v`: how far it stands off the axis and along it.
    profile: Box<dyn Fn(f64) -> (f64, f64)>,
    /// The profile's circle, its centre off the axis and its radius; none
    /// where the profile is a line.
    round: Option<(f64, f64)>,
}

impl Turned {
    fn of(surface: &Surface<f64>) -> Self {
        let round = |frame, off: f64, r: f64| Self {
            frame,
            profile: Box::new(move |v: f64| (off + r * v.cos(), r * v.sin())),
            round: Some((off, r)),
        };
        match *surface {
            Surface::Sphere { frame, radius } => round(frame, 0.0, radius.get()),
            Surface::Spindle { frame, sheet } => {
                round(frame, sheet.major_radius(), sheet.minor_radius())
            }
            Surface::Torus { frame, ring } => {
                round(frame, ring.major_radius(), ring.minor_radius())
            }
            Surface::Cylinder { frame, radius } => Self {
                frame,
                profile: Box::new(move |v| (radius.get(), v)),
                round: None,
            },
            _ => panic!("no turned surface of the rows: {surface:?}"),
        }
    }

    fn at(&self, u: f64, v: f64) -> Point3<f64> {
        let (off, along) = (self.profile)(v);
        self.frame.origin() + self.frame.radial(u).get() * off + self.frame.axis() * along
    }

    /// The arc round the axis at `v`, `u` growing.
    fn parallel(&self, v: f64, u: [f64; 2]) -> EdgeCurveSpec<f64> {
        let (off, along) = (self.profile)(v);
        let centre = self.frame.origin() + self.frame.axis() * along;
        let radius = geom_core::Size::fixture(off);
        let circle = Curve3::circle(centre, self.frame.axis(), radius, self.frame.u_ref());
        EdgeCurveSpec::arc_of_circle(StatedCurve::new(circle), u[0], u[1]).unwrap()
    }

    /// The profile's stretch at `u`, `v` growing.
    fn meridian(&self, u: f64, v: [f64; 2]) -> EdgeCurveSpec<f64> {
        let Some((off, r)) = self.round else {
            return EdgeCurveSpec::line_between(self.at(u, v[0]), self.at(u, v[1]));
        };
        let out = self.frame.radial(u).get();
        let circle = Curve3::circle(
            self.frame.origin() + out * off,
            out.cross(self.frame.axis()),
            geom_core::Size::fixture(r),
            out,
        );
        EdgeCurveSpec::arc_of_circle(StatedCurve::new(circle), v[0], v[1]).unwrap()
    }
}

fn counts(body: &Body<f64>) -> [usize; 3] {
    [
        body.faces().count(),
        body.edges().count(),
        body.vertices().count(),
    ]
}

/// The half-edge of `face`'s outline that starts at `at`.
fn leaving(body: &Body<f64>, face: FaceKey, at: Point3<f64>) -> HalfEdgeKey {
    let outer = body.get_face(face).unwrap().outer;
    let LoopBoundary::Cycle { first } = body.get_loop(outer).unwrap().boundary else {
        panic!("an outline is a cycle")
    };
    let start = |he| body.get_half_edge(he).unwrap().start;
    let point = |he| {
        *body
            .get_point(body.get_vertex(start(he)).unwrap().point)
            .unwrap()
    };
    body.loop_cycle(first)
        .unwrap()
        .into_iter()
        .find(|&he| (point(he) - at).norm() < 1e-9)
        .expect("a corner of the outline stands there")
}

/// An island's rim, the edges between it and the face it lies in.
fn rim(body: &Body<f64>, [holed, island]: [FaceKey; 2]) -> BTreeSet<EdgeKey> {
    let side = |h| body.face_of_half_edge(h).unwrap();
    body.edges()
        .filter(|(_, e)| {
            let (p, m) = (side(e.he_plus), side(e.he_minus));
            (p, m) == (holed, island) || (p, m) == (island, holed)
        })
        .map(|(k, _)| k)
        .collect()
}

/// How a row cuts its island out.
#[derive(Clone, Copy, Debug)]
enum Rim {
    /// A quadrangle of two parallels and two meridians.
    Four,
    /// One closed circle with one vertex, on a sphere.
    Closed,
}

/// `body` with an island cut in its face `holed` from the foot of a strut
/// that leaves the outline at `(u, from)` along the profile, and the island.
fn islanded(
    mut body: Body<f64>,
    holed: FaceKey,
    (u, from): (f64, f64),
    shape: Rim,
    tol: Tol,
) -> (Body<f64>, FaceKey) {
    let turned = Turned::of(body.face_surface(holed).unwrap());
    let (v0, v1, w) = (from + 0.6, from + 0.9, u + 0.5);
    let anchor = leaving(&body, holed, turned.at(u, from));
    let fan = |he| MevSite::Fan { he1: he, he2: he };
    let strut = body
        .mev(
            fan(anchor),
            turned.at(u, v0),
            turned.meridian(u, [from, v0]),
            tol,
        )
        .unwrap();
    let ring = body.kemr(strut.he_plus, strut.he_minus).unwrap().ring;
    let lone = MevSite::Lone { r#loop: ring };
    let island = match shape {
        Rim::Four => {
            let across = body
                .mev(lone, turned.at(w, v0), turned.parallel(v0, [u, w]), tol)
                .unwrap();
            let up = body
                .mev(
                    fan(across.he_minus),
                    turned.at(w, v1),
                    turned.meridian(w, [v0, v1]),
                    tol,
                )
                .unwrap();
            let side = body
                .mev(
                    fan(across.he_plus),
                    turned.at(u, v1),
                    turned.meridian(u, [v0, v1]),
                    tol,
                )
                .unwrap();
            let chords = MefSite::Chords {
                he1: side.he_minus,
                he2: up.he_minus,
            };
            body.mef(
                chords,
                turned.parallel(v1, [u, w]),
                FaceSurface::Inherit,
                tol,
            )
            .unwrap()
            .face
        }
        Rim::Closed => {
            let (_, r) = turned.round.expect("a sphere");
            let out = turned.at(w, v1) - turned.frame.origin();
            let axis = out / out.norm();
            let foot = turned.at(u, v0) - turned.frame.origin();
            let along = foot.dot(axis);
            let arm = foot - axis * along;
            let circle = Curve3::circle(
                turned.frame.origin() + axis * along,
                axis,
                geom_core::Size::fixture((r * r - along * along).sqrt()),
                arm / arm.norm(),
            );
            let spec = EdgeCurveSpec::arc_of_circle(StatedCurve::new(circle), 0.0, TAU).unwrap();
            body.mef(
                MefSite::Lone { r#loop: ring },
                spec,
                FaceSurface::Inherit,
                tol,
            )
            .unwrap()
            .face
        }
    };
    for edge in rim(&body, [holed, island]) {
        body.describe_at_rest(edge, tol).unwrap();
    }
    (body, island)
}

/// The one face of `body` on a `kind` surface.
fn wall(body: &Body<f64>, kind: geom::SurfaceKind) -> FaceKey {
    let mut on = body
        .faces()
        .filter(|(k, _)| body.face_surface(*k).unwrap().kind() == kind);
    let (face, _) = on.next().expect("a face of the kind");
    assert!(on.next().is_none(), "one face of the kind");
    face
}

/// `body` with the edge of `wall`'s outline round its foot split in the
/// middle, and the new vertex as `wall`'s chart places it.
fn split_foot(mut body: Body<f64>, wall: FaceKey, foot: f64, tol: Tol) -> (Body<f64>, (f64, f64)) {
    let low = |p: Point3<f64>| (p.y - foot).abs() < 1e-9;
    let (edge, mid) = body
        .edges()
        .find_map(|(k, e)| {
            let bounds = [e.he_plus, e.he_minus]
                .iter()
                .any(|&h| body.face_of_half_edge(h) == Some(wall));
            let curve = body.get_curve_geom(e.curve)?.certified()?;
            let (t0, t1) = curve.params();
            let at = |t| curve.carrier().eval(t);
            let mid = 0.5 * (t0 + t1);
            (bounds && low(at(t0)) && low(at(mid)) && low(at(t1))).then_some((k, mid))
        })
        .expect("the wall's foot");
    let made = body.split_edge(edge, mid, tol).unwrap();
    let at = *body.get_point(made.point).unwrap();
    let turned = Turned::of(body.face_surface(wall).unwrap());
    let (x, y, along) = turned.frame.local(at);
    let v = turned
        .round
        .map_or(along, |(off, _)| along.atan2(x.hypot(y) - off));
    (body, (y.atan2(x), v))
}

/// Profiles revolved about `y`: `(x, y, bulge)` corners.
fn revolved(corners: &[(f64, f64, f64)], turn: Revolution<f64>, tol: Tol) -> Body<f64> {
    let corners = corners.iter().map(|&(x, y, b)| (Point2::new(x, y), b));
    revolved_about_y(corners.collect(), turn, tol)
}

fn volume(body: &Body<f64>, tol: Tol) -> (f64, f64) {
    let read = topo::mass_properties(
        &sweep::test_support::finished("a body of the rows", body.clone(), tol),
        tol,
        topo::test_support::pinned_resolution(tol),
    )
    .unwrap()
    .enclosure;
    (read.volume, read.volume_pad)
}

/// *Breaks if* the last edge of a rim stays in a curved face, or the vertex
/// of its ring goes unrecorded.
#[test]
fn an_island_of_a_closed_sheet_merges_back() {
    let tol = Tol::witness();
    let ball = ball_poled_y(1.0, Vec3::zero(), tol);
    let lemon = revolved(&[(0.0, -1.0, 0.4), (0.0, 1.0, 0.0)], Revolution::Full, tol);
    // The lemon's south apex, where its profile meets the axis.
    let apex = {
        let on = wall(&lemon, geom::SurfaceKind::Spindle);
        let Ok(Surface::Spindle { sheet, .. }) = lemon.face_surface(on) else {
            panic!("a spindle sheet")
        };
        -(-sheet.major_radius() / sheet.minor_radius()).acos()
    };
    for (what, body, kind, from, shape) in [
        (
            "a ball, four sides",
            &ball,
            geom::SurfaceKind::Sphere,
            -PI / 2.0,
            Rim::Four,
        ),
        (
            "a ball, one circle",
            &ball,
            geom::SurfaceKind::Sphere,
            -PI / 2.0,
            Rim::Closed,
        ),
        (
            "a lemon",
            &lemon,
            geom::SurfaceKind::Spindle,
            apex,
            Rim::Four,
        ),
    ] {
        merges_back(what, body, kind, (1.0, from), shape, tol);
    }
}

/// **So does one of a wall whose surface a closed curve winds round**, where
/// the wall itself closes no period: a half turn of a cylinder's and of a
/// ring's. The foot of the strut splits an edge that the merge joins again.
///
/// *Breaks if* the read that spares a run its trial counts a rim's last edge
/// as a cut that keeps a period open.
#[test]
fn an_island_of_a_half_turned_wall_merges_back() {
    let tol = Tol::witness();
    for (what, radii, bulge, kind) in [
        ("a cylinder", (0.0, 1.0), 0.0, geom::SurfaceKind::Cylinder),
        ("a ring", (2.5, 3.0), 0.6, geom::SurfaceKind::Torus),
    ] {
        let whole = revolved(
            &[
                (radii.0, -1.0, 0.0),
                (radii.1, -1.0, bulge),
                (radii.1, 1.0, 0.0),
                (radii.0, 1.0, 0.0),
            ],
            Revolution::Partial(PI),
            tol,
        );
        let on = wall(&whole, kind);
        let (split, foot) = split_foot(whole.clone(), on, -1.0, tol);
        let (cut, island) = islanded(split, on, foot, Rim::Four, tol);
        goes_back(what, &whole, cut, [on, island], tol);
    }
}

fn merges_back(
    what: &str,
    whole: &Body<f64>,
    kind: geom::SurfaceKind,
    foot: (f64, f64),
    shape: Rim,
    tol: Tol,
) {
    let holed = wall(whole, kind);
    let (body, island) = islanded(whole.clone(), holed, foot, shape, tol);
    goes_back(what, whole, body, [holed, island], tol);
}

/// The merge of `body` is `whole` again, `holed` holding the island.
fn goes_back(
    what: &str,
    whole: &Body<f64>,
    mut body: Body<f64>,
    [holed, island]: [FaceKey; 2],
    tol: Tol,
) {
    let rim = rim(&body, [holed, island]);
    assert_eq!(
        body.faces().count(),
        whole.faces().count() + 1,
        "{what}: cut"
    );
    assert_eq!(topo::validate_closed(&body), Ok(()), "{what}: the cut body");
    let gone: BTreeSet<Cell> = {
        let ends = rim.iter().flat_map(|&e| {
            let (a, b) = body.edge_vertices(e).unwrap();
            [a, b]
        });
        ends.map(Cell::Vertex)
            .chain(rim.iter().map(|&e| Cell::Edge(e)))
            .chain([Cell::Face(island)])
            .collect()
    };
    let outcome = body
        .merge_coplanar_faces(tol)
        .unwrap_or_else(|e| panic!("{what}: {e:?}"));
    assert!(outcome.skipped.is_empty(), "{what}: {:?}", outcome.skipped);
    let [group] = &outcome.groups[..] else {
        panic!("{what}: one run: {outcome:?}")
    };
    assert_eq!(group.kept, holed, "{what}");
    assert_eq!(
        group.substitutions().collect::<BTreeSet<_>>(),
        gone.into_iter().map(|c| (c, Cell::Face(holed))).collect(),
        "{what}: the wall holds the island, its rim and its corners"
    );
    assert_eq!(
        counts(&body),
        counts(whole),
        "{what}: the body that was never cut"
    );
    let ((got, pad), (want, slack)) = (volume(&body, tol), volume(whole, tol));
    assert!(
        (got - want).abs() <= pad + slack + 1e-12,
        "{what}: volume {got} ± {pad} against {want} ± {slack}"
    );
}

/// **A pocket filled again beside one that stays open takes its own rim
/// alone.** Two pockets cut in a ball by blocks, clear of its seam, and one
/// of the two filled with the piece that was cut out: the other's rim is a
/// ring of the same face, and what is left is the ball less that pocket, its
/// faces, edges, vertices and volume. Then the other is filled too, and the
/// ball is the one that was never cut.
///
/// *Breaks if* the ring that goes with a rim's last vertex is another of the
/// face's rings.
#[test]
fn a_pocket_filled_again_beside_an_open_one_leaves_it_open() {
    use sweep::test_support::{brick, finished};
    let tol = Tol::witness();
    let ball = finished("a ball", ball_poled_y(1.0, Vec3::zero(), tol), tol);
    let tools = [(0.8, 1.5), (-1.5, -0.8)].map(|z| {
        finished(
            "a block",
            brick::<f64>((-0.2, 0.25), (-0.15, 0.2), z, tol),
            tol,
        )
    });
    let built = |what: &str, result: Result<topo::BooleanResult<f64>, topo::BooleanError>| {
        let topo::BooleanResult::Body(built) = result.unwrap_or_else(|e| panic!("{what}: {e:?}"))
        else {
            panic!("{what}: no body")
        };
        built.body
    };
    let near = |what: &str, got: &Body<f64>, want: &Body<f64>| {
        assert_eq!(counts(got), counts(want), "{what}");
        let ((a, pad_a), (b, pad_b)) = (volume(got, tol), volume(want, tol));
        assert!((a - b).abs() <= pad_a + pad_b, "{what}: {a} for {b}");
    };
    let one = |k: usize| built("one pocket", topo::subtract(&ball, &tools[k], tol));
    let piece = |k: usize| built("the piece", topo::intersect(&ball, &tools[k], tol));
    let both = built("two pockets", topo::subtract(&one(0), &tools[1], tol));
    for (filled, open) in [(0, 1), (1, 0)] {
        let what = format!("pocket {filled} filled");
        let half = built(&what, topo::union(&both, &piece(filled), tol));
        near(&what, &half, &one(open));
        let whole = built(&what, topo::union(&half, &piece(open), tol));
        near("both filled", &whole, &ball);
    }
}
