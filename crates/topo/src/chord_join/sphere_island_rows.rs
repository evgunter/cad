//! **Random islands on a sphere sheet wind and re-home as a stereographic
//! oracle says** ([`super::path_island_winding`],
//! [`super::path_ring_side`]). Their runs often reach both sides of the
//! closing chord's plane, the shape the sphere's first reading refused.
//! Each row is a fixed draw of islands — its seed is a fixture
//! identifier, every draw at three frames and three scales (1, 1e-3,
//! and 9e2, a sphere the session box holds about each frame's
//! origin) — not a counterexample search.

use super::*;
use crate::construction::MevSite;
use crate::ring_path::RingPathRead;
use crate::ring_path::cone_islands::{Frame, band, frames, plane, read_at};
use core::f64::consts::PI;
use geom_core::decision::Escalation;
use test_utils::fuzz::{Rng, pinned};

fn tol() -> Tol {
    Tol::witness()
}

#[derive(Clone, Copy)]
struct Sph {
    f: Frame,
    r: f64,
}

impl Sph {
    fn at(&self, az: f64, z: f64) -> Point3<f64> {
        let s = (1.0 - z * z).sqrt();
        self.f
            .at(self.r * s * az.cos(), self.r * s * az.sin(), self.r * z)
    }
    /// The point at angular distance `rho` from `+x`, bearing `theta`.
    fn polar(&self, rho: f64, theta: f64) -> Point3<f64> {
        self.f.at(
            self.r * rho.cos(),
            self.r * rho.sin() * theta.cos(),
            self.r * rho.sin() * theta.sin(),
        )
    }
    fn surface(&self) -> geom::Surface<f64> {
        geom::Surface::Sphere {
            frame: geom::Frame::new(self.f.o, self.f.z, self.f.x),
            radius: geom::Radius::fixture(self.r, geom_core::Tol::witness()),
        }
    }
    /// Stereographic image of `p` from the antipode of `+x`.
    fn proj(&self, p: Point3<f64>) -> (f64, f64) {
        let w = (p - self.f.o) / self.r;
        let (x, y, z) = (w.dot(self.f.x), w.dot(self.f.y), w.dot(self.f.z));
        (y / (1.0 + x), z / (1.0 + x))
    }
}

/// A circle arc of the sphere from `a` through `v` to `b`.
#[derive(Clone)]
struct Arc3 {
    carrier: geom::Curve3<f64>,
    end: f64,
    plane: (Point3<f64>, Vec3<f64>),
}

fn arc3(s: Sph, a: Point3<f64>, v: Point3<f64>, b: Point3<f64>) -> Arc3 {
    let n0 = (v - a).cross(b - a).normalize();
    let tau = 2.0 * PI;
    for n in [n0, -n0] {
        let center = s.f.o + n * n.dot(a - s.f.o);
        let radius = (a - center).norm();
        let u = (a - center) / radius;
        let par = |p: Point3<f64>| {
            let w = p - center;
            w.dot(n.cross(u)).atan2(w.dot(u)).rem_euclid(tau)
        };
        let (tv, tb) = (par(v), par(b));
        if tv < tb {
            return Arc3 {
                carrier: geom::Curve3::circle(center, n, geom_core::Size::fixture(radius), u),
                end: tb,
                plane: (center, n),
            };
        }
    }
    unreachable!()
}

fn spec(body: &mut Body<f64>, surface: SurfaceKey, a: &Arc3) -> EdgeCurveSpec<f64> {
    let s2 = body.add_surface(plane(a.plane.0, a.plane.1));
    EdgeCurveSpec {
        description: geom_brep::EdgeDescriptionSpec::Intersection {
            pair: geom_brep::SurfacePair::new(surface, s2),
            selector: geom_brep::CurveSelector::Witness(a.carrier.mid_point(0.0, a.end)),
        },
        carrier: geom_brep::StatedCurve::new(a.carrier.clone()),
        param_start: 0.0,
        param_end: a.end,
    }
}

/// A face of the sphere between the latitudes ±0.97 and the meridians
/// at azimuths ±2.9.
fn sheet(s: Sph, sense: geom_brep::FaceSense) -> (Body<f64>, FaceKey, SurfaceKey) {
    // The loop rule ([`super::island_rows`]).
    let (lo, hi, t) = (-0.97, 0.97, super::island_rows::loop_start(sense, 2.9));
    let mut body = Body::<f64>::new();
    let start = s.at(-t, lo);
    let seed = body.mvfs(start, sense).unwrap();
    let surface = body
        .set_face_surface(
            seed.face,
            FaceSurface::New {
                surface: s.surface(),
                sense,
            },
        )
        .unwrap();
    let e = spec(
        &mut body,
        surface,
        &arc3(s, start, s.at(0.0, lo), s.at(t, lo)),
    );
    let first = body
        .mev(
            MevSite::Lone {
                r#loop: seed.r#loop,
            },
            s.at(t, lo),
            e,
            tol(),
        )
        .unwrap();
    let e = spec(
        &mut body,
        surface,
        &arc3(s, s.at(t, lo), s.at(t, 0.0), s.at(t, hi)),
    );
    let up = body
        .mev(
            MevSite::Fan {
                he1: first.he_minus,
                he2: first.he_minus,
            },
            s.at(t, hi),
            e,
            tol(),
        )
        .unwrap();
    let e = spec(
        &mut body,
        surface,
        &arc3(s, s.at(t, hi), s.at(0.0, hi), s.at(-t, hi)),
    );
    let last = body
        .mev(
            MevSite::Fan {
                he1: up.he_minus,
                he2: up.he_minus,
            },
            s.at(-t, hi),
            e,
            tol(),
        )
        .unwrap();
    let e = spec(
        &mut body,
        surface,
        &arc3(s, start, s.at(-t, 0.0), s.at(-t, hi)),
    );
    let face = body
        .mef(
            MefSite::Chords {
                he1: first.he_plus,
                he2: last.he_minus,
            },
            e,
            FaceSurface::Shared {
                key: surface,
                sense,
            },
            tol(),
        )
        .unwrap()
        .face;
    (body, face, surface)
}

