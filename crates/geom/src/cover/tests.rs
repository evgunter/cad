//! Every piece's methods hold its locus, at `f64` and at `Interval`.
//!
//! Each row builds a piece from `f64` data at both scalars and samples
//! its locus as `Interval` enclosures of exact points of that data:
//! densely, and at the points where each bound is attained (a support's
//! crest, the nearest and farthest point from a site), so a bound that
//! falls short of an attained point goes red. What each scalar owes is
//! `check`'s.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI, TAU};
use geom_core::scalar_map::Included as _;
use std::sync::Arc;

use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Dual, Interval, KnotVector, Point3, Real, Sym, UnitVec3, Vec3};
use test_utils::fuzz::{self, Rng};

use super::{
    Around, BoxAxes, Core, Cover, CoverSpan, Covered, Entity, Lattice, ParamWindow, Site,
    Uncovered, Unknown,
};
use crate::curves::NurbsCurve3;
use crate::{ConeSlope, Conic, Curve3, Frame, Line, Surface, SurfaceKind};

test_utils::gated_to![
    "crates/geom/src/curves/boxes.rs",
    "crates/geom/src/curves.rs",
    "crates/geom/src/cover/gauge.rs",
    "crates/geom/src/curves/conic.rs"
];

fn iv(x: f64) -> Interval {
    Interval::from_f64(x)
}

fn ipt(p: Point3<f64>) -> Point3<Interval> {
    p.map(iv)
}

fn ivec(v: Vec3<f64>) -> Vec3<Interval> {
    Vec3::new(iv(v.x), iv(v.y), iv(v.z))
}

fn unit(rng: &mut Rng) -> Vec3<f64> {
    loop {
        let v = Vec3::new(
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
        );
        if v.norm() > 0.2 {
            return v.normalize();
        }
    }
}

fn point(rng: &mut Rng, scale: f64) -> Point3<f64> {
    Point3::new(
        rng.range(-scale, scale),
        rng.range(-scale, scale),
        rng.range(-scale, scale),
    )
}

/// A unit `u_ref` across `axis`.
fn across(axis: Vec3<f64>, rng: &mut Rng) -> Vec3<f64> {
    loop {
        let v = unit(rng).cross(axis);
        if v.norm() > 0.2 {
            return v.normalize();
        }
    }
}

/// The solid ball about `c` of radius `|r|`: the tube with no spine.
fn ball<T: Real>(c: Point3<T>, r: T) -> Cover<T> {
    Cover::tube(&Frame::new(c, Vec3::unit_z(), Vec3::unit_x()), T::zero(), r).unwrap()
}

/// The circle of radius `radius` about `center` normal to `axis`.
fn core_about(center: Point3<f64>, axis: Vec3<f64>, radius: f64) -> Around<f64> {
    Around::Circle(Core {
        axis: crate::Line {
            origin: center,
            // The circle names its axis by direction alone.
            dir: geom_core::UnitVec3::along(axis),
        },
        radius,
    })
}

fn band() -> Band {
    Band::new(1e-9, 1e-8).unwrap()
}

fn unit_at<T: geom_core::Decide>(v: Vec3<T>) -> UnitVec3<T> {
    UnitVec3::new(v, geom_core::test_support::StandIn::Reading, band()).unwrap()
}

/// The angle of `p·cos t + q·sin t`'s crest, and its trough's.
fn crests(p: f64, q: f64) -> [f64; 2] {
    let t = q.atan2(p);
    [t, t + PI]
}

/// The angles of `ts` that fall in `[lo, hi]` modulo a turn, plus the
/// two ends.
fn in_window(ts: &[f64], lo: f64, hi: f64) -> Vec<f64> {
    let (lo, hi) = (lo.min(hi), lo.max(hi));
    let mut out = vec![lo, hi];
    for &t in ts {
        let mut x = t;
        while x > lo {
            x -= TAU;
        }
        while x < lo {
            x += TAU;
        }
        while x <= hi {
            out.push(x);
            x += TAU;
        }
    }
    out
}

/// `n + 1` parameters from `lo` to `hi`, both ends exact and every one
/// inside the span, which a rounded step can leave.
fn dense(lo: f64, hi: f64, n: usize) -> impl Iterator<Item = f64> {
    let (a, b) = (lo.min(hi), lo.max(hi));
    (0..=n).map(move |i| match i {
        0 => lo,
        _ if i == n => hi,
        _ => (lo + (hi - lo) * (i as f64) / (n as f64)).clamp(a, b),
    })
}

/// One piece at both scalars, its locus samples, the directions and sites
/// its extremal samples were taken for.
struct Case {
    name: String,
    at_f64: Cover<f64>,
    at_iv: Cover<Interval>,
    samples: Vec<Point3<Interval>>,
    dirs: Vec<Vec3<f64>>,
    sites: Vec<Site<f64>>,
}

fn lift_site(site: &Site<f64>) -> Site<Interval> {
    match site {
        Site::Point(q) => Site::Point(ipt(*q)),
        Site::Line(l) => Site::Line(Line {
            origin: ipt(l.origin),
            // The stated direction's lift: its polar unit enclosure.
            dir: l.dir.included::<geom_core::Interval>(),
        }),
    }
}

fn distance(s: Point3<Interval>, site: &Site<f64>) -> Interval {
    match site {
        Site::Point(q) => (s - ipt(*q)).norm(),
        Site::Line(l) => {
            let w = s - ipt(l.origin);
            let d = ivec(l.dir.get());
            (w - d * (w.dot(d) / d.dot(d))).norm()
        }
    }
}

/// **A part turn read square to its plane answers a point of itself**, where
/// every point of it stands as high: an arc, and the level rim of a ball's or a
/// ring's patch whose azimuths are a part turn, each either way along its axis. Red where the whole turn's answer,
/// the centre, is given for a part.
#[test]
fn a_part_turn_read_square_to_its_plane_answers_a_point_of_it() {
    // Square to the world's axes a direction along this one reads no height at
    // all; leaned, it reads what rounding leaves.
    let leaned = Vec3::new(0.3, -0.5, 0.8).normalize();
    for axis in [Vec3::unit_z(), leaned] {
        let frame = Frame::new(Point3::new(2.0, 1.0, -3.0), axis, Vec3::new(1.0, 0.0, 0.0));
        let part = |lo, hi| CoverSpan::from(ParamWindow::new(lo, hi));
        let from = Point3::new(0.5, 0.5, 0.5);
        for (lo, hi) in [(0.2, 1.5), (-1.0, -0.9), (3.0, 5.5)] {
            let arc = Cover::arc(&frame, (1.5, 0.7), part(lo, hi)).unwrap();
            let round = Cover::arc(&frame, (1.5, 1.5), part(lo, hi)).unwrap();
            for (what, cover) in [("an ellipse's arc", arc), ("a circle's", round)] {
                for e in [axis, -axis] {
                    let at = from + cover.support_point_from(from, e);
                    let off = cover.nearest_from(&Site::Point(at));
                    assert!(off < 1e-12, "{what} over ({lo}, {hi}): {off} off it");
                }
            }
            for (what, major) in [("a ball's patch", 0.0), ("a ring's", 1.5)] {
                let patch = Cover::patch(&frame, (major, 0.5), part(lo, hi), part(-0.6, 0.4));
                for e in [axis, -axis] {
                    let at = from + patch.as_ref().unwrap().support_point_from(from, e);
                    let (x, y) = frame.in_plane(at);
                    // Its azimuth is in the part: the nearest turn of it to the middle.
                    let middle = 0.5 * (lo + hi);
                    let azimuth = y.atan2(x);
                    let turns = ((middle - azimuth) / TAU).round();
                    let inside = (azimuth + turns * TAU - middle).abs() <= 0.5 * (hi - lo) + 1e-12;
                    assert!(inside, "{what} over ({lo}, {hi}): at the azimuth {azimuth}");
                }
            }
        }
    }
}

/// Whether the region is a meet's anywhere in its expression.
fn meets(node: &super::Node<f64>) -> bool {
    use super::Node;
    match node {
        Node::Piece(_) => false,
        Node::Meet(_) => true,
        Node::Hull(chain) => chain.iter().any(meets),
        Node::Convex(inner) | Node::Within(inner, _) => meets(inner),
    }
}

/// **The two scalars' obligations** (`[simple.conditioned]`): at
/// `Interval` every bound encloses every sample, with nothing to spare;
/// at `f64` every bound is the same real-arithmetic value to rounding,
/// so it lies in the interval bound's enclosure up to `tol`, and holds
/// the samples up to `tol`, both a test-side allowance for `f64`'s own
/// rounding and never a charge the cover carries.
#[allow(clippy::too_many_lines)]
fn check(case: &Case) {
    let what = |m: &str| format!("{}: {m}; {}", case.name, fuzz::replay());
    assert!(!case.samples.is_empty(), "{}", what("no samples"));
    let scale = case
        .samples
        .iter()
        .map(|s| (*s - Point3::origin()).norm().hi())
        .chain(case.sites.iter().map(|site| match site {
            Site::Point(q) => (*q - Point3::origin()).norm(),
            Site::Line(l) => (l.origin - Point3::origin()).norm(),
        }))
        .fold(1e-300, f64::max);
    let tol = 64.0 * f64::EPSILON * scale;
    let same = |f: f64, i: Interval, m: &str| {
        assert!(
            i.lo() - tol <= f && f <= i.hi() + tol,
            "{}",
            what(&format!(
                "f64 {m} {f} is not the interval's {i:?} to rounding"
            ))
        );
    };
    let mut frames = vec![BoxAxes::World];
    frames.extend(case.dirs.iter().map(|&e| BoxAxes::aimed(unit_at(e))));
    // The cover's middle, from either scalar: the region, to rounding.
    let middles = [case.at_f64.middle(), case.at_iv.middle()].map(Option::unwrap);
    for &e in &case.dirs {
        let (sf, si) = (case.at_f64.support(e), case.at_iv.support(ivec(e)));
        same(sf, si, "support");
        for middle in &middles {
            same(middle.support(e), si, "support at the middle");
        }
        // The point is where the height is read, and on what is covered but
        // for a meet's, which is a point of one operand.
        let from = Point3::new(0.3 * scale, -0.2 * scale, 0.1 * scale);
        let at = case.at_f64.support_point_from(from, e);
        let high = case.at_f64.support_from(from, e);
        assert!(
            (at.dot(e) - high).abs() <= tol,
            "{}",
            what(&format!("the point {at:?} stands off {high} along {e:?}"))
        );
        let off = if meets(&case.at_f64.0) {
            0.0
        } else {
            case.at_f64.nearest_from(&Site::Point(from + at))
        };
        assert!(
            off <= tol,
            "{}",
            what(&format!("the point along {e:?} is {off} off the cover"))
        );
        for s in &case.samples {
            let x = (*s - Point3::origin()).dot(ivec(e)).lo();
            assert!(
                x <= si.hi(),
                "{}",
                what(&format!("interval support {si:?} along {e:?} short of {x}"))
            );
            assert!(
                x <= sf + tol,
                "{}",
                what(&format!("f64 support {sf} along {e:?} short of {x}"))
            );
        }
    }
    for frame in &frames {
        let rows = frame.rows();
        let (lf, hf) = case.at_f64.box_in(frame);
        let (li, hi) = case.at_iv.box_in(&BoxAxes::Rows(rows.map(ivec)));
        let lows = [(lf.x, li.x), (lf.y, li.y), (lf.z, li.z)];
        let highs = [(hf.x, hi.x), (hf.y, hi.y), (hf.z, hi.z)];
        for k in 0..3 {
            same(lows[k].0, lows[k].1, "box low");
            same(highs[k].0, highs[k].1, "box high");
        }
        for s in &case.samples {
            let v = *s - Point3::origin();
            for (k, &r) in rows.iter().enumerate() {
                let c = v.dot(ivec(r));
                assert!(
                    lows[k].1.lo() <= c.hi() && lows[k].0 <= c.hi() + tol,
                    "{}",
                    what(&format!("box row {k} low {:?} above {c:?}", lows[k]))
                );
                assert!(
                    highs[k].1.hi() >= c.lo() && highs[k].0 >= c.lo() - tol,
                    "{}",
                    what(&format!("box row {k} high {:?} below {c:?}", highs[k]))
                );
            }
        }
    }
    let aabb = case.at_iv.aabb(0.0);
    let (cf, rf) = case.at_f64.ball();
    let (ci, ri) = case.at_iv.ball();
    same(rf, ri, "ball radius");
    for s in &case.samples {
        assert!(
            aabb.min_x <= s.x.hi()
                && s.x.lo() <= aabb.max_x
                && aabb.min_y <= s.y.hi()
                && s.y.lo() <= aabb.max_y
                && aabb.min_z <= s.z.hi()
                && s.z.lo() <= aabb.max_z,
            "{}",
            what(&format!("interval aabb {aabb:?} misses {s:?}"))
        );
        let di = (*s - ci).norm().lo();
        assert!(
            di <= ri.hi(),
            "{}",
            what(&format!("interval ball {ri:?} short of {di}"))
        );
        let df = (*s - ipt(cf)).norm().lo();
        assert!(
            df <= rf + tol,
            "{}",
            what(&format!("f64 ball {rf} short of {df}"))
        );
    }
    for site in &case.sites {
        let (nf, ff) = case.at_f64.distance_range(site);
        let (ni, fi) = case.at_iv.distance_range(&lift_site(site));
        assert!(
            nf >= 0.0 && ni.lo() >= 0.0,
            "{}",
            what("a negative nearest distance")
        );
        same(ff, fi, "farthest");
        same(nf, ni, "nearest");
        for s in &case.samples {
            let d = distance(*s, site);
            assert!(
                ni.lo() <= d.hi() && nf <= d.hi() + tol,
                "{}",
                what(&format!("nearest {nf}/{ni:?} above {d:?} from {site:?}"))
            );
            assert!(
                fi.hi() >= d.lo() && ff >= d.lo() - tol,
                "{}",
                what(&format!("farthest {ff}/{fi:?} below {d:?} from {site:?}"))
            );
        }
    }
}

/// Directions for the extremal samples, both senses of each.
fn directions(rng: &mut Rng, n: usize) -> Vec<Vec3<f64>> {
    let mut dirs = vec![Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z()];
    dirs.extend((0..n).map(|_| unit(rng)));
    dirs.iter().flat_map(|&e| [e, -e]).collect()
}

fn sites(rng: &mut Rng, center: Point3<f64>, scale: f64) -> Vec<Site<f64>> {
    let mut out = vec![Site::Point(center)];
    for _ in 0..2 {
        out.push(Site::Point(
            center + (point(rng, 2.0 * scale) - Point3::origin()),
        ));
        out.push(Site::Line(Line {
            origin: center + (point(rng, 2.0 * scale) - Point3::origin()),
            // A site line's distance reads its direction alone; the
            // length's draw is kept, so every later draw is the stream it
            // was.
            dir: geom_core::UnitVec3::along(unit(rng) * rng.range(0.5, 2.0)),
        }));
    }
    out
}

fn site_points(sites: &[Site<f64>]) -> Vec<Point3<f64>> {
    sites
        .iter()
        .filter_map(|s| match s {
            Site::Point(q) => Some(*q),
            Site::Line(_) => None,
        })
        .collect()
}

/// A torus or sphere surface's samples: dense over `us × vs`, plus the
/// crest of every direction and the nearest and farthest point from every
/// site point that falls in the windows.
fn chart_samples(
    surface: &Surface<f64>,
    (center, axis, u_ref, major): (Point3<f64>, Vec3<f64>, Vec3<f64>, f64),
    us: (f64, f64),
    vs: (f64, f64),
    dirs: &[Vec3<f64>],
    points: &[Point3<f64>],
) -> Vec<Point3<Interval>> {
    let at = surface.fixture_at(geom_core::lift::Stated(&iv));
    let v_ref = axis.cross(u_ref);
    let mut params: Vec<(f64, f64)> = Vec::new();
    for u in dense(us.0, us.1, 12) {
        for v in dense(vs.0, vs.1, 12) {
            params.push((u, v));
        }
    }
    for &e in dirs {
        let (p, q, a) = (u_ref.dot(e), v_ref.dot(e), axis.dot(e));
        for u in in_window(&crests(p, q), us.0, us.1) {
            let radial = u_ref * u.cos() + v_ref * u.sin();
            for v in in_window(&crests(radial.dot(e), a), vs.0, vs.1) {
                params.push((u, v));
            }
        }
    }
    for &q in points {
        let w = q - center;
        for u in in_window(&crests(u_ref.dot(w), v_ref.dot(w)), us.0, us.1) {
            let radial = u_ref * u.cos() + v_ref * u.sin();
            let d = q - (center + radial * major);
            for v in in_window(&crests(radial.dot(d), axis.dot(d)), vs.0, vs.1) {
                params.push((u, v));
            }
        }
    }
    params
        .into_iter()
        .map(|(u, v)| at.eval(iv(u), iv(v)))
        .collect()
}

fn curve_samples(curve: &Curve3<f64>, ts: impl IntoIterator<Item = f64>) -> Vec<Point3<Interval>> {
    let at = curve.fixture_at(geom_core::lift::Stated(iv));
    ts.into_iter().map(|t| at.eval(iv(t))).collect()
}

