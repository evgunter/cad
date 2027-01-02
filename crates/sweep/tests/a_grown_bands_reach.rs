//! **The reach of a band with no axis** (`blend/reach/grown.rs`), asked
//! directly: no carve builds one yet.
//!
//! What stands clear of the band, and by how much, is known in closed form
//! at each pose here. The hand-made regions are read against bodies that
//! are no part of the blended one, which costs no boolean; the two
//! witnesses are read whole, seams and all.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::{Curve3, Surface};
use geom_brep::EdgeCurveSpec;
use geom_brep::growth::{Grown, Growth, Stretch, grow};
use geom_brep::{Convexity, FaceSense, SurfaceSide};
use geom_core::{Arc2, Band, Point2, Point3, Real, Size, Tol, Vec3};
use profile::{Profile, RawLoop, Segment, SketchPlane};
use sweep::blend::{BlendError, BlendRequest, Meet};
use sweep::test_support::{GrownBand, band_reach, brick, finished, grown_reach, region_reach};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::construction::{Construct as _, MevSite};
use topo::{AtRestBody, Body, EdgeKey, EntityId, FaceKey};

const MM: f64 = 1e-3;

fn tol() -> Tol {
    Tol::witness()
}

fn band() -> Band {
    Band::linear(tol()).unwrap()
}

/// The solid on `plane` between loops of points, each going on to the next
/// by a line or by an arc `(centre, sweep)`, extruded by `h`.
fn prism(plane: SketchPlane<f64>, loops: &[Ring], h: f64) -> AtRestBody<f64> {
    let at = |(x, y): Pt| Point2::new(x, y);
    let ring = |l: &Ring| {
        RawLoop::new(l.iter().map(|&(p, arc)| {
            let segment = arc.map_or(Segment::Line, |(centre, sweep)| {
                Segment::Arc(Arc2 {
                    centre: at(centre),
                    radius: (at(p) - at(centre)).norm(),
                    sweep,
                })
            });
            (at(p), segment)
        }))
    };
    let profile = Profile::new(plane, loops.iter().map(ring).collect())
        .validate(tol())
        .unwrap();
    let extrusion = Extrusion::Distance {
        depth: h,
        side: ExtrudeSide::Along,
        slide: None,
    };
    extrude(&profile, extrusion, tol()).unwrap().body
}

type Pt = (f64, f64);

/// Each point of a loop, with the arc on to the next where it is no line.
type Ring = Vec<(Pt, Option<(Pt, f64)>)>;

/// `plane`'s circles of radii `r` about `(x, y)`, the first the outline and
/// the rest holes, extruded by `h`.
fn rods(plane: SketchPlane<f64>, circles: &[(f64, f64, f64)], h: f64) -> AtRestBody<f64> {
    let whole = |&(r, x, y): &(f64, f64, f64)| vec![((x + r, y), Some(((x, y), f64::pi() * 2.0)))];
    prism(plane, &circles.iter().map(whole).collect::<Vec<_>>(), h)
}

/// Whether a length of `x` millimetres is far enough from nought to be
/// decided at the run's tolerance.
fn decided(x: f64) -> bool {
    (x * MM).abs() > 2.0 * band().escalate()
}

/// A hundredth of a millimetre, or a coarse tolerance's own least thickness.
fn thin() -> f64 {
    (0.01 * MM).max(4.0 * band().escalate())
}

/// A rod along `x` from `x0`, of radius `r` about `(y, z)`.
fn rod_along_x(r: f64, (y, z): (f64, f64), x0: f64, h: f64) -> Body<f64> {
    let rod = rods(SketchPlane::yz(), &[(r, 0.0, 0.0)], h);
    let to = geom_core::RigidMotion::translation(Vec3::new(x0, y, z)).unwrap();
    topo::transform_rigid(&*rod, &to).unwrap()
}

fn faces_of(b: &Body<f64>, e: EdgeKey) -> [FaceKey; 2] {
    let edge = b.get_edge(e).unwrap();
    [edge.he_plus, edge.he_minus].map(|h| {
        let l = b.get_half_edge(h).unwrap().parent_loop;
        b.get_loop(l).unwrap().face
    })
}

/// A run of a body's edges, and what is said to grow from it.
struct Asked {
    growth: Growth,
    edges: Vec<EdgeKey>,
}

impl Asked {
    fn band(&self, body: &Body<f64>) -> Result<GrownBand<'_>, BlendError> {
        GrownBand::of(body, (self.edges[0], &self.edges), &self.growth, band())
    }
}