/// `island`'s corners and three stations of each edge lie in `face`
/// ([`super::island_rows::assert_in_face`]).
fn assert_island_in_face(body: &Body<f64>, face: FaceKey, s: Sph, island: &Island) {
    let edges: Vec<Arc3> = (0..island.corners.len())
        .map(|k| island.edge(s, k))
        .collect();
    let stations = edges
        .iter()
        .flat_map(|a| super::island_rows::stations(&a.carrier, (0.0, a.end), 3));
    super::island_rows::assert_in_face(
        body,
        face,
        island.corners.iter().copied().chain(stations),
        false,
    );
}

fn empty_ring(body: &mut Body<f64>, face: FaceKey, p: Point3<f64>) -> LoopKey {
    let outer = body.get_face(face).unwrap().outer;
    let LoopBoundary::Cycle { first } = body.get_loop(outer).unwrap().boundary else {
        panic!("outer is a cycle");
    };
    let u = body.half_edge_start_point(first).unwrap();
    let bridge = body
        .mev(
            MevSite::Fan {
                he1: first,
                he2: first,
            },
            p,
            EdgeCurveSpec::line_between(u, p),
            tol(),
        )
        .unwrap();
    body.kemr(bridge.he_plus, bridge.he_minus).unwrap().ring
}

/// An island: corners, and per edge the via point.
#[derive(Clone)]
struct Island {
    corners: Vec<Point3<f64>>,
    vias: Vec<Point3<f64>>,
}

impl Island {
    fn edge(&self, s: Sph, k: usize) -> Arc3 {
        let n = self.corners.len();
        arc3(
            s,
            self.corners[k % n],
            self.vias[k % n],
            self.corners[(k + 1) % n],
        )
    }
    fn reversed(&self) -> Island {
        let n = self.corners.len();
        Island {
            corners: (0..n).map(|k| self.corners[(n - k) % n]).collect(),
            vias: (0..n).map(|k| self.vias[n - 1 - k]).collect(),
        }
    }
    fn polyline(&self, s: Sph) -> Vec<(f64, f64)> {
        let mut out = Vec::new();
        for k in 0..self.corners.len() {
            let a = self.edge(s, k);
            for i in 0..400 {
                out.push(s.proj(a.carrier.eval(a.end * f64::from(i) / 400.0)));
            }
        }
        out
    }
}

fn winding(poly: &[(f64, f64)], (px, py): (f64, f64)) -> f64 {
    let mut total = 0.0;
    for i in 0..poly.len() {
        let (ax, ay) = (poly[i].0 - px, poly[i].1 - py);
        let j = (i + 1) % poly.len();
        let (bx, by) = (poly[j].0 - px, poly[j].1 - py);
        total += (ax * by - ay * bx).atan2(ax * bx + ay * by);
    }
    total / (2.0 * PI)
}

fn simple(poly: &[(f64, f64)]) -> bool {
    let n = poly.len();
    let cross = |o: (f64, f64), a: (f64, f64), b: (f64, f64)| {
        (a.0 - o.0) * (b.1 - o.1) - (a.1 - o.1) * (b.0 - o.0)
    };
    for i in 0..n {
        for j in i + 2..n {
            if i == 0 && j == n - 1 {
                continue;
            }
            let (a, b, c, d) = (poly[i], poly[(i + 1) % n], poly[j], poly[(j + 1) % n]);
            if (cross(a, b, c) * cross(a, b, d) < 0.0) && (cross(c, d, a) * cross(c, d, b) < 0.0) {
                return false;
            }
        }
    }
    true
}

fn random_island(s: Sph, rng: &mut Rng) -> Option<Island> {
    let k = 3 + (rng.unit() * 3.0) as usize;
    let mut th: Vec<f64> = (0..k).map(|_| rng.range(0.0, 2.0 * PI)).collect();
    th.sort_by(f64::total_cmp);
    for i in 0..k {
        let gap = (th[(i + 1) % k] - th[i]).rem_euclid(2.0 * PI);
        if gap < 0.35 {
            return None;
        }
    }
    let rho: Vec<f64> = (0..k).map(|_| rng.range(0.12, 0.7)).collect();
    let corners = (0..k).map(|i| s.polar(rho[i], th[i])).collect();
    let vias = (0..k)
        .map(|i| {
            let j = (i + 1) % k;
            let gap = (th[j] - th[i]).rem_euclid(2.0 * PI);
            let mid = th[i] + 0.5 * gap;
            let r = 0.5 * (rho[i] + rho[j]) * rng.range(0.35, 1.6);
            s.polar(r.min(0.95), mid)
        })
        .collect();
    let island = Island { corners, vias };
    let poly = island.polyline(s);
    // Stay well inside the sheet and away from the projection pole.
    for k in 0..island.corners.len() {
        let a = island.edge(s, k);
        for i in 0..=40 {
            let p = a.carrier.eval(a.end * f64::from(i) / 40.0);
            if ((p - s.f.o) / s.r).dot(s.f.x) < 0.25 {
                return None;
            }
        }
    }
    simple(&poly).then_some(island)
}

