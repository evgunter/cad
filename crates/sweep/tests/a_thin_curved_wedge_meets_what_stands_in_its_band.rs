//! **A blend in a wedge thinner than its walls bend meets what stands in
//! its band.** The wedge is a crescent between two arcs that leave the
//! edge a few degrees apart and curve the same way, so one wall has the
//! band on its hollow side and the other on its bulging side, and the mean
//! of the edge and the two feet lies outside the wedge. Each wall's side
//! has to come from the link, or the region metered misses the band and
//! the carve builds through what stands in it.
//!
//! Four more shapes put part of the band where a bound on one support, or
//! on one end, could leave it out: past a cone's apex, behind the edge
//! beside a hollow, at a short edge between ends that lean over it, and at
//! a leaning end beside a foot far round a curved wall.
//!
//! The obstacle is a hole through the band or a rib standing up into it,
//! and each row runs it inside the band, where the blend refuses
//! before it carves (`FaceClearance`, or `WhollyInside` where the band's
//! region is exact), and just past it, where the blend builds.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Tol, Vec2, Vec3};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use sweep::blend::{BlendError, Blended};
use sweep::test_support::{RevolvedBody, at_rest};
use topo::{Body, BooleanOp, EdgeKey, validate_geometric};

type P = (f64, f64);
type V = (f64, f64, f64);

fn tol() -> Tol {
    Tol::witness()
}

/// A crescent between two arcs from one corner, each `(centre, radius)`
/// and starting at `from` radians, both running `turn` radians by `way`.
struct Crescent {
    arcs: [(P, f64, f64); 2],
    turn: f64,
    way: f64,
}

impl Crescent {
    /// Two arcs of radius 1 that leave `(4, 2)` `open` radians apart.
    fn equal(open: f64, turn: f64) -> Self {
        let centre = |a: f64| (4.0 - a.cos(), 2.0 - a.sin());
        Self {
            arcs: [(centre(0.0), 1.0, 0.0), (centre(open), 1.0, open)],
            turn,
            way: -1.0,
        }
    }

    /// Two arcs centred on the axis that leave one corner `open` radians
    /// apart: turned, two spheres.
    fn on_axis(open: f64, turn: f64) -> Self {
        let (lat, x, y) = (0.3f64, 0.3f64.cos(), 0.3f64.sin());
        let up = lat + open;
        Self {
            arcs: [
                ((0.0, 0.0), 1.0, lat),
                ((0.0, y - x * up.tan()), x / up.cos(), up),
            ],
            turn,
            way: 1.0,
        }
    }

    /// The point `w` of the way across from the first arc to the second,
    /// `t` radians from the corner.
    fn at(&self, t: f64, w: f64) -> P {
        let [a, b] = self.arcs.map(|(c, r, from)| {
            let t = from + self.way * t;
            (c.0 + r * t.cos(), c.1 + r * t.sin())
        });
        (a.0 + w * (b.0 - a.0), a.1 + w * (b.1 - a.1))
    }

    fn bulge(&self, turn: f64) -> f64 {
        self.way * (turn / 4.0).tan()
    }

    /// The crescent's outline, closed across its open end by a line, or by
    /// a rib that runs back up its middle to `rib`.
    fn outline(&self, rib: Option<f64>) -> Vec<V> {
        let corner = |(x, y): P, b: f64| (x, y, b);
        let end = self.turn;
        let mut out = vec![
            corner(self.at(0.0, 0.0), self.bulge(end)),
            corner(self.at(end, 0.0), 0.0),
        ];
        if let Some(top) = rib {
            let side = self.bulge(end - top);
            out.extend([
                corner(self.at(end, 0.4), -side),
                corner(self.at(top, 0.4), 0.0),
                corner(self.at(top, 0.6), side),
                corner(self.at(end, 0.6), 0.0),
            ]);
        }
        out.push(corner(self.at(end, 1.0), -self.bulge(end)));
        out
    }

    /// A small hole across the crescent's middle, `t` radians along it.
    fn hole(&self, t: f64) -> Vec<V> {
        [
            (t - 0.01, 0.4),
            (t + 0.01, 0.4),
            (t + 0.01, 0.6),
            (t - 0.01, 0.6),
        ]
        .map(|(t, w)| self.at(t, w))
        .map(|(x, y)| (x, y, 0.0))
        .to_vec()
    }
}

fn profile(loops: Vec<Vec<V>>) -> (profile::ValidatedProfile<f64>, profile::CanonicalStructure) {
    let loops = loops
        .into_iter()
        .map(|l| {
            bulge_loop(
                l.into_iter()
                    .map(|(x, y, b)| (Point2::new(x, y), b))
                    .collect(),
            )
        })
        .collect();
    Profile::new(SketchPlane::xy(), loops)
        .validate_recording(tol())
        .expect("the outline is a profile")
}