/// The ball of radius `r` grown from `edges`, a closed chain or one open
/// edge, over one pair of surfaces, on the material's side of a convex one.
fn asked(b: &Body<f64>, edges: Vec<EdgeKey>, convexity: Convexity, r: f64) -> Asked {
    grown_or(None, b, edges, convexity, r)
}

/// [`asked`], with the growth where another body has the same edge.
fn grown_or(
    grown: Option<Growth>,
    b: &Body<f64>,
    edges: Vec<EdgeKey>,
    convexity: Convexity,
    r: f64,
) -> Asked {
    let first = faces_of(b, edges[0]);
    let side = |f: FaceKey| {
        let outward = b.get_face(f).unwrap().sense == FaceSense::ALONG;
        if outward == (convexity == Convexity::Convex) {
            SurfaceSide::Inner
        } else {
            SurfaceSide::Outer
        }
    };
    let curve = |e: EdgeKey| {
        let curve = b.get_edge(e).unwrap().curve;
        b.get_curve_geom(curve).unwrap().certified().unwrap()
    };
    let extent = edges
        .iter()
        .map(|&e| {
            let (t0, t1) = curve(e).params();
            let at = |i: u32| {
                curve(e)
                    .carrier()
                    .eval(t0 + (t1 - t0) * f64::from(i) / 64.0)
            };
            (0..64).map(|i| (at(i + 1) - at(i)).norm()).sum::<f64>()
        })
        .sum();
    let c = curve(edges[0]);
    let (v, w) = b.edge_vertices(edges[0]).unwrap();
    let open = edges.len() == 1 && v != w;
    let anew = || {
        grow(
            first.map(|f| b.face_surface(f).unwrap()),
            first.map(side),
            Stretch {
                from: c.carrier().eval(c.params().0),
                toward: c.carrier().deriv(c.params().0),
                to: open.then(|| c.carrier().eval(c.params().1)),
            },
            extent,
            (Grown::Ball, r),
            band(),
        )
        .expect("the blend grows")
    };
    let growth = grown.unwrap_or_else(anew);
    Asked { growth, edges }
}

/// The edges between two cylinders of unlike axes, joined into loops.
fn crossing_loops(b: &Body<f64>) -> Vec<Vec<EdgeKey>> {
    let axis = |f: FaceKey| match b.face_surface(f).unwrap() {
        Surface::Cylinder { frame, .. } => Some(frame.axis()),
        _ => None,
    };
    let mut left: Vec<EdgeKey> = b
        .edges()
        .map(|(e, _)| e)
        .filter(|&e| {
            let [f, g] = faces_of(b, e).map(axis);
            f.zip(g).is_some_and(|(f, g)| f.dot(g).abs() < 0.5)
        })
        .collect();
    let mut loops = Vec::new();
    while let Some(e) = left.pop() {
        let (from, mut at) = b.edge_vertices(e).unwrap();
        let mut chain = vec![e];
        while at != from {
            let next = left
                .iter()
                .position(|&e| {
                    let (v, w) = b.edge_vertices(e).unwrap();
                    v == at || w == at
                })
                .expect("the loop closes");
            let next = left.remove(next);
            let (v, w) = b.edge_vertices(next).unwrap();
            at = if v == at { w } else { v };
            chain.push(next);
        }
        loops.push(chain);
    }
    loops
}

/// The mouth at `x > 0` of a hole of radius 3 mm along `x` through a shaft
/// of radius 10 mm along `z`, and a ball of `r` grown from it, made by hand.
fn mouth(r: f64) -> Growth {
    let (x, z) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
    let cylinder = |axis, u, r| Surface::Cylinder {
        frame: geom::Frame::new(Point3::origin(), axis, u),
        radius: geom::Radius::fixture(r, tol()),
    };
    let (shaft, hole) = (cylinder(z, x, 10.0 * MM), cylinder(x, z, 3.0 * MM));
    let (y, h) = (3.0 * MM * 0.3f64.cos(), 3.0 * MM * 0.3f64.sin());
    grow(
        [&shaft, &hole],
        [SurfaceSide::Inner, SurfaceSide::Outer],
        Stretch {
            from: Point3::new((1e-4 - y * y).sqrt(), y, h),
            toward: Vec3::new(0.0, -h, y),
            to: None,
        },
        19.0 * MM,
        (Grown::Ball, r),
        band(),
    )
    .expect("the hole's rim takes the ball")
}

/// Whether `growth`'s region is clear of `other`, none of whose faces is
/// its support.
fn clear_of(growth: &Growth, other: &Body<f64>) -> Result<(), BlendError> {
    region_reach(other, growth.region().unwrap(), band())
}