/// **A sphere's and a torus's whole cover hold the carrier.** Tilted
/// frames, odd cases skewed (axis and `u_ref` neither unit nor
/// orthogonal), a ring torus's tube out to near its ring: every method
/// holds for any frame.
#[test]
fn the_whole_carrier_covers_hold_the_sphere_and_the_torus() {
    let mut rng = fuzz::start("cover::the_whole_carrier_covers_hold_the_sphere_and_the_torus");
    for case in 0..fuzz::scaled(6) {
        let scale = rng.log_uniform(1e-3, 1e3);
        let center = point(&mut rng, 10.0 * scale);
        let axis = unit(&mut rng);
        let u_ref = across(axis, &mut rng);
        let (axis, u_ref) = if case % 2 == 1 {
            let tilt = axis * rng.range(-0.5, 0.5);
            (
                axis * rng.range(0.5, 2.0),
                (u_ref + tilt) * rng.range(0.5, 2.0),
            )
        } else {
            (axis, u_ref)
        };
        let sign = if rng.unit() < 0.25 { -1.0 } else { 1.0 };
        let minor_sign = if rng.unit() < 0.25 { -1.0 } else { 1.0 };
        let dirs = directions(&mut rng, 3);
        let sites = sites(&mut rng, center, 2.0 * scale);
        let points = site_points(&sites);
        let r = scale * rng.range(0.3, 1.0);
        let sphere = Surface::Sphere {
            frame: crate::Frame::new(center, axis, u_ref),
            radius: crate::Radius::fixture(r, geom_core::Tol::witness()),
        };
        check(&Case {
            name: format!("sphere #{case}"),
            at_f64: sphere.cover().unwrap(),
            at_iv: sphere
                .fixture_at(geom_core::lift::Stated(&iv))
                .cover()
                .unwrap(),
            samples: chart_samples(
                &sphere,
                (center, axis, u_ref, 0.0),
                (0.0, TAU),
                (-FRAC_PI_2, FRAC_PI_2),
                &dirs,
                &points,
            ),
            dirs: dirs.clone(),
            sites: sites.clone(),
        });
        // A torus holds a ring (`RingTorus`): both radii positive, the
        // tube inside the ring. The signs once drawn for its radii are
        // kept, unread, so the stream is unmoved.
        let _ = (sign, minor_sign);
        let (big, small) = (scale, scale * rng.range(0.05, 0.95));
        let torus = Surface::Torus {
            frame: crate::Frame::new(center, axis, u_ref),
            ring: crate::RingTorus::fixture(big, small, geom_core::Tol::witness()),
        };
        check(&Case {
            name: format!("torus #{case}"),
            at_f64: torus.cover().unwrap(),
            at_iv: torus
                .fixture_at(geom_core::lift::Stated(&iv))
                .cover()
                .unwrap(),
            samples: chart_samples(
                &torus,
                (center, axis, u_ref, big),
                (0.0, TAU),
                (0.0, TAU),
                &dirs,
                &points,
            ),
            dirs,
            sites,
        });
    }
}

/// **The tube's support is exact**: along a unit `e`, `c·e + R·|e⊥| + r`
/// to within its charge, not the box's `(R + r)·|e⊥| + r·|eₐ|`.
#[test]
fn the_tubes_support_is_r_times_the_cross_part_plus_r() {
    let mut rng = fuzz::start("cover::the_tubes_support_is_r_times_the_cross_part_plus_r");
    for _ in 0..fuzz::scaled(200) {
        let center = point(&mut rng, 5.0);
        let axis = unit(&mut rng);
        let (big, small) = (rng.range(1.0, 3.0), rng.range(0.1, 0.9));
        let tube = Cover::tube(
            &Frame::new(center, axis, across(axis, &mut rng)),
            big,
            small,
        )
        .unwrap();
        let e = unit(&mut rng);
        let exact = (center - Point3::origin()).dot(e) + big * axis.cross(e).norm() + small;
        let got = tube.support(e);
        assert!(
            (got - exact).abs() < 1e-12,
            "support {got} against R·|e⊥| + r = {exact}; {}",
            fuzz::replay()
        );
    }
}

/// **An interval torus's cover encloses every torus its brackets admit.**
#[test]
fn a_bracketed_tube_encloses_every_torus_it_admits() {
    let mut rng = fuzz::start("cover::a_bracketed_tube_encloses_every_torus_it_admits");
    for case in 0..fuzz::scaled(4) {
        let center = point(&mut rng, 4.0);
        let axis = unit(&mut rng);
        let u_ref = across(axis, &mut rng);
        let (big, small) = (rng.range(1.0, 3.0), rng.range(0.1, 0.9));
        let w = rng.log_uniform(1e-9, 1e-2);
        let wide = |x: f64| Interval::from_bounds(x - w, x + w);
        let cover = Cover::tube(
            &Frame::new(center.map(wide), ivec(axis), ivec(u_ref)),
            wide(big),
            wide(small),
        )
        .unwrap();
        let dirs = directions(&mut rng, 3);
        for _ in 0..4 {
            let mut jitter = |x: f64| x + rng.range(-w, w);
            let c = Point3::new(jitter(center.x), jitter(center.y), jitter(center.z));
            let torus = Surface::Torus {
                frame: crate::Frame::new(c, axis, u_ref),
                ring: crate::RingTorus::fixture(
                    jitter(big),
                    jitter(small),
                    geom_core::Tol::witness(),
                ),
            };
            let samples = chart_samples(
                &torus,
                (c, axis, u_ref, big),
                (0.0, TAU),
                (0.0, TAU),
                &dirs,
                &[],
            );
            for &e in &dirs {
                let s = cover.support(ivec(e)).hi();
                for p in &samples {
                    let x = (*p - Point3::origin()).dot(ivec(e)).hi();
                    assert!(
                        x <= s,
                        "case {case}: bracketed support {s} short of {x}; {}",
                        fuzz::replay()
                    );
                }
            }
        }
    }
}

/// **A curve's cover over a span holds the curve there**: lines, circle
/// and ellipse arcs in either orientation and past a turn, spiric arcs
/// over the same windows, and a rational spline whole and over a
/// sub-window across a knot, in either orientation.
#[test]
fn a_curves_cover_over_a_span_holds_it() {
    let mut rng = fuzz::start("cover::a_curves_cover_over_a_span_holds_it");
    for case in 0..fuzz::scaled(4) {
        let scale = rng.log_uniform(1e-2, 1e2);
        let center = point(&mut rng, 10.0 * scale);
        let axis = unit(&mut rng);
        let u_ref = across(axis, &mut rng);
        let v_ref = axis.cross(u_ref);
        let dirs = directions(&mut rng, 3);
        let sites = sites(&mut rng, center, scale);
        let t0 = rng.range(-7.0, 7.0);
        let t1 = t0 + rng.range(-8.0, 8.0);
        let window = ParamWindow::new(t0, t1);
        let iwin = ParamWindow::new(iv(t0), iv(t1));
        let run = |name: &str, curve: Curve3<f64>, extra: Vec<f64>| {
            let mut ts: Vec<f64> = dense(t0, t1, 48).collect();
            ts.extend(extra);
            check(&Case {
                name: format!("{name} #{case}"),
                at_f64: curve.cover_over(window).unwrap(),
                at_iv: curve
                    .fixture_at(geom_core::lift::Stated(iv))
                    .cover_over(iwin)
                    .unwrap(),
                samples: curve_samples(&curve, ts),
                dirs: dirs.clone(),
                sites: sites.clone(),
            });
        };
        let line = Curve3::Line(Line {
            origin: center,
            dir: geom_core::UnitVec3::along(unit(&mut rng) * scale),
        });
        run("line", line, vec![]);
        let conic_extremes = |a: f64, b: f64| {
            let mut ts = Vec::new();
            for &e in &dirs {
                ts.extend(in_window(
                    &crests(a * u_ref.dot(e), b * v_ref.dot(e)),
                    t0,
                    t1,
                ));
            }
            for q in site_points(&sites) {
                let w = q - center;
                ts.extend(in_window(
                    &crests(a * u_ref.dot(w), b * v_ref.dot(w)),
                    t0,
                    t1,
                ));
            }
            ts
        };
        let radius = scale * rng.range(0.2, 1.0);
        // One in five seamed a half turn on, at `−u_ref`: the points a
        // signed radius `−radius` would place, at the same parameters.
        let turned = rng.unit() < 0.2;
        let (r, seam) = if turned {
            (-radius, -u_ref)
        } else {
            (radius, u_ref)
        };
        let circle = Curve3::Circle(crate::Circle::new(
            crate::Frame::new(center, axis, seam),
            geom_core::Size::fixture(radius),
        ));
        run("circle", circle, conic_extremes(r, r));
        let (a, b) = (scale, scale * rng.range(0.1, 1.0));
        let ellipse = Curve3::Ellipse(crate::Ellipse::new(
            crate::Frame::new(center, axis, u_ref),
            geom_core::Size::fixture(a),
            geom_core::Size::fixture(b),
        ));
        run("ellipse", ellipse, conic_extremes(a, b));
        let (big, small) = (scale, scale * rng.range(0.1, 0.5));
        let side = if rng.unit() < 0.5 { -1.0 } else { 1.0 };
        let offset = (big - small) * rng.range(0.05, 0.95) * side;
        let spiric = Curve3::spiric(
            center,
            axis,
            u_ref,
            crate::RingTorus::fixture(big, small, geom_core::Tol::witness()),
            offset,
            band(),
        )
        .unwrap();
        // The spiric's rectangle over the window turns at the crests of
        // `cos v` and `sin v` in it.
        let turns = [crests(1.0, 0.0), crests(0.0, 1.0)]
            .iter()
            .flat_map(|c| in_window(c, t0, t1))
            .collect();
        run("spiric", spiric, turns);
        let control: Vec<Point3<f64>> = (0..6)
            .map(|_| center + (point(&mut rng, scale) - Point3::origin()))
            .collect();
        let knots =
            KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 2.0, 3.0, 3.0, 3.0, 3.0], 3).unwrap();
        let weights = vec![1.0, 2.0, 0.5, 1.0, 3.0, 1.0];
        let spline = Curve3::Nurbs(Arc::new(NurbsCurve3::new(knots, control, weights).unwrap()));
        check(&Case {
            name: format!("spline #{case}"),
            at_f64: spline.cover_over(ParamWindow::new(0.0, 3.0)).unwrap(),
            at_iv: spline
                .fixture_at(geom_core::lift::Stated(iv))
                .cover_over(ParamWindow::new(iv(0.0), iv(3.0)))
                .unwrap(),
            samples: curve_samples(&spline, dense(0.0, 3.0, 120)),
            dirs: dirs.clone(),
            sites: sites.clone(),
        });
        // Over a sub-window the pieces' nets hold it there, across a knot.
        let (a, b) = (rng.range(0.2, 1.4), rng.range(1.6, 2.8));
        check(&Case {
            name: format!("spline over [{a}, {b}] #{case}"),
            at_f64: spline.cover_over(ParamWindow::new(b, a)).unwrap(),
            at_iv: spline
                .fixture_at(geom_core::lift::Stated(iv))
                .cover_over(ParamWindow::new(iv(b), iv(a)))
                .unwrap(),
            samples: curve_samples(&spline, dense(a, b, 120)),
            dirs: dirs.clone(),
            sites: sites.clone(),
        });
    }
}

/// The trim pieces' rows, one family per test: the axial slab and the
/// cone frustum; a ring torus's chart rectangle and latitude zone and a
/// sphere's; a vertex set and a control net.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Trim {
    Axial,
    Chart,
    Hull,
}

/// **The axial slab and the cone frustum hold their solids.**
#[test]
fn the_axial_pieces_hold_their_solids() {
    trim_rows(Trim::Axial, "cover::the_axial_pieces_hold_their_solids");
}

/// **A ring torus's and a sphere's chart rectangle and latitude zone hold
/// the chart's image.**
#[test]
fn the_chart_patches_hold_their_image() {
    trim_rows(Trim::Chart, "cover::the_chart_patches_hold_their_image");
}

/// **A vertex set holds its points and a control net its hull.**
#[test]
fn a_point_set_and_a_net_hold_their_points() {
    trim_rows(Trim::Hull, "cover::a_point_set_and_a_net_hold_their_points");
}

#[allow(clippy::too_many_lines)]
fn trim_rows(part: Trim, label: &str) {
    let mut rng = fuzz::start(label);
    for case in 0..fuzz::scaled(4) {
        let scale = rng.log_uniform(1e-2, 1e2);
        let center = point(&mut rng, 10.0 * scale);
        let axis = unit(&mut rng);
        let u_ref = across(axis, &mut rng);
        let dirs = directions(&mut rng, 3);
        let sites = sites(&mut rng, center, scale);
        let points = site_points(&sites);
        let h0 = scale * rng.range(-2.0, 2.0);
        let h1 = h0 + scale * rng.range(-2.0, 2.0);
        let (lo, hi) = (h0.min(h1), h0.max(h1));
        // The solid about the interval cover's own unit axis, along
        // interval unit directions across it: exact members of the region.
        let iaxis = unit_at(ivec(axis));
        let (ib1, ib2) = iaxis.orthonormal_basis();
        let ia = iaxis.get();
        let across_of = |v: Vec3<f64>| {
            let v = ivec(v);
            let off = v - ia * v.dot(ia);
            off / off.norm()
        };
        let solid = |radius_at: &dyn Fn(f64) -> f64, base: Point3<f64>| {
            let mut out = Vec::new();
            let mut at = |t: f64, rho: f64, dir: Vec3<Interval>| {
                out.push(ipt(base) + ia * iv(t) + dir * iv(rho));
            };
            for t in dense(lo, hi, 6).chain([0.0_f64.max(lo).min(hi)]) {
                for phi in dense(0.0, TAU, 12) {
                    let dir = ib1 * iv(phi.cos()) + ib2 * iv(phi.sin());
                    let dir = dir / dir.norm();
                    for f in [0.0, 0.5, 1.0] {
                        at(t, radius_at(t) * f, dir);
                    }
                }
                for &e in &dirs {
                    if (e - axis * axis.dot(e)).norm() > 1e-9 {
                        at(t, radius_at(t), across_of(e));
                    }
                }
                for &q in &points {
                    let w = q - base;
                    if (w - axis * axis.dot(w)).norm() > 1e-9 {
                        at(t, radius_at(t), across_of(w));
                        at(t, radius_at(t), -across_of(w));
                    }
                }
            }
            out
        };
        let radius = scale * rng.range(0.1, 1.0);
        let window = ParamWindow::new(h0, h1);
        let iwin = ParamWindow::new(iv(h0), iv(h1));
        if part == Trim::Axial {
            check(&Case {
                name: format!("slab #{case}"),
                at_f64: Cover::slab(center, unit_at(axis), radius, window).unwrap(),
                at_iv: Cover::slab(ipt(center), unit_at(ivec(axis)), iv(radius), iwin).unwrap(),
                samples: solid(&|_| radius, center),
                dirs: dirs.clone(),
                sites: sites.clone(),
            });
            let tan = rng.range(0.05, 3.0);
            check(&Case {
                name: format!("frustum #{case}"),
                at_f64: Cover::frustum(center, unit_at(axis), ConeSlope::fixture(tan), window)
                    .unwrap(),
                at_iv: Cover::frustum(
                    ipt(center),
                    unit_at(ivec(axis)),
                    ConeSlope::fixture(iv(tan)),
                    iwin,
                )
                .unwrap(),
                samples: solid(&|t: f64| t.abs() * tan, center),
                dirs: dirs.clone(),
                sites: sites.clone(),
            });
        }
        let u0 = rng.range(-7.0, 7.0);
        let u1 = u0 + rng.range(0.1, 6.0);
        let v0 = rng.range(-7.0, 7.0);
        let v1 = v0 + rng.range(0.1, 6.0);
        let (big, small) = (scale, scale * rng.range(0.05, 0.95));
        // A torus holds a ring (`RingTorus`), so its tube is positive;
        // the draw that once signed it is kept so the stream is unmoved.
        let _ = rng.unit();
        let signed = small;
        let torus = Surface::Torus {
            frame: crate::Frame::new(center, axis, u_ref),
            ring: crate::RingTorus::fixture(big, small, geom_core::Tol::witness()),
        };
        for (zone, us) in [(false, (u0, u1)), (true, (0.0, TAU))] {
            if part != Trim::Chart {
                break;
            }
            let u = if zone {
                CoverSpan::Whole
            } else {
                ParamWindow::new(u0, u1).into()
            };
            let iu = if zone {
                CoverSpan::Whole
            } else {
                ParamWindow::new(iv(u0), iv(u1)).into()
            };
            check(&Case {
                name: format!("torus patch (zone {zone}) #{case}"),
                at_f64: Cover::patch(
                    &Frame::new(center, axis, u_ref),
                    (big, signed),
                    u,
                    ParamWindow::new(v0, v1),
                )
                .unwrap(),
                at_iv: Cover::patch(
                    &Frame::new(ipt(center), ivec(axis), ivec(u_ref)),
                    (iv(big), iv(signed)),
                    iu,
                    ParamWindow::new(iv(v0), iv(v1)),
                )
                .unwrap(),
                samples: chart_samples(
                    &torus,
                    (center, axis, u_ref, big),
                    us,
                    (v0, v1),
                    &dirs,
                    &points,
                ),
                dirs: dirs.clone(),
                sites: sites.clone(),
            });
            let lat0 = rng.range(-FRAC_PI_2, FRAC_PI_2);
            let lat1 = rng.range(-FRAC_PI_2, FRAC_PI_2);
            let sphere = Surface::Sphere {
                frame: crate::Frame::new(center, axis, u_ref),
                radius: crate::Radius::fixture(small, geom_core::Tol::witness()),
            };
            check(&Case {
                name: format!("sphere patch (zone {zone}) #{case}"),
                at_f64: Cover::patch(
                    &Frame::new(center, axis, u_ref),
                    (0.0, small),
                    u,
                    ParamWindow::new(lat0, lat1),
                )
                .unwrap(),
                at_iv: Cover::patch(
                    &Frame::new(ipt(center), ivec(axis), ivec(u_ref)),
                    (iv(0.0), iv(small)),
                    iu,
                    ParamWindow::new(iv(lat0), iv(lat1)),
                )
                .unwrap(),
                samples: chart_samples(
                    &sphere,
                    (center, axis, u_ref, 0.0),
                    us,
                    (lat0, lat1),
                    &dirs,
                    &points,
                ),
                dirs: dirs.clone(),
                sites: sites.clone(),
            });
        }
        if part != Trim::Hull {
            continue;
        }
        let net: Vec<Point3<f64>> = (0..7)
            .map(|_| center + (point(&mut rng, scale) - Point3::origin()))
            .collect();
        check(&Case {
            name: format!("points #{case}"),
            at_f64: Cover::points(net.clone()).unwrap(),
            at_iv: Cover::points(net.iter().map(|&p| ipt(p)).collect()).unwrap(),
            samples: net.iter().map(|&p| ipt(p)).collect(),
            dirs: dirs.clone(),
            sites: sites.clone(),
        });
        let mut hull: Vec<Point3<Interval>> = net.iter().map(|&p| ipt(p)).collect();
        for _ in 0..60 {
            let w: Vec<f64> = net.iter().map(|_| rng.unit().powi(4)).collect();
            let total: f64 = w.iter().sum();
            let p = net
                .iter()
                .zip(&w)
                .fold(Vec3::new(iv(0.0), iv(0.0), iv(0.0)), |acc, (&p, &wi)| {
                    acc + (ipt(p) - Point3::origin()) * (iv(wi) / iv(total))
                });
            hull.push(Point3::origin() + p);
        }
        check(&Case {
            name: format!("net #{case}"),
            at_f64: Cover::net(net.clone()).unwrap(),
            at_iv: Cover::net(net.iter().map(|&p| ipt(p)).collect()).unwrap(),
            samples: hull,
            dirs: dirs.clone(),
            sites: sites.clone(),
        });
    }
}

