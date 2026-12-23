//! **A torus face whose edges stand off its torus reads no wrong side**
//! ([`geom_brep::curve_pair::on_surface::OnSurface::meet`], "An edge off
//! its surface"): faces on the torus `(R, r + δ)` bounded by curves of the
//! torus `(R, r)`, `δ` within the band. A curve's foot on the face's torus
//! keeps its chart coordinates, both tubes sharing one core circle, so a
//! station's side is read off its chart point exactly.
//!
//! A leg read across an edge's plane crosses the face's torus where the
//! plane cuts it, `δ/sin θ` from the edge at the angle `θ` between them.
//! A station between the two is one the door cannot place.

use super::*;
use core::f64::consts::{PI, TAU};
use geom_core::{Interval, Point2, Real};

/// The band's top the rows read at, and the stand under it.
const TOP: f64 = 1e-9;
const STAND: f64 = 0.9 * TOP;

/// The band a trim certified within `top` of its face is read at.
fn placed(top: f64) -> Band {
    Band::new(top / 2.0, top).unwrap()
}

fn z() -> Vec3<f64> {
    Vec3::new(0.0, 0.0, 1.0)
}

fn x() -> Vec3<f64> {
    Vec3::new(1.0, 0.0, 0.0)
}

fn torus(major: f64, minor: f64) -> geom::Surface<f64> {
    geom::Surface::Torus {
        frame: geom::Frame::new(Point3::origin(), z(), x()),
        ring: geom::RingTorus::fixture(major, minor, geom_core::Tol::witness()),
    }
}

fn edge(carrier: geom::Curve3<f64>, (t0, t1): (f64, f64), forward: bool) -> Edge<f64> {
    RegionEdge {
        edge: crate::EdgeKey::default(),
        r#loop: crate::entity::LoopKey::default(),
        cycle: 0,
        carrier,
        t0,
        t1,
        turn: crate::region::fixture_turn(t0, t1),
        forward,
        slit: false,
    }
}

fn region(surface: &geom::Surface<f64>, edges: Vec<Edge<f64>>) -> TorusFaceRegion<f64> {
    TorusFaceRegion::on(
        Charted::record(Default::default(), surface),
        geom_brep::FaceSense::ALONG,
        edges,
    )
}

/// `region` at the interval scalar.
fn enclosed(region: &TorusFaceRegion<f64>) -> TorusFaceRegion<Interval> {
    let lift = Interval::from_f64;
    let surface = region.charted.surface();
    let edges = region.edges.iter().map(|e| RegionEdge {
        edge: e.edge,
        r#loop: e.r#loop,
        cycle: e.cycle,
        carrier: e.carrier.fixture_at(geom_core::lift::Embed),
        t0: lift(e.t0),
        t1: lift(e.t1),
        turn: crate::region::fixture_turn_interval(e.t0, e.t1),
        forward: e.forward,
        slit: e.slit,
    });
    TorusFaceRegion::on(
        Charted::record(
            Default::default(),
            &surface.fixture_at(geom_core::lift::Embed),
        ),
        region.sense,
        edges.collect(),
    )
}

/// The door's answer at `f64`, then at `Interval`, each read as it is
/// asked for.
fn both(
    (region, twin): (&TorusFaceRegion<f64>, &TorusFaceRegion<Interval>),
    (u, v): (f64, f64),
    band: Band,
) -> impl Iterator<Item = Option<bool>> {
    let p = region.charted.surface().eval(u, v);
    let at = move || region.contains(p, band);
    let enclosing = move || twin.contains(p.map(Interval::from_f64), band);
    core::iter::once_with(move || at().ok().flatten())
        .chain(core::iter::once_with(move || enclosing().ok().flatten()))
}

/// **The patch beside a spiric arc about the inner equator**, on the torus
/// `(3, 1)`: the arc of the section by the plane `offset` from the axis
/// over the minor angles `over`, two parallels and the meridian at
/// `far`. The arc's azimuth at minor angle `v` is [`Patch::azimuth`]'s.
struct Patch {
    offset: f64,
    /// Whether the face lies past the arc in the azimuth, or before it.
    past: bool,
    over: (f64, f64),
}