/// What a refusal that only says it was not shown clear names: more work
/// would not have shown it, or the work ran out.
fn not_shown_clear(got: &Result<(), BlendError>) -> Option<EntityId> {
    match *got {
        Err(
            BlendError::FaceClearance {
                at, bounded: true, ..
            }
            | BlendError::ReachSpent { at, .. },
        ) => Some(at),
        _ => None,
    }
}

fn assert_refused_as_a_bound(what: &str, got: Result<(), BlendError>) {
    let at = not_shown_clear(&got);
    assert!(matches!(at, Some(EntityId::Face(_))), "{what}: {got:?}");
}

/// **A rod beside the mouth** touches the region first at the top of the
/// trim on the shaft, `(10, 0, 3 + r)`: there the ball's centre is at the
/// height `3 + r`, and the trim curves away from it on both sides.
#[test]
fn a_rod_is_clear_of_the_region_up_to_the_trim() {
    let r = 1.0 * MM;
    let growth = mouth(r);
    let beside = |gap: f64| {
        let z = 3.0 * MM + r + 0.5 * MM + gap;
        clear_of(
            &growth,
            &rod_along_x(0.5 * MM, (0.0, z), 5.0 * MM, 10.0 * MM),
        )
    };
    for gap in [-1.0, -0.1, -0.01, -0.001]
        .into_iter()
        .filter(|&g| decided(g))
    {
        assert_refused_as_a_bound(&format!("{gap} mm into the region"), beside(gap * MM));
    }
    for gap in [0.01, 0.1, 1.0].into_iter().filter(|&g| decided(g)) {
        let got = beside(gap * MM);
        assert!(got.is_ok(), "{gap} mm clear of the region: {got:?}");
    }
}

/// **What the region crosses wholly** shows it neither a vertex nor an
/// edge: a sheet across the whole mouth, and a wire through it, each
/// [`thin`]. A sheet as thin that stands just past the region is clear.
#[test]
fn a_thin_sheet_and_a_wire_across_the_region_refuse() {
    let growth = mouth(1.0 * MM);
    let wide = (-30.0 * MM, 30.0 * MM);
    let sheet = |y: f64| brick(wide, (y, y + thin()), wide, tol());
    assert_refused_as_a_bound("a sheet at y = 2.7", clear_of(&growth, &sheet(2.7 * MM)));
    // The region ends at the trim on the shaft, `(3 + r)·10/(10 − r)`.
    let end = 40.0 / 9.0 * MM;
    assert_refused_as_a_bound(
        "a sheet at the end",
        clear_of(&growth, &sheet(end - 1.5 * thin())),
    );
    let got = clear_of(&growth, &sheet(end + thin()));
    assert!(got.is_ok(), "a sheet past the end: {got:?}");
    // Along the hole's axis, inside the region where it stands 3.2 from it.
    let wire = rod_along_x(0.5 * thin(), (0.0, 3.2 * MM), -30.0 * MM, 60.0 * MM);
    assert_refused_as_a_bound("a wire along the hole", clear_of(&growth, &wire));
}

/// **A rod's end rims beside a bore**, which the coaxial reach reads too:
/// a bore along the rod stands `gap` from the band of either rim of the
/// rod, and the rod's wall `gap` from the band of either of its own.
/// Whatever the coaxial reach refuses the general one refuses, and both are
/// clear at a tenth of a millimetre. In between the general one may refuse
/// alone, as a bound: it does beside a bore on the rod's axis, which is as
/// near all the way round, up to a hundredth.
#[test]
fn the_general_reach_refuses_whatever_the_coaxial_one_does() {
    for (big, bore, off, turn) in [
        (10.0, 6.0, 0.0, 0.0),
        (10.0, 2.0, 5.0, 0.0),
        (4.0, 0.8, 2.0, 2.9),
        (25.0, 8.0, 11.0, 4.4),
    ] {
        let gaps = [-0.5, -1e-2, 0.003, 0.01, 0.03, 0.1];
        for gap in gaps.into_iter().filter(|&g| decided(g)) {
            // The outer rim's fillet reaches in to the bore less the gap,
            // and the bore's own out to the wall less it.
            let r = big - off - bore - gap;
            if r <= 0.0 {
                continue;
            }
            let at = (
                bore * MM,
                off * MM * f64::cos(turn),
                off * MM * f64::sin(turn),
            );
            let body = rods(
                SketchPlane::xy(),
                &[(big * MM, 0.0, 0.0), at],
                3.0 * r * MM + 5.0 * MM,
            );
            for (e, _) in body.edges() {
                let (v, w) = body.edge_vertices(e).unwrap();
                if v != w {
                    continue;
                }
                let req = BlendRequest {
                    body: &body,
                    records: &topo::ContactRecords::default(),
                    meets: vec![Meet::Edge(e)],
                    size: Size::given(r * MM).unwrap(),
                };
                let coaxial = band_reach(&req, (band(), tol()));
                let general = asked(&body, vec![e], Convexity::Convex, r * MM);
                let general = within(&body, &[general]);
                let what = format!("R {big} bore {bore} off {off} gap {gap}");
                let refused = coaxial.is_err();
                assert_eq!(refused, gap < 0.0, "{what}: the closed form {coaxial:?}");
                if refused {
                    assert!(general.is_err(), "{what}: the general reach clears it");
                } else if gap >= 0.1 {
                    assert!(general.is_ok(), "{what}: {general:?}");
                }
            }
        }
    }
}

