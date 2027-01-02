//! Review probes for PR 12459 (reviewer v2): a separate test target so that
//! the aggregated binary is not rebuilt. Each prints a tally and asserts the
//! soundness conditions; `REVIEW_V2_DUMP` writes the answers of the conic
//! population to a file, for a tree-against-tree comparison.
#![allow(clippy::all, clippy::pedantic, clippy::restriction, clippy::nursery)]
#![allow(missing_docs, unused)]

use geom::{Curve3, Surface};
use geom_brep::{ConicBend, EntersMaterial, ReferenceNormal, conic_bend_side};
use geom_core::{Band, Decide, Interval, Point3, Real, Size, Tol, Vec3};
use std::f64::consts::{FRAC_PI_2, PI, TAU};
use std::io::Write as _;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn log(&mut self, lo: f64, hi: f64) -> f64 {
        (lo.ln() + (hi.ln() - lo.ln()) * self.unit()).exp()
    }
    fn pick<T: Copy>(&mut self, of: &[T]) -> T {
        of[(self.next() % of.len() as u64) as usize]
    }
}

fn v<T: Real>(a: Vec3<f64>) -> Vec3<T> {
    Vec3::new(T::from_f64(a.x), T::from_f64(a.y), T::from_f64(a.z))
}

/// An ellipse (or circle where `b` is `None`) with its semi-axes as given.
fn conic<T: Real>(o: Vec3<f64>, w: Vec3<f64>, u: Vec3<f64>, a: T, b: Option<T>) -> Curve3<T> {
    let frame = geom::Frame::new(
        Point3::new(T::from_f64(o.x), T::from_f64(o.y), T::from_f64(o.z)),
        v(w),
        v(u),
    );
    match b {
        Some(b) => Curve3::Ellipse(geom::Ellipse::new(frame, Size::fixture(a), Size::fixture(b))),
        None => Curve3::Circle(geom::Circle::new(frame, Size::fixture(a))),
    }
}

fn side_of<T: Decide>(
    carrier: &Curve3<T>,
    (t0, t1): (f64, f64),
    he_plus: bool,
    n: Vec3<f64>,
    band: Band,
) -> Option<EntersMaterial> {
    let (t0, t1) = (T::from_f64(t0), T::from_f64(t1));
    let from = if he_plus { t0 } else { t1 };
    let along = carrier.deriv(from);
    let tangent = if he_plus { along } else { -along };
    let bend = ConicBend::of(carrier, tangent, carrier.deriv2(from), t1 - t0);
    let extent = geom_brep::edge_extent_inf(carrier, t0, t1).length();
    conic_bend_side(tangent, extent, bend, ReferenceNormal::of_split_plane(v(n)), band).ok()
}

fn code(s: Option<EntersMaterial>) -> char {
    match s {
        None => 'R',
        Some(EntersMaterial::Tangent) => 'T',
        Some(EntersMaterial::Enters) => 'E',
        Some(EntersMaterial::Exits) => 'X',
    }
}

fn rot(rng: &mut Rng) -> (Vec3<f64>, Vec3<f64>) {
    let w = Vec3::new(rng.unit() - 0.5, rng.unit() - 0.5, rng.unit() - 0.5).normalize();
    let k = Vec3::new(rng.unit() - 0.5, rng.unit() - 0.5, rng.unit() - 0.5);
    let u = (k - w * k.dot(w)).normalize();
    (w, u)
}

#[derive(Default, Debug)]
struct Tally {
    asked: u32,
    tied: u32,
    tangent: u32,
    side: u32,
    refused: u32,
    boxed_differs: u32,
    boxed_refuses_more: u32,
    // soundness, under the first-order tie
    no_witness: u32,
    tangent_out_of_band: u32,
    deep_other_side: u32,
    worst_other_side: f64,
    // without the tie (information)
    untied_side: u32,
    untied_mostly_other: u32,
    // completeness
    clear_refused: u32,
}