const WIDE: (f64, f64) = (PI - 0.5, PI + 0.5);

impl Patch {
    fn azimuth(&self, v: f64) -> f64 {
        (self.offset / (3.0 + v.cos())).acos()
    }

    fn far(&self) -> f64 {
        if self.past { 2.0 } else { -1.0 }
    }

    fn inside(&self, (u, v): (f64, f64)) -> bool {
        let side = if self.past {
            u > self.azimuth(v)
        } else {
            u < self.azimuth(v)
        };
        side && self.over.0 < v && v < self.over.1
    }

    /// The patch on the torus `(3, 1 + moved)`, its edges on `(3, 1)`.
    fn on(&self, moved: f64) -> TorusFaceRegion<f64> {
        let (v0, v1) = self.over;
        let arc = geom::Curve3::spiric(
            Point3::origin(),
            z(),
            x(),
            geom::RingTorus::fixture(3.0, 1.0, geom_core::Tol::witness()),
            self.offset,
            Band::new(1e-9, 1e-8).unwrap(),
        )
        .unwrap();
        let parallel = |v: f64, forward| {
            let us = (self.azimuth(v), self.far());
            let circle = geom::Curve3::circle(
                Point3::new(0.0, 0.0, v.sin()),
                z(),
                geom_core::Size::fixture(3.0 + v.cos()),
                x(),
            );
            edge(circle, (us.0.min(us.1), us.0.max(us.1)), forward)
        };
        let radial = Vec3::new(self.far().cos(), self.far().sin(), 0.0);
        let meridian = geom::Curve3::circle(
            Point3::origin() + radial * 3.0,
            radial.cross(z()),
            geom_core::Size::fixture(1.0),
            radial,
        );
        region(
            &torus(3.0, 1.0 + moved),
            vec![
                parallel(v0, true),
                edge(meridian, (v0, v1), self.past),
                parallel(v1, false),
                edge(arc, (v0, v1), !self.past),
            ],
        )
    }
}

/// Stations `k` tops of the band from the arc at minor angle `v`, either
/// side of it.
fn beside(patch: &Patch, v: f64, k: f64) -> [(f64, f64); 2] {
    // The arc's own turn along the parallel, metres of azimuth per metre
    // of its normal, is one at the inner equator and more off it: a
    // station `k` tops off along the parallel is no nearer than the
    // least of them, and `k` starts past the band.
    let du = k * TOP / (3.0 + v.cos());
    [(patch.azimuth(v) - du, v), (patch.azimuth(v) + du, v)]
}

/// **The measured table**: stations beside the arc's middle, on both
/// faces of it, the face's tube moved by `±0.9` of the band's top under
/// its edges. No station is placed on the wrong side at either scalar,
/// however near the arc's plane stands to tangent. A station past the
/// section, `δ/sin θ` from the arc, is placed right. On a face not moved
/// every station is placed.
///
/// Mutants: the meeting's reach dropped (a wrong side at `1.9`, `2.2`
/// tops off); the reach as the root's own distance from the edge at its
/// parameter; the reach as the stand without the angle.
#[test]
fn a_station_beside_a_spiric_arc_off_its_torus_reads_no_wrong_side() {
    let band = placed(TOP);
    let ks = [1.3, 1.7, 2.2, 3.0, 6.1, 8.0, 11.9, 14.0, 20.0, 60.0];
    for offset in [1.0, 1.9, 1.98, 1.995] {
        for past in [true, false] {
            let patch = Patch {
                offset,
                past,
                over: WIDE,
            };
            for moved in [STAND, -STAND, 0.0] {
                let region = patch.on(moved);
                let twin = enclosed(&region);
                for k in ks {
                    for v in [PI, PI + 0.03, PI - 0.2] {
                        for at in beside(&patch, v, k) {
                            let what = format!(
                                "offset {offset}, past {past}, moved {moved:e}, {k} off at {v}"
                            );
                            let want = Some(patch.inside(at));
                            // The section stands `moved·cot θ` along the
                            // torus from the arc's foot; twice that and
                            // the band's top is clear of both.
                            let sin = (1.0 - (offset / (3.0 + v.cos())).powi(2)).sqrt();
                            let clear = moved == 0.0 && k > 2.0
                                || k > 2.0 * (moved.abs() / TOP / sin) + 2.0;
                            let enclosing = v == PI && offset > 1.0 && past;
                            for got in
                                both((&region, &twin), at, band).take(1 + usize::from(enclosing))
                            {
                                assert!(got.is_none() || got == want, "{what}: {got:?}");
                                assert!(!clear || got == want, "{what}: not placed");
                            }
                        }
                    }
                }
            }
        }
    }
}