/// What [`wedge`] is measured in: a millimetre, or more at a tolerance so
/// coarse that the wedge's narrow end would be near it.
fn unit() -> f64 {
    MM.max(1e4 * band().escalate())
}

/// The angle between the walls of [`wedge`] at its edge.
const WEDGE: f64 = 0.3;

/// **A thin wedge between two walls that curve the same way**, one toward
/// the ball and one away from it, turned about `y`; and up the wedge from
/// its open end a rib, whose tip stands at the angle `top` round the inner
/// wall. The edge between the walls is at the angle 0, and `hollow` puts
/// the material outside the wedge.
fn wedge(top: f64, hollow: bool) -> AtRestBody<f64> {
    let turn = 0.8f64;
    let c = (4.0 - WEDGE.cos(), 2.0 - WEDGE.sin());
    let a = |t: f64| (c.0 + (WEDGE - t).cos(), c.1 + (WEDGE - t).sin());
    let b = |t: f64| (3.0 + t.cos(), 2.0 - t.sin());
    let at = |t: f64, w: f64| {
        let (x, y) = (a(t), b(t));
        (y.0 + w * (x.0 - y.0), y.1 + w * (x.1 - y.1))
    };
    let round = |t: f64| (t / 4.0).tan();
    let rib = round(turn - top);
    let sides = [
        ((4.0, 2.0), -round(turn)),
        (b(turn), 0.0),
        (at(turn, 0.4), rib),
        (at(top, 0.4), 0.0),
        (at(top, 0.6), -rib),
        (at(turn, 0.6), 0.0),
        (a(turn), round(turn)),
    ];
    let block = [(1.0, 0.0), (6.0, 0.0), (6.0, 3.0), (1.0, 3.0)].map(|p| (p, 0.0));
    let ring = |l: &[((f64, f64), f64)]| {
        let at =
            |&((x, y), bulge): &((f64, f64), f64)| (Point2::new(x * unit(), y * unit()), bulge);
        profile::test_support::bulge_loop(l.iter().map(at).collect())
    };
    let loops = if hollow {
        vec![ring(&block), ring(&sides)]
    } else {
        vec![ring(&sides)]
    };
    let profile = Profile::new(SketchPlane::xy(), loops)
        .validate(tol())
        .unwrap();
    let axis = sweep::RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: geom_core::Vec2::new(0.0, 1.0),
    };
    sweep::revolve(&profile, axis, sweep::Revolution::Full, tol())
        .unwrap()
        .body
}

/// **A rib that runs up a thin curved wedge into the band** refuses, however
/// far it runs in. The ball of radius `r` is `1 + r` from the inner wall's
/// centre and `1 − r` from the outer's, which puts its contact with the
/// inner wall at the angle 0.329 and the near side of it at 0.281. A rib
/// whose tip is past that is in the ball and not in the band; it is shown
/// clear a little further on.
#[test]
fn a_rib_into_the_band_in_a_thin_curved_wedge_refuses() {
    let r = 0.05;
    for hollow in [true, false] {
        let mut grown = None;
        for (top, clear) in [(0.1, false), (0.2, false), (0.27, false), (0.36, true)] {
            let body = wedge(top, hollow);
            let edge = body
                .edges()
                .map(|(e, _)| e)
                .find(|&e| {
                    let (v, w) = body.edge_vertices(e).unwrap();
                    let (_, p) = body.vertex_points().find(|(k, _)| *k == v).unwrap();
                    v == w && (p.y - 2.0 * unit()).abs() < 1e-9 && p.x.hypot(p.z) > 3.9 * unit()
                })
                .unwrap();
            let convexity = if hollow {
                Convexity::Concave
            } else {
                Convexity::Convex
            };
            let band = [grown_or(
                grown.take(),
                &body,
                vec![edge],
                convexity,
                r * unit(),
            )];
            let got = within(&body, &band);
            grown = band.into_iter().next().map(|b| b.growth);
            if clear {
                assert!(got.is_ok(), "hollow {hollow}, rib to {top}: {got:?}");
            } else {
                assert_refused_as_a_bound(&format!("hollow {hollow}, rib to {top}"), got);
            }
        }
    }
}