/// **A meet holds what lies in both, a hull what lies in either.** The
/// meet's samples are the torus's that lie certainly inside a ball about
/// one of its points; the hull's are a torus's and a sphere's.
#[test]
fn a_meet_holds_what_lies_in_both_and_a_hull_what_lies_in_either() {
    let mut rng =
        fuzz::start("cover::a_meet_holds_what_lies_in_both_and_a_hull_what_lies_in_either");
    for case in 0..fuzz::scaled(4) {
        let center = point(&mut rng, 5.0);
        let axis = unit(&mut rng);
        let u_ref = across(axis, &mut rng);
        let (big, small) = (rng.range(1.0, 3.0), rng.range(0.1, 0.9));
        let torus = Surface::Torus {
            frame: crate::Frame::new(center, axis, u_ref),
            ring: crate::RingTorus::fixture(big, small, geom_core::Tol::witness()),
        };
        let dirs = directions(&mut rng, 3);
        let sites = sites(&mut rng, center, 3.0);
        let all = chart_samples(
            &torus,
            (center, axis, u_ref, big),
            (0.0, TAU),
            (0.0, TAU),
            &dirs,
            &site_points(&sites),
        );
        let (u, v) = (rng.range(0.0, TAU), rng.range(0.0, TAU));
        let b = torus.eval(u, v);
        let rho = rng.range(0.2, 2.0);
        // The ball's own centre's torus point is always in both.
        let centre = torus
            .fixture_at(geom_core::lift::Stated(&iv))
            .eval(iv(u), iv(v));
        let inside: Vec<_> = all
            .iter()
            .chain([&centre])
            .copied()
            .filter(|s| (*s - ipt(b)).norm().hi() <= rho)
            .collect();
        check(&Case {
            name: format!("tube ∧ ball #{case}"),
            at_f64: torus.cover().unwrap().meet(ball(b, rho)),
            at_iv: torus
                .fixture_at(geom_core::lift::Stated(&iv))
                .cover()
                .unwrap()
                .meet(ball(ipt(b), iv(rho))),
            samples: inside,
            dirs: dirs.clone(),
            sites: sites.clone(),
        });
        let c2 = point(&mut rng, 5.0);
        let sphere = Surface::Sphere {
            frame: crate::Frame::new(c2, axis, u_ref),
            radius: crate::Radius::fixture(rng.range(0.1, 2.0), geom_core::Tol::witness()),
        };
        let mut both = all.clone();
        both.extend(chart_samples(
            &sphere,
            (c2, axis, u_ref, 0.0),
            (0.0, TAU),
            (-FRAC_PI_2, FRAC_PI_2),
            &dirs,
            &site_points(&sites),
        ));
        check(&Case {
            name: format!("tube ∨ ball #{case}"),
            at_f64: torus.cover().unwrap().hull(sphere.cover().unwrap()),
            at_iv: torus
                .fixture_at(geom_core::lift::Stated(&iv))
                .cover()
                .unwrap()
                .hull(
                    sphere
                        .fixture_at(geom_core::lift::Stated(&iv))
                        .cover()
                        .unwrap(),
                ),
            samples: both,
            dirs,
            sites,
        });
    }
}

/// **A refusal is the meet's identity and the hull's absorber**, two
/// refusals keep both reasons, and each unbounded or poisoned carrier
/// refuses naming its kind and what was not known.
#[test]
fn the_lattice_keeps_what_was_proved_and_what_was_not_known() {
    let plane = Surface::Plane {
        frame: crate::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
    };
    let proved: Covered<f64> = Ok(ball(Point3::new(1.0, 2.0, 3.0), 0.5));
    let refused = plane.cover();
    let unbounded = Uncovered::new(Entity::Surface(SurfaceKind::Plane), Unknown::Unbounded);
    assert_eq!(
        refused.as_ref().err(),
        Some(&unbounded),
        "a plane is unbounded"
    );
    let met = proved
        .clone()
        .meet(refused.clone())
        .expect("Ok ∧ Err is Ok");
    assert_eq!(
        met.support(Vec3::unit_x()),
        ball(Point3::new(1.0, 2.0, 3.0), 0.5).support(Vec3::unit_x()),
        "the meet keeps the proved cover"
    );
    assert!(
        refused.clone().meet(proved.clone()).is_ok(),
        "Err ∧ Ok is Ok"
    );
    assert_eq!(
        proved.clone().hull(refused.clone()).err(),
        Some(unbounded.clone()),
        "Ok ∨ Err is the Err"
    );
    assert_eq!(
        refused.clone().hull(proved).err(),
        Some(unbounded.clone()),
        "Err ∨ Ok is the Err"
    );
    let spline =
        crate::test_support::poisoned_nurbs_segment::<f64>().cover_over(ParamWindow::new(0.0, 1.0));
    let poisoned = Uncovered::new(Entity::Curve(crate::CurveKind::Nurbs), Unknown::PoisonedNet);
    assert_eq!(
        spline.as_ref().err(),
        Some(&poisoned),
        "a poisoned spline's net bounds nothing"
    );
    let both = refused.meet(spline).expect_err("Err ∧ Err is Err");
    assert_eq!(
        both.unknowns(),
        &[
            (Entity::Surface(SurfaceKind::Plane), Unknown::Unbounded),
            (Entity::Curve(crate::CurveKind::Nurbs), Unknown::PoisonedNet)
        ],
        "two refusals keep both reasons"
    );
    for (surface, kind) in [
        (
            Surface::Cylinder {
                frame: crate::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                radius: crate::Radius::fixture(1.0, geom_core::Tol::witness()),
            },
            SurfaceKind::Cylinder,
        ),
        (
            Surface::Cone(crate::Cone::at_apex(
                crate::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                crate::ConeSlope::fixture_half_angle(0.3),
            )),
            SurfaceKind::Cone,
        ),
    ] {
        assert_eq!(
            surface.cover().err(),
            Some(Uncovered::new(Entity::Surface(kind), Unknown::Unbounded)),
            "{kind:?} is unbounded"
        );
    }
    let kv = || {
        geom_core::spline::Knots::from(KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap())
            .fixture_at(f64::from_f64)
    };
    let infinite = crate::NurbsSurface::new(
        kv(),
        kv(),
        (0..4)
            .map(|i| Point3::new(f64::INFINITY, f64::from(i), 0.0))
            .collect(),
        vec![1.0; 4],
    )
    .unwrap();
    assert_eq!(
        Surface::Nurbs(Arc::new(infinite)).cover().err(),
        Some(Uncovered::new(
            Entity::Surface(SurfaceKind::Nurbs),
            Unknown::PoisonedNet
        )),
        "a surface net that is not finite bounds nothing"
    );
}

/// **Every scalar reads the same arithmetic**: a dual's value channel and
/// a symbolic lane's bracket give the `f64` bounds bit for bit, so the
/// `f64` rows above carry to them.
#[test]
fn a_dual_and_a_symbolic_cover_read_the_f64_bounds() {
    let torus = Surface::Torus {
        frame: crate::Frame::new(
            Point3::new(0.3, -1.2, 2.5),
            Vec3::new(0.48, 0.6, 0.64),
            Vec3::new(0.8, -0.6, 0.0),
        ),
        ring: crate::RingTorus::fixture(2.0, 0.4, geom_core::Tol::witness()),
    };
    let spiric = Curve3::spiric(
        Point3::new(1.0, 0.0, 0.0),
        Vec3::unit_z(),
        Vec3::unit_x(),
        crate::RingTorus::fixture(2.0, 0.5, geom_core::Tol::witness()),
        0.7,
        band(),
    )
    .unwrap();
    let window = ParamWindow::new(0.3, 2.9);
    let f = [
        torus.cover().unwrap(),
        spiric.cover_over(window).unwrap(),
        Curve3::Circle(crate::Circle::new(
            crate::Frame::new(Point3::new(0.0, 1.0, 0.0), Vec3::unit_y(), Vec3::unit_z()),
            geom_core::Size::fixture(1.5),
        ))
        .cover_over(window)
        .unwrap(),
    ];
    let lift = |c: &Curve3<f64>| c.fixture_at(geom_core::lift::Embed);
    let d = [
        torus
            .fixture_at(geom_core::lift::Stated(geom_core::Dual::constant))
            .cover()
            .unwrap(),
        lift(&spiric)
            .cover_over(ParamWindow::new(Dual::constant(0.3), Dual::constant(2.9)))
            .unwrap(),
        lift(&Curve3::Circle(crate::Circle::new(
            crate::Frame::new(Point3::new(0.0, 1.0, 0.0), Vec3::unit_y(), Vec3::unit_z()),
            geom_core::Size::fixture(1.5),
        )))
        .cover_over(ParamWindow::new(Dual::constant(0.3), Dual::constant(2.9)))
        .unwrap(),
    ];
    let sym = |x: f64| <Sym<f64> as Real>::from_f64(x);
    let s = [
        torus
            .fixture_at(geom_core::lift::Stated(&sym))
            .cover()
            .unwrap(),
        spiric
            .fixture_at(geom_core::lift::Stated(sym))
            .cover_over(ParamWindow::new(sym(0.3), sym(2.9)))
            .unwrap(),
        Curve3::Circle(crate::Circle::new(
            crate::Frame::new(Point3::new(0.0, 1.0, 0.0), Vec3::unit_y(), Vec3::unit_z()),
            geom_core::Size::fixture(1.5),
        ))
        .fixture_at(geom_core::lift::Stated(sym))
        .cover_over(ParamWindow::new(sym(0.3), sym(2.9)))
        .unwrap(),
    ];
    let e = Vec3::new(0.36, -0.48, 0.8);
    let q = Point3::new(2.0, 2.0, -1.0);
    for k in 0..3 {
        let want = (
            f[k].support(e),
            f[k].distance_range(&Site::Point(q)),
            f[k].ball().1,
        );
        let dual = (
            d[k].support(e.map(Dual::constant)).hi(),
            d[k].distance_range(&Site::Point(q.map(Dual::constant))),
            d[k].ball().1.hi(),
        );
        let symbolic = (
            s[k].support(e.map(sym)).hi(),
            s[k].distance_range(&Site::Point(q.map(sym))),
            s[k].ball().1.hi(),
        );
        assert_eq!(
            want.0.to_bits(),
            dual.0.to_bits(),
            "cover {k}: the dual's support"
        );
        assert_eq!(
            want.0.to_bits(),
            symbolic.0.to_bits(),
            "cover {k}: the symbolic support"
        );
        assert_eq!(
            (want.1.0.to_bits(), want.1.1.to_bits()),
            (dual.1.0.hi().to_bits(), dual.1.1.hi().to_bits()),
            "cover {k}: the dual's range"
        );
        assert_eq!(
            (want.1.0.to_bits(), want.1.1.to_bits()),
            (symbolic.1.0.hi().to_bits(), symbolic.1.1.hi().to_bits()),
            "cover {k}: the symbolic range"
        );
        assert_eq!(
            want.2.to_bits(),
            dual.2.to_bits(),
            "cover {k}: the dual's ball"
        );
        assert_eq!(
            want.2.to_bits(),
            symbolic.2.to_bits(),
            "cover {k}: the symbolic ball"
        );
    }
}

/// **Each radius's sign is read, once**: a tube, a ball, a slab and a
/// frustum of negative radius occupy what the magnitude names, and a
/// torus patch of negative tube radius reaches where its locus does.
/// `patch(c = 0, R = 3, r = −1, every azimuth, v ∈ [0, π/2])` is
/// `(3 − cos v)·ρ − sin v·axis`: along the axis it reaches `z = 0` (at
/// `v = 0`) and down to `z = −1`.
#[test]
fn a_negative_radius_occupies_what_its_magnitude_or_its_locus_names() {
    let o = Point3::origin();
    let (z, x) = (Vec3::unit_z(), Vec3::unit_x());
    let near = |got: f64, want: f64, what: &str| {
        assert!((got - want).abs() < 1e-12, "{what}: {got} against {want}");
    };
    let tube = Cover::tube(&Frame::new(o, z, x), 2.0, -0.5).unwrap();
    near(tube.support(z), 0.5, "the tube along its axis");
    near(tube.support(x), 2.5, "the tube across its axis");
    near(tube.ball().1, 2.5, "the tube's ball");
    near(ball(o, -1.0).support(x), 1.0, "a ball");
    let window = ParamWindow::new(-1.0, 2.0);
    near(
        Cover::slab(o, unit_at(z), -0.5, window).unwrap().support(x),
        0.5,
        "a slab across its axis",
    );
    near(
        Cover::frustum(o, unit_at(z), ConeSlope::fixture(0.5), window)
            .unwrap()
            .support(x),
        1.0,
        "a frustum across its axis at its wide end",
    );
    let patch = Cover::patch(
        &Frame::new(o, z, x),
        (3.0, -1.0),
        CoverSpan::Whole,
        ParamWindow::new(0.0, FRAC_PI_2),
    )
    .unwrap();
    near(patch.support(z), 0.0, "the patch along the axis");
    near(patch.support(-z), 1.0, "the patch against the axis");
    near(
        patch.support(x),
        2.0 + 1.0,
        "the patch across the axis, at v = π/2",
    );
}

/// **A hull's ball reaches both parts' far sides, in either order**: the
/// ball about the two centres' midpoint must reach a small ball's far
/// side past a large one's in one order and the large one's in the
/// other, so each of the two reaches it takes the greater of is read.
#[test]
fn a_hulls_ball_reaches_each_parts_far_side_in_either_order() {
    let large = || ball(Point3::origin(), 5.0);
    let small = || ball(Point3::new(10.0, 0.0, 0.0), 0.1);
    for (what, hull) in [
        ("large then small", large().hull(small())),
        ("small then large", small().hull(large())),
    ] {
        let (c, r) = hull.ball();
        for far in [Point3::new(-5.0, 0.0, 0.0), Point3::new(10.1, 0.0, 0.0)] {
            assert!(
                (far - c).norm() <= r,
                "{what}: the ball ({c:?}, {r}) misses {far:?}"
            );
        }
    }
}

