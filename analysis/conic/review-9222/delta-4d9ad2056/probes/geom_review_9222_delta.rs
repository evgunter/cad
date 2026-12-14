//! Delta-review probe for PR 9222 at 4d9ad2056 (reviewer scratch, not a suite row).
#![allow(clippy::unwrap_used, clippy::print_stdout, missing_docs)]

use geom::{Curve3, Nearest};
use geom_core::lift::Embed;
use geom_core::{Bounds, Interval, Point3, Real, Size, Vec3};

struct Lcg(u64);
impl Lcg {
    fn unit(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 11) as f64) / ((1u64 << 53) as f64)
    }
}

/// Claim (a): Every's clearance against sampled members of the box.
#[test]
fn every_clearance_is_a_lower_bound_over_the_box() {
    let axes = [
        ("z", Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0)),
        ("tilt", Vec3::new(1.0, 2.0, 3.0), Vec3::new(2.0, -1.0, 0.0)),
    ];
    let mut rng = Lcg(0x9222);
    let (mut every, mut at, mut low_bad, mut hi_bad, mut worst_w) = (0, 0, 0, 0, 0.0f64);
    for (name, axis, u) in axes {
        let an = axis * (1.0 / axis.norm());
        let un = u * (1.0 / u.norm());
        for o in [0.0, 1e3, 1e6, 1e9] {
            let centre = Point3::new(o, -o, o);
            for r in [3.0, 1e-3, 1e3] {
                let c = Curve3::circle(centre, axis, Size::fixture(r), u);
                let ci: Curve3<Interval> = c.map_scalar(Embed);
                for h in [0.0, 4.0, 1e3] {
                    for half in [0.0, 1e-12, 1e-6, 1e-3, 0.5 * r, r, 2.0 * r] {
                        for off in [0.0, 0.5, 1.0] {
                            let q = centre + an * h + un * (off * half);
                            let w = |x: f64| Interval::from_bounds(x - half, x + half);
                            let qi = Point3::new(w(q.x), w(q.y), w(q.z));
                            match ci.nearest(qi, Interval::from_f64(0.3)) {
                                Nearest::Every { clearance: d } => {
                                    every += 1;
                                    // members: corners and random interior points
                                    let mut least = f64::INFINITY;
                                    let mut most = 0.0f64;
                                    for k in 0..264 {
                                        let s = |i: u32, rng: &mut Lcg| if k < 8 { if (k >> i) & 1 == 0 { -1.0 } else { 1.0 } } else { 2.0 * rng.unit() - 1.0 };
                                        let m = Point3::new(q.x + half * s(0, &mut rng), q.y + half * s(1, &mut rng), q.z + half * s(2, &mut rng));
                                        let wv = m - centre;
                                        let hh = wv.dot(an);
                                        let rho = (wv - an * hh).norm();
                                        let d_true = (hh * hh + (rho - r) * (rho - r)).sqrt();
                                        least = least.min(d_true);
                                        most = most.max(d_true);
                                    }
                                    let slack = 1e-9 * (1.0 + o) + 1e-12 * least;
                                    let lower_ok = d.lo() <= least + slack;
                                    let hi_ok = d.hi() >= most - slack;
                                    let width = d.hi() - d.lo();
                                    let rel = if half > 0.0 { width / half } else { width };
                                    if half > 0.0 { worst_w = worst_w.max(rel); }
                                    if !lower_ok { low_bad += 1; }
                                    if !hi_ok { hi_bad += 1; }
                                    if !lower_ok || !hi_ok || (half > 0.0 && rel > 6.0) {
                                        println!("{name} o={o:e} r={r:e} h={h:e} half={half:e} off={off}: d=[{:e},{:e}] members=[{least:e},{most:e}] width/half={rel:.3} {}{}", d.lo(), d.hi(), if lower_ok {""} else {"LOW-BAD "}, if hi_ok {""} else {"HI-BELOW-MEMBER"});
                                    }
                                }
                                Nearest::At(_) => at += 1,
                                Nearest::Unread => unreachable!(),
                            }
                        }
                    }
                    // f64 on the z frame: clearance against the float formula
                    if name == "z" {
                        let q = centre + an * h;
                        if let Nearest::Every { clearance } = c.nearest(q, 0.3) {
                            let truth = r.hypot(h);
                            let rel = (clearance - truth).abs() / truth.max(1e-300);
                            if rel > 4e-16 { println!("F64 z o={o:e} r={r:e} h={h:e}: {clearance:e} vs {truth:e} rel={rel:e}"); }
                        } else { println!("F64 z o={o:e} r={r:e} h={h:e}: NOT EVERY"); }
                    }
                }
            }
        }
    }
    println!("EVERY={every} AT={at} LOW_BAD={low_bad} HI_BELOW={hi_bad} WORST_WIDTH_OVER_HALF={worst_w}");
}

/// Claim (e): the point-scalar rule, underflow and signed zero.
#[test]
fn undirected_rule_cases() {
    for (y, x) in [(0.0, 0.0), (-0.0, 0.0), (1e-170, 0.0), (5e-324, 0.0), (0.0, -5e-324), (1e-300, 1e-300)] {
        let a = geom::Azimuth::of(y, x);
        println!("of({y:e},{x:e}): undirected={} near(0.3)={:e} principal_in={:e} length={:e}", a.is_undirected(), a.near(0.3), a.principal_in(geom::Window::Angle, geom_core::Band::least()), a.length());
    }
    let c = Curve3::circle(Point3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0), Size::fixture(3.0), Vec3::new(1.0, 0.0, 0.0));
    for rho in [0.0, 5e-324, 1e-300, 1e-200, 1e-170, 1e-160] {
        println!("rho={rho:e}: {:?} foot.nearest={:?}", c.nearest(Point3::new(rho, 0.0, 4.0), 0.3), c.foot(Point3::new(rho, 0.0, 4.0), 0.3).nearest());
    }
}