/// The heights of the edge's points over the plane through its vertex, by
/// the carrier's own evaluation: least and greatest.
fn heights(c: &Curve3<f64>, (t0, t1): (f64, f64), he_plus: bool, n: Vec3<f64>) -> (f64, f64, f64) {
    let from = if he_plus { t0 } else { t1 };
    let base = c.eval(from);
    let samples = 6000;
    let (mut lo, mut hi) = (0.0_f64, 0.0_f64);
    let mut pos = 0u32;
    for k in 0..=samples {
        let s = f64::from(k) / f64::from(samples);
        // finer near the vertex
        for s in [s, s * s * s] {
            let t = if he_plus { t0 + (t1 - t0) * s } else { t1 - (t1 - t0) * s };
            let h = (c.eval(t) - base).dot(n);
            lo = lo.min(h);
            hi = hi.max(h);
            if h > 0.0 {
                pos += 1;
            }
        }
    }
    (lo, hi, f64::from(pos) / f64::from(2 * (samples + 1)))
}

fn population(seed: u64, draws: u32, dump: Option<&mut std::fs::File>) -> Tally {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let (zero, esc) = (tol.eps(), tol.eps() * tol.k());
    let mut rng = Rng(seed);
    let mut tally = Tally::default();
    let mut dump = dump;
    for i in 0..draws {
        let a = rng.log(1e-3, 100.0);
        let ratio = rng.pick(&[1.0, 1.0, 0.7, 0.3, 0.1, 0.04, 0.01, 0.003, 0.001]);
        let circle = ratio == 1.0 && rng.unit() < 0.7;
        let (su, sv) = if rng.unit() < 0.5 { (a, a * ratio) } else { (a * ratio, a) };
        let (w, u) = rot(&mut rng);
        let o = Vec3::new(rng.unit() - 0.5, rng.unit() - 0.5, rng.unit() - 0.5) * rng.pick(&[0.0, 1.0, 1000.0]);
        let t0 = match rng.next() % 6 {
            0 => rng.pick(&[0.0, FRAC_PI_2, PI, 3.0 * FRAC_PI_2]),
            1 => rng.pick(&[0.0, FRAC_PI_2, PI, 3.0 * FRAC_PI_2]) + (rng.unit() - 0.5) * rng.log(1e-9, 1e-1),
            _ => rng.unit() * TAU,
        };
        let span = match rng.next() % 8 {
            0 => rng.pick(&[FRAC_PI_2, PI, TAU, 3.0 * FRAC_PI_2]),
            1 => PI + (rng.unit() - 0.5) * rng.log(1e-9, 1e-1),
            2 => TAU - rng.log(1e-9, 1e-1),
            3 => rng.log(PI, TAU),
            _ => rng.log(1e-4, TAU),
        };
        let he_plus = rng.unit() < 0.5;
        let c = conic::<f64>(o, w, u, su, (!circle).then_some(sv));
        let from = if he_plus { t0 } else { t0 + span };
        let d1 = c.deriv(from);
        let tangent = (if he_plus { d1 } else { -d1 }).normalize();
        let d2 = c.deriv2(from);
        let nn = (d2 - tangent * d2.dot(tangent)).normalize();
        let bn = tangent.cross(nn);
        let lean = match rng.next() % 5 {
            0 => rng.pick(&[0.0, PI, FRAC_PI_2, -FRAC_PI_2]),
            1 => rng.pick(&[FRAC_PI_2, -FRAC_PI_2]) + (rng.unit() - 0.5) * rng.log(1e-12, 1e-2),
            _ => rng.unit() * TAU,
        };
        let extent = geom_brep::edge_extent_inf(&c, t0, t0 + span).length();
        let tilt = rng.pick(&[0.0, 0.0, 0.5, -0.5, 0.95, -0.95, 3.0, -3.0, 30.0, -30.0, 3000.0, -3000.0]) * zero / extent;
        let n = (nn * lean.cos() + bn * lean.sin() + tangent * tilt).normalize();
        let plain = side_of(&c, (t0, t0 + span), he_plus, n, band);
        let ci = conic::<Interval>(
            o,
            w,
            u,
            Interval::from_f64(su),
            (!circle).then_some(Interval::from_f64(sv)),
        );
        let boxed = side_of(&ci, (t0, t0 + span), he_plus, n, band);
        if let Some(f) = dump.as_deref_mut() {
            writeln!(f, "{i} {}{}", code(plain), code(boxed)).unwrap();
        }
        tally.asked += 1;
        if plain != boxed {
            if boxed.is_none() {
                tally.boxed_refuses_more += 1;
            } else {
                tally.boxed_differs += 1;
                eprintln!("BOXED DIFFERS draw {i}: plain {plain:?} boxed {boxed:?} a {su} b {sv} t0 {t0} span {span} lean {lean} tilt {tilt}");
            }
        }
        let tied = (tangent.dot(n) * extent).abs() <= zero;
        let (lo, hi, share_pos) = heights(&c, (t0, t0 + span), he_plus, n);
        let at = || format!("draw {i}: |o| {} a {su} b {sv} circle {circle} t0 {t0} span {span} plus {he_plus} lean {lean} tilt {tilt} extent {extent} heights [{lo:e}, {hi:e}]", o.norm());
        for got in [plain, boxed] {
            match got {
                None => {}
                Some(EntersMaterial::Tangent) => {
                    // The sampler subtracts absolute positions: its own rounding is a few
                    // ulps of the centre's distance from the origin.
                    if lo.abs().max(hi) > zero * 1.001 + 8.0 * f64::EPSILON * (o.norm() + a) {
                        tally.tangent_out_of_band += 1;
                        eprintln!("TANGENT OUT OF BAND {}", at());
                    }
                }
                Some(side) => {
                    let (toward, other) = if side == EntersMaterial::Enters { (-lo, hi) } else { (hi, -lo) };
                    if toward < esc * 0.999 {
                        tally.no_witness += 1;
                        eprintln!("NO WITNESS {side:?} {}", at());
                    }
                    if tied {
                        tally.worst_other_side = tally.worst_other_side.max(other / zero);
                        if other > zero * 1.1 + 1e-13 * a {
                            tally.deep_other_side += 1;
                            eprintln!("DEEP OTHER SIDE {side:?} {}", at());
                        }
                    }
                }
            }
        }
        if tied {
            tally.tied += 1;
            match plain {
                None => {
                    tally.refused += 1;
                    let clear = lo.abs().max(hi) < 0.5 * zero
                        || (hi > 2.0 * esc && -lo < 0.5 * zero)
                        || (-lo > 2.0 * esc && hi < 0.5 * zero);
                    if clear {
                        tally.clear_refused += 1;
                    }
                }
                Some(EntersMaterial::Tangent) => tally.tangent += 1,
                Some(_) => tally.side += 1,
            }
        } else if let Some(side @ (EntersMaterial::Enters | EntersMaterial::Exits)) = plain {
            tally.untied_side += 1;
            let share = if side == EntersMaterial::Exits { share_pos } else { 1.0 - share_pos };
            if share < 0.5 {
                tally.untied_mostly_other += 1;
            }
        }
    }
    tally
}