fn shaft_with_a_hole() -> AtRestBody<f64> {
    let shaft = rods(
        SketchPlane::xy_at(Point3::new(0.0, 0.0, -40.0 * MM)),
        &[(10.0 * MM, 0.0, 0.0)],
        80.0 * MM,
    );
    drilled(&shaft, 3.0 * MM, 0.0)
}

/// `body` less a hole of radius `r` along `x` at the height `z`.
fn drilled(body: &AtRestBody<f64>, r: f64, z: f64) -> AtRestBody<f64> {
    let hole = finished(
        "hole",
        rod_along_x(r, (0.0, z), -20.0 * MM, 40.0 * MM),
        tol(),
    );
    let cut = topo::subtract(body, &hole, tol()).unwrap();
    cut.body().unwrap().body.clone()
}

fn within(body: &Body<f64>, asked: &[Asked]) -> Result<(), BlendError> {
    let bands = asked
        .iter()
        .map(|a| a.band(body))
        .collect::<Result<Vec<_>, _>>()?;
    grown_reach(body, &bands, (band(), tol()))
}

/// **The pipe tee**, radii 10 and 6 and a ball of 1, all in millimetres:
/// its seam is three open edges, cut by the walls' own seams. Together they
/// are clear, and none of them is alone.
#[test]
fn the_pipe_tees_fillet_is_clear() {
    let run = rods(
        SketchPlane::xy_at(Point3::new(0.0, 0.0, -40.0 * MM)),
        &[(10.0 * MM, 0.0, 0.0)],
        80.0 * MM,
    );
    let branch = rod_along_x(6.0 * MM, (0.0, 0.0), 0.0, 40.0 * MM);
    let tee = topo::union(&run, &finished("branch", branch, tol()), tol()).unwrap();
    let tee = &tee.body().unwrap().body;
    let mut loops = crossing_loops(tee);
    assert_eq!(loops.len(), 1);
    let seam = asked(tee, loops.pop().unwrap(), Convexity::Concave, 1.0 * MM);
    assert_eq!(seam.edges.len(), 3, "the walls' seams cut it");
    let got = within(tee, std::slice::from_ref(&seam));
    assert!(got.is_ok(), "{got:?}");

    // One of the three alone ends where the others go on, and what goes on
    // from an end touches its region there.
    for &edge in &seam.edges {
        let alone = asked(tee, vec![edge], Convexity::Concave, 1.0 * MM);
        let got = within(tee, &[alone]);
        assert!(
            matches!(got, Err(BlendError::RingClearance { bounded: true, .. })),
            "an open run: {got:?}"
        );
    }
}

/// **The hole of radius 3 across the shaft of radius 10**, each mouth
/// alone and both at once, a ball of 1; and beside it a second hole, whose
/// mouth on the shaft stands clear of the trim or in the strip.
#[test]
fn a_cross_holes_fillets_are_clear_until_another_hole_is_drilled_close() {
    let mouths = |b: &Body<f64>, z: f64, r: f64| -> Vec<Asked> {
        crossing_loops(b)
            .into_iter()
            .filter(|l| {
                let (v, _) = b.edge_vertices(l[0]).unwrap();
                let (_, p) = b.vertex_points().find(|(w, _)| *w == v).unwrap();
                (p.z - z).abs() <= 3.001 * MM
            })
            .map(|l| asked(b, l, Convexity::Convex, r))
            .collect()
    };
    let shaft = shaft_with_a_hole();
    let mut both = mouths(&shaft, 0.0, 1.0 * MM);
    assert_eq!(both.len(), 2);
    assert!(within(&shaft, &both).is_ok(), "both mouths");
    let one = both.pop().unwrap();
    assert!(within(&shaft, &[one]).is_ok(), "one mouth");
    assert!(within(&shaft, &both).is_ok(), "the other mouth");

    for (gap, clear) in [(-0.2, false), (0.02, true)] {
        // The second hole, of radius 1, at the top of the trim.
        let two = drilled(&shaft, 1.0 * MM, 5.0 * MM + gap * MM);
        for mouth in mouths(&two, 0.0, 1.0 * MM) {
            let got = within(&two, &[mouth]);
            if clear {
                assert!(got.is_ok(), "{gap} mm from the trim: {got:?}");
            } else {
                assert!(
                    matches!(got, Err(BlendError::RingClearance { bounded: true, .. })),
                    "{gap} mm from the trim: {got:?}"
                );
            }
        }
    }
}