fn turned(loops: Vec<Vec<V>>) -> RevolvedBody<f64> {
    let (outline, structure) = profile(loops);
    let axis = sweep::RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: Vec2::new(0.0, 1.0),
    };
    let made = sweep::revolve(&outline, axis, sweep::Revolution::Full, tol()).expect("turns");
    RevolvedBody::new(made, structure)
}

#[derive(Clone, Copy, Debug)]
enum Verb {
    Fillet,
    Chamfer,
}

fn blended(
    body: &Body<f64>,
    edge: EdgeKey,
    verb: Verb,
    size: f64,
) -> Result<Blended<f64>, BlendError> {
    let body = at_rest(body, tol());
    match verb {
        Verb::Fillet => sweep::fillet::fillet_edges(&body, &[edge], size, tol()),
        Verb::Chamfer => sweep::chamfer::chamfer_edges(&body, &[edge], size, tol()),
    }
    .map_err(|r| r.error)
}

/// The blend refuses with the obstacle in its band and builds, tier-3
/// valid, with it just past.
fn meets_and_clears(
    what: &str,
    make: impl Fn(f64) -> (Body<f64>, EdgeKey),
    (within, past): (&[f64], f64),
    verb: Verb,
    size: f64,
) {
    for &at in within {
        let (body, edge) = make(at);
        let got = blended(&body, edge, verb, size);
        assert!(
            matches!(
                got,
                Err(BlendError::FaceClearance { .. } | BlendError::WhollyInside { .. })
            ),
            "{what}, {verb:?} {size}, obstacle at {at}: refuses, got {:?}",
            got.map(|out| validate_geometric(&out.body, tol()))
        );
    }
    let (body, edge) = make(past);
    let out = blended(&body, edge, verb, size)
        .unwrap_or_else(|e| panic!("{what}, {verb:?} {size}, obstacle past at {past}: {e}"));
    validate_geometric(&out.body, tol()).unwrap_or_else(|e| panic!("{what}, {verb:?}: {e:?}"));
}

/// The blend fills a void in which another piece of the body stands: it
/// builds, and says that it overlaps the piece, or not, with it just past.
fn overlaps_and_clears(
    what: &str,
    make: impl Fn(f64) -> (Body<f64>, EdgeKey),
    (within, past): (&[f64], f64),
    verb: Verb,
    size: f64,
) {
    for (at, met) in within.iter().map(|&at| (at, true)).chain([(past, false)]) {
        let (body, edge) = make(at);
        let what = format!("{what}, {verb:?} {size}, the piece at {at}");
        let out = blended(&body, edge, verb, size).unwrap_or_else(|e| panic!("{what}: {e}"));
        let said = &out.made.overlaps;
        assert_eq!(!said.is_empty(), met, "{what}: overlaps, said {said:?}");
    }
}

/// Two tori, the wedge of material and the wedge of void, and a rib up its
/// middle.
#[test]
fn a_rib_up_a_slot_between_two_tori_is_met() {
    let slot = Crescent::equal(0.14, 0.8);
    for void in [false, true] {
        let make = |top: f64| {
            let outline = slot.outline(Some(top));
            let loops = if void {
                let block = [(1.0, 0.0), (6.0, 0.0), (6.0, 3.0), (1.0, 3.0)];
                vec![block.map(|(x, y)| (x, y, 0.0)).to_vec(), outline]
            } else {
                vec![outline]
            };
            let part = turned(loops);
            let edge = part.one_edge_rim(usize::from(void), 0);
            (part.body, edge)
        };
        let what = format!("tori, void {void}");
        meets_and_clears(&what, make, (&[0.42, 0.3, 0.2], 0.53), Verb::Chamfer, 0.5);
        meets_and_clears(&what, make, (&[0.6, 0.3], 0.78), Verb::Fillet, 0.045);
    }
}

/// Two spheres and a cavity between them.
#[test]
fn a_cavity_between_two_spheres_is_met() {
    let lens = Crescent::on_axis(0.08, 0.8);
    let make = |t: f64| {
        let part = turned(vec![lens.outline(None), lens.hole(t)]);
        let edge = part.one_edge_rim(0, 0);
        (part.body, edge)
    };
    meets_and_clears("spheres", make, (&[0.15, 0.2], 0.35), Verb::Chamfer, 0.3);
    meets_and_clears("spheres", make, (&[0.15, 0.2], 0.5), Verb::Fillet, 0.012);
}

