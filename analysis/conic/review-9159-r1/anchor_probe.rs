
    // ===== review-9159-r1 probe (not part of the PR): the cylinder's anchored mint =====
    fn r9159_h(x: f64) -> String { format!("{:016x}", x.to_bits()) }
    fn r9159_surfaces<T: geom_core::Decide>(q: Point3<f64>, n: Vec3<f64>, o: Point3<f64>, a: Vec3<f64>, r: f64) -> (Surface<T>, Surface<T>) {
        let l = |x: f64| T::from_f64(x);
        let lp = |p: Point3<f64>| Point3::new(l(p.x), l(p.y), l(p.z));
        let lv = |p: Vec3<f64>| Vec3::new(l(p.x), l(p.y), l(p.z));
        let uref = |n: Vec3<f64>| { let u = if n.x.abs() < 0.9 { Vec3::unit_x() } else { Vec3::unit_y() }; (u - n * u.dot(n)).normalize() };
        (
            Surface::Plane { frame: geom::Frame::new(lp(q), lv(n), lv(uref(n))) },
            Surface::Cylinder { frame: geom::Frame::new(lp(o), lv(a), lv(uref(a))), radius: geom::Radius::<T>::fixture(r, geom_core::Tol::witness()) },
        )
    }
    #[test]
    fn review_9159_r1_anchor_dump() {
        use std::fmt::Write as _;
        use geom_core::Interval;
        let mut out = String::new();
        let h = r9159_h;
        let axis = Vec3::new(1.0, 2.0, 2.0).normalize();
        let side0 = { let s = Vec3::new(0.3, -0.5, 0.2); (s - axis * s.dot(axis)).normalize() };
        let mut id = 0;
        let mut refused = std::collections::BTreeMap::<String, usize>::new();
        for r in [1e-2, 1.0, 1.7, 1e3, 1e6] {
            for tilt in [1e-1, 1e-2, 1e-3, 1e-5, 1e-7, 1e-9] {
                for csign in [1.0, -1.0] {
                    for off in [0.0, 0.4, 0.93] {
                        // plane nearly along the axis: normal = side + axis*tilt
                        let n = (side0 + axis * (csign * tilt)).normalize();
                        let o = Point3::new(0.3, -0.2, 0.1);
                        let q = o + side0 * (off * r);
                        let c = axis.dot(n);
                        let s = axis.cross(n).norm();
                        // the axis meets the plane at o + axis*lam0
                        let lam0 = (q - o).dot(n) / c;
                        for xi in [0.0, 0.3, -0.3, 0.9, -0.9, 1.0 - 0.5 * c.abs(), -(1.0 - 0.5 * c.abs()), (1.0 - 0.5 * c.abs()) * (1.0 + 1e-12), 1.0, -1.0, 1.5, -1.5, 50.0] {
                            let pivot = o + axis * (lam0 + xi * r * s / c);
                            for lane in ["f64", "iv"] {
                                id += 1;
                                let tag = format!("S{id}");
                                if lane == "f64" {
                                    let (pl, cy) = r9159_surfaces::<f64>(q, n, o, axis, r);
                                    let reach = Reach::Measured { at: pivot, lever: r };
                                    match plane_cylinder_section(&pl, &cy, &reach, band()) {
                                        Ok(PlaneCylinderSection::TiltedEllipse(cv)) => {
                                            let (Surface::Plane { frame: pf }, Surface::Cylinder { frame: cf, radius }) = (&pl, &cy) else { panic!() };
                                            let e = cv.as_ellipse().unwrap();
                                            let k = cv.conic().unwrap();
                                            let d = |x| cv.data().named(x);
                                            let (Some(geom::DatumValue::Point(an)), Some(geom::DatumValue::Direction(ph))) = (d(geom::CurveDatum::Anchor), d(geom::CurveDatum::Phase)) else { panic!("not anchored {cv:?}") };
                                            let (bu, bv) = k.plane_basis();
                                            let (sa, sb) = k.semi_axes();
                                            let v3 = |v: Vec3<f64>| format!("{} {} {}", h(v.x), h(v.y), h(v.z));
                                            let p3 = |v: Point3<f64>| format!("{} {} {}", h(v.x), h(v.y), h(v.z));
                                            writeln!(out, "{tag} POSE {} {} {} {} {} {} {} {} {} {}", h(r), h(tilt), h(csign), h(off), h(xi), p3(pf.origin()), v3(pf.axis()), p3(cf.origin()), v3(cf.axis()), h(radius.get())).unwrap();
                                            writeln!(out, "{tag} PIVOT {}", p3(pivot)).unwrap();
                                            writeln!(out, "{tag} STORED {} {} {} {} {} {} {} {}", p3(an), v3(e.axis()), v3(bu), v3(bv), h(sa), h(sb), h(ph.x), h(ph.y)).unwrap();
                                            let th0 = ph.y.atan2(ph.x);
                                            for t in [0.0, 1e-9, -1e-9, 1e-6, -1e-6, 1e-3, -1e-3, 0.1, -0.1, -2.0 * th0, -2.0 * th0 + 1e-6, -2.0 * th0 - 1e-3] {
                                                writeln!(out, "{tag} PT {} {}", h(t), p3(k.point_at(t))).unwrap();
                                            }
                                            let m = -2.0 * th0;
                                            let lo = k.speed_lo(); let hi = k.speed_hi();
                                            let w = 10.0 / hi; // ±10 m of arc at the fast end
                                            writeln!(out, "{tag} RES {} {} {} {} {}", h(resolution(&cv, -w, w).unwrap()), h(resolution(&cv, m - w, m + w).unwrap()), h(lo), h(hi), h(m)).unwrap();
                                            // the same section read at another reach: one locus, two statements?
                                            let other = Reach::Measured { at: pivot + axis * (0.37 * r), lever: r };
                                            if let Ok(PlaneCylinderSection::TiltedEllipse(c2)) = plane_cylinder_section(&pl, &cy, &other, band()) {
                                                writeln!(out, "{tag} SAME {}", cv.same_content(&c2)).unwrap();
                                            }
                                        }
                                        Ok(other) => { *refused.entry(format!("f64 other {:?}", core::mem::discriminant(&other))).or_default() += 1; }
                                        Err(e) => { *refused.entry(format!("f64 {}", format!("{e:?}").chars().take(60).collect::<String>())).or_default() += 1; }
                                    }
                                } else {
                                    let (pl, cy) = r9159_surfaces::<Interval>(q, n, o, axis, r);
                                    let l = |x: f64| Interval::point(x);
                                    let reach = Reach::Measured { at: Point3::new(l(pivot.x), l(pivot.y), l(pivot.z)), lever: l(r) };
                                    match plane_cylinder_section(&pl, &cy, &reach, band()) {
                                        Ok(PlaneCylinderSection::TiltedEllipse(cv)) => {
                                            let d = |x| cv.data().named(x);
                                            let (Some(geom::DatumValue::Point(an)), Some(geom::DatumValue::Direction(ph))) = (d(geom::CurveDatum::Anchor), d(geom::CurveDatum::Phase)) else { panic!("not anchored {cv:?}") };
                                            let wd = |x: Interval| x.hi() - x.lo();
                                            writeln!(out, "{tag} IV {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}", h(r), h(tilt), h(xi),
                                                h(an.x.lo()), h(an.x.hi()), h(an.y.lo()), h(an.y.hi()), h(an.z.lo()), h(an.z.hi()),
                                                h(ph.x.lo()), h(ph.x.hi()), h(ph.y.lo()), h(ph.y.hi()), h(wd(an.x).max(wd(an.y)).max(wd(an.z))), h(wd(ph.x).max(wd(ph.y)))).unwrap();
                                        }
                                        Ok(_) => { *refused.entry("iv other".into()).or_default() += 1; }
                                        Err(e) => { *refused.entry(format!("iv {}", format!("{e:?}").chars().take(60).collect::<String>())).or_default() += 1; }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        for (k, v) in refused { writeln!(out, "REFUSED {v} {k}").unwrap(); }
        std::fs::write(std::env::var("R9159_ANCHOR").unwrap(), out).unwrap();
    }