/// **No data that is not a finite number builds a cover**: the
/// constructors refuse it, and the readings refuse `NonFinite` naming the
/// kind, so no region a cover names is the whole space.
#[test]
fn a_non_finite_datum_builds_no_cover() {
    let o = Point3::origin();
    let (z, x) = (Vec3::unit_z(), Vec3::unit_x());
    let (nan, inf) = (f64::NAN, f64::INFINITY);
    let window = ParamWindow::new(0.0, 1.0);
    assert!(
        Cover::tube(&Frame::new(o, z, x), 0.0, inf).is_none(),
        "an infinite ball"
    );
    assert!(
        Cover::points(vec![o, Point3::new(0.0, 0.0, inf)]).is_none(),
        "an infinite vertex"
    );
    assert!(
        Cover::arc(&Frame::new(o, z, x), (1.0, nan), window).is_none(),
        "a NaN semi-axis"
    );
    assert!(
        Cover::slab(o, unit_at(z), inf, window).is_none(),
        "an infinite slab radius"
    );
    assert!(
        Cover::frustum(
            Point3::new(nan, 0.0, 0.0),
            unit_at(z),
            ConeSlope::fixture(0.5),
            window
        )
        .is_none(),
        "a cone's NaN apex"
    );
    for (curve, kind) in [
        (
            Curve3::Circle(crate::Circle::new(
                crate::Frame::new(Point3::new(nan, 0.0, 0.0), z, x),
                geom_core::Size::fixture(1.0),
            )),
            crate::CurveKind::Circle,
        ),
        (
            Curve3::Ellipse(crate::Ellipse::new(
                crate::Frame::new(Point3::new(inf, 0.0, 0.0), z, x),
                geom_core::Size::fixture(2.0),
                geom_core::Size::fixture(1.0),
            )),
            crate::CurveKind::Ellipse,
        ),
    ] {
        assert_eq!(
            curve.cover_over(window).err(),
            Some(Uncovered::new(Entity::Curve(kind), Unknown::NonFinite)),
            "a non-finite {kind:?}"
        );
    }
    assert!(
        Cover::tube(&Frame::new(Point3::new(f64::NAN, 0.0, 0.0), z, x), 2.0, 0.5).is_none(),
        "a NaN centre"
    );
    assert!(
        Cover::segment(o, Point3::new(f64::INFINITY, 0.0, 0.0)).is_none(),
        "an infinite end"
    );
    assert!(
        Cover::net(vec![o, Point3::new(0.0, f64::NEG_INFINITY, 0.0)]).is_none(),
        "an infinite net point"
    );
    assert!(
        Cover::patch(
            &Frame::new(o, z, x),
            (3.0, 1.0),
            CoverSpan::Whole,
            ParamWindow::new(0.0, f64::INFINITY)
        )
        .is_none(),
        "an infinite window"
    );
    let sphere = Surface::Sphere {
        frame: crate::Frame::new(Point3::new(f64::INFINITY, 0.0, 0.0), z, x),
        radius: crate::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    assert_eq!(
        sphere.cover().err(),
        Some(Uncovered::new(
            Entity::Surface(SurfaceKind::Sphere),
            Unknown::NonFinite
        )),
        "a sphere about an infinite centre"
    );
    let line = Curve3::Line(Line {
        origin: o,
        dir: crate::stated_direction(x),
    });
    assert_eq!(
        line.cover_over(ParamWindow::new(0.0, f64::INFINITY)).err(),
        Some(Uncovered::new(
            Entity::Curve(crate::CurveKind::Line),
            Unknown::NonFinite
        )),
        "a line over an unbounded span"
    );
}

/// **A segment whose end cancels is enclosed at `Interval`.** The line
/// `x = 6e4 + 0.6·t` at `t = −1e5`: the product `0.6·t` rounds at the
/// scale of `6e4` while the end lands near zero, so an end rounded once
/// at `f64` misses its exact point by far more than an ulp of itself.
/// The interval end encloses it, and the cover built at `Interval`
/// holds that enclosure on both sides.
#[test]
fn a_cancelling_segment_end_is_enclosed_at_interval() {
    let line = Curve3::Line(Line {
        origin: Point3::new(6e4, 8e4, 0.0),
        // `0.6` and `0.8` are not `f64`s, so the end's products round.
        dir: crate::stated_direction(Vec3::new(0.6, 0.8, 0.0)),
    });
    let at = line.fixture_at(geom_core::lift::Stated(iv));
    let cover = at.cover_over(ParamWindow::new(iv(-1e5), iv(0.0))).unwrap();
    let end = at.eval(iv(-1e5)).x;
    let x = ivec(Vec3::unit_x());
    let (lo, hi) = (iv(0.0) - cover.support(-x), cover.support(x));
    assert!(
        lo.lo() <= end.lo() && end.hi() <= hi.hi(),
        "the end {end:?} against the cover's [{lo:?}, {hi:?}]"
    );
    let ((near, _), q) = (
        cover.distance_range(&Site::Point(ipt(Point3::new(-1.0, 0.0, 0.0)))),
        Point3::new(iv(-1.0), iv(0.0), iv(0.0)),
    );
    assert!(
        near.lo() <= (end - q.x).abs().lo(),
        "the nearest distance {near:?} above the end's {:?}",
        (end - q.x).abs()
    );
}

/// **The nearest distance is posed as a distance**: from a point `δ`
/// off a thin tube of a large ring, off a sphere, and off a circle arc,
/// along the surface's own normal, both scalars read `δ` to the
/// rounding of the point's coordinates. The squared form this replaced
/// read `1.05e-6` for `δ = 1e-6` at `R = 1000`, `r = 1e-3`, and its
/// enclosure fell to `[0, 1.1e-5]` at `R = 1e4`.
#[test]
fn the_nearest_distance_just_off_the_surface_is_the_offset() {
    let (x, y, z) = (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z());
    let delta = 1e-6;
    // (what, at f64, at Interval, the point, the carrier's size)
    type Row = (String, Cover<f64>, Cover<Interval>, Point3<f64>, f64);
    let mut cases: Vec<Row> = Vec::new();
    for (big, small) in [(1e3, 1e-3), (1e4, 1e-3), (3.0, 1.0)] {
        let torus = Surface::Torus {
            frame: crate::Frame::new(Point3::new(5.0, -2.0, 1.0), z, x),
            ring: crate::RingTorus::fixture(big, small, geom_core::Tol::witness()),
        };
        let (u, v) = (0.7_f64, 0.3_f64);
        let normal = (x * u.cos() + y * u.sin()) * v.cos() + z * v.sin();
        let q = torus.eval(u, v) + normal * delta;
        cases.push((
            format!("torus R = {big}, r = {small}"),
            torus.cover().unwrap(),
            torus
                .fixture_at(geom_core::lift::Stated(&iv))
                .cover()
                .unwrap(),
            q,
            big + small,
        ));
    }
    let c = Point3::new(1.0, 2.0, 3.0);
    let r = 1e3;
    cases.push((
        "sphere".to_string(),
        ball(c, r),
        ball(ipt(c), iv(r)),
        c + y * (r + delta),
        r,
    ));
    let circle = Curve3::Circle(crate::Circle::new(
        crate::Frame::new(c, z, x),
        geom_core::Size::fixture(r),
    ));
    let t = 0.4_f64;
    let q = circle.eval(t) + (x * t.cos() + y * t.sin()) * delta;
    cases.push((
        "circle arc".to_string(),
        circle.cover_over(ParamWindow::new(0.0, 1.0)).unwrap(),
        circle
            .fixture_at(geom_core::lift::Stated(iv))
            .cover_over(ParamWindow::new(iv(0.0), iv(1.0)))
            .unwrap(),
        q,
        r,
    ));
    for (what, f, i, q, size) in cases {
        let scale = (q - Point3::origin()).norm() + size;
        let tol = 64.0 * f64::EPSILON * scale;
        let nf = f.nearest_from(&Site::Point(q));
        let ni = i.nearest_from(&Site::Point(ipt(q)));
        assert!(
            (nf - delta).abs() <= tol,
            "{what}: the f64 nearest {nf} against the offset {delta}"
        );
        assert!(
            ni.lo() <= delta + tol && ni.lo() >= delta - tol,
            "{what}: the interval nearest {ni:?} against the offset {delta}"
        );
    }
}

/// **An ellipse's nearest distance reads its annulus**: the whole
/// ellipse of semi-axes `2` and `1` lies between radii `1` and `2` in its
/// plane, so from a point `1` above its centre, and from one `1` above
/// the plane and `1` past its major vertex, both scalars read the true
/// nearest distance `√2`, the nearer semi-axis's end or the vertex. The
/// circle of the mean radius `1.5` less the semi-axes' departure `0.5`
/// reads `√3.25 − 0.5 ≈ 1.30` at both: red where the annulus is dropped.
#[test]
fn an_ellipses_nearest_distance_reads_its_annulus() {
    let frame = Frame::new(Point3::new(1.0, -2.0, 0.5), Vec3::unit_z(), Vec3::unit_x());
    let ellipse = Curve3::Ellipse(crate::Ellipse::new(
        frame,
        geom_core::Size::fixture(2.0),
        geom_core::Size::fixture(1.0),
    ));
    let f = ellipse.cover().unwrap();
    let i = ellipse
        .fixture_at(geom_core::lift::Stated(iv))
        .cover()
        .unwrap();
    for (what, q) in [
        ("above the centre", frame.origin() + Vec3::unit_z()),
        (
            "above and past the vertex",
            frame.origin() + Vec3::new(3.0, 0.0, 1.0),
        ),
    ] {
        let nf = f.nearest_from(&Site::Point(q));
        let ni = i.nearest_from(&Site::Point(ipt(q)));
        let exact = 2.0f64.sqrt();
        assert!(
            (nf - exact).abs() <= 1e-12,
            "{what}: the f64 nearest {nf} against the true {exact}"
        );
        assert!(
            ni.lo() <= exact && ni.lo() >= exact - 1e-12,
            "{what}: the interval nearest {ni:?} against the true {exact}"
        );
    }
}

/// **The nearest distance from a line is posed as a distance**: a line
/// tangent to a circle arc or to a thin torus's outer equator, `δ` out
/// along the radial in the circle's plane, stands `δ` from it, and both
/// scalars read that to the rounding of the line's placement. The
/// squared harmonic form this replaced cancelled `|w|² + ρ² ≈ 2·10⁶`
/// against `2|w|ρ` and read about `3·10⁻⁵` here. Lifted `δ` off the
/// plane as well, the line stands `√2·δ` from the arc, and the reading
/// is the annulus of the arc's shadow along the line, `δ`: sound, and
/// no tighter.
#[test]
fn the_nearest_distance_from_a_line_just_off_the_locus_is_the_offset() {
    let (x, y, z) = (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z());
    let delta = 1e-6;
    let c = Point3::new(5.0, -2.0, 1.0);
    let t = 0.7_f64;
    let (radial, tangent) = (x * t.cos() + y * t.sin(), y * t.cos() - x * t.sin());
    // (what, at f64, at Interval, the point the line passes, its size)
    type Row = (&'static str, Cover<f64>, Cover<Interval>, Point3<f64>, f64);
    let (big, small) = (1e3, 1e-3);
    let torus = Surface::Torus {
        frame: crate::Frame::new(c, z, x),
        ring: crate::RingTorus::fixture(big, small, geom_core::Tol::witness()),
    };
    let circle = Curve3::Circle(crate::Circle::new(
        crate::Frame::new(c, z, x),
        geom_core::Size::fixture(big),
    ));
    let rows: Vec<Row> = vec![
        (
            "torus",
            torus.cover().unwrap(),
            torus
                .fixture_at(geom_core::lift::Stated(&iv))
                .cover()
                .unwrap(),
            c + radial * (big + small),
            big,
        ),
        (
            "circle arc",
            circle.cover_over(ParamWindow::new(0.0, 1.5)).unwrap(),
            circle
                .fixture_at(geom_core::lift::Stated(iv))
                .cover_over(ParamWindow::new(iv(0.0), iv(1.5)))
                .unwrap(),
            c + radial * big,
            big,
        ),
    ];
    let lifted = delta * core::f64::consts::SQRT_2;
    for (what, f, i, on, size) in rows {
        for (lift, want, least) in [(0.0, delta, delta), (delta, lifted, delta)] {
            let origin = on + radial * delta + z * lift;
            let line = Line {
                origin,
                dir: crate::stated_direction(tangent),
            };
            let scale = (origin - Point3::origin()).norm() + size;
            let tol = 64.0 * f64::EPSILON * scale;
            let nf = f.nearest_from(&Site::Line(line));
            let ni = i.nearest_from(&Site::Line(Line {
                origin: ipt(line.origin),
                dir: line.dir.included::<geom_core::Interval>(),
            }));
            assert!(
                nf <= want + tol && nf >= least - tol,
                "{what}, lifted {lift}: the f64 nearest {nf:e} against {want:e}"
            );
            assert!(
                ni.lo() <= want + tol && ni.lo() >= least - tol,
                "{what}, lifted {lift}: the interval nearest {ni:?} against {want:e}"
            );
        }
    }
}

/// **A circle about the line reads its radius both ways round.** A
/// circle of radius 2 about `z`, its frame's axis along the line and
/// against it, stands exactly 2 from the line at every point: the arc
/// turns with the line's sense in one frame and against it in the
/// other, so the circle is the part turning with `t` in one and the
/// part turning against it in the other. Red where the line reading
/// takes either part alone (it reads `[0, 4]` for the other frame), or
/// takes the shorter as the circle.
#[test]
fn a_circle_about_the_line_reads_its_radius_in_either_sense() {
    let line = Site::Line(Line {
        origin: Point3::new(0.0, 0.0, -7.0),
        dir: geom_core::UnitVec3::exact_z(),
    });
    for axis in [Vec3::unit_z(), -Vec3::unit_z()] {
        let circle = Curve3::Circle(crate::Circle::new(
            crate::Frame::new(Point3::new(0.0, 0.0, 3.0), axis, Vec3::unit_x()),
            geom_core::Size::fixture(2.0),
        ));
        for (lo, hi) in [(0.0, TAU), (0.3, 1.1)] {
            let (near, far) = circle
                .cover_over(ParamWindow::new(lo, hi))
                .unwrap()
                .distance_range(&line);
            assert!(
                (near - 2.0).abs() <= 1e-15 && (far - 2.0).abs() <= 1e-15,
                "axis {axis:?}, [{lo}, {hi}]: [{near}, {far}] is not the radius"
            );
        }
    }
}

/// **The farthest distance from a point near a short arc of a large
/// conic is posed as a distance.** A circle and an ellipse of size `1e3`
/// placed `1e3` from the origin, an arc of `1e-6` rad (about `1e-3` m)
/// read from a point on it: the farthest is the chord to the far end.
/// The squared harmonic form reads it as the root of `|w|² + …` with
/// `|w|² ≈ 1e6`, whose rounding (about `1e-10`) is a relative `1e-4` of
/// the chord's square, and goes red here. Each distance form differences
/// points placed about `2e3` from the origin, so its error is a few ulps
/// of that placement, not of the arc: about `1e-12` m, a relative `1e-9`
/// of the millimetre chord, and a relative error that grows as the arc
/// shrinks against its placement (a `1.6e-9` rad arc placed `13` out
/// reads to `3e-8`). The interval lane encloses it.
#[test]
fn the_farthest_distance_from_a_point_by_a_short_arc_is_the_chord() {
    let (x, z) = (Vec3::unit_x(), Vec3::unit_z());
    let c = Point3::new(700.0, -400.0, 500.0);
    let (t0, t1) = (0.3_f64, 0.3 + 1e-6);
    let circle = Curve3::Circle(crate::Circle::new(
        crate::Frame::new(c, z, x),
        geom_core::Size::fixture(1e3),
    ));
    let ellipse = Curve3::Ellipse(crate::Ellipse::new(
        crate::Frame::new(c, z, x),
        geom_core::Size::fixture(1.3e3),
        geom_core::Size::fixture(0.9e3),
    ));
    for (what, carrier) in [("circle", circle), ("ellipse", ellipse)] {
        let (a, b) = (carrier.eval(t0), carrier.eval(t1));
        let chord = (b - a).norm();
        let f = carrier.cover_over(ParamWindow::new(t0, t1)).unwrap();
        let far = f.farthest_from(&Site::Point(a));
        assert!(
            far >= chord * (1.0 - 1e-9) && far <= chord * (1.0 + 1e-6),
            "{what}: the f64 farthest {far:e} against the chord {chord:e}"
        );
        let i = carrier
            .fixture_at(geom_core::lift::Stated(iv))
            .cover_over(ParamWindow::new(iv(t0), iv(t1)))
            .unwrap();
        let far = i.farthest_from(&Site::Point(ipt(a)));
        assert!(
            far.hi() >= chord,
            "{what}: the interval farthest {far:?} against the chord {chord:e}"
        );
    }
}

/// **A closed arc's distance range at `Interval` is decided and tight.**
/// A circle over exactly one turn read from a point off it: the span's
/// `π − h` straddles zero, and the farthest and nearest are the whole
/// circle's, `√(h² + (ρ ± r)²)`. A crest test that asked whether the
/// span is a full turn read both arms there and spanned the whole range
/// between the ends and the crest; a Gram bound read through self-dots
/// of near-zero enclosures rooted below zero and poisoned the read.
#[test]
fn a_closed_arcs_range_at_interval_is_decided() {
    let (x, z) = (Vec3::unit_x(), Vec3::unit_z());
    let c = Point3::new(0.1, 0.2, 0.3);
    let circle = Curve3::Circle(crate::Circle::new(
        crate::Frame::new(c, z, x),
        geom_core::Size::fixture(1.5),
    ));
    let q = Point3::new(2.0, -1.0, 0.5);
    let w = q - c;
    let rho = (w.x * w.x + w.y * w.y).sqrt();
    let want = [
        (w.z.powi(2) + (rho - 1.5).powi(2)).sqrt(),
        (w.z.powi(2) + (rho + 1.5).powi(2)).sqrt(),
    ];
    for t0 in [0.0, 1.0] {
        let cover = circle
            .fixture_at(geom_core::lift::Stated(iv))
            .cover_over(ParamWindow::new(iv(t0), iv(t0 + TAU)))
            .unwrap();
        let (near, far) = cover.distance_range(&Site::Point(ipt(q)));
        for (what, got, want) in [("nearest", near, want[0]), ("farthest", far, want[1])] {
            assert!(
                !got.is_poison()
                    && got.lo() <= want
                    && want <= got.hi()
                    && got.hi() - got.lo() <= 1e-12,
                "t0 = {t0}: the {what} {got:?} against {want}"
            );
        }
    }
}

/// **A circle arc on a tilted frame reads its range at `Interval`.** A
/// circle's two semi-axes are one radius, so the deviation of its arc
/// from its mean circle is zero in the reals, and an enclosure of it
/// straddles zero where the radius enters as an enclosure with width
/// and the frame is off the world's axes (`axis × u_ref` rounds). The Gram bound under the root reads each
/// side's length as a squared norm, which an enclosure keeps at or above
/// zero; read as a self-dot product, the enclosure of a near-zero
/// vector reaches below zero, the root is a domain violation (decorated
/// below `Def`), and the deciding lanes refuse the range.
#[test]
fn a_tilted_circle_arcs_range_at_interval_is_decided() {
    let axis = Vec3::new(1.0, 2.0, 3.0).normalize();
    let u_ref = Vec3::new(3.0, 0.0, -1.0).normalize();
    let c = Point3::new(0.3, -1.2, 2.5);
    let circle = Curve3::Circle(crate::Circle::new(
        crate::Frame::new(c, axis, u_ref),
        geom_core::Size::fixture(0.7),
    ));
    // The radius as an enclosure a few ulps wide, as a computed datum
    // enters: the two semi-axes are that one enclosure, so their
    // difference straddles zero.
    let radius = Interval::from_bounds(0.7, 0.7 * (1.0 + 8.0 * f64::EPSILON));
    let wide = Curve3::Circle(crate::Circle::new(
        crate::Frame::new(ipt(c), ivec(axis), ivec(u_ref)),
        geom_core::Size::fixture(radius),
    ));
    let q = Point3::new(4.0, 1.0, -2.0);
    for (t0, t1) in [(0.2, 1.9), (-1.0, 4.0), (0.5, 0.5 + TAU)] {
        let cover = wide.cover_over(ParamWindow::new(iv(t0), iv(t1))).unwrap();
        let (near, far) = cover.distance_range(&Site::Point(ipt(q)));
        for (what, got) in [("nearest", near), ("farthest", far)] {
            assert!(
                got.is_certified(),
                "[{t0}, {t1}]: the {what} distance {got:?} is not certified"
            );
        }
        for p in curve_samples(&circle, dense(t0, t1, 400)) {
            let d = (p - ipt(q)).norm();
            assert!(
                near.lo() <= d.hi() && d.lo() <= far.hi(),
                "[{t0}, {t1}]: the arc's point at {d:?} from q leaves [{near:?}, {far:?}]"
            );
        }
    }
}

/// **A convex hull's least distance is its hull's, not its pieces'**:
/// two points at `x = ±1` stand 1 from the origin, which lies on the
/// segment between them. Their hull reads 1 there, the union's own
/// least; their convex hull reads 0, and its greatest stays 1. Red
/// where the convex node reads its inner region's least.
#[test]
fn a_convex_hulls_least_distance_reaches_between_its_pieces() {
    let pair = || {
        Cover::points(vec![Point3::new(-1.0, 0.0, 0.0)])
            .unwrap()
            .hull(Cover::points(vec![Point3::new(1.0, 0.0, 0.0)]).unwrap())
    };
    let origin = Site::Point(Point3::origin());
    assert_eq!(pair().distance_range(&origin), (1.0, 1.0), "the union");
    let (near, far) = pair().convex().distance_range(&origin);
    assert_eq!((near, far), (0.0, 1.0), "the convex hull");
    let line = Site::Line(Line {
        origin: Point3::new(0.0, -3.0, 0.0),
        dir: crate::stated_direction(Vec3::unit_y()),
    });
    assert_eq!(
        pair().convex().nearest_from(&line),
        0.0,
        "a line through the hull"
    );
    assert_eq!(
        pair().convex().support(Vec3::unit_x()),
        1.0,
        "the support is the region's"
    );
}

/// **A meet's ball is narrower than either piece's where they overlap
/// in part**: two unit-radius point sets' boxes `[0, 2]` and `[1, 3]`
/// along `x` meet in `[1, 2]`, whose ball has radius ½. Red where the
/// meet reads the smaller piece ball alone (radius 1).
#[test]
fn a_meets_ball_is_its_boxs_where_the_pieces_overlap_in_part() {
    let pair = |a: f64, b: f64| {
        Cover::points(vec![Point3::new(a, 0.0, 0.0), Point3::new(b, 0.0, 0.0)]).unwrap()
    };
    let (c, r) = pair(0.0, 2.0).meet(pair(1.0, 3.0)).ball();
    assert_eq!(
        (c.x, c.y, c.z, r),
        (1.5, 0.0, 0.0, 0.5),
        "the overlap's ball"
    );
}

/// **A tube reads its own core circle at its minor radius**, and a
/// circle's distance bounds hold off it: the torus `R = 2`, `r = ½`
/// about `z` stands within `[0, ½]` of its core, and a point set reads
/// its points' exact distances. Red where the tube is read through its
/// whole `(ρ, t)` box, which gives `½·√2`.
#[test]
fn a_tube_reads_its_core_at_its_minor_radius() {
    let torus = Cover::tube(
        &Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        2.0,
        0.5,
    )
    .unwrap();
    let (near, far) = torus.range_about(&core_about(Point3::origin(), Vec3::unit_z() * 3.0, 2.0));
    assert_eq!((near, far), (0.0, 0.5), "the core");
    let (near, far) = torus.range_about(&core_about(Point3::origin(), Vec3::unit_z(), 1.0));
    assert!(
        near <= 0.5 && far >= 1.5,
        "a smaller coaxial circle: {near}, {far}"
    );
    let points =
        Cover::points(vec![Point3::new(3.0, 0.0, 0.0), Point3::new(0.0, 0.0, 1.0)]).unwrap();
    let (near, far) = points.range_about(&core_about(Point3::origin(), Vec3::unit_z(), 2.0));
    assert!(
        (near - 1.0).abs() < 1e-15 && (far - 5.0f64.sqrt()).abs() < 1e-15,
        "two points: {near}, {far}"
    );
}

/// **A carrier's surface reads its level about its own site, and keeps
/// it only through a meet**: a cylinder's wall of radius 0.8 about its
/// axis, a sphere's of radius 0.7 about its centre, a torus's of minor
/// radius 0.5 about its core, each exact on a unit orthogonal frame. A
/// meet with a trim that holds the surface keeps the level; a hull with
/// a point inside, and a convex hull, report none and read from below
/// it. Red where a shell is read as its solid (every least is zero), or
/// a hull or a convex hull keeps a level its region does not lie at.
#[test]
fn a_carriers_surface_reads_its_level_about_its_own_site() {
    let frame = Frame::new(Point3::new(1.0, 2.0, 3.0), Vec3::unit_z(), Vec3::unit_x());
    let within = Cover::segment(Point3::new(1.0, 2.0, 2.0), Point3::new(1.0, 2.0, 5.0)).unwrap();
    let wall = Cover::wall(&frame, -0.8, &within).unwrap();
    let sphere = Cover::sphere(&frame, -0.7).unwrap();
    let torus = Cover::torus(&frame, 2.0, 0.5).unwrap();
    let trim = ball(frame.origin(), 10.0);
    let on_core = Point3::new(3.0, 2.0, 3.0);
    for (name, shell, level, inside) in [
        ("wall", wall, 0.8, frame.origin()),
        ("sphere", sphere, 0.7, frame.origin()),
        ("torus", torus, 0.5, on_core),
    ] {
        let site = match shell.about()[..] {
            [site] => site,
            ref other => panic!("the {name} is measured about one site: {other:?}"),
        };
        assert_eq!(shell.range_about(&site), (level, level), "the {name}");
        let met = trim.clone().meet(shell.clone());
        assert_eq!(
            met.range_about(&site),
            (level, level),
            "the {name} met with a trim"
        );
        let inside = Cover::points(vec![inside]).unwrap();
        let hull = shell.clone().hull(inside);
        assert!(hull.about().is_empty(), "the {name}'s hull proposes none");
        assert!(
            hull.nearest_about(&site) < level,
            "the {name}'s hull reads below it"
        );
        let convex = shell.clone().convex();
        assert!(
            convex.about().is_empty(),
            "the {name}'s convex hull proposes none"
        );
        assert!(
            convex.nearest_about(&site) < level,
            "the {name}'s convex hull reads below it"
        );
    }
    let solid = Cover::tube(&frame, 2.0, 0.5).unwrap();
    assert_eq!(
        solid.nearest_about(&solid.about()[0]),
        0.0,
        "a solid tube lies at no level about its core"
    );
    let spindle = Cover::torus(&frame, 0.4, 0.5).unwrap();
    let site = spindle.about()[0];
    assert_eq!(
        spindle.nearest_about(&site),
        0.0,
        "a spindle comes nearer its core"
    );
}

/// **A shell read from another core stands no nearer than its points
/// do**: the torus `R = 1`, `r = ¼` about `z`, read from the coaxial
/// circle of radius 1 about `(0.3, 0, 0)`, which passes 0.05 off the
/// tube's outer equator. The shell's level is ¼ about its own core and
/// only `¼ − 0.3` (nothing) about the other, so the least is the
/// spine's. Red where the other core's reach from the shell's is
/// dropped (`reach_to` read as zero): the least then reads ¼, past
/// every point near the other circle.
#[test]
fn a_shell_reads_a_nearby_core_no_nearer_than_its_points() {
    let frame = Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    let torus = Cover::torus(&frame, 1.0, 0.25).unwrap();
    let other = Core {
        axis: crate::Line {
            origin: Point3::new(0.3, 0.0, 0.0),
            dir: crate::stated_direction(Vec3::unit_z()),
        },
        radius: 1.0,
    };
    let (near, far) = torus.range_about(&Around::Circle(other));
    let n = 256;
    let (mut least, mut most) = (f64::INFINITY, 0.0f64);
    for i in 0..n {
        let u = TAU * f64::from(i) / f64::from(n);
        for j in 0..n {
            let v = TAU * f64::from(j) / f64::from(n);
            let k = 1.0 + 0.25 * v.cos();
            let p = Point3::new(k * u.cos(), k * u.sin(), 0.25 * v.sin());
            let d = other.offset(p);
            least = least.min(d);
            most = most.max(d);
        }
    }
    assert!(least < 0.06, "the circle passes near the tube: {least}");
    assert!(near <= least, "the least {near} holds the points' {least}");
    assert!(far >= most, "the greatest {far} holds the points' {most}");
}

/// **A cover proposes the sites its pieces of revolution are measured
/// about, level or none**: a cylinder wall its axis line, a cone's frustum
/// that and its two lines, a torus and a solid tube their core, a sphere its
/// centre
/// (one spelling, whether built as a sphere or as a torus of no spine).
/// A meet proposes both sides', a hull and a convex hull none, a
/// chart patch none (its carrier proposes the core), and an arc none. The frustum has no
/// level. Red where a piece with an axis and no level proposes nothing,
/// or a meet drops a side.
#[test]
fn a_cover_proposes_the_sites_it_is_measured_about() {
    let frame = Frame::new(Point3::new(1.0, 2.0, 3.0), Vec3::unit_z(), Vec3::unit_x());
    let within = Cover::segment(Point3::new(1.0, 2.0, 4.0), Point3::new(1.0, 2.0, 5.0)).unwrap();
    let xyz = |p: Point3<f64>| (p.x, p.y, p.z);
    let line = |s: &Around<f64>| match *s {
        Around::Line(l) => Some((xyz(l.origin), (l.dir.get().x, l.dir.get().y, l.dir.get().z))),
        _ => None,
    };
    let wall = Cover::wall(&frame, 0.8, &within).unwrap();
    let cone = Cover::cone_between(
        &frame,
        crate::ConeSlope::fixture_half_angle(0.3),
        ParamWindow::new(1.0, 2.0),
    )
    .unwrap();
    for (name, cover, beside) in [("wall", &wall, 0), ("cone", &cone, 2)] {
        let sites = cover.about();
        assert_eq!(sites.len(), 1 + beside, "the {name}'s sites");
        assert!(
            sites[1..].iter().all(|s| matches!(s, Around::Meridian(_))),
            "a cone's lines follow its axis: {sites:?}"
        );
        let (o, d) = line(&sites[0]).unwrap_or_else(|| panic!("the {name}'s axis"));
        assert_eq!(
            (o, d),
            (xyz(frame.origin()), (0.0, 0.0, 1.0)),
            "the {name}'s axis"
        );
    }
    let (near, far) = cone.range_about(&cone.about()[0]);
    assert!(near < far, "a frustum lies at no level: {near}, {far}");
    let centre = |c: &Cover<f64>| match c.about()[..] {
        [Around::Point(p)] => xyz(p),
        ref other => panic!("one centre: {other:?}"),
    };
    assert_eq!(
        centre(&Cover::sphere(&frame, 0.7).unwrap()),
        xyz(frame.origin())
    );
    assert_eq!(
        centre(&Cover::torus(&frame, 0.0, 0.7).unwrap()),
        xyz(frame.origin())
    );
    for cover in [
        Cover::torus(&frame, 2.0, 0.5).unwrap(),
        Cover::tube(&frame, 2.0, 0.5).unwrap(),
    ] {
        assert!(
            matches!(cover.about()[..], [Around::Circle(Core { radius, .. })] if radius == 2.0),
            "a torus or a tube is measured about its core"
        );
    }
    let patch = Cover::patch(
        &frame,
        (2.0, 0.5),
        ParamWindow::new(0.0, 1.0),
        ParamWindow::new(0.0, 1.0),
    )
    .unwrap();
    assert!(patch.about().is_empty(), "a patch proposes none");
    let core = core_about(frame.origin(), frame.axis(), 2.0);
    assert!(
        patch.nearest_about(&core) < 0.5,
        "a patch is no shell of its own"
    );
    let met = cone.clone().meet(wall.clone());
    assert_eq!(met.about().len(), 4, "a meet proposes both sides'");
    assert!(cone.clone().hull(wall).about().is_empty(), "a hull none");
    assert!(cone.convex().about().is_empty(), "a convex hull none");
    let point = Cover::points(vec![frame.origin()]).unwrap();
    assert!(point.about().is_empty(), "a point set none");
    // An arc is its window's piece met with its whole conic's: two arc
    // pieces of one axis, and neither proposes it, so the meet proposes
    // nothing twice.
    let arc = Cover::arc(&frame, (0.5, 0.5), ParamWindow::new(0.0, 1.0)).unwrap();
    assert!(arc.about().is_empty(), "an arc none");
}

/// **A cone's surface is read end by end along its axis**: of slope 3/4
/// over the heights `[1, 2]` from its apex it lies between 3/4 and 3/2 off
/// its axis, at zero off its own line, and between 6/5 and 12/5 off its
/// other. A window across the apex reaches the axis. A solid frustum of the
/// same slope reaches it anywhere, and inside its line. A cone about a line
/// square to its axis is read no nearer than it stands.
///
/// Red where the surface's least slope is dropped or read at the wrong
/// height, where a line's sign is, or where the apex between two ends is
/// passed over.
#[test]
fn a_cones_surface_is_read_end_by_end_along_its_axis() {
    let apex = Point3::new(0.5, -1.0, 2.0);
    let frame = Frame::new(apex, Vec3::unit_z(), Vec3::unit_x());
    let over = |lo: f64, hi: f64| {
        // A ruling's length is 5/4 of its height.
        let along = ParamWindow::new(lo * 1.25, hi * 1.25);
        Cover::cone_between(&frame, crate::ConeSlope::fixture(0.75), along).unwrap()
    };
    let near = |(a, b): (f64, f64), (c, d): (f64, f64)| {
        assert!(
            (a - c).abs() < 1e-14 && (b - d).abs() < 1e-14,
            "read ({a}, {b}), not ({c}, {d})"
        );
    };
    let cone = over(1.0, 2.0);
    let [axis, own, other] = cone.about()[..] else {
        panic!("three sites: {:?}", cone.about());
    };
    near(cone.range_about(&axis), (0.75, 1.5));
    near(cone.range_about(&own), (0.0, 0.0));
    near(cone.range_about(&other), (1.2, 2.4));
    // On the other nappe the two lines change places.
    near(over(-2.0, -1.0).range_about(&own), (1.2, 2.4));
    near(over(-2.0, -1.0).range_about(&other), (0.0, 0.0));
    near(over(-1.0, 2.0).range_about(&axis), (0.0, 1.5));
    near(over(-1.0, 2.0).range_about(&other), (0.0, 2.4));
    let window = ParamWindow::new(1.0, 2.0);
    let solid = Cover::frustum(
        apex,
        unit_at(Vec3::unit_z()),
        crate::ConeSlope::fixture(0.75),
        window,
    )
    .unwrap();
    near(solid.range_about(&axis), (0.0, 1.5));
    near(solid.range_about(&own), (-1.2, 0.0));
    let across = Around::Line(Line {
        origin: apex + Vec3::unit_z() * 4.0,
        dir: unit_at(Vec3::unit_x()),
    });
    // The rim's nearest point to it: height 2, on the line's own plane.
    assert!(cone.nearest_about(&across) <= 2.0, "no nearer than it is");
}

/// A cone of half-angle 45° from its apex, the origin, to height 1, its
/// axis on the diagonal of `x` and `y`: the cone, its axis, and the unit
/// direction across it in that plane.
fn diagonal_cone() -> (Cover<f64>, Vec3<f64>, Vec3<f64>) {
    let axis = Vec3::new(1.0, 1.0, 0.0).normalize();
    let across = Vec3::new(1.0, -1.0, 0.0).normalize();
    let window = ParamWindow::new(0.0, 1.0);
    let cone = Cover::frustum(
        Point3::origin(),
        unit_at(axis),
        ConeSlope::fixture(1.0),
        window,
    )
    .unwrap();
    (cone, axis, across)
}

/// **A frustum's farthest is its box's where that is the tighter**: the
/// [`diagonal_cone`] from a site at height 2 and 1 off the axis. The slab
/// about it reaches `√8` and its box `√6`.
#[test]
fn a_frustums_farthest_is_its_boxs_where_that_is_the_tighter() {
    let (cone, axis, across) = diagonal_cone();
    let site = Site::Point(Point3::origin() + axis * 2.0 + across);
    let far = cone.farthest_from(&site);
    assert!((far - 6f64.sqrt()).abs() < 1e-14, "the box's: {far}");
}

/// **Each end about a site is that site's, by its own name**: a segment
/// out along `x` from 1 to 3, about the `z` axis, the origin and the unit
/// circle about them.
#[test]
fn each_end_about_a_site_is_read_by_its_name() {
    let ends = (Point3::new(1.0, 0.0, 0.0), Point3::new(3.0, 0.0, 0.0));
    let out = Cover::segment(ends.0, ends.1).unwrap();
    let axis = Line {
        origin: Point3::origin(),
        dir: unit_at(Vec3::unit_z()),
    };
    let unit = Core { axis, radius: 1.0 };
    for (site, near, far) in [
        (Around::Line(axis), 1.0, 3.0),
        (Around::Point(Point3::origin()), 1.0, 3.0),
        (Around::Circle(unit), 0.0, 2.0),
    ] {
        assert_eq!(out.nearest_about(&site), near, "{site:?}");
        assert_eq!(out.farthest_about(&site), far, "{site:?}");
        assert_eq!(out.range_about(&site), (near, far), "{site:?}");
    }
}

/// **A region's distance is its box's where the box is the tighter**:
/// inside a solid of revolution's slab, tube or ball and outside the box.
///
/// - The [`diagonal_cone`] from a point in its slab beside the apex,
///   `0.6/√2` below its box.
/// - A ring torus's piece about its azimuth zero, from the core's far side,
///   which the whole tube holds, and from the core at the piece, which the
///   whole tube's other side is `2.25` from.
/// - A segment's convex hull, from a point its ball holds.
#[test]
fn a_distance_is_the_boxs_where_the_box_is_the_tighter() {
    let close = |what: &str, read: f64, want: f64| {
        assert!(
            (read - want).abs() < 1e-14,
            "{what}: read {read}, not {want}"
        );
    };
    let site = |x, y, z| Site::Point(Point3::new(x, y, z));

    let (cone, axis, across) = diagonal_cone();
    let beside = Site::Point(Point3::origin() + axis * 0.2 - across * 0.8);
    close(
        "a frustum's nearest",
        cone.nearest_from(&beside),
        0.6 / 2f64.sqrt(),
    );

    let frame = Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    let turn = ParamWindow::new(-0.1, 0.1);
    let ring = Cover::patch(&frame, (1.0, 0.25), turn, CoverSpan::Whole).unwrap();
    let low = 0.75 * 0.1f64.cos();
    close(
        "a patch's nearest",
        ring.nearest_from(&site(-1.0, 0.0, 0.0)),
        1.0 + low,
    );
    let corner = Vec3::new(1.0 - low, 1.25 * 0.1f64.sin(), 0.25);
    close(
        "a patch's farthest",
        ring.farthest_from(&site(1.0, 0.0, 0.0)),
        corner.norm(),
    );

    let ends = (Point3::new(-1.0, 0.0, 0.0), Point3::new(1.0, 0.0, 0.0));
    let hull = Cover::segment(ends.0, ends.1).unwrap().convex();
    close(
        "a convex hull's nearest",
        hull.nearest_from(&site(0.0, 0.5, 0.0)),
        0.5,
    );
}

/// **A convex hull's nearest is its ball's where the ball is the
/// tighter**: a unit sphere's hull from `(2, 2, 2)`, which stands `√12 − 1`
/// from the ball and `√3` from the box.
#[test]
fn a_convex_hulls_nearest_is_its_balls_where_the_ball_is_the_tighter() {
    let frame = Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    let hull = Cover::sphere(&frame, 1.0).unwrap().convex();
    let near = hull.nearest_from(&Site::Point(Point3::new(2.0, 2.0, 2.0)));
    assert!((near - (12f64.sqrt() - 1.0)).abs() < 1e-14, "read {near}");
}

/// **A cone's frustum holds its surface over a stretch of its rulings**: of
/// half-angle 0.3 over the heights `[1, 2]` above the apex it reaches
/// `2·tan 0.3` off the axis and not beyond; on a frame stated askew, which
/// the frame squares, every sampled point of the surface whose ruling's
/// length is in the window lies within the support along every direction.
#[test]
fn a_cones_frustum_holds_its_surface_over_its_rulings() {
    let apex = Point3::new(0.5, -1.0, 2.0);
    let unit = Frame::new(apex, Vec3::unit_z(), Vec3::unit_x());
    let along = ParamWindow::new(1.0 / 0.3f64.cos(), 2.0 / 0.3f64.cos());
    let cone =
        Cover::cone_between(&unit, crate::ConeSlope::fixture_half_angle(0.3), along).unwrap();
    let reach = cone.support(Vec3::unit_x()) - apex.x;
    assert!(
        (reach - 2.0 * 0.3f64.tan()).abs() < 1e-14,
        "the frustum reaches 2·tan α: {reach}"
    );
    let skew = Frame::new(apex, Vec3::new(0.2, 0.1, 1.28), Vec3::new(1.1, 0.3, 0.25));
    let slope = crate::ConeSlope::fixture_half_angle(0.4);
    let axis = skew.axis().normalize();
    let cone = Cover::cone_between(&skew, slope, ParamWindow::new(0.5, 1.5)).unwrap();
    let steps = [-1.0, 0.0, 1.0];
    let dirs: Vec<Vec3<f64>> = steps
        .iter()
        .flat_map(|&x| {
            steps
                .iter()
                .flat_map(move |&y| steps.map(|z| Vec3::new(x, y, z)))
        })
        .filter(|e| e.norm_squared() > 0.0)
        .collect();
    let (s_a, c_a) = slope.sin_cos();
    let mut held = 0;
    for i in 0..400 {
        let u = TAU * f64::from(i) / 400.0;
        let rho = skew.u_ref() * u.cos() + skew.v_ref() * u.sin();
        let step = skew.axis() * c_a + rho * s_a;
        for j in 0..=40 {
            let v = 2.5 * f64::from(j) / 40.0 - 1.25;
            let p = apex + step * v;
            let along = (p - apex).norm().copysign((p - apex).dot(axis));
            if !(0.5..=1.5).contains(&along) {
                continue;
            }
            held += 1;
            for &e in &dirs {
                let x = (p - Point3::origin()).dot(e);
                assert!(cone.support(e) >= x - 1e-12, "u {u}, v {v} along {e:?}");
            }
        }
    }
    assert!(held > 1000, "the window holds samples: {held}");
}

/// **A hull of many small pieces reads the ball about its box**: three
/// points on a line, hulled one at a time. The balls about each pair's
/// midpoint grow to 1.25; the ball about the hull's box is 1, and a hull
/// hulled again, or met with something, keeps it.
#[test]
fn a_hull_of_small_pieces_reads_the_ball_about_its_box() {
    let p = |x: f64| Cover::points(vec![Point3::new(x, 0.0, 0.0)]).unwrap();
    let hull = p(0.0).hull(p(1.0)).hull(p(2.0));
    let (c, r) = hull.ball();
    assert!(
        (r - 1.0).abs() < 1e-15 && (c - Point3::new(1.0, 0.0, 0.0)).norm() < 1e-15,
        "the hull's ball is ({c:?}, {r}), not its box's (1, 0, 0) out to 1"
    );
    let big = Cover::points(vec![Point3::new(1.0, 0.0, 0.0)])
        .unwrap()
        .hull(Cover::points(vec![Point3::new(1.0, 50.0, 0.0)]).unwrap());
    let (_, r_meet) = hull.clone().meet(big).ball();
    assert!(r_meet <= 1.0 + 1e-15, "the meet's ball reaches {r_meet}");
    let (_, r_again) = hull.convex().hull(p(1.0)).ball();
    assert!(
        r_again <= 1.0 + 1e-15,
        "the hull hulled again reaches {r_again}"
    );
}

/// **A whole circle held by its centre, axis and radius** is the region
/// of every point at its radius in its plane, whatever its seam: its
/// ball is its centre out to the radius, its support along the axis is
/// the centre's, and along its plane the radius past it.
#[test]
fn a_whole_circle_is_its_turn_whatever_its_seam() {
    let (c, axis, r) = (Point3::new(1.0, -2.0, 3.0), Vec3::new(0.0, 0.6, 0.8), 2.5);
    let circle = Cover::circle(Core {
        axis: Line {
            origin: c,
            dir: crate::stated_direction(axis),
        },
        radius: r,
    })
    .unwrap();
    let (centre, radius) = circle.ball();
    assert!(
        (centre - c).norm() < 1e-12 && (radius - r).abs() < 1e-12,
        "the circle's ball is ({centre:?}, {radius})"
    );
    let along = |e: Vec3<f64>| circle.support(e) - (c - Point3::origin()).dot(e);
    assert!(
        along(axis).abs() < 1e-12,
        "it stands {} off its plane",
        along(axis)
    );
    let across = Vec3::new(0.0, 0.8, -0.6);
    assert!(
        (along(across) - r).abs() < 1e-12,
        "it reaches {} across",
        along(across)
    );
    assert!(
        Cover::circle(Core {
            axis: Line {
                origin: Point3::new(f64::NAN, 0.0, 0.0),
                dir: crate::stated_direction(axis),
            },
            radius: r,
        })
        .is_none(),
        "a non-finite centre has a cover"
    );
}

/// **An arc's cover never reads past its whole conic's**: the window's
/// piece alone rounds its far distance from the conic's centre an ulp
/// above the whole turn's piece on these arcs (`span_reach_hunt`'s seeds
/// `0xe429b8c6a93f17ee` and `0x52cefed7fc20b9ed`), and [`Cover::arc`]'s
/// meet with the whole conic reads the lesser.
#[test]
fn an_arcs_cover_reads_no_farther_than_its_whole_conics_piece() {
    let rows = [
        (
            [
                0.830_304_973_648_282_8,
                -0.416_467_848_902_350_56,
                0.370_335_228_631_537_84,
            ],
            [
                -0.828_978_939_411_948_3,
                0.480_638_571_787_519,
                -0.285_972_868_156_221,
            ],
            [
                0.307_146_392_996_351_8,
                0.818_559_802_054_640_1,
                0.485_408_017_784_625_2,
            ],
            (866.025_403_784_438_6, 1000.0),
            (-4.616_193_293_956_75, -3.767_850_344_482_187_4),
        ),
        (
            [0.0, 0.0, 0.0],
            [
                0.414_840_037_039_107_05,
                -0.735_167_300_097_304_7,
                -0.536_131_312_774_241_9,
            ],
            [
                0.119_112_848_247_196_9,
                -0.540_275_439_858_399,
                0.833_015_353_080_754_3,
            ],
            (1000.0, 141.067_359_796_658_93),
            (-4.180_645_483_569_217, 8.234_684_407_467_041),
        ),
    ];
    let v = |[x, y, z]: [f64; 3]| Vec3::new(x, y, z);
    for (origin, axis, u_ref, (a, b), (t0, t1)) in rows {
        let [x, y, z] = origin;
        let centre = Point3::new(x, y, z);
        let Curve3::Ellipse(ellipse) = Curve3::Ellipse(crate::Ellipse::new(
            Frame::new(centre, v(axis), v(u_ref)),
            geom_core::Size::fixture(a),
            geom_core::Size::fixture(b),
        )) else {
            unreachable!()
        };
        let site = Site::Point(centre);
        let got = Cover::arc(
            &ellipse.frame(),
            ellipse.semi_axes(),
            ParamWindow::new(t0, t1),
        )
        .unwrap()
        .farthest_from(&site);
        let whole = Cover::piece(super::Piece::Arc(super::Arc {
            frame: ellipse.frame(),
            semi_u: ellipse.semi_u(),
            semi_v: ellipse.semi_v(),
            span: CoverSpan::Whole,
        }))
        .farthest_from(&site);
        assert!(
            got <= whole,
            "the arc over [{t0}, {t1}]: its cover reads {got}, past its whole conic's {whole}"
        );
    }
}

/// **A chain as long as the entities it joins is one node** (`Node`): a
/// hull of a hundred thousand point covers, built left to right as an
/// operand's faces are, is copied, read, joined to beside its copy and
/// dropped on a thread with a 256 KiB stack. As a left-deep tree, its clone and drop recursed once
/// per operand and overflowed a test thread's 2 MiB stack at about a
/// hundred (the `Dual<Interval>` corpus rows that filed
/// `main-red-two-dual-interval-corpus-rows-overflow-the-stack`). Its
/// support reads the greatest point's coordinate, as the fold over every
/// operand must.
#[test]
fn a_hull_of_a_hundred_thousand_covers_is_read_and_dropped_on_a_small_stack() {
    let run = std::thread::Builder::new()
        .stack_size(256 * 1024)
        .spawn(|| {
            let n = 100_000;
            let chain = (0..n)
                .map(|i| Cover::points(vec![Point3::new(f64::from(i), 0.0, 0.0)]).unwrap())
                .reduce(Cover::hull)
                .unwrap();
            let copy = chain.clone();
            let last = Cover::points(vec![Point3::new(f64::from(n), 0.0, 0.0)]).unwrap();
            let far = copy.hull(last).support(Vec3::new(1.0, 0.0, 0.0));
            let near = chain
                .meet(Cover::points(vec![Point3::new(0.5, 0.0, 0.0)]).unwrap())
                .support(Vec3::new(1.0, 0.0, 0.0));
            (far, near)
        })
        .unwrap();
    let (far, near) = run.join().expect("the chain is read on a small stack");
    assert_eq!(
        far, 100_000.0,
        "the hull's support is its greatest operand's"
    );
    assert_eq!(near, 0.5, "a meet with a point reads that point's support");
}

/// **A right operand of a hull's own kind is not spliced into its
/// chain** (`Node`): the hull's ball does not associate, so
/// `a ∪ (b ∪ c)` and `(a ∪ b) ∪ c` read two balls, and a chain read as
/// the left-deep form must keep the right one nested. Unit spheres, `a`
/// at the origin and `b`, `c` at 10 along x: `b ∪ c` is `c`'s own ball,
/// so `a ∪ (b ∪ c)` reads the exact `(5, 6)`, while `(a ∪ b) ∪ c` hulls
/// `(5, 6)` with `c` to `(7.5, 8.5)` and narrows only to its box's ball,
/// `√38`.
#[test]
fn a_hull_folded_on_the_right_reads_another_ball_than_on_the_left() {
    let at = |x: f64| {
        Cover::sphere(
            &Frame::new(Point3::new(x, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
            1.0,
        )
        .unwrap()
    };
    let left = at(0.0).hull(at(10.0)).hull(at(10.0));
    let right = at(0.0).hull(at(10.0).hull(at(10.0)));
    assert!(
        matches!(&right.0, super::Node::Hull(chain) if chain.0.rest.len() == 1 && matches!(chain.0.rest[0], super::Node::Hull(_))),
        "the right operand stays one, nested"
    );
    assert!(
        matches!(&left.0, super::Node::Hull(chain) if chain.0.rest.len() == 2),
        "the left fold is one chain"
    );
    let read = |x: &Cover<f64>| {
        let (o, r) = x.ball();
        (o.x, o.y, o.z, r)
    };
    assert_eq!(read(&left), (5.0, 0.0, 0.0, 38.0_f64.sqrt()));
    assert_eq!(read(&right), (5.0, 0.0, 0.0, 6.0));
}

/// **A chain joined to is read as one built afresh, and its copy as it
/// was** (`Chain`): a hull's and a meet's copies share their operands and
/// their extent once read, so each is read, copied, joined to and read
/// again, beside the same chains built with no reading between. Red where
/// a join keeps the extent read before it, where it reaches the copy, and
/// where a copy does not hold what the chain it was made from has read.
#[test]
fn a_joined_chain_drops_its_extent_and_leaves_its_copy() {
    type Join = fn(Cover<f64>, Cover<f64>) -> Cover<f64>;
    let at = |x: f64, r: f64| {
        let about = Frame::new(Point3::new(x, 0.3, -0.1), Vec3::unit_z(), Vec3::unit_x());
        Cover::sphere(&about, r).unwrap()
    };
    let text = |x: &Cover<f64>| format!("{:?}", x.extent());
    for join in [Cover::hull as Join, Cover::meet as Join] {
        let two = || join(at(0.0, 1.0), at(0.7, 0.9));
        let three = || join(two(), at(1.1, 0.4));
        let read = two();
        assert_eq!(text(&read), text(&two()));
        let copy = read.clone();
        assert!(std::sync::Arc::ptr_eq(&chain(&read).0, &chain(&copy).0));
        assert!(chain(&copy).0.extent.get().is_some(), "read by the first");
        let joined = join(read, at(1.1, 0.4));
        assert_eq!(text(&joined), text(&three()), "the extent of all three");
        assert_ne!(text(&joined), text(&copy), "the third narrows or widens it");
        assert_eq!(text(&copy), text(&two()), "the copy is of two");
        assert_eq!(format!("{copy:?}"), format!("{:?}", two()));
        // No copy stands: the chain is joined to in place.
        let alone = two();
        let _ = alone.extent();
        assert_eq!(text(&join(alone, at(1.1, 0.4))), text(&three()));
    }
}

/// The operands of a meet's or a hull's cover.
fn chain<T: Real>(cover: &Cover<T>) -> &super::Chain<T> {
    let (super::Node::Meet(chain) | super::Node::Hull(chain)) = &cover.0 else {
        panic!("a meet or a hull");
    };
    chain
}

/// A chain read inside a symbolic session keeps no extent, as a spline
/// keeps none of its readings there (`crate::memo`); one read outside
/// one does.
#[test]
fn a_session_never_fills_a_chains_extent() {
    let at =
        |x: f64| Cover::points(vec![Point3::new(x, 0.0, 0.0).map(Sym::<f64>::from_f64)]).unwrap();
    let hull = at(0.0).hull(at(1.0));
    let budget = geom_core::SymBudget {
        max_terms: 64,
        max_degree: 8,
    };
    let _ = geom_core::sym::with_session(budget, || hull.extent());
    assert!(chain(&hull).0.extent.get().is_none(), "read in a session");
    let _ = hull.extent();
    assert!(chain(&hull).0.extent.get().is_some(), "read outside one");
}

/// The curve an arc-held ellipse's stored numbers state, in
/// double-double: the oracle of [`a_far_sections_cover_holds_its_stored_arc`].
mod stored_arc {
    use geom_core::exact::Dd;
    use geom_core::{Point3, Vec3};

    /// `sin x` for `|x| ≤ 0.3`, by its series to `x²³`.
    fn sin(x: Dd) -> Dd {
        let x2 = x * x;
        let (mut term, mut sum) = (x, x);
        for k in 1..12 {
            let n = f64::from(2 * k * (2 * k + 1));
            term = term * x2 * Dd::of(-1.0 / n);
            // The reciprocal's rounding is a relative `u` of a term at
            // most `x²/6` of the sum.
            sum = sum + term;
        }
        sum
    }

    /// The point at `theta` of the ellipse held at `anchor` (its point at
    /// zero) with semi-axes `a` along `u` and `b` along `n × u`, as its
    /// three coordinates.
    pub(super) fn point(
        (anchor, n, u): (Point3<f64>, Vec3<f64>, Vec3<f64>),
        (a, b): (f64, f64),
        theta: f64,
    ) -> [Dd; 3] {
        let cross = |p: f64, q: f64, r: f64, s: f64| Dd::product(p, q) - Dd::product(r, s);
        let v = [
            cross(n.y, u.z, n.z, u.y),
            cross(n.z, u.x, n.x, u.z),
            cross(n.x, u.y, n.y, u.x),
        ];
        let half = sin(Dd::of(0.5 * theta));
        let ku = half * half * Dd::of(-2.0);
        let kv = sin(Dd::of(theta));
        let (at, u) = ([anchor.x, anchor.y, anchor.z], [u.x, u.y, u.z]);
        core::array::from_fn(|i| Dd::of(at[i]) + Dd::product(u[i], a) * ku + v[i] * Dd::of(b) * kv)
    }

    /// `p − q`, to the rounding of the difference.
    pub(super) fn from(p: [Dd; 3], q: Point3<f64>) -> Vec3<f64> {
        Vec3::new(
            (p[0].hi() - q.x) + p[0].lo(),
            (p[1].hi() - q.y) + p[1].lo(),
            (p[2].hi() - q.z) + p[2].lo(),
        )
    }
}

/// **A far section's cover holds the arc its stored numbers state.** An
/// ellipse held on its arc at its near vertex, semi-axes from 22 m to
/// 2.2e7 m, a short arc about the vertex: 65 points of the stored curve
/// in double-double (the anchor plus `u·a·(−2·sin²(θ/2)) + v·b·sin θ`,
/// `v = n × u`) against the cover's ball, its support along three
/// directions and its distance range from a point beside the arc. Each
/// holds the points to a few roundings of the points' own coordinates,
/// and the ball is of the arc's size.
///
/// Red where the cover is stated from the derived centre: the ball then
/// misses the points by a rounding of the semi-axis (`1e-10` m at
/// `2.2e6`).
#[test]
fn a_far_sections_cover_holds_its_stored_arc() {
    let n = Vec3::new(1.0, 2.0, 2.0) / 3.0;
    let toward = Vec3::new(2.0, 1.0, -2.0) / 3.0;
    let anchor = Point3::new(40.25, -7.5, 3.125);
    let u = f64::EPSILON * 0.5;
    for (a, half) in [
        (2.2e1, 1e-3),
        (2.2e2, 3.0 / 2.2e2),
        (2.2e3, 3.0 / 2.2e3),
        (2.2e4, 3.0 / 2.2e4),
        (2.2e5, 3.0 / 2.2e5),
        (2.2e6, 3.0 / 2.2e6),
        (2.2e7, 3.0 / 2.2e7),
    ] {
        let b = 0.8 * a;
        let e = crate::Ellipse::anchored(
            anchor,
            n,
            toward,
            geom_core::Size::fixture(a),
            geom_core::Size::fixture(b),
        );
        let stored = (anchor, e.axis(), e.plane_basis().0);
        let cover = Curve3::Ellipse(e)
            .cover_over(ParamWindow::new(-half, half))
            .unwrap();
        let (mid, radius) = cover.ball();
        // The points' own scale: what a rounding of a coordinate is.
        let own = 8.0 * u * (anchor - Point3::origin()).norm();
        assert!(
            radius <= 2.0 * a * half + own,
            "a {a:e}: the ball is of the arc's size, {radius:e}"
        );
        let site_at = anchor + n * 0.5 + toward * 0.25;
        let (near, far) = cover.distance_range(&Site::Point(site_at));
        let dirs = [n, toward, Vec3::new(0.6, -0.8, 0.0)];
        let supports = dirs.map(|d| cover.support(d));
        let mut worst = [0.0_f64; 4];
        for k in 0..=64 {
            let t = -half + 2.0 * half * f64::from(k) / 64.0;
            let p = stored_arc::point(stored, (a, b), t);
            worst[0] = worst[0].max(stored_arc::from(p, mid).norm() - radius);
            let d = stored_arc::from(p, site_at).norm();
            worst[1] = worst[1].max(near - d);
            worst[2] = worst[2].max(d - far);
            for (dir, sup) in dirs.iter().zip(supports) {
                let h = stored_arc::from(p, Point3::origin()).dot(*dir);
                worst[3] = worst[3].max(h - sup);
            }
        }
        // The same arc at `Interval`, every datum a point enclosure: each
        // reading is bounded and encloses the stored points.
        let ie = crate::Ellipse::anchored(
            ipt(anchor),
            ivec(n),
            ivec(toward),
            geom_core::Size::fixture(iv(a)),
            geom_core::Size::fixture(iv(b)),
        );
        let icover = Curve3::Ellipse(ie)
            .cover_over(ParamWindow::new(iv(-half), iv(half)))
            .unwrap();
        let (imid, iradius) = icover.ball();
        let (inear, ifar) = icover.distance_range(&Site::Point(ipt(site_at)));
        let isupports = dirs.map(|d| icover.support(ivec(d)));
        for x in [iradius, inear, ifar].into_iter().chain(isupports) {
            assert!(
                x.is_bounded(),
                "a {a:e}: an Interval reading is bounded: {x:?}"
            );
        }
        // An enclosure misses nothing: the bar is the rounding of the
        // oracle's own last difference.
        let exact = u * (anchor - Point3::origin()).norm();
        let m = |x: Interval| {
            0.5 * (geom_core::test_support::RawEnds::lo(x)
                + geom_core::test_support::RawEnds::hi(x))
        };
        let centre = Point3::new(m(imid.x), m(imid.y), m(imid.z));
        let spread = geom_core::test_support::RawEnds::hi((imid - ipt(centre)).norm());
        for k in 0..=64 {
            let t = -half + 2.0 * half * f64::from(k) / 64.0;
            let p = stored_arc::point(stored, (a, b), t);
            let out = stored_arc::from(p, centre).norm()
                - spread
                - geom_core::test_support::RawEnds::hi(iradius);
            let d = stored_arc::from(p, site_at).norm();
            assert!(
                out <= exact
                    && geom_core::test_support::RawEnds::lo(inear) - d <= exact
                    && d - geom_core::test_support::RawEnds::hi(ifar) <= exact,
                "a {a:e}: the Interval cover holds the stored point at {t:e}: ball {out:e}, \
                 distance {d:e} in [{inear:?}, {ifar:?}]"
            );
            for (dir, sup) in dirs.iter().zip(isupports) {
                let h = stored_arc::from(p, Point3::origin()).dot(*dir);
                assert!(
                    h - geom_core::test_support::RawEnds::hi(sup) <= exact,
                    "a {a:e}: the Interval support holds the stored point at {t:e}: {h:e} past {sup:?}"
                );
            }
        }
        for (what, w) in ["ball", "nearest", "farthest", "support"].iter().zip(worst) {
            assert!(
                w <= own,
                "a {a:e}: the cover's {what} misses a point of the stored arc by {w:e}, \
                 past {own:e}"
            );
        }
    }
}

mod cone_rows;
pub(crate) mod gauge_rows;
mod held_arc_rows;
mod held_arc_sweep;
mod range_from_rows;
mod whole_span_rows;

/// **A crest beside the anchor of a far arc-held ellipse reads at the
/// arc's scale, from both sides.** Along a direction a hair off the
/// seam the harmonic crests `1e-8` rad from the anchor, inside the
/// window: the extent's upper end is the stored curve's point there (in
/// double-double) to a few roundings of its coordinates, neither under
/// it nor over. Red where the crest is read as the difference `A − k`,
/// which is off by a rounding of the semi-axis (`2e-9` m here), and
/// where the trough takes the crest's sign.
#[test]
fn a_crest_beside_a_far_anchor_reads_at_the_arcs_scale() {
    let n = Vec3::new(1.0, 2.0, 2.0) / 3.0;
    let toward = Vec3::new(2.0, 1.0, -2.0) / 3.0;
    let anchor = Point3::new(40.25, -7.5, 3.125);
    let own = 8.0 * (f64::EPSILON * 0.5) * (anchor - Point3::origin()).norm();
    for a in [2.2e5, 2.2e6, 2.2e7] {
        let b = 0.8 * a;
        let e = crate::Ellipse::anchored(
            anchor,
            n,
            toward,
            geom_core::Size::fixture(a),
            geom_core::Size::fixture(b),
        );
        let stored = (anchor, e.axis(), e.plane_basis().0);
        for tilt in [1e-8, -3e-8, 6e-8] {
            let d = (e.plane_basis().0 + e.plane_basis().1 * tilt).normalize();
            let (p, q) = Conic::along(&e, d);
            let crest = q.atan2(p);
            let half = 3.0 / a;
            assert!(
                crest.abs() < half,
                "the crest {crest:e} is inside the window"
            );
            let window = crate::curves::boxes::ArcWindow::new(-half, half);
            let (lo, hi) = Conic::extent_along(&e, &window, Point3::origin(), d);
            let at = |t: f64| {
                stored_arc::from(stored_arc::point(stored, (a, b), t), Point3::origin()).dot(d)
            };
            let top = at(crest);
            assert!(
                (hi - top).abs() <= own,
                "a {a:e}, tilt {tilt:e}: the crest reads {hi}, the stored curve's is {top}"
            );
            // The same harmonic turned over: its trough is this crest.
            let (under, _) = Conic::extent_along(&e, &window, Point3::origin(), -d);
            assert!(
                (under + top).abs() <= own,
                "a {a:e}, tilt {tilt:e}: the trough along the reversed direction reads \
                 {under}, the stored curve's is {}",
                -top
            );
            let bottom = at(-half).min(at(half));
            assert!(
                (lo - bottom).abs() <= own,
                "a {a:e}, tilt {tilt:e}: the lower end reads {lo}, the stored curve's is {bottom}"
            );
        }
    }
}

/// **A borrowed conic reads as the conic, held on its arc too, and each
/// kind's own direction doors are the trait's.** The extent and the
/// cover of `&e` are `e`'s to the bit for an arc-held ellipse (red where
/// a forwarder falls to the centre-held default), and `axis`, `u_ref`
/// and `v_ref` read the same bits by a kind's inherent door, by the
/// trait, through a borrow and through the frame.
/// An extent, a cover's ball and the three directions, as
/// [`a_borrowed_conic_and_each_direction_door_read_the_conic`] reads them.
type ConicRead = ((f64, f64), (Point3<f64>, f64), [Vec3<f64>; 3]);

#[allow(
    clippy::needless_borrows_for_generic_args,
    reason = "the borrow is the subject: `&K` reads through the forwarders"
)]
#[test]
fn a_borrowed_conic_and_each_direction_door_read_the_conic() {
    let n = Vec3::new(1.0, 2.0, 2.0) / 3.0;
    let toward = Vec3::new(2.0, 1.0, -2.0) / 3.0;
    let anchor = Point3::new(40.25, -7.5, 3.125);
    let e = crate::Ellipse::anchored(
        anchor,
        n,
        toward,
        geom_core::Size::fixture(2.2e6),
        geom_core::Size::fixture(1.7e6),
    );
    let c = crate::Circle::new(Frame::new(anchor, n, toward), geom_core::Size::fixture(0.7));
    let window = crate::curves::boxes::ArcWindow::new(-0.2, 0.9);
    let d = Vec3::new(0.3, -0.5, 0.8);
    let o = Point3::new(1.0, 2.0, 3.0);
    fn through<K: Conic<f64>>(
        k: K,
        w: &crate::curves::boxes::ArcWindow<f64>,
        o: Point3<f64>,
        d: Vec3<f64>,
    ) -> ConicRead {
        (
            k.extent_along(w, o, d),
            k.cover_over(ParamWindow::new(-0.2, 0.9).into())
                .unwrap()
                .ball(),
            [k.axis(), k.plane_basis().0, k.plane_basis().1],
        )
    }
    let bits = |((lo, hi), (m, r), dirs): ConicRead| {
        let mut out = vec![lo, hi, m.x, m.y, m.z, r];
        out.extend(dirs.iter().flat_map(|v| [v.x, v.y, v.z]));
        out.into_iter().map(f64::to_bits).collect::<Vec<_>>()
    };
    assert_eq!(
        bits(through(&e, &window, o, d)),
        bits(through(e, &window, o, d)),
        "an ellipse, borrowed"
    );
    assert_eq!(
        bits(through(&c, &window, o, d)),
        bits(through(c, &window, o, d)),
        "a circle, borrowed"
    );
    let same = |a: Vec3<f64>, b: Vec3<f64>, what: &str| {
        assert_eq!(
            [a.x, a.y, a.z].map(f64::to_bits),
            [b.x, b.y, b.z].map(f64::to_bits),
            "{what}"
        );
    };
    let (fe, fc) = (Conic::frame(&e), Conic::frame(&c));
    same(e.axis(), Conic::axis(&e), "ellipse axis");
    same(e.plane_basis().0, Conic::plane_basis(&e).0, "ellipse û");
    same(e.plane_basis().1, Conic::plane_basis(&e).1, "ellipse v̂");
    same(e.axis(), fe.axis(), "ellipse axis by the frame");
    same(e.plane_basis().0, fe.u_ref(), "ellipse û by the frame");
    same(e.plane_basis().1, fe.v_ref(), "ellipse v̂ by the frame");
    same(e.axis_unit().get(), e.axis(), "ellipse axis as a unit");
    same(
        Conic::axis_unit(&e).get(),
        fe.axis_unit().get(),
        "ellipse axis as a unit, by the frame",
    );
    same(c.axis_unit().get(), c.axis(), "circle axis as a unit");
    same(
        Conic::axis_unit(&c).get(),
        fc.axis_unit().get(),
        "circle axis as a unit, by the frame",
    );
    same(
        Conic::axis_unit(&&e).get(),
        e.axis(),
        "a borrowed ellipse's axis as a unit",
    );
    same(c.axis(), Conic::axis(&c), "circle axis");
    same(c.u_ref(), Conic::plane_basis(&c).0, "circle u_ref");
    same(c.v_ref(), Conic::plane_basis(&c).1, "circle v_ref");
    same(c.axis(), fc.axis(), "circle axis by the frame");
    same(c.u_ref(), fc.u_ref(), "circle u_ref by the frame");
    same(c.v_ref(), fc.v_ref(), "circle v_ref by the frame");
}

/// **A centre-held arc's farthest distance holds the crest of a piece.**
/// An ellipse held at its centre, read from a point 50 m off along the
/// inward normal at the middle of the window's first quarter: the
/// farthest point of the arc from there is that middle, between the
/// piece's ends, and the cover's farthest distance is at least its
/// distance and within the piece's bulge of it. The mean-circle bound is
/// looser by the semi-axes' difference, so the four-piece bound is the
/// one read. Red where a piece's bulge is dropped or halved.
#[test]
fn a_centre_held_arcs_farthest_distance_holds_a_pieces_crest() {
    let (a, b) = (1.0, 0.4);
    let frame = Frame::new(Point3::new(0.5, -1.0, 2.0), Vec3::unit_z(), Vec3::unit_x());
    let e = crate::Ellipse::new(
        frame,
        geom_core::Size::fixture(a),
        geom_core::Size::fixture(b),
    );
    for (lo, hi) in [(0.2, 1.8), (2.0, 3.2), (-1.0, -0.2)] {
        let quarter = (hi - lo) / 4.0;
        let t = lo + 0.5 * quarter;
        let p = Conic::point_at(&e, t);
        // The outward normal of `(a·cos, b·sin)` is along `(cos/a, sin/b)`.
        let (s, c) = t.sin_cos();
        let out = (e.plane_basis().0 * (c / a) + e.plane_basis().1 * (s / b)).normalize();
        let site = p - out * 50.0;
        let far = Curve3::Ellipse(e)
            .cover_over(ParamWindow::new(lo, hi))
            .unwrap()
            .farthest_from(&Site::Point(site));
        let bulge = a * (1.0 - (0.5 * quarter).cos());
        assert!(
            far >= 50.0 - 1e-12 && far <= 50.0 + bulge,
            "window [{lo}, {hi}]: the farthest distance {far} against the crest's 50, \
             a bulge of {bulge}"
        );
    }
}

/// One piece's readings as bits: its range along each direction and
/// its nearest from each site, `None` for a piece with no cover.
type PieceBits = Option<Vec<(u64, u64, u8)>>;

/// **A curve's pieces read each piece as its own cover does, bit for
/// bit** ([`super::Pieced`]): the range along a direction and the
/// nearest from a point and from a line, over a line, a circle, an
/// ellipse held at its centre and one held on its arc, a spiric oval
/// and a rational spline, at `f64` and at `Interval`, with a reversed
/// window, a whole turn and a window with an end that is no number
/// among them. A
/// shared term taken from the wrong piece, or a far side read for a
/// near one, moves a value.
#[test]
fn a_curves_pieces_read_as_each_pieces_cover_does() {
    fn readings<T: geom_core::spline::SpanLocate>(
        curve: &Curve3<T>,
        windows: &[ParamWindow<T>],
        dirs: &[Vec3<T>],
        sites: &[Site<T>],
        bits: fn(T) -> (u64, u64, u8),
    ) -> (Vec<PieceBits>, Vec<PieceBits>) {
        let pieces = curve.pieces_over(windows);
        let along: Vec<_> = dirs
            .iter()
            .map(|&d| pieces.range_along(Point3::origin(), d))
            .collect();
        let near: Vec<_> = sites.iter().map(|s| pieces.nearest_from(s)).collect();
        let pieced = (0..windows.len())
            .map(|k| {
                let mut row = Vec::new();
                for a in &along {
                    let (lo, hi) = a[k]?;
                    row.extend([bits(lo), bits(hi)]);
                }
                for n in &near {
                    row.push(bits(n[k]?));
                }
                Some(row)
            })
            .collect();
        let covered = windows
            .iter()
            .map(|&w| {
                let cover = curve.cover_over(w).ok()?;
                let mut row = Vec::new();
                for &d in dirs {
                    let (lo, hi) = cover.range_along(Point3::origin(), d);
                    row.extend([bits(lo), bits(hi)]);
                }
                for s in sites {
                    row.push(bits(cover.nearest_from(s)));
                }
                Some(row)
            })
            .collect();
        (pieced, covered)
    }
    let center = Point3::new(0.3, -0.2, 0.1);
    let axis = Vec3::new(0.1, 0.2, 1.0);
    let u_ref = Vec3::new(1.0, 0.3, 0.0);
    let knots =
        KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 2.0, 3.0, 3.0, 3.0, 3.0], 3).unwrap();
    let control = vec![
        Point3::new(0.0, 0.0, 0.0),
        Point3::new(2.0, 1.0, 0.5),
        Point3::new(1.0, -2.0, 1.0),
        Point3::new(0.5, 0.5, 2.0),
        Point3::new(-1.0, 1.5, 2.5),
        Point3::new(-2.0, 0.0, 1.0),
    ];
    let weights = vec![1.0, 2.0, 0.5, 1.0, 3.0, 1.0];
    let curves = [
        Curve3::line(center, UnitVec3::along(Vec3::new(1.0, 2.0, -0.5))),
        Curve3::circle(center, axis, geom_core::Size::fixture(2.0), u_ref),
        Curve3::ellipse(
            center,
            axis,
            geom_core::Size::fixture(3.0),
            geom_core::Size::fixture(1.0),
            u_ref,
        )
        .unwrap(),
        Curve3::ellipse_anchored(
            center,
            axis,
            u_ref,
            (geom_core::Size::fixture(3.0), geom_core::Size::fixture(1.0)),
        )
        .unwrap(),
        Curve3::spiric(
            Point3::origin(),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
            crate::RingTorus::fixture(2.0, 0.5, geom_core::Tol::witness()),
            0.3,
            band(),
        )
        .unwrap(),
        Curve3::Nurbs(Arc::new(NurbsCurve3::new(knots, control, weights).unwrap())),
    ];
    let windows = [
        (0.0, TAU),
        (0.2, 1.9),
        (2.5, 0.75),
        (1.0, 1.25),
        (0.5, f64::NAN),
    ];
    let dirs = [Vec3::new(0.3, -0.5, 0.8), Vec3::new(-2.0, 0.1, 0.0)];
    let sites = [
        Site::Point(Point3::new(3.2, 0.1, -0.4)),
        Site::Point(center),
        Site::Line(Line {
            origin: Point3::new(0.2, 0.1, 0.0),
            dir: UnitVec3::along(Vec3::new(0.1, -0.3, 1.0)),
        }),
    ];
    for (index, curve) in curves.iter().enumerate() {
        let at_f64 = readings(
            curve,
            &windows.map(|(lo, hi)| ParamWindow::new(lo, hi)),
            &dirs,
            &sites,
            |x| (x.to_bits(), 0, 0),
        );
        assert_eq!(at_f64.0, at_f64.1, "f64, curve {index}");
        // A window with an end that is no number has no cover, but for
        // the spline's, which its whole net still holds.
        assert!(
            at_f64.0[..4].iter().all(Option::is_some) && at_f64.0[4].is_some() == (index == 5),
            "curve {index}: {:?}",
            at_f64.0.iter().map(Option::is_some).collect::<Vec<_>>()
        );
        let at_iv = readings(
            &curve.fixture_at(geom_core::lift::Stated(iv)),
            &windows.map(|(lo, hi)| ParamWindow::new(iv(lo), iv(hi))),
            &dirs.map(ivec),
            &sites.map(|s| lift_site(&s)),
            |x| {
                (
                    x.lo().to_bits(),
                    x.hi().to_bits(),
                    u8::from(x.is_certified()),
                )
            },
        );
        assert_eq!(at_iv.0, at_iv.1, "Interval, curve {index}");
    }
}