/// **Behind a gentle crest the band leaves its support's circle, and what
/// stands there is met.** A post's straight wall runs into a convex round
/// 40 degrees off smooth, whose circle comes back through the wall 0.77
/// below the edge. The chamfer's foot on the wall is lower, so by it the
/// band is outside the circle, where the round has long ended at the edge.
/// A cavity just inside the wall there is in the band.
#[test]
fn a_cavity_behind_a_gentle_crest_is_met() {
    let (r, off, turn) = (0.6f64, 40f64.to_radians(), 2.2f64);
    let centre = (2.0 - r * off.cos(), 2.0 - r * off.sin());
    let top = off + turn;
    let end = (centre.0 + r * top.cos(), centre.1 + r * top.sin());
    let post = vec![
        (0.5, 0.0, 0.0),
        (2.0, 0.0, 0.0),
        (2.0, 2.0, (turn / 4.0).tan()),
        (end.0, end.1, 0.0),
        (0.5, end.1, 0.0),
    ];
    let make = |deep: f64| {
        let (x, y, h) = (2.0 - deep, 1.1, 0.02);
        let cavity = vec![
            (x - h, y - h, 0.0),
            (x + h, y - h, 0.0),
            (x + h, y + h, 0.0),
            (x - h, y + h, 0.0),
        ];
        let part = turned(vec![post.clone(), cavity]);
        let edge = part.one_edge_rim(0, 2);
        (part.body, edge)
    };
    let met = &[0.05, 0.08, 0.11];
    meets_and_clears("a crest", make, (met, 1.2), Verb::Chamfer, 1.0);
}

/// **A band rises past a cone's apex, where the cone's distance reads its
/// other nappe.** A thin hat between two cones that share a rim, the lower
/// one's apex below most of the band, and a rib up beside the upper one.
#[test]
fn a_rib_past_a_cones_apex_is_met() {
    let rim = (2.0f64, 0.0f64);
    let leg = |apex: f64, s: f64| {
        let l = rim.0.hypot(apex);
        (rim.0 * (1.0 - s / l), apex * s / l)
    };
    let at = |s: f64, w: f64| {
        let (a, b) = (leg(0.5, s), leg(1.5, s));
        (a.0 + w * (b.0 - a.0), a.1 + w * (b.1 - a.1))
    };
    let end = 1.9;
    for void in [false, true] {
        let make = |(tip, w0, w1): (f64, f64, f64)| {
            let hat = [
                rim,
                at(end, 0.0),
                at(end, w0),
                at(tip, w0),
                at(tip, w1),
                at(end, w1),
                at(end, 1.0),
            ];
            let mut loops = vec![hat.map(|(x, y)| (x, y, 0.0)).to_vec()];
            if void {
                let block = [(0.02, -1.0), (6.0, -1.0), (6.0, 3.0), (0.02, 3.0)];
                loops.insert(0, block.map(|(x, y)| (x, y, 0.0)).to_vec());
            }
            let part = turned(loops);
            let edge = part.one_edge_rim(usize::from(void), 0);
            (part.body, edge)
        };
        let what = format!("a hat, void {void}");
        let chamfer = |tip| make((tip, 0.75, 0.85));
        meets_and_clears(&what, chamfer, (&[1.5, 1.45], 1.7), Verb::Chamfer, 1.6);
        let fillet = |tip| make((tip, 0.9, 0.96));
        meets_and_clears(&what, fillet, (&[1.55, 1.5], 1.8), Verb::Fillet, 0.35);
    }
}

/// **Behind the edge the band leaves the chord on the circle it is
/// outside of.** A round of radius 1 runs into a hollow of 2.6, five
/// degrees off smooth, so the round's own stretch turns past the line of
/// the hollow's chord, run back over the edge. A cavity just inside the
/// round there is in the band.
#[test]
fn a_cavity_behind_a_hollows_chord_is_met() {
    let (off, big) = (5f64.to_radians(), 2.6f64);
    let (round_turn, hollow_turn) = (2.6f64, 0.95f64);
    let p = (6.0f64, 0.0f64);
    let foot = (5.0 + round_turn.cos(), -round_turn.sin());
    let centre = (p.0 + big * off.cos(), big * off.sin());
    let top = off - hollow_turn;
    let head = (centre.0 - big * top.cos(), centre.1 - big * top.sin());
    let make = |deep: f64| {
        let (r, t, h) = (1.0 - deep, 0.27f64, 0.002);
        let (x, y) = (5.0 + r * t.cos(), -r * t.sin());
        let part = turned(vec![
            vec![
                (foot.0, foot.1, (round_turn / 4.0).tan()),
                (p.0, p.1, -(hollow_turn / 4.0).tan()),
                (head.0, head.1, 0.0),
                (2.0, head.1, 0.0),
                (2.0, foot.1, 0.0),
            ],
            vec![
                (x - h, y - h, 0.0),
                (x + h, y - h, 0.0),
                (x + h, y + h, 0.0),
                (x - h, y + h, 0.0),
            ],
        ]);
        let edge = part.one_edge_rim(0, 1);
        (part.body, edge)
    };
    let met = &[0.006, 0.016, 0.05];
    meets_and_clears("a hollow", make, (met, 2.5), Verb::Chamfer, 1.8);
}