#[test]
fn conic_bend_population() {
    let draws: u32 = std::env::var("REVIEW_V2_DRAWS").ok().and_then(|s| s.parse().ok()).unwrap_or(40_000);
    let mut file = std::env::var("REVIEW_V2_DUMP").ok().map(|p| std::fs::File::create(p).unwrap());
    let tally = population(0x9E3779B97F4A7C15, draws, file.as_mut());
    eprintln!("eps {:e}: {tally:#?}", Tol::witness().eps());
    assert_eq!(tally.no_witness, 0, "a side with no point of the edge past the band on it");
    assert_eq!(tally.tangent_out_of_band, 0);
    assert_eq!(tally.deep_other_side, 0);
    assert_eq!(tally.boxed_differs, 0);
}

/// A box of ellipses: the answer at the box holds at each member drawn.
#[test]
fn conic_bend_boxes() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let (zero, esc) = (tol.eps(), tol.eps() * tol.k());
    let mut rng = Rng(0xD1B54A32D192ED03);
    let (mut asked, mut decided, mut bad) = (0, 0, 0);
    for i in 0..20_000 {
        let a = rng.log(1e-2, 10.0);
        let ratio = rng.pick(&[0.7, 0.3, 0.1, 0.01, 0.001]);
        let (su, sv) = if rng.unit() < 0.5 { (a, a * ratio) } else { (a * ratio, a) };
        let wide = rng.pick(&[0.1, 1.0, 3.0, 30.0, 300.0]) * zero;
        let (w, u) = rot(&mut rng);
        let o = Vec3::new(0.1, 0.2, -0.3);
        let t0 = if rng.unit() < 0.3 { rng.pick(&[0.0, FRAC_PI_2, PI]) } else { rng.unit() * TAU };
        let span = rng.log(1e-3, TAU);
        let he_plus = rng.unit() < 0.5;
        let lean = if rng.unit() < 0.3 { FRAC_PI_2 + (rng.unit() - 0.5) * rng.log(1e-10, 1e-2) } else { rng.unit() * TAU };
        let mid = conic::<f64>(o, w, u, su, Some(sv));
        let from = if he_plus { t0 } else { t0 + span };
        let d1 = mid.deriv(from);
        let tangent = (if he_plus { d1 } else { -d1 }).normalize();
        let d2 = mid.deriv2(from);
        let nn = (d2 - tangent * d2.dot(tangent)).normalize();
        let bn = tangent.cross(nn);
        let n = (nn * lean.cos() + bn * lean.sin()).normalize();
        let ci = conic::<Interval>(
            o,
            w,
            u,
            Interval::from_bounds(su - wide, su + wide),
            Some(Interval::from_bounds(sv - wide, sv + wide)),
        );
        let boxed = side_of(&ci, (t0, t0 + span), he_plus, n, band);
        asked += 1;
        let Some(got) = boxed else { continue };
        decided += 1;
        for (du, dv) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0), (0.0, 0.0), (0.3, -0.7)] {
            let c = conic::<f64>(o, w, u, su + du * wide, Some(sv + dv * wide));
            let (lo, hi, _) = heights(&c, (t0, t0 + span), he_plus, n);
            // The member's own tangent may stand off the plane, which was
            // drawn through the middle's: its residue is the member's own.
            let fromp = c.deriv(from);
            let tm = (if he_plus { fromp } else { -fromp }).normalize();
            let residue = (tm.dot(n)).abs() * 2.0 * su.max(sv);
            let ok = match got {
                EntersMaterial::Tangent => lo.abs().max(hi) <= esc,
                EntersMaterial::Enters => -lo >= zero && hi <= zero * 1.1 + residue,
                EntersMaterial::Exits => hi >= zero && -lo <= zero * 1.1 + residue,
            };
            if !ok {
                bad += 1;
                eprintln!("BOX MEMBER draw {i}: {got:?} a {su} b {sv} wide {wide} t0 {t0} span {span} lean {lean}: member ({du},{dv}) heights [{lo:e}, {hi:e}] residue {residue:e}");
            }
        }
    }
    eprintln!("boxes: asked {asked}, decided {decided}, bad members {bad}");
    assert_eq!(bad, 0);
}