/// **A region widened by a length moves every bound out by it**
/// ([`Cover::within`]): the segment from `(0, 0, 0)` to `(1, 0, 0)`
/// widened by `0.25` supports `x` to `1.25` and `−x` to `0.25`, `y` to
/// `0.25` and `(1, 1, 0)` to `1 + 0.25·√2`; its nearest from `(3, 0, 0)`
/// is `1.75` and its farthest `3.25`, from a point on it zero, never
/// below; its ball's radius and its box's sides move out by the pad; its
/// range about a circle about its axis moves out by the pad either way,
/// floored at zero; and it proposes the segment's sites, none. Every
/// sampled point within the pad of the segment lies in each bound. Red
/// on a widening that moves a bound in, or not at all.
#[test]
fn a_region_widened_by_a_length_moves_every_bound_out_by_it() {
    let seg = Cover::segment(Point3::origin(), Point3::new(1.0, 0.0, 0.0)).unwrap();
    let pad = 0.25;
    let wide = seg.clone().within(pad);
    let close = |a: f64, b: f64, what: &str| assert!((a - b).abs() < 1e-12, "{what}: {a} vs {b}");
    close(wide.support(Vec3::new(1.0, 0.0, 0.0)), 1.25, "support +x");
    close(wide.support(Vec3::new(-1.0, 0.0, 0.0)), 0.25, "support −x");
    close(wide.support(Vec3::new(0.0, 1.0, 0.0)), 0.25, "support +y");
    close(
        wide.support(Vec3::new(1.0, 1.0, 0.0)),
        1.0 + pad * 2f64.sqrt(),
        "support along an unnormalised direction",
    );
    let corner = wide.support_point_from(Point3::origin(), Vec3::new(1.0, 1.0, 0.0));
    let out = pad / 2f64.sqrt();
    let off = (corner - Vec3::new(1.0 + out, out, 0.0)).norm();
    close(off, 0.0, "the point it is read at, past the segment's end");
    let far = Site::Point(Point3::new(3.0, 0.0, 0.0));
    close(wide.nearest_from(&far), 1.75, "nearest");
    close(wide.farthest_from(&far), 3.25, "farthest");
    close(
        wide.nearest_from(&Site::Point(Point3::new(0.5, 0.1, 0.0))),
        0.0,
        "nearest from inside, floored",
    );
    let (c, r) = seg.ball();
    let (cw, rw) = wide.ball();
    close((cw - c).norm(), 0.0, "ball centre");
    close(rw, r + pad, "ball radius");
    let (lo, hi) = wide.box_in(&BoxAxes::World);
    close(lo.y, -pad, "box low");
    close(hi.x, 1.0 + pad, "box high");
    let core = Core {
        axis: Line {
            origin: Point3::new(0.5, 0.0, 0.0),
            dir: UnitVec3::along(Vec3::new(1.0, 0.0, 0.0)),
        },
        radius: 2.0,
    };
    let (near, far_c) = seg.range_about(&Around::Circle(core));
    let (wn, wf) = wide.range_about(&Around::Circle(core));
    close(wn, (near - pad).max(0.0), "circle range near");
    close(wf, far_c + pad, "circle range far");
    let mut rng = Rng::from_seed(0x5eed_0f0a_1d00);
    for _ in 0..200 {
        let t = rng.unit();
        let dir = Vec3::new(rng.unit() - 0.5, rng.unit() - 0.5, rng.unit() - 0.5).normalize();
        let q = Point3::new(t, 0.0, 0.0) + dir * (pad * rng.unit());
        for e in [
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.3, -0.7, 0.2),
            Vec3::new(0.0, 0.0, -1.0),
        ] {
            assert!(
                (q - Point3::origin()).dot(e) <= wide.support(e) + 1e-12,
                "{q:?} along {e:?}"
            );
        }
        assert!((q - far_point()).norm() <= wide.farthest_from(&Site::Point(far_point())) + 1e-12);
        assert!((q - far_point()).norm() >= wide.nearest_from(&Site::Point(far_point())) - 1e-12);
    }
}

