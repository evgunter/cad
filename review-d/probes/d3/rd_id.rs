/// Reviewer probe: the two forms of `E` over random cells, against an enclosure of `E` at angles in each.
#[test]
fn rd_id() {
    use geom_core::{Bounds as _, Interval, Real, Vec3 as V};
    let mut z = 88_172_645_463_325_252u64;
    let mut next = move || {
        z ^= z << 13;
        z ^= z >> 7;
        z ^= z << 17;
        (z >> 11) as f64 / (1u64 << 53) as f64
    };
    let lift = |x: f64| <Interval as Real>::from_f64(x);
    let lv = |v: V<f64>| V::new(lift(v.x), lift(v.y), lift(v.z));
    for place in 0..8 {
        for oval in [false, true] {
            let mut c = [0usize; 7];
            for _ in 0..1500 {
                let mut unit = || loop {
                    let v = V::new(2.0 * next() - 1.0, 2.0 * next() - 1.0, 2.0 * next() - 1.0);
                    let n = v.norm();
                    if n > 0.1 && n < 1.0 {
                        break v / n;
                    }
                };
                let (d, uu, ax0, e, o) = (unit(), unit(), unit(), unit(), unit());
                let mut num = |a: f64, b: f64| a + (b - a) * next();
                let long = d.cross(uu).cross(d).normalize();
                let big = 10f64.powf(num(-2.0, 1.0));
                let ratio = if oval {
                    [1.0, 1.5, 8.0, 40.0][num(0.0, 4.0) as usize]
                } else {
                    1.0
                };
                let half = num(0.02, 1.5);
                let across = e.cross(d).normalize();
                let at = Point3::origin() + o * num(0.0, 5.0);
                // near, far, inside, on the axis, a ruling along the axis, all but along it, very far, along the axis itself
                let (ax, off) = match place {
                    0 => (ax0, e * (big * 2.0)),
                    1 => (ax0, e * (big * 40.0)),
                    2 => (ax0, across * (big * 0.3 / ratio)),
                    3 => (ax0, d * (big * num(-3.0, 3.0))),
                    4 => (d * half.cos() + across * half.sin(), e * (big * 3.0)),
                    5 => (
                        d * (half + 1e-7).cos() + across * (half + 1e-7).sin(),
                        e * (big * 3.0),
                    ),
                    6 => (ax0, e * (big * 1e5)),
                    _ => (d, e * (big * 2.0)),
                };
                let frame = geom::Frame::new(at, d, long);
                let apex = at + off;
                let ax = ax.normalize();
                let n = ax.cross(uu).normalize();
                let m = ax.cross(n);
                let partner = if oval {
                    super::Form::elliptic(
                        at,
                        &frame,
                        geom::SectionAxes::fixture(big, big / ratio, Tol::witness()),
                    )
                } else {
                    super::Form::cylinder(
                        geom::Line {
                            origin: at,
                            dir: frame.axis_unit(),
                        },
                        big,
                    )
                };
                let lever = ExtentBall::fixture(at, 4.0 * big).lever_from(apex);
                let cone = super::RuledCone {
                    apex,
                    axis: ax,
                    n,
                    m,
                    sc: half.sin_cos(),
                    partner,
                    lever,
                };
                for k in 0..40 {
                    let width = 10f64.powf(-1.3 - 0.25 * f64::from(k));
                    let lo = if place == 4 || place == 5 {
                        let z = d.dot(m).atan2(d.dot(n)).rem_euclid(core::f64::consts::TAU);
                        (z - width * num(0.0, 1.0)).clamp(0.0, 6.2)
                    } else {
                        num(0.0, 6.2)
                    };
                    let cell = Cell::<f64>::new(lo, lo + width);
                    let q = cone.quadratic(&cell);
                    let r = match partner.kind {
                        super::FormKind::Cylinder(r) => r,
                        super::FormKind::Elliptic(o) => o.least,
                        _ => unreachable!(),
                    };
                    let (delta, _) = cone.axis_distance(&cell);
                    let room = delta.square().from(r * r);
                    let charge = geom_core::rounding_charge(4.0 * (4.0 * r * r + room.size()));
                    let two = q.p2.times(room).scale(4.0).widen(charge);
                    let one =
                        q.p1.square()
                            .plus(q.p2.times(q.p0).scale(-4.0))
                            .widen(cone.charges().3);
                    c[0] += 1;
                    if two.lo > one.hi || one.lo > two.hi {
                        c[1] += 1;
                    }
                    if q.e.hi - q.e.lo < 0.5 * (one.hi - one.lo) {
                        c[2] += 1;
                    }
                    for s in 0..5 {
                        let phi = (lo + width * f64::from(s) / 4.0).min(lo + width);
                        let (sp, cp) = Real::sin_cos(lift(phi));
                        let v =
                            lv(ax) * lift(cone.sc.1) + (lv(n) * cp + lv(m) * sp) * lift(cone.sc.0);
                        let u = V::new(
                            lift(apex.x) - lift(at.x),
                            lift(apex.y) - lift(at.y),
                            lift(apex.z) - lift(at.z),
                        );
                        let (v, u) = match partner.oval() {
                            Some(o) => {
                                let sh = |w: V<Interval>| {
                                    let f = |e: V<f64>, a: f64| {
                                        lv(e) * (lv(e).dot(w) * lift(o.least) / lift(a))
                                    };
                                    f(o.dirs.0, o.semi.0) + f(o.dirs.1, o.semi.1)
                                };
                                (sh(v), sh(u))
                            }
                            None => (v, u),
                        };
                        let (w, x) = (v.cross(lv(d)), u.cross(lv(d)));
                        let e = (w.norm_squared() * lift(r).powi(2) - w.cross(x).norm_squared())
                            * lift(4.0);
                        let Some(e) = e.ends() else {
                            c[6] += 1;
                            continue;
                        };
                        c[3] += 1;
                        if e.lo() > q.e.hi || e.hi() < q.e.lo {
                            c[4] += 1;
                            if c[4] < 3 {
                                println!(
                                    "  OUT place {place} oval {oval} big {big:e} ratio {ratio} half {half} width {width:e} e {:e} {:e} in {:e} {:e}; one {:e} {:e} two {:e} {:e}",
                                    e.lo(),
                                    e.hi(),
                                    q.e.lo,
                                    q.e.hi,
                                    one.lo,
                                    one.hi,
                                    two.lo,
                                    two.hi
                                );
                            }
                        }
                        if e.lo() > two.hi || e.hi() < two.lo {
                            c[5] += 1;
                        }
                    }
                }
            }
            println!(
                "place {place} oval {oval}: cells {} forms-disjoint {} halved {} | samples {} E-outside {} outside-second {} unread {}",
                c[0], c[1], c[2], c[3], c[4], c[5], c[6]
            );
        }
    }
}