fn spheroid(a: f64, c: f64) -> Surface<f64> {
    Surface::Spheroid {
        frame: geom::Frame::new(Point3::new(0.3, -0.2, 0.1), Vec3::new(0.6, 0.0, 0.8), Vec3::new(0.8, 0.0, -0.6)),
        radii: geom::SpheroidRadii::fixture(a, c, Tol::witness()),
    }
}

/// The lesser principal radius at the eccentric latitude `t`, by the
/// meridian ellipse `(a·cos t, c·sin t)`.
fn lesser(a: f64, c: f64, t: f64) -> f64 {
    let w = (a * a * t.sin().powi(2) + c * c * t.cos().powi(2)).sqrt();
    (w.powi(3) / (a * c)).min(a * w / c)
}

#[test]
fn charged_radius_is_under_every_radius_it_reads() {
    let mut rng = Rng(0xA0761D6478BD642F);
    let (mut asked, mut bad, mut over_own) = (0u32, 0u32, 0u32);
    let mut least_share = f64::INFINITY;
    for (a, c) in [(1.0, 1.5), (1.5, 1.0), (1.0, 3.0), (3.0, 1.0), (1.0, 10.0), (10.0, 1.0), (1.0, 100.0), (100.0, 1.0), (0.05, 2.0), (2.0, 0.05)] {
        let s = spheroid(a, c);
        for _ in 0..1500 {
            let t = match rng.next() % 4 {
                0 => FRAC_PI_2 - rng.log(1e-9, 1.0),
                1 => rng.log(1e-9, 1.0),
                _ => rng.unit() * FRAC_PI_2,
            };
            // The surface's own latitude parameter may not be the eccentric
            // one: the point is built here.
            let (frame_o, ax, ux) = (Point3::new(0.3, -0.2, 0.1), Vec3::new(0.6, 0.0, 0.8), Vec3::new(0.8, 0.0, -0.6));
            let at = |t: f64| frame_o + ux * (a * t.cos()) + ax * (c * t.sin());
            let p = at(t);
            let beside = geom_brep::BesideSpheroid::at(&s, p).unwrap();
            let own = lesser(a, c, t);
            let slope = rng.log(1e-9, 1.0);
            let reach = rng.log(1e-7, 1e3);
            for (charged, within) in [
                {
                    let l = beside.charged_radius(slope, reach);
                    (l, 1.12 * (slope * l / 2.0).min(reach))
                },
                (beside.radius(), 0.56 * beside.radius()),
            ] {
                asked += 1;
                if charged > own * (1.0 + 1e-9) {
                    over_own += 1;
                    eprintln!("OVER OWN ({a},{c}) t {t}: {charged} over {own}");
                }
                least_share = least_share.min(charged / own);
                // every meridian point within `within` of p, both ways and
                // over the pole
                let mut worst = f64::INFINITY;
                for k in 0..=4000 {
                    let tt = -PI + TAU * f64::from(k) / 4000.0;
                    for tt in [tt, t + (tt / PI).powi(5) * PI] {
                        if at(tt).distance(p) <= within {
                            worst = worst.min(lesser(a, c, tt));
                        }
                    }
                }
                if worst < charged * (1.0 - 1e-9) {
                    bad += 1;
                    eprintln!("UNDER ({a},{c}) t {t} slope {slope} reach {reach}: charged {charged}, a radius {worst} within {within}");
                }
            }
        }
    }
    eprintln!("charged radius: asked {asked}, bad {bad}, over own {over_own}, least share of own {least_share}");
    assert_eq!(bad + over_own, 0);
}