/// Every island, from every corner, in both directions and at both
/// senses, winds as the oracle's left-of-run membership says.
#[test]
fn a_random_sphere_island_winds_as_its_stereographic_oracle_does() {
    let mut rng = pinned("a random sphere island winds", 0x0123456789abcdef);
    let (mut seen, mut m2, mut asked) = ([0usize; 2], 0usize, 0usize);
    let mut failures = Vec::new();
    let mut built = 0;
    let (target, mut stood) = (36, 0);
    while built < target {
        let f = frames()[built % 3];
        let r = [1.0, 1e-3, 9e2][(built / 3) % 3];
        let s = Sph { f, r };
        let Some(island) = random_island(s, &mut rng) else {
            continue;
        };
        built += 1;
        if !read_at(0.1 * r) || 1e-13 * r > band().zero() {
            stood += 1;
            continue;
        }
        let poly = island.polyline(s);
        for back in [false, true] {
            let island = if back {
                island.reversed()
            } else {
                island.clone()
            };
            let n = island.corners.len();
            for c in 0..n {
                // The run leaves corner `c`; the chord is edge c-1.
                let closing = island.edge(s, c + n - 1);
                let (o, nn) = closing.plane;
                let mut sides = [false; 2];
                for k in 0..n - 1 {
                    let a = island.edge(s, c + k);
                    for i in 1..200 {
                        let d = nn.dot(a.carrier.eval(a.end * f64::from(i) / 200.0) - o) / r;
                        if d > 1e-6 {
                            sides[0] = true;
                        }
                        if d < -1e-6 {
                            sides[1] = true;
                        }
                    }
                }
                let both = sides[0] && sides[1];
                for sense in [true, false] {
                    let first = island.edge(s, c);
                    let m = first.carrier.mid_point(0.0, first.end);
                    let travel = first.carrier.deriv(0.5 * first.end);
                    let radial = (m - f.o) / r;
                    let outward = geom_brep::OutwardNormal::from_chart(
                        radial,
                        geom_brep::FaceSense::of_same_sense(sense),
                    )
                    .vec();
                    let left = outward.cross(travel).normalize();
                    let x = m + left * (1e-4 * r);
                    let x = f.o + (x - f.o).normalize() * r;
                    let want = if winding(&poly, s.proj(x)).abs() > 0.5 {
                        Sign::Positive
                    } else {
                        Sign::Negative
                    };
                    let (mut body, face, key) =
                        sheet(s, geom_brep::FaceSense::of_same_sense(sense));
                    assert_island_in_face(&body, face, s, &island);
                    let ring = empty_ring(&mut body, face, island.corners[c]);
                    let mut halves: Vec<crate::construction::MevCreated> = Vec::new();
                    for k in 0..n - 1 {
                        let a = island.edge(s, c + k);
                        let e = spec(&mut body, key, &a);
                        let site = match halves.last() {
                            None => MevSite::Lone { r#loop: ring },
                            Some(h) => MevSite::Fan {
                                he1: h.he_minus,
                                he2: h.he_minus,
                            },
                        };
                        halves.push(
                            body.mev(site, island.corners[(c + k + 1) % n], e, tol())
                                .unwrap(),
                        );
                    }
                    let run = (halves[0].he_plus, halves[n - 2].he_plus);
                    let cs = spec(&mut body, key, &closing);
                    asked += 1;
                    m2 += usize::from(both);
                    let got = path_island_winding(&body, face, run, Some(&cs), band());
                    match got {
                        Ok(Ok(g)) if g == want => {}
                        other => failures.push(format!(
                            "r {r:e}, back {back}, corner {c}, sense {sense}, both sides {both}: want {want:?}, got {other:?}"
                        )),
                    }
                    seen[usize::from(want == Sign::Positive)] += 1;
                }
            }
        }
    }
    if stood > 0 {
        test_utils::vacuity::stood_down(
            "a sphere island at scale 1e-3 or 9e2",
            "its smallest feature is within ten thousand coincidence widths at this ε, or \
             its arcs, built in f64, certify their ends only to about 1e-13 of its size",
        );
    }
    assert!(
        failures.is_empty() && seen[0] > 0 && seen[1] > 0 && m2 > 0,
        "asked {asked}, a run on both sides of the chord's plane {m2}, windings {seen:?}: {:?}",
        &failures[..failures.len().min(10)]
    );
}

/// A grid point inside `island` and one outside it, each on the sheet and
/// off the boundary.
fn bystanders(s: Sph, island: &Island) -> Option<(Point3<f64>, Point3<f64>)> {
    let poly = island.polyline(s);
    let mut pin = None;
    let mut pout = None;
    for i in 0..30 {
        for j in 0..30 {
            let p = s.polar(0.03 * f64::from(i), 2.0 * PI * f64::from(j) / 30.0 + 0.01);
            let w = winding(&poly, s.proj(p));
            let clear = poly.iter().all(|q| {
                let pp = s.proj(p);
                ((q.0 - pp.0).powi(2) + (q.1 - pp.1).powi(2)).sqrt() > 0.02
            });
            if !clear {
                continue;
            }
            if w.abs() > 0.5 && pin.is_none() {
                pin = Some(p);
            }
            if w.abs() < 0.5 && pout.is_none() && i > 3 {
                pout = Some(p);
            }
        }
    }
    Some((pin?, pout?))
}

/// `island` walled off `face` by its run from corner `c` and the chord that
/// closes it: the new face, and the ring left in the old one.
fn wall_off(
    body: &mut Body<f64>,
    (face, key): (FaceKey, SurfaceKey),
    s: Sph,
    island: &Island,
    c: usize,
) -> (FaceKey, LoopKey) {
    let n = island.corners.len();
    let rring = empty_ring(body, face, island.corners[c]);
    let mut halves: Vec<crate::construction::MevCreated> = Vec::new();
    for k in 0..n - 1 {
        let a = island.edge(s, c + k);
        let e = spec(body, key, &a);
        let site = match halves.last() {
            None => MevSite::Lone { r#loop: rring },
            Some(h) => MevSite::Fan {
                he1: h.he_minus,
                he2: h.he_minus,
            },
        };
        halves.push(
            body.mev(site, island.corners[(c + k + 1) % n], e, tol())
                .unwrap(),
        );
    }
    let run = (halves[0].he_plus, halves[n - 2].he_plus);
    let after = body.get_half_edge(run.1).unwrap().next;
    let site = MefSite::Chords {
        he1: run.0,
        he2: after,
    };
    let back = island.reversed();
    // The chord from corner c back to corner c-1 is the reversed
    // island's edge from its corner (n - c) % n.
    let chord = back.edge(s, (n - c) % n);
    let cs = spec(body, key, &chord);
    let made = body
        .mef(
            site,
            cs,
            FaceSurface::Shared {
                key,
                sense: geom_brep::FaceSense::ALONG,
            },
            tol(),
        )
        .unwrap();
    (made.face, body.get_half_edge(after).unwrap().parent_loop)
}

/// After the chord's `mef`, a bystander ring inside the island moves and
/// one outside stays.
#[test]
fn a_bystander_of_a_random_sphere_island_is_re_homed_as_its_oracle_says() {
    let mut rng = pinned("a random sphere island re-homes", 0xfedcba9876543210);
    let (mut asked, mut failures) = (0usize, Vec::new());
    let mut built = 0;
    let (target, mut stood) = (18, 0);
    while built < target {
        let f = frames()[built % 3];
        let r = [1.0, 1e-3, 9e2][(built / 3) % 3];
        let s = Sph { f, r };
        let Some(island) = random_island(s, &mut rng) else {
            continue;
        };
        let Some((pin, pout)) = bystanders(s, &island) else {
            continue;
        };
        built += 1;
        if !read_at(0.1 * r) || 1e-13 * r > band().zero() {
            stood += 1;
            continue;
        }
        let n = island.corners.len();
        for c in 0..n {
            let (mut body, face, key) = sheet(s, geom_brep::FaceSense::ALONG);
            assert_island_in_face(&body, face, s, &island);
            let ring_in = empty_ring(&mut body, face, pin);
            let ring_out = empty_ring(&mut body, face, pout);
            let (newf, remainder) = wall_off(&mut body, (face, key), s, &island, c);
            let mut joiner = ChordJoiner::new(band());
            asked += 1;
            match joiner.rehome_rings(
                &mut body,
                (face, remainder),
                newf,
                &super::StillToJoin::none(),
                tol(),
            ) {
                Err(e) => failures.push(format!("r {r:e} corner {c}: {e:?}")),
                Ok(_) => {
                    let face_of = |ring| body.get_loop(ring).unwrap().face;
                    if face_of(ring_in) != newf || face_of(ring_out) != face {
                        failures.push(format!(
                            "r {r:e} corner {c}: in on new {}, out on old {}",
                            face_of(ring_in) == newf,
                            face_of(ring_out) == face
                        ));
                    }
                }
            }
        }
    }
    if stood > 0 {
        test_utils::vacuity::stood_down(
            "a sphere island at scale 1e-3 or 9e2",
            "its smallest feature is within ten thousand coincidence widths at this ε, or \
             its arcs, built in f64, certify their ends only to about 1e-13 of its size",
        );
    }
    assert!(
        failures.is_empty() && asked > 0,
        "asked {asked}: {:?}",
        &failures[..failures.len().min(10)]
    );
}

/// **A strut at a corner of the run on a sphere goes where its partner is**,
/// inside the island or outside it, and two struts there that are each
/// other's only partner refuse: a cycle places nothing, and no ring on a
/// curved face is left pending.
#[test]
fn a_strut_on_a_spheres_run_goes_where_its_partner_is() {
    let mut rng = pinned("a random sphere island re-homes", 0xfedcba9876543210);
    let s = Sph {
        f: frames()[0],
        r: 1.0,
    };
    let (island, (pin, pout)) = core::iter::repeat_with(|| random_island(s, &mut rng))
        .flatten()
        .find_map(|island| bystanders(s, &island).map(|by| (island, by)))
        .unwrap();
    // The struts at `at`, each a ring, and the island walled off, with the
    // first two each other's partner.
    let homed = |at: [Point3<f64>; 2]| {
        let (mut body, face, key) = sheet(s, geom_brep::FaceSense::ALONG);
        let struts = at.map(|p| {
            let ring = empty_ring(&mut body, face, p);
            let site = MevSite::Lone { r#loop: ring };
            let strut = body
                .mev_null(site, crate::null::NewVertexSide::Above)
                .unwrap();
            (ring, strut.he_minus)
        });
        let (newf, remainder) = wall_off(&mut body, (face, key), s, &island, 0);
        let later = super::StillToJoin {
            halves: &[struts.map(|(_, he)| he)],
            ..super::StillToJoin::none()
        };
        let mut joiner = ChordJoiner::new(band());
        joiner
            .rehome_rings(&mut body, (face, remainder), newf, &later, tol())
            .map(|()| struts.map(|(ring, _)| body.get_loop(ring).unwrap().face == newf))
    };
    let on = [island.corners[1], island.corners[2]];
    if !read_at(0.1) {
        test_utils::vacuity::stood_down(
            "a strut on a unit sphere's run",
            "the island's smallest feature is within ten thousand coincidence widths at this ε",
        );
        return;
    }
    assert_eq!(homed([on[0], pin]).unwrap(), [true, true]);
    assert_eq!(homed([on[0], pout]).unwrap(), [false, false]);
    assert!(matches!(
        homed(on),
        Err(JoinError::RingHomingAmbiguous { .. })
    ));
}

/// A thin lune on the unit-scale sphere, `delta` thick at its middle: the
/// closing arc from `b` back to `a` through its midpoint `q` (bearing
/// π/2, 0.3 from `+x`), and the run from `a` to `b` through the point
/// `delta` past `q`.
fn thin_lune(s: Sph, delta: f64) -> (Island, Point3<f64>) {
    let (a, b) = (s.polar(0.4, 0.0), s.polar(0.4, PI));
    let q = s.polar(0.3, 0.5 * PI);
    let island = Island {
        corners: vec![a, b],
        vias: vec![s.polar(0.3 + delta / s.r, 0.5 * PI), q],
    };
    (island, q)
}

/// **Where the middle and 0.30 of a closing chord are both silent, 0.63 tells.**
/// The rim of a round hole, one vertex `v` on a sphere marked with one more
/// point, the face's outer loop: that point stands where the two great circles
/// that touch the rim at its middle and at 0.30 cross, so its paths to both run
/// along the rim there. Either way round.
///
/// *Breaks if* the closing chord is aimed at off its middle at 0.30 alone.
#[test]
fn a_rim_silent_at_its_middle_and_at_thirty_winds_by_sixty_three() {
    let s = Sph {
        f: frames()[0],
        r: 1.0,
    };
    let rho: f64 = 0.19;
    // The rim turns from 0.30 to its middle through a fifth of a turn: the point
    // that sees both along the rim stands on the bearing between them.
    let off = (rho.tan() / (0.2 * PI).cos()).atan();
    for (turn, want) in [(1.0, Sign::Positive), (-1.0, Sign::Negative)] {
        let sense = geom_brep::FaceSense::ALONG;
        let mut body = Body::<f64>::new();
        let seed = body.mvfs(s.polar(off, turn * 0.8 * PI), sense).unwrap();
        let surface = FaceSurface::New {
            surface: s.surface(),
            sense,
        };
        let key = body.set_face_surface(seed.face, surface).unwrap();
        let v = s.polar(rho, 0.0);
        let bridge = body
            .mev(
                MevSite::Lone {
                    r#loop: seed.r#loop,
                },
                v,
                EdgeCurveSpec::line_between(s.polar(off, turn * 0.8 * PI), v),
                tol(),
            )
            .unwrap();
        let ring = body.kemr(bridge.he_plus, bridge.he_minus).unwrap().ring;
        let strut = body
            .mev_null(
                MevSite::Lone { r#loop: ring },
                crate::null::NewVertexSide::Above,
            )
            .unwrap();
        let run = (strut.he_plus, strut.he_minus);
        let n = s.f.x * turn;
        let center = s.f.o + s.f.x * rho.cos();
        let rim = Arc3 {
            carrier: geom::Curve3::circle(center, n, geom_core::Size::fixture(rho.sin()), s.f.y),
            end: 2.0 * PI,
            plane: (center, n),
        };
        let closing = spec(&mut body, key, &rim);
        let island = IslandReading::new(&body, seed.face, run, Some(&closing), band())
            .unwrap()
            .unwrap();
        let place = |share| {
            let aimed = ((&body, seed.face), (run, Some(&closing)));
            let island = island.aimed_beside(aimed.0, aimed.1, share, band());
            island.unwrap().unwrap().winding(&body, seed.face, band())
        };
        let middle = island.winding(&body, seed.face, band());
        assert!(
            matches!((&middle, &place(30)), (Ok(Ok(None)), Ok(Ok(None)))),
            "turned {turn}: the middle {middle:?}, 0.30 {:?}",
            place(30)
        );
        assert!(
            matches!(place(63), Ok(Ok(Some(sign))) if sign == want),
            "turned {turn}: 0.63 {:?}",
            place(63)
        );
        let got = path_island_winding(&body, seed.face, run, Some(&closing), band());
        assert!(
            matches!(got, Ok(Ok(sign)) if sign == want),
            "turned {turn}: {got:?}"
        );
    }
}

/// **A closing chord that crosses the run it closes refuses**, whichever side
/// its first telling place is on. The run goes from `a` over the chord to its
/// middle, and under it to `b`, so the two halves of the chord bound lobes
/// that wind the two ways.
///
/// *Breaks if* the first place off the middle that tells is taken without the
/// other.
#[test]
fn a_chord_that_crosses_its_run_reads_two_sides_and_refuses() {
    let s = Sph {
        f: frames()[0],
        r: 1.0,
    };
    let sense = geom_brep::FaceSense::ALONG;
    let [a, b] = [PI, 0.0].map(|bearing| s.polar(0.4, bearing));
    let middle = s.polar(0.0, 0.0);
    let (mut body, face, key) = sheet(s, sense);
    let ring = empty_ring(&mut body, face, a);
    let over = arc3(s, a, s.polar(0.25, 0.75 * PI), middle);
    let under = arc3(s, middle, s.polar(0.25, -0.25 * PI), b);
    let e = spec(&mut body, key, &over);
    let first = body
        .mev(MevSite::Lone { r#loop: ring }, middle, e, tol())
        .unwrap();
    let e = spec(&mut body, key, &under);
    let site = MevSite::Fan {
        he1: first.he_minus,
        he2: first.he_minus,
    };
    let second = body.mev(site, b, e, tol()).unwrap();
    let run = (first.he_plus, second.he_plus);
    let closing = spec(&mut body, key, &arc3(s, b, middle, a));
    let island = IslandReading::new(&body, face, run, Some(&closing), band())
        .unwrap()
        .unwrap();
    let told = OFF_THE_MIDDLE.map(|share| {
        let island = island.aimed_beside((&body, face), (run, Some(&closing)), share, band());
        island.unwrap().unwrap().winding(&body, face, band())
    });
    assert!(
        matches!(told, [Ok(Ok(Some(p))), Ok(Ok(Some(q)))] if p != q),
        "the two lobes: {told:?}"
    );
    let got = island.beside_the_middle((&body, face), (run, Some(&closing)), band());
    assert!(
        matches!(got, Err(JoinError::SectionInvariant { .. })),
        "{got:?}"
    );
}

/// The offsets a thin lune is made, from the band's zero threshold to ten
/// times its escalation threshold, geometrically.
fn thin_offsets() -> impl Iterator<Item = f64> {
    let b = band();
    let (lo, hi) = (b.zero(), 10.0 * b.escalate());
    (0..=60).map(move |k| lo * (hi / lo).powf(f64::from(k) / 60.0))
}

/// **Where no path decides a winding, it escalates carrying the first
/// path's reading.** A lune so thin that its run passes within the band
/// of the closing arc's midpoint, where every path arrives, and as near at
/// the places off the middle: every path reads in the band, at all three. The winding escalates, and its diagnostic is the
/// first escalated path's in the order the paths are asked — not a
/// later one's — at some thickness where the paths' readings differ.
#[test]
fn a_winding_no_path_decides_escalates_with_the_first_reading() {
    let s = Sph {
        f: frames()[0],
        r: 1.0,
    };
    let surface = s.surface();
    let quadric = Quadric::of(&surface).unwrap();
    let (mut asserted, mut distinct) = (0, false);
    // Every other thickness: each builds a sheet.
    for delta in thin_offsets().step_by(2) {
        let (island, _) = thin_lune(s, delta);
        let (mut body, face, key) = sheet(s, geom_brep::FaceSense::ALONG);
        assert_island_in_face(&body, face, s, &island);
        let ring = empty_ring(&mut body, face, island.corners[0]);
        let run_edge = spec(&mut body, key, &island.edge(s, 0));
        let h = body
            .mev(
                MevSite::Lone { r#loop: ring },
                island.corners[1],
                run_edge,
                tol(),
            )
            .unwrap()
            .he_plus;
        let closing = spec(&mut body, key, &island.edge(s, 1));
        let Ok(Err(got)) = path_island_winding(&body, face, (h, h), Some(&closing), band()) else {
            continue;
        };
        let got = got.reading();
        let (t0, t1) = (closing.param_start, closing.param_end);
        let q = closing.carrier.mid_point(t0, t1);
        let left = quadric
            .outward(q, geom_brep::FaceSense::ALONG)
            .cross(closing.carrier.deriv(geom::mid_param(t0, t1)) * (t1 - t0));
        let mut arcs = run_loop_arcs(
            &body,
            face,
            (&surface, &RingWall::of(&surface).unwrap()),
            &[h],
            band(),
        )
        .unwrap();
        arcs.push(LoopArc::of(&closing.carrier, (t0, t1)).unwrap());
        let reading = |w: Point3<f64>| {
            let path = quadric.paths((w, q), band()).unwrap().remove(0);
            let lean = decide(
                RingPathRead::Lean,
                Margin::levered(
                    -path.arrival.dot(left) / left.norm(),
                    quadric.lever(&surface, q),
                ),
                band(),
            )
            .map_err(Escalation::erased)?;
            assert!(lean != Sign::Zero, "every path arrives across the chord");
            path_parity(&path, &arcs, Some(1), band())
        };
        let refs = outer_references(&body, face, &[]).unwrap();
        let readings: Vec<_> = refs.iter().map(|&w| reading(w)).collect();
        assert!(
            readings.iter().all(|r| !matches!(r, Ok(Some(_)))),
            "no path decides"
        );
        assert_eq!(
            readings.iter().find_map(|r| r.err()),
            Some(PathRefusal::Band(got)),
            "offset {delta:e}: the first escalated reading"
        );
        asserted += 1;
        distinct |= refs
            .iter()
            .any(|&w| reading(w).is_err_and(|d| d != PathRefusal::Band(got)));
    }
    assert!(
        asserted > 0 && distinct,
        "asserted {asserted}, distinct readings {distinct}"
    );
}

/// [`thin_lune`] walled off a sheet of the sphere, with a bystander in its
/// middle: the body, the sheet's face and the lune's, the bystander, and the
/// division's remainder.
fn lune_off_a_sheet(s: Sph, delta: f64) -> (Body<f64>, [FaceKey; 2], LoopKey, LoopKey) {
    let (island, _) = thin_lune(s, delta);
    let p = s.polar(0.3 + 0.5 * delta, 0.5 * PI);
    let (mut body, face, key) = sheet(s, geom_brep::FaceSense::ALONG);
    assert_island_in_face(&body, face, s, &island);
    let bystander = empty_ring(&mut body, face, p);
    let ring = empty_ring(&mut body, face, island.corners[0]);
    let run_edge = spec(&mut body, key, &island.edge(s, 0));
    let h = body
        .mev(
            MevSite::Lone { r#loop: ring },
            island.corners[1],
            run_edge,
            tol(),
        )
        .unwrap()
        .he_plus;
    let after = body.get_half_edge(h).unwrap().next;
    let chord = spec(&mut body, key, &island.reversed().edge(s, 0));
    let made = body
        .mef(
            MefSite::Chords { he1: h, he2: after },
            chord,
            FaceSurface::Shared {
                key,
                sense: geom_brep::FaceSense::ALONG,
            },
            tol(),
        )
        .unwrap();
    let remainder = body.get_half_edge(after).unwrap().parent_loop;
    (body, [face, made.face], bystander, remainder)
}

/// **Where no path decides a ring's side, re-homing escalates carrying
/// the first path's reading.** A bystander inside the thin lune, within
/// the band of both its arcs: every path from it reads in the band, and
/// re-homing escalates with the first escalated path's diagnostic. Where
/// the lune is wide enough for the ring to be read, it goes into the
/// lune's face; where it is under the band's zero wide, the ring is on
/// the run and is refused as that.
#[test]
fn a_re_homing_no_path_decides_escalates_with_the_first_reading() {
    let s = Sph {
        f: frames()[0],
        r: 1.0,
    };
    let (mut asserted, mut distinct) = (0, false);
    let (mut placed, mut by_door, mut on_the_run) = (0, 0, 0);
    for delta in thin_offsets() {
        let (mut body, [face, lune], bystander, remainder) = lune_off_a_sheet(s, delta);
        let got = match ChordJoiner::new(band()).rehome_rings(
            &mut body,
            (face, remainder),
            lune,
            &super::StillToJoin::none(),
            tol(),
        ) {
            Err(JoinError::Escalated { diag, .. }) => diag,
            Ok(()) => {
                assert_eq!(
                    body.get_loop(bystander).unwrap().face,
                    lune,
                    "offset {delta:e}: a ring inside the lune, read, is in the lune's face"
                );
                placed += 1;
                continue;
            }
            Err(JoinError::RingHomingAmbiguous { ring }) => {
                assert_eq!(ring, bystander, "offset {delta:e}: the ring on the run");
                on_the_run += 1;
                continue;
            }
            Err(e) => panic!("offset {delta:e}: {e:?}"),
        };
        let readings = super::wall_ring_rows::plain_readings(&body, lune, bystander);
        assert!(
            readings.iter().all(|r| !matches!(r, Ok(Some(_)))),
            "no path decides"
        );
        // Where every path passes, the lune's own width is what is in band,
        // and the point-in-face door did not decide the ring either.
        let Some(first) = readings.iter().find_map(|r| r.err()) else {
            by_door += 1;
            continue;
        };
        assert_eq!(
            first,
            PathRefusal::Band(got),
            "offset {delta:e}: the first escalated reading"
        );
        asserted += 1;
        distinct |= readings
            .iter()
            .any(|r| r.is_err_and(|d| d != PathRefusal::Band(got)));
    }
    assert!(
        asserted > 0 && distinct,
        "asserted {asserted}, distinct readings {distinct}"
    );
    println!(
        "[measured] asserted {asserted}, placed {placed}, escalated by the door {by_door}, on the run {on_the_run}"
    );
}

/// **A rowless ring the chord join re-homes onto a minted face is
/// minted there**: a sheet of the sphere, its rows minted, holds a
/// strut ring whose halves store no row (as a ring a section left
/// uncertified does) inside an island between two parallels and two
/// meridians. After the island's closing `mef`, the keys-only
/// `ring_move` refuses `KeysOnly` on the island's face, which owes a
/// re-mint, and [`ChordJoiner::rehome_rings`] moves the ring there and
/// mints its halves in the island's chart.
#[test]
fn a_rowless_ring_re_homed_onto_a_minted_island_is_minted_there() {
    let s = Sph {
        f: frames()[0],
        r: 1.0,
    };
    let (mut body, face, key) = sheet(s, geom_brep::FaceSense::ALONG);
    let p = |az: f64, z: f64| s.at(az, z);
    let ring = empty_ring(&mut body, face, p(-0.1, 0.3));
    let e = spec(
        &mut body,
        key,
        &arc3(s, p(-0.1, 0.3), p(0.0, 0.3), p(0.1, 0.3)),
    );
    let strut = body
        .mev(MevSite::Lone { r#loop: ring }, p(0.1, 0.3), e, tol())
        .unwrap();
    let island = Island {
        corners: vec![p(-0.5, 0.2), p(0.5, 0.2), p(0.5, 0.5), p(-0.5, 0.5)],
        vias: vec![p(0.0, 0.2), p(0.5, 0.35), p(0.0, 0.5), p(-0.5, 0.35)],
    };
    let rring = empty_ring(&mut body, face, island.corners[0]);
    let mut halves: Vec<crate::construction::MevCreated> = Vec::new();
    for k in 0..3 {
        let e = spec(&mut body, key, &island.edge(s, k));
        let site = match halves.last() {
            None => MevSite::Lone { r#loop: rring },
            Some(h) => MevSite::Fan {
                he1: h.he_minus,
                he2: h.he_minus,
            },
        };
        halves.push(body.mev(site, island.corners[k + 1], e, tol()).unwrap());
    }
    let after = body.get_half_edge(halves[2].he_plus).unwrap().next;
    // The closing chord runs from corner 0 back to corner 3: the
    // reversed island's edge from its corner 0.
    let cs = spec(&mut body, key, &island.reversed().edge(s, 0));
    let made = body
        .mef(
            MefSite::Chords {
                he1: halves[0].he_plus,
                he2: after,
            },
            cs,
            FaceSurface::Shared {
                key,
                sense: geom_brep::FaceSense::ALONG,
            },
            tol(),
        )
        .unwrap();
    let remainder = body.get_half_edge(after).unwrap().parent_loop;
    crate::pcurves::mint_pcurves(&mut body, tol()).unwrap();
    let ring_halves = [strut.he_plus, strut.he_minus];
    body.drop_rows(ring_halves);
    assert!(
        matches!(
            body.clone().ring_move(ring, made.face),
            Err(EulerOpError::PcurveMint {
                refusal: crate::pcurves::SiteRowRefusal::KeysOnly,
                ..
            })
        ),
        "the keys-only door refuses the move: the island's face owes a re-mint"
    );
    ChordJoiner::new(band())
        .rehome_rings(
            &mut body,
            (face, remainder),
            made.face,
            &super::StillToJoin::none(),
            tol(),
        )
        .unwrap();
    assert_eq!(
        body.get_loop(ring).unwrap().face,
        made.face,
        "the ring is re-homed into the island"
    );
    assert!(
        ring_halves.iter().all(|&he| body.pcurve(he).is_some()),
        "the ring's halves are minted on the island's face"
    );
    assert_eq!(
        crate::pcurves::validate_pcurves(&body, band()),
        Vec::new(),
        "every stored row validates at tier 3 after the re-home"
    );
}

/// **A piece whose width is read in the escalation band does not hide the
/// other's** ([`either_has_width`]): a lune thin by an in-band hair, asked
/// ahead of the sheet it was walled off. *Breaks if* a ladder stops at its
/// first undecided reading.
#[test]
fn a_width_in_band_is_passed_for_the_other_pieces() {
    let (f, r) = (frames()[0], 1.0);
    let hair = (band().zero() * band().escalate()).sqrt();
    let (body, [face, lune], ..) = lune_off_a_sheet(Sph { f, r }, hair);
    let read = |pieces| either_has_width(&body, pieces, band()).unwrap();
    assert!(matches!(read([lune, lune]), Err(PathRefusal::Band(_))));
    assert_eq!(read([lune, face]), Ok(true));
}

/// **A ring tied to a piece whose division was not decided refuses with that
/// reading** ([`ChordJoiner::finish`]), where no later one places it.
#[test]
fn a_tied_ring_refuses_with_the_width_that_was_in_band() {
    let (f, r) = (frames()[0], 1.0);
    let hair = (band().zero() * band().escalate()).sqrt();
    let (body, [face, lune], ring, _) = lune_off_a_sheet(Sph { f, r }, hair);
    let mut joiner = ChordJoiner::new(band());
    joiner.tie(ring, vec![face, lune]);
    joiner.settle_ties(&body, (lune, lune)).unwrap();
    assert!(matches!(
        joiner.finish(&body),
        Err(JoinError::Escalated { .. })
    ));
}