/// **A short edge between two ends that lean over it.** Both ends lean the
/// same way, so at the edge's middle the band's section is already past
/// the end it leans over, and which side of an end the band is on is the
/// edge's to say. A cavity along the middle of the band.
#[test]
fn a_cavity_beside_a_short_leaning_edge_is_met() {
    let (lean, high) = (2.0, 2.0);
    let slab = |outline: Vec<P>, foot: f64, depth: f64| {
        let outline = outline.into_iter().map(|(x, y)| (x, y, 0.0)).collect();
        let (outline, _) = profile(vec![outline]);
        let side = sweep::ExtrudeSide::Along;
        let made = sweep::extrude(
            &outline,
            sweep::Extrusion::Distance {
                depth,
                side,
                slide: None,
            },
            tol(),
        );
        let up = geom_core::RigidMotion::translation(Vec3::new(0.0, 0.0, foot)).unwrap();
        topo::transform_rigid(&made.expect("extrudes").body.into_body(), &up).unwrap()
    };
    let make = |deep: f64| {
        let bar = vec![
            (0.0, 0.0),
            (1.0, 0.0),
            (1.0 + lean * high, high),
            (lean * high, high),
        ];
        let (x, h) = (0.5 + lean * deep, 0.02);
        let hole = vec![
            (x - h, deep - h),
            (x + h, deep - h),
            (x + h, deep + h),
            (x - h, deep + h),
        ];
        let (bar, tool) = (slab(bar, 0.0, high), slab(hole, deep - h, 2.0 * h));
        let bar = sweep::test_support::realized(BooleanOp::Subtract, &bar, &tool, tol());
        let on = |v| {
            let q = topo::readback::vertex_point(&bar, v).unwrap();
            q.y.abs() < 1e-9 && q.z.abs() < 1e-9
        };
        let edge = topo::query::all_edges(&bar)
            .into_iter()
            .find(|&e| {
                let (a, b) = bar.edge_vertices(e).unwrap();
                on(a) && on(b)
            })
            .expect("the short edge");
        (bar, edge)
    };
    let met = &[0.1, 0.2, 0.3];
    meets_and_clears("a leaning bar", make, (met, 0.6), Verb::Chamfer, 0.8);
    meets_and_clears(
        "a leaning bar",
        make,
        (&[0.06, 0.1], 0.6),
        Verb::Fillet,
        0.8,
    );
}