/// A spheroid's `side_at` beside the wall: its sign, and its size against
/// the true distance, out and in.
#[test]
fn side_at_beside_a_spheroid() {
    use geom_brep::curve_face::carrier_distance::side_at;
    let eps = Tol::witness().eps();
    let mut rng = Rng(0xE7037ED1A0B428DB);
    let (mut asked, mut wrong_sign, mut under) = (0u32, 0u32, 0u32);
    let mut worst_over = 1.0_f64;
    let mut worst_at = String::new();
    for (a, c) in [(1.0, 1.5), (1.5, 1.0), (1.0, 10.0), (10.0, 1.0), (1.0, 100.0), (100.0, 1.0), (0.05, 2.0), (2.0, 0.05)] {
        let s = spheroid(a, c);
        let (frame_o, ax, ux, vx) = (Point3::new(0.3, -0.2, 0.1), Vec3::new(0.6, 0.0, 0.8), Vec3::new(0.8, 0.0, -0.6), Vec3::new(0.0, 1.0, 0.0));
        for _ in 0..4000 {
            let t = match rng.next() % 4 {
                0 => (FRAC_PI_2 - rng.log(1e-9, 1.0)) * rng.pick(&[1.0, -1.0]),
                1 => rng.log(1e-9, 1.0),
                _ => (rng.unit() - 0.5) * PI,
            };
            let az = rng.unit() * TAU;
            let radial = ux * az.cos() + vx * az.sin();
            let on = frame_o + radial * (a * t.cos()) + ax * (c * t.sin());
            let normal = (radial * (t.cos() / a) + ax * (t.sin() / c)).normalize();
            let own = lesser(a, c, t);
            let delta = rng.pick(&[0.1, 0.9, 1.0, 3.0, 9.0, 10.0, 11.0, 30.0, 100.0, 1000.0, 1e5]) * eps * rng.pick(&[1.0, -1.0]);
            // Inside, the foot is the nearest point only while the offset is
            // under the least radius there.
            if delta < 0.0 && -delta > 0.5 * own {
                continue;
            }
            let q = on + normal * delta;
            let got = side_at(&s, q).unwrap().least;
            asked += 1;
            if got.signum() != delta.signum() {
                wrong_sign += 1;
                eprintln!("SIGN ({a},{c}) t {t}: {got:e} for {delta:e}");
            }
            let share = got.abs() / delta.abs();
            if share < 1.0 - 1e-6 && delta.abs() > 1e-12 * a.max(c) * 1e3 {
                under += 1;
                eprintln!("UNDER ({a},{c}) t {t}: {got:e} for {delta:e}");
            }
            if share > worst_over && delta.abs() >= 0.9 * eps {
                worst_over = share;
                worst_at = format!("({a},{c}) t {t} delta {delta:e} ({} eps): read {got:e}", delta / eps);
            }
        }
    }
    eprintln!("side_at: asked {asked}, wrong sign {wrong_sign}, under {under}, most over {worst_over} at {worst_at}");
    assert_eq!(wrong_sign, 0);
}