/// **A leg whose extreme over the edge's plane is inside the edge's stand
/// is set aside, whether it meets the plane or not**: meridians about the
/// arc's middle whose height over the arc's plane at the inner equator is
/// `h`, against an arc `0.9` tops off its torus, read at a band far under
/// that. Within the stand the arc's foot may cross the leg twice where
/// the plane misses it, or not at all where the plane crosses it twice.
/// Past it on one side the leg misses the arc, and on the other it
/// crosses twice.
///
/// Mutant: the extreme's decision dropped, which reads a miss at `−0.5`.
#[test]
fn a_leg_whose_extreme_is_inside_the_stand_is_set_aside() {
    let band = placed(TOP / 100.0);
    let patch = Patch {
        offset: 1.9,
        past: true,
        over: WIDE,
    };
    for moved in [STAND, -STAND] {
        let region = patch.on(moved);
        let arc = region.edges[3].clone();
        // The meridian at azimuth `u` stands `ρ·cos u − offset` over the
        // plane at the inner equator, where it stands least.
        let rho = 3.0 - (1.0 + moved);
        for (h, want) in [
            (0.5, None),
            (-0.5, None),
            (0.95, Some(0)),
            (3.0, Some(0)),
            (-0.95, Some(2)),
            (-3.0, Some(2)),
        ] {
            let u = ((1.9 + h * TOP) / rho).acos();
            let foot = QueryFoot::of_chart(region.charted.surface(), Point2::new(u, 0.3));
            let leg = region.meridian(foot, true).unwrap();
            let got = region::landings(&region, &arc, &leg, band);
            match want {
                None => assert!(
                    matches!(&got, Err(crate::ray_walk::RayFault::InBand(_))),
                    "moved {moved:e}, extreme {h}: {got:?}"
                ),
                Some(n) => assert_eq!(
                    got.as_ref().map(Vec::len).ok(),
                    Some(n),
                    "moved {moved:e}, extreme {h}: {got:?}"
                ),
            }
        }
    }
}

/// **A leg past the corner a section leaves open is set aside**: meridian
/// legs by the corner of the arc and its first parallel, `0.1` round from
/// the inner equator, the arc's other end `0.3` round the other way. The
/// section stands some nine tops off the arc there, so a leg may cross
/// the arc just inside its end where the section's parameter reads past
/// it. Such a leg would enter the face unseen and read a station before
/// it as in the face where it leaves by the arc's far part. No station on
/// such a leg reads a wrong side, and the unmoved face places each clear
/// of the arc.
///
/// Mutant: the parameter's place read at the root alone.
#[test]
fn a_leg_by_an_edges_end_reads_no_wrong_side() {
    let band = placed(TOP);
    for past in [true, false] {
        let patch = Patch {
            offset: 1.995,
            past,
            over: (PI - 0.1, PI + 0.3),
        };
        for moved in [STAND, -STAND, 0.0] {
            let region = patch.on(moved);
            let twin = enclosed(&region);
            let (v0, _) = patch.over;
            for k in [-12.0, -6.0, -4.0, -2.0, 2.0, 4.0, 6.0, 12.0] {
                let u = patch.azimuth(v0) + k * TOP / (3.0 + v0.cos());
                for v in [PI - 0.6, PI, PI + 0.6] {
                    for got in both((&region, &twin), (u, v), band) {
                        let what = format!("past {past}, moved {moved:e}, {k} by the corner, {v}");
                        let want = Some(patch.inside((u, v)));
                        assert!(got.is_none() || got == want, "{what}: {got:?}");
                        assert!(moved != 0.0 || got == want, "{what}: not placed");
                    }
                }
            }
        }
    }
}