/// The edges of `b` at the height `z` that go round the axis of `z` at the
/// radius `r` from `(x, y)`.
fn rims(b: &Body<f64>, (r, x, y): (f64, f64, f64), z: f64) -> Vec<EdgeKey> {
    let on = |e: EdgeKey| {
        let c = b.get_curve_geom(b.get_edge(e).unwrap().curve).unwrap();
        let c = c.certified().unwrap();
        let (t0, t1) = c.params();
        (0..6).all(|i| {
            let p = c.carrier().eval(t0 + (t1 - t0) * f64::from(i) / 5.0);
            (p.z - z).abs() < 1e-9 && ((p.x - x).hypot(p.y - y) - r).abs() < 1e-9
        })
    };
    b.edges().map(|(e, _)| e).filter(|&e| on(e)).collect()
}

fn assert_no_room_on_a_support(what: &str, got: Result<(), BlendError>) {
    assert!(
        matches!(got, Err(BlendError::RingClearance { bounded: true, .. })),
        "{what}: {got:?}"
    );
}

/// A disc of radius 4 mm and height `h`, its rim in two arcs, less the
/// round holes.
fn disc_in_two(holes: &[(f64, f64, f64)], h: f64) -> AtRestBody<f64> {
    let o = (0.0, 0.0);
    let half = |x: f64| ((x * MM, 0.0), Some((o, f64::pi())));
    let hole = |&(r, x, y): &(f64, f64, f64)| {
        vec![(
            ((x + r) * MM, y * MM),
            Some(((x * MM, y * MM), f64::pi() * 2.0)),
        )]
    };
    let mut loops = vec![vec![half(4.0), half(-4.0)]];
    loops.extend(holes.iter().map(hole));
    prism(SketchPlane::xy(), &loops, h)
}

/// **A band is of the run its growth went over, or of none.** The rim of a
/// disc is two arcs, and a hole stands in the strip beside one of them. The
/// growth of the other arc, told as that of both, says nothing of the
/// strip the hole is in.
#[test]
fn a_growth_that_went_over_other_edges_makes_no_band() {
    let r = 1.0 * MM;
    let (h, rim) = (6.0 * MM, (4.0 * MM, 0.0, 0.0));
    let body = disc_in_two(&[(0.1, 0.0, -3.5)], h);
    let both = rims(&body, rim, h);
    assert_eq!(both.len(), 2);
    assert_no_room_on_a_support(
        "both arcs, and what grows from both",
        within(&body, &[asked(&body, both.clone(), Convexity::Convex, r)]),
    );
    let refused = |what: &str, growth: &Growth, edges: &[EdgeKey]| {
        let got = GrownBand::of(&body, (edges[0], edges), growth, band());
        assert!(
            matches!(got, Err(BlendError::UnsupportedGeometry { .. })),
            "{what}: {got:?}"
        );
    };
    let whole = asked(&body, both.clone(), Convexity::Convex, r).growth;
    let below = rims(&body, rim, 0.0);
    for (i, &one) in both.iter().enumerate() {
        let alone = asked(&body, vec![one], Convexity::Convex, r).growth;
        refused("one arc's growth, both named", &alone, &both);
        refused("one arc's growth, the other named", &alone, &[both[1 - i]]);
        refused("the whole rim's growth, one named", &whole, &[one]);
    }
    refused("the other rim's growth", &whole, &below);
    refused("two rims as one run", &whole, &[both[0], both[1], below[0]]);
    refused("one arc twice", &whole, &[both[0], both[0]]);

    let bare = disc_in_two(&[], h);
    let both = rims(&bare, rim, h);
    let got = within(&bare, &[asked(&bare, both, Convexity::Convex, r)]);
    assert!(got.is_ok(), "no hole: {got:?}");
}

