//! **A blend in a wedge thinner than its walls bend meets what stands in
//! its band.** The wedge is a crescent between two arcs that leave the
//! edge a few degrees apart and curve the same way, so one wall has the
//! band on its hollow side and the other on its bulging side, and the mean
//! of the edge and the two feet lies outside the wedge. Each wall's side
//! has to come from the link, or the region metered misses the band and
//! the carve builds through what stands in it.
//!
//! The obstacle is a hole through the band or a rib standing up into it,
//! and each row runs it inside the band, where the blend refuses
//! `FaceClearance`, and just past it, where the blend builds.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Tol, Vec2};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use sweep::blend::{BlendError, Blended};
use sweep::test_support::{RevolvedBody, at_rest};
use topo::{Body, EdgeKey, validate_geometric};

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
            matches!(got, Err(BlendError::FaceClearance { .. })),
            "{what}, {verb:?} {size}, obstacle at {at}: refuses, got {:?}",
            got.map(|out| validate_geometric(&out.body, tol()))
        );
    }
    let (body, edge) = make(past);
    let out = blended(&body, edge, verb, size)
        .unwrap_or_else(|e| panic!("{what}, {verb:?} {size}, obstacle past at {past}: {e}"));
    validate_geometric(&out.body, tol()).unwrap_or_else(|e| panic!("{what}, {verb:?}: {e:?}"));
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

/// Two cylinders along a ruling, and a hole between them: the straight
/// link's own region. A hole across the ball refuses, and one wholly
/// behind it goes with the material, so the bar comes out as the solid
/// one does.
#[test]
fn a_hole_between_two_cylinders_is_met() {
    let lens = Crescent::equal(0.08, 0.8);
    let bar_with = |hole: Option<f64>| {
        let mut loops = vec![lens.outline(None)];
        loops.extend(hole.map(|t| lens.hole(t)));
        let (outline, _) = profile(loops);
        let bar = sweep::extrude(
            &outline,
            sweep::Extrusion::Distance {
                depth: 1.0,
                side: sweep::ExtrudeSide::Along,
            },
            tol(),
        )
        .expect("extrudes")
        .body
        .into_body();
        let p = lens.at(0.0, 0.0);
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
    let make = |t: f64| bar_with(Some(t));
    meets_and_clears("cylinders", make, (&[0.285], 0.5), Verb::Fillet, 0.012);
    let after = |(bar, edge): (Body<f64>, EdgeKey)| {
        let out = blended(&bar, edge, Verb::Fillet, 0.012).expect("the hole goes");
        validate_geometric(&out.body, tol()).expect("tier-3 valid");
        let body = topo::test_support::finished("the bar", out.body.into_body(), tol());
        topo::test_support::pinned_volume("the bar", &body, tol()).volume
    };
    let (holed, solid) = (after(make(0.15)), after(bar_with(None)));
    assert!((holed - solid).abs() < 1e-12, "{holed} against {solid}");
}