fn far_point() -> Point3<f64> {
    Point3::new(3.0, -1.0, 0.5)
}

/// **A widened region's other bounds move out by the pad too**
/// ([`Cover::within`]): the segment from `(1, 0, 2)` to `(1, 0, 3)`
/// widened by `0.25` is `0.75` from the `z` axis at its nearest and `1.25`
/// at its farthest; its range off a line of the cone of slope `0.5` about
/// `z` (the measure with a sign, [`Around::Meridian`]) moves out by the
/// pad either way; the cone over it ([`Cover::cone`], read off its feet
/// on the rulings) reaches past the cone over the segment both ways along
/// the axis; and a widened cone proposes the cone's sites, its axis and its
/// two lines. Red on a widening that leaves any of these as the region's.
#[test]
fn a_widened_region_reads_its_line_meridian_feet_and_sites_out_by_the_pad() {
    let seg = Cover::segment(Point3::new(1.0, 0.0, 2.0), Point3::new(1.0, 0.0, 3.0)).unwrap();
    let pad = 0.25;
    let wide = seg.clone().within(pad);
    let close = |a: f64, b: f64, what: &str| assert!((a - b).abs() < 1e-12, "{what}: {a} vs {b}");
    let z = Line {
        origin: Point3::origin(),
        dir: UnitVec3::along(Vec3::unit_z()),
    };
    close(
        wide.nearest_from(&Site::Line(z)),
        1.0 - pad,
        "nearest from the axis",
    );
    close(
        wide.farthest_from(&Site::Line(z)),
        1.0 + pad,
        "farthest from the axis",
    );
    let frame = Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    let slope = ConeSlope::fixture(0.5);
    let cone = Cover::cone_between(&frame, slope, ParamWindow::new(1.0, 2.0)).unwrap();
    let sites = cone.about();
    let meridians: Vec<_> = sites
        .iter()
        .filter(|s| matches!(s, Around::Meridian(_)))
        .collect();
    assert!(
        !meridians.is_empty(),
        "a cone proposes its lines: {sites:?}"
    );
    for m in meridians {
        let (lo, hi) = seg.range_about(m);
        let (wlo, whi) = wide.range_about(m);
        close(wlo, lo - pad, "meridian range low");
        close(whi, hi + pad, "meridian range high");
    }
    let along = |c: &Cover<f64>| c.range_along(Point3::origin(), Vec3::unit_z());
    let (lo, hi) = along(&Cover::cone(&frame, slope, &seg).unwrap());
    let (wlo, whi) = along(&Cover::cone(&frame, slope, &wide).unwrap());
    assert!(
        wlo < lo - 0.1 * pad && whi > hi + 0.1 * pad,
        "the cone over the widened segment, [{wlo}, {whi}], past the segment's, [{lo}, {hi}]"
    );
    let widened = cone.clone().within(pad).about();
    assert_eq!(widened.len(), sites.len(), "{widened:?} against {sites:?}");
    for (w, s) in widened.iter().zip(&sites) {
        assert_eq!(
            core::mem::discriminant(w),
            core::mem::discriminant(s),
            "{w:?} against {s:?}"
        );
    }
}