/// **Two bands of one request**, the rims of two holes in a plate: each is
/// clear of all the body, and the two together are clear where there is room
/// for both trims.
#[test]
fn two_bands_that_run_into_each_other_refuse() {
    let (r, hole, h) = (1.0 * MM, 2.0 * MM, 6.0 * MM);
    for (gap, clear) in [(-0.1, false), (0.1, true)] {
        let x = hole + r + 0.5 * gap * MM;
        let plate = rods(
            SketchPlane::xy(),
            &[(25.0 * MM, 0.0, 0.0), (hole, x, 0.0), (hole, -x, 0.0)],
            h,
        );
        let both = [x, -x].map(|x| {
            let rim = rims(&plate, (hole, x, 0.0), h);
            asked(&plate, rim, Convexity::Convex, r)
        });
        for one in &both {
            let got = within(&plate, std::slice::from_ref(one));
            assert!(got.is_ok(), "{gap}, one: {got:?}");
        }
        let got = within(&plate, &both);
        if clear {
            assert!(got.is_ok(), "{gap}, both: {got:?}");
        } else {
            assert!(
                matches!(not_shown_clear(&got), Some(EntityId::Edge(_))),
                "{gap}, both: {got:?}"
            );
        }
    }
}

/// A disc of radius 4 mm and height 6 whose top rim is one closed edge,
/// that rim, and its side in the top face.
fn disc() -> (Body<f64>, EdgeKey, topo::HalfEdgeKey) {
    let h = 6.0 * MM;
    let body = rods(SketchPlane::xy(), &[(4.0 * MM, 0.0, 0.0)], h).into_body();
    let rim = rims(&body, (4.0 * MM, 0.0, 0.0), h)[0];
    let edge = body.get_edge(rim).unwrap();
    let flat = |f: FaceKey| matches!(body.face_surface(f).unwrap(), Surface::Plane { .. });
    let side = usize::from(!flat(faces_of(&body, rim)[0]));
    let top = [edge.he_plus, edge.he_minus][side];
    (body, rim, top)
}

/// **A cut that leaves the band and comes back into it.** From the rim's
/// vertex a slit in the top runs along a circle through `(4, 0)` about
/// `(2, 1)`, inward past the trim at the radius 3. Stopped there it is what
/// a wall's seam is to a band. Carried on it comes back into the strip, 3.7
/// from the axis.
#[test]
fn a_cut_that_comes_back_into_the_strip_refuses() {
    for (turn, clear) in [(3.1, true), (4.2, false)] {
        let (mut body, rim, top) = disc();
        let u = Vec3::new(2.0, -1.0, 0.0);
        let carrier = Curve3::circle(
            Point3::new(2.0 * MM, 1.0 * MM, 6.0 * MM),
            Vec3::new(0.0, 0.0, -1.0),
            Size::fixture(u.norm() * MM),
            u.normalize(),
        );
        let to = carrier.eval(turn);
        let slit =
            EdgeCurveSpec::arc_of_circle(geom_brep::StatedCurve::new(carrier), 0.0, turn).unwrap();
        body.mev(MevSite::Fan { he1: top, he2: top }, to, slit, tol())
            .unwrap();
        let got = within(
            &body,
            &[asked(&body, vec![rim], Convexity::Convex, 1.0 * MM)],
        );
        if clear {
            assert!(got.is_ok(), "a slit that ends past the trim: {got:?}");
        } else {
            assert_no_room_on_a_support("a slit that comes back", got);
        }
    }
}

/// Put a vertex on its own at `to` in the face of `side`, by a strut to it
/// that is taken away.
fn lone_vertex(body: &mut Body<f64>, side: topo::HalfEdgeKey, to: Point3<f64>) {
    let site = MevSite::Fan {
        he1: side,
        he2: side,
    };
    let strut = body.mev_line(site, to, tol()).unwrap();
    let ring = body.kemr(strut.he_plus, strut.he_minus).unwrap().ring;
    assert!(
        matches!(
            body.get_loop(ring).unwrap().boundary,
            topo::LoopBoundary::Empty { vertex } if vertex == strut.vertex
        ),
        "the vertex is a ring of the face"
    );
}

/// **A vertex on its own on a support** is a boundary of it like any other.
#[test]
fn a_lone_vertex_in_the_strip_refuses() {
    for (x, clear) in [(-2.0, true), (-3.5, false)] {
        let (mut body, rim, top) = disc();
        lone_vertex(&mut body, top, Point3::new(x * MM, 0.0, 6.0 * MM));
        let got = within(
            &body,
            &[asked(&body, vec![rim], Convexity::Convex, 1.0 * MM)],
        );
        if clear {
            assert!(got.is_ok(), "{x}: {got:?}");
        } else {
            assert_no_room_on_a_support("a vertex in the strip", got);
        }
    }
}