/// **A strip between two Villarceau circles off its torus reads no wrong
/// side**, and places every station a hundred tops off its edges where
/// the edges' planes are clear of tangent. Each circle's plane is tangent
/// to the torus `(2, 0.5)` at two points of the circle; stations stand
/// `k` tops off an edge either side, all along it and `1e-5` to `1e-2`
/// round from a tangency. On the torus itself every station `2` tops off,
/// clear of the tangencies, is placed.
///
/// Mutant: the edge's own circle read without the reach, which drops the
/// root on the edge's branch beside a tangency.
#[test]
fn a_villarceau_strip_off_its_torus_reads_no_wrong_side() {
    let band = placed(TOP);
    let (big, small) = (2.0_f64, 0.5_f64);
    let (sin, cos) = (small / big, (1.0 - (small / big).powi(2)).sqrt());
    let turned = |phi: f64, v: Vec3<f64>| {
        let (s, c) = phi.sin_cos();
        Vec3::new(c * v.x - s * v.y, s * v.x + c * v.y, v.z)
    };
    let (centre, axis, seam) = (
        Vec3::new(0.0, small, 0.0),
        Vec3::new(-sin, 0.0, cos),
        Vec3::new(cos, 0.0, sin),
    );
    let circle = |phi: f64, forward| {
        let c = geom::Curve3::circle(
            Point3::origin() + turned(phi, centre),
            turned(phi, axis),
            geom_core::Size::fixture(big),
            turned(phi, seam),
        );
        edge(c, (0.0, TAU), forward)
    };
    let width = 0.7;
    // The plane is tangent where its circle meets its mirror: on the
    // seam's line through the axis, `cos θ` of the centre's offset.
    let tangencies = [(-small / big).asin(), PI + (small / big).asin()];
    for moved in [STAND, -STAND, 0.0] {
        let surface = torus(big, small + moved);
        let strip = region(&surface, vec![circle(0.0, true), circle(width, false)]);
        let twin = enclosed(&strip);
        let mut thetas: Vec<(f64, bool)> = (0..12)
            .map(|i| 0.13 + f64::from(i) * TAU / 12.0)
            .map(|t| (t, tangencies.iter().all(|c| (t - c).cos() < 0.95)))
            .collect();
        for c in tangencies {
            thetas.extend([1e-5, 1e-4, 1e-3, 1e-2].map(|d| (c + d, false)));
        }
        let mut placed_near = 0;
        for (theta, open) in thetas {
            let (s, c) = theta.sin_cos();
            let y = centre + (seam * c + axis.cross(seam) * s) * big;
            for k in [1.5, 4.0, 20.0, 100.0, 2000.0, 1e5] {
                for side in [1.0, -1.0] {
                    // A turn of the circle about the torus's axis by `φ`
                    // moves its points across it by `φ·ρ·sin` of the angle
                    // between, which is `r/ρ` at least on this torus.
                    let phi = side * k * TOP / small;
                    for (at, inside) in [(phi, side > 0.0), (width + phi, side < 0.0)] {
                        let q = turned(at, y);
                        let rho = q.x.hypot(q.y);
                        let uv = (q.y.atan2(q.x), q.z.atan2(rho - big));
                        for got in both((&strip, &twin), uv, band) {
                            let what = format!("moved {moved:e}, {k} off at {theta}, {at:e}");
                            assert!(got.is_none() || got == Some(inside), "{what}: {got:?}");
                            let clear = open && k >= if moved == 0.0 { 4.0 } else { 100.0 };
                            assert!(!clear || got.is_some(), "{what}: not placed");
                            placed_near += usize::from(!open && got.is_some());
                        }
                    }
                }
            }
        }
        assert!(placed_near > 0, "moved {moved:e}: no station by a tangency");
    }
}