/// **A loop's cover over a window ends where the window does, motion and
/// all**: at a dual the first piece's net starts at the loop's point at the
/// window's start and the last ends at its end's, each with the tangent the
/// loop reads there, over a window inside the two turns, one whole turns
/// off, one that starts at a knot and one over the base turn. Red where the
/// view's end is a number: the piece then ends still.
#[test]
fn a_loops_cover_ends_with_its_windows_motion() {
    use crate::cover::{Node, Piece, SPLINE_PIECES};
    let points: Vec<Point3<f64>> = (0..11)
        .map(|i| {
            let a = core::f64::consts::TAU * f64::from(i) / 11.0;
            Point3::new(2.0 * a.cos(), a.sin(), 0.3 * (2.0 * a).cos())
        })
        .collect();
    let plain = crate::PeriodicNurbs3::interpolate(&points).unwrap();
    let knot = plain.turn_breaks()[4];
    let of = plain.fixture_at(Dual::constant);
    let carrier = Curve3::Periodic(std::sync::Arc::new(of.clone()));
    // The pieces are the last thing the cover is met with, hulled in order.
    fn pieces(node: &Node<Dual<f64>>) -> Vec<&[Point3<Dual<f64>>]> {
        match node {
            Node::Meet(chain) => pieces(chain.0.rest.last().unwrap()),
            Node::Hull(chain) => chain.iter().flat_map(pieces).collect(),
            Node::Piece(Piece::Net(net)) => vec![net],
            other => panic!("a loop's cover is made of nets: {other:?}"),
        }
    }
    for (a, b) in [(0.13, 0.71), (6.2, 6.9), (knot, knot + 0.3), (0.0, 1.0)] {
        let (lo, hi) = (Dual::new(a, 1.0), Dual::new(b, -0.5));
        let cover = carrier.cover_over(ParamWindow::new(lo, hi)).unwrap();
        let nets = pieces(&cover.0);
        assert!(nets.len() >= SPLINE_PIECES as usize, "{}", nets.len());
        let (first, last) = (nets[0], nets[nets.len() - 1]);
        for (p, t) in [(first[0], lo), (last[last.len() - 1], hi)] {
            let q = of.eval(t);
            for (p, q) in [(p.x, q.x), (p.y, q.y), (p.z, q.z)] {
                assert!(
                    (p.value - q.value).abs() < 1e-12 && (p.deriv - q.deriv).abs() < 1e-9,
                    "[{a}, {b}] at {t:?}: {p:?}, the loop's {q:?}"
                );
            }
            assert!(q.y.deriv.abs() + q.x.deriv.abs() > 0.1, "the end moves");
        }
    }
}