/// **A far foot runs farther along a leaning end than the ball's centre
/// stands from the edge.** A rod of radius 1 with a flat half its radius
/// off, its end cut by a plane of slope 2 through the ruling between them.
/// The fillet, close to the largest that fits, touches the round wall 1.29
/// from the edge, its centre 0.75 off. A bar across the band's face there,
/// just under the end: a cavity in the rod, and a loose bar in a pocket of
/// the rod's shape.
#[test]
fn a_bar_at_a_leaning_ends_far_foot_is_met() {
    let slab = |points: Vec<V>, foot: f64, depth: f64| {
        let (outline, _) = profile(vec![points]);
        let side = sweep::ExtrudeSide::Along;
        let made = sweep::extrude(
            &outline,
            sweep::Extrusion::Distance {
                depth,
                side,
                slide: None,
            },
            tol(),
        );
        let up = geom_core::RigidMotion::translation(Vec3::new(0.0, 0.0, foot)).unwrap();
        topo::transform_rigid(&made.expect("extrudes").body.into_body(), &up).unwrap()
    };
    let minus = |a: &Body<f64>, b: &Body<f64>| {
        sweep::test_support::realized(BooleanOp::Subtract, a, b, tol())
    };
    let square = |k: f64| vec![(-k, -k, 0.0), (k, -k, 0.0), (k, k, 0.0), (-k, k, 0.0)];
    let (flat, lean, end) = (-0.5f64, 2.0f64, 3.0f64);
    let (half, round) = (0.75f64.sqrt(), 4.0 * core::f64::consts::PI / 3.0);
    let rod = slab(
        vec![(-half, flat, 0.0), (half, flat, (round / 4.0).tan())],
        0.0,
        9.0,
    );
    let at = geom_core::Point3::new(0.0, flat, end);
    let up = geom_core::UnitVec3::along(Vec3::new(0.0, -lean, 1.0));
    let past = geom_core::RigidMotion::aimed(at, up).unwrap();
    let rod = minus(
        &rod,
        &topo::transform_rigid(&slab(square(40.0), 0.0, 80.0), &past).unwrap(),
    );
    for loose in [false, true] {
        let make = |from: f64| {
            let (y, b) = (0.68, 0.008);
            let z = end + lean * (y - flat) - 0.09;
            let bar = [(from, y - b), (-0.45, y - b), (-0.45, y + b), (from, y + b)];
            let bar = slab(bar.map(|(x, y)| (x, y, 0.0)).to_vec(), z - b, 2.0 * b);
            let mut body = minus(&rod, &bar);
            if loose {
                body = minus(&slab(square(3.0), -1.0, 12.0), &body);
            }
            let on = |v| {
                let q = topo::readback::vertex_point(&body, v).unwrap();
                (q.x + half).abs() < 1e-9 && (q.y - flat).abs() < 1e-9
            };
            let edge = topo::query::all_edges(&body)
                .into_iter()
                .find(|&e| {
                    let (a, b) = body.edge_vertices(e).unwrap();
                    on(a) && on(b)
                })
                .expect("the rod's edge");
            (body, edge)
        };
        let what = format!("a rod's leaning end, loose {loose}");
        // The band's face there is at x = -0.676.
        let stands = (&[-0.71, -0.69][..], -0.62);
        if loose {
            overlaps_and_clears(&what, make, stands, Verb::Fillet, 0.745);
        } else {
            meets_and_clears(&what, make, stands, Verb::Fillet, 0.745);
        }
    }
}

/// Two cylinders along a ruling, and a cavity between them: the straight
/// link's own region. A cavity across the ball refuses and so does one
/// behind it, which no cap shows to be inside. A hole right through the
/// bar behind the ball is shown inside at both caps and goes with the
/// material, so the bar comes out as the solid one does.
#[test]
fn a_cavity_between_two_cylinders_is_met() {
    let lens = Crescent::equal(0.08, 0.8);
    let prism = |loops: Vec<Vec<V>>, foot: f64, depth: f64| {
        let (outline, _) = profile(loops);
        let side = sweep::ExtrudeSide::Along;
        let made = sweep::extrude(
            &outline,
            sweep::Extrusion::Distance {
                depth,
                side,
                slide: None,
            },
            tol(),
        );
        let up = geom_core::RigidMotion::translation(Vec3::new(0.0, 0.0, foot)).unwrap();
        topo::transform_rigid(&made.expect("extrudes").body.into_body(), &up).unwrap()
    };
    let p = lens.at(0.0, 0.0);
    let corner = |bar: Body<f64>| {
        let on = |v| {
            let q = topo::readback::vertex_point(&bar, v).unwrap();
            (q.x - p.0).hypot(q.y - p.1) < 1e-9
        };
        let edge = topo::query::all_edges(&bar)
            .into_iter()
            .find(|&e| {
                let (a, b) = bar.edge_vertices(e).unwrap();
                on(a) && on(b)
            })
            .expect("the corner's strut");
        (bar, edge)
    };
    let hollow = |t: f64| {
        let bar = prism(vec![lens.outline(None)], 0.0, 1.0);
        let tool = prism(vec![lens.hole(t)], 0.4, 0.2);
        let bar = sweep::test_support::realized(BooleanOp::Subtract, &bar, &tool, tol());
        corner(bar)
    };
    meets_and_clears(
        "cylinders",
        hollow,
        (&[0.15, 0.285], 0.5),
        Verb::Fillet,
        0.012,
    );
    let after = |loops: Vec<Vec<V>>| {
        let (bar, edge) = corner(prism(loops, 0.0, 1.0));
        let out = blended(&bar, edge, Verb::Fillet, 0.012).expect("the hole goes");
        validate_geometric(&out.body, tol()).expect("tier-3 valid");
        let body = topo::test_support::finished("the bar", out.body.into_body(), tol());
        topo::test_support::pinned_volume("the bar", &body, tol()).volume
    };
    let holed = after(vec![lens.outline(None), lens.hole(0.15)]);
    let solid = after(vec![lens.outline(None)]);
    assert!((holed - solid).abs() < 1e-12, "{holed} against {solid}");
}
