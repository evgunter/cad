//! Review probe for PR 9222 (reviewer scratch, not a suite row).
#![allow(clippy::unwrap_used, clippy::print_stdout, missing_docs)]

use geom::Curve3;
use geom_core::lift::Embed;
use geom_core::{Bounds, Interval, Point3, Real, Size, Vec3};

fn thin(p: Point3<f64>) -> Point3<Interval> {
    Point3::new(
        Interval::from_f64(p.x),
        Interval::from_f64(p.y),
        Interval::from_f64(p.z),
    )
}
fn boxed(p: Point3<f64>, r: f64) -> Point3<Interval> {
    let w = |x: f64| Interval::from_bounds(x - r, x + r);
    Point3::new(w(p.x), w(p.y), w(p.z))
}

#[test]
fn probe_near_axis_points_at_both_scalars() {
    let axes = [
        ("z", Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0)),
        (
            "tilt",
            Vec3::new(1.0, 2.0, 3.0),
            Vec3::new(2.0, -1.0, 0.0),
        ),
    ];
    let mut bad = 0;
    for (name, axis, u) in axes {
        let an = axis * (1.0 / axis.norm());
        let un = u * (1.0 / u.norm());
        for o in [0.0, 1e3, 1e6, 1e9] {
            let centre = Point3::new(o, -o, o);
            for r in [3.0, 1e-3, 1e3] {
                let c = Curve3::circle(centre, axis, Size::fixture(r), u);
                let ci: Curve3<Interval> = c.map_scalar(Embed);
                for h in [0.0, 4.0, 1e3] {
                    for rho in [
                        0.0, 1e-300, 1e-200, 1e-160, 1e-100, 1e-30, 1e-20, 1e-17, 1e-16, 1e-15,
                        1e-13, 1e-12, 1e-9, 1e-6,
                    ] {
                        let rho = if rho == 1e-6 { 1e-6 * r } else { rho };
                        let q = centre + an * h + un * rho;
                        let qi = thin(q);
                        let ef = c.equidistant(q);
                        let ei = ci.equidistant(qi);
                        let nf = c.nearest(q, 0.3);
                        let ni = ci.nearest(qi, Interval::from_f64(0.3));
                        let arc = (0.25, 2.0);
                        let df = c.distance_within(q, arc).unwrap();
                        let di = ci
                            .distance_within(qi, (Interval::from_f64(arc.0), Interval::from_f64(arc.1)))
                            .unwrap();
                        // oracle (float, rel 1e-15): angle 0 is inside neither arc (0.25,2.0) → ends,
                        // unless rho==0 (exactly on axis) → sqrt(r²+h²). Use what the stored q says.
                        let w = q - centre;
                        let hh = w.dot(an);
                        let v = w - an * hh;
                        let rr = v.norm();
                        let ends = (q - c.eval(arc.0)).norm().min((q - c.eval(arc.1)).norm());
                        let circ = (hh * hh + (rr - r) * (rr - r)).sqrt();
                        // tolerant truth range: between circ and ends
                        let (tlo, thi) = (circ.min(ends), circ.max(ends));
                        let tol = 1e-9 * (1.0 + o.abs()) ;
                        let f_ok = df >= tlo - tol && df <= thi + tol;
                        let i_ok = di.lo() <= thi + tol && di.hi() >= tlo - tol;
                        let lanes = ef == ei;
                        if !f_ok || !i_ok {
                            bad += 1;
                        }
                        println!(
                            "{name} o={o:e} r={r:e} h={h:e} rho={rho:e} | eq f64={ef} box={ei} {} | nearest f64={nf:?} box={:?} | d f64={df:e} box=[{:e},{:e}] w={:e} | circ={circ:e} ends={ends:e} {}{}",
                            if lanes { "" } else { "LANES-PART" },
                            ni.map(|t| (t.lo(), t.hi())),
                            di.lo(),
                            di.hi(),
                            di.hi() - di.lo(),
                            if f_ok { "" } else { "F64-BAD " },
                            if i_ok { "" } else { "BOX-BAD" },
                        );
                    }
                }
                // wide boxes: touching the axis at a corner / beside the axis
                for (label, off, half) in [
                    ("touch-corner", 1e-3, 1e-3),
                    ("beside", 2.5e-3, 1e-3),
                    ("astride", 0.0, 1e-3),
                ] {
                    let q = centre + an * 4.0 + un * off;
                    let qi = boxed(q, half);
                    let d = ci
                        .distance_within(qi, (Interval::from_f64(0.25), Interval::from_f64(2.0)))
                        .unwrap();
                    println!(
                        "{name} o={o:e} r={r:e} WIDE {label}: eq={} nearest={:?} d=[{:e},{:e}]",
                        ci.equidistant(qi),
                        ci.nearest(qi, Interval::from_f64(0.3)).map(|t| (t.lo(), t.hi())),
                        d.lo(),
                        d.hi()
                    );
                }
            }
        }
    }
    println!("BAD={bad}");
}