/// **An arc's farthest from a point is never short of the arc, and on a long
/// ellipse is no farther than its box**: many arcs of many ellipses, held
/// from a point of them and from their centre, against the farthest of points
/// along each, from sites in and round it.
#[test]
fn an_arcs_farthest_from_a_point_holds_it_and_is_within_its_box() {
    let rng =
        &mut fuzz::start("cover::an_arcs_farthest_from_a_point_holds_it_and_is_within_its_box");
    for _ in 0..fuzz::scaled(400) {
        let (at, axis, toward) = (point(rng, 3.0), unit(rng), unit(rng));
        let semi = (
            geom_core::Size::fixture(rng.range(0.1, 9.0)),
            geom_core::Size::fixture(1.0),
        );
        let e = if rng.range(0.0, 1.0) < 0.5 {
            crate::Ellipse::anchored(at, axis, toward, semi.0, semi.1)
        } else {
            crate::Ellipse::new(Frame::new(at, axis, toward), semi.0, semi.1)
        };
        let curve = Curve3::Ellipse(e);
        let from = rng.range(-3.0, 3.0);
        let run = rng.range(0.01, TAU);
        let cover = curve
            .cover_over(ParamWindow::new(from, from + run))
            .unwrap();
        let (centre, radius) = cover.ball();
        for reach in [0.0, 0.1, 1.0, 5.0] {
            let site = centre + unit(rng) * (reach * radius);
            let sampled = (0..=400).fold(0.0_f64, |far, k| {
                let p = curve.eval(from + run * f64::from(k) / 400.0);
                far.max(p.distance(site))
            });
            let got = cover.farthest_from(&Site::Point(site));
            let slack = 1e-13 * (1.0 + got + (site - Point3::origin()).norm());
            assert!(
                sampled <= got + slack,
                "{got} is short of {sampled}; {}",
                fuzz::replay()
            );
            let boxed = super::box_farthest(cover.box_in(&BoxAxes::World), site);
            assert!(
                got <= boxed + slack,
                "{got} is past the box's {boxed}; {}",
                fuzz::replay()
            );
        }
    }
}