/// **A box in the hollow of the band**, inside the ball and beside the
/// middle of the arc: its nearest edge stands `gap` from the band. The arc
/// there is 0.29 of the radius from its chord.
#[test]
fn a_box_is_clear_of_the_middle_of_the_band() {
    let r = 1.0 * MM;
    let growth = mouth(r);
    let half = 0.02 * MM;
    for (gap, clear) in [(-0.05, false), (0.03, true), (0.2, true)] {
        // The ball at the top of the mouth is about `(9, 0, 4)`, and the
        // middle of its arc is toward the edge at `(10, 0, 3)`.
        let near = (r - gap * MM) * 0.5f64.sqrt();
        let (x, z) = (9.0 * MM + near, 4.0 * MM - near);
        let cube = brick(
            (x - 2.0 * half, x),
            (-half, half),
            (z, z + 2.0 * half),
            tol(),
        );
        let got = clear_of(&growth, &cube);
        if clear {
            assert!(got.is_ok(), "{gap} mm inside the band: {got:?}");
        } else {
            assert_refused_as_a_bound(&format!("{gap} mm"), got);
        }
    }
}

/// **A feature as near the band as the tolerance refuses as a bound**, and not
/// as too close to call: a lone vertex on the trim, and a hair past it.
#[test]
fn a_vertex_at_the_trim_refuses_as_a_bound() {
    for past in [0.0, 0.5] {
        let (mut body, rim, top) = disc();
        let x = 3.0 * MM - past * band().escalate();
        lone_vertex(&mut body, top, Point3::new(-x, 0.0, 6.0 * MM));
        let got = within(
            &body,
            &[asked(&body, vec![rim], Convexity::Convex, 1.0 * MM)],
        );
        assert_no_room_on_a_support(&format!("{past} of the tolerance past the trim"), got);
    }
}

/// **An open run whose next edges all lean away** meets them at its ends
/// alone, and refuses for that and not as too close to call. The run is the
/// ridge of a hipped roof, along `x` at the height 4.
#[test]
fn an_open_run_refuses_where_it_ends() {
    let polygon = |l: &[Pt]| l.iter().map(|&(x, y)| ((x * MM, y * MM), None)).collect();
    let gable = polygon(&[(14.0, -2.0), (26.0, -2.0), (20.0, 4.0)]);
    let hips = polygon(&[(-4.0, 7.0), (6.0, 17.0), (6.0, 23.0), (-4.0, 33.0)]);
    let gable = prism(SketchPlane::yz(), &[gable], 40.0 * MM);
    let hips = prism(SketchPlane::zx(), &[hips], 40.0 * MM);
    let roof = topo::intersect(&gable, &hips, tol()).unwrap();
    let roof = &roof.body().unwrap().body;
    let ridge = roof
        .edges()
        .map(|(e, _)| e)
        .find(|&e| {
            let (v, w) = roof.edge_vertices(e).unwrap();
            let high = |v| {
                let (_, p) = roof.vertex_points().find(|(k, _)| *k == v).unwrap();
                (p.z - 4.0 * MM).abs() < 1e-9
            };
            high(v) && high(w)
        })
        .unwrap();
    let got = within(
        roof,
        &[asked(roof, vec![ridge], Convexity::Convex, 1.0 * MM)],
    );
    assert_no_room_on_a_support("a ridge between two hips", got);
}

/// **A long edge is read as closely as a short one.** A bore on a disc's own
/// axis stands as near to the band all the way round, so it is cut into more
/// cells the longer the rim is. A fixed number of them clears a rim of 5
/// radii at a fiftieth of the radius, and one of 500 at three radii.
#[test]
fn a_long_rim_is_clear_of_a_wall_beside_all_of_it() {
    let r = 1.0 * MM;
    for (big, gap, clear) in [
        (5.0, 0.05, true),
        (50.0, 0.1, true),
        (50.0, -0.1, false),
        (500.0, 1.0, true),
    ] {
        let bore = (big - 1.0 - gap) * MM;
        let h = 4.0 * r;
        let body = rods(
            SketchPlane::xy(),
            &[(big * MM, 0.0, 0.0), (bore, 0.0, 0.0)],
            h,
        );
        let rim = rims(&body, (big * MM, 0.0, 0.0), h);
        let got = within(&body, &[asked(&body, rim, Convexity::Convex, r)]);
        if clear {
            assert!(got.is_ok(), "{big} radii, {gap} mm: {got:?}");
        } else {
            assert!(got.is_err(), "{big} radii, {gap} mm");
        }
    }
}
