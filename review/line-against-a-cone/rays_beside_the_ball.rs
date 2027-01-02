mod cone_ray_rows {

    /// Review draw: rays beside a cone face's ball against the exact crossing.
    #[test]
    fn review_rays_beside_the_ball_of_a_cone_face() {
        let tol = Tol::witness();
        let band = Band::linear(tol).expect("the band");
        let eps = tol.eps();
        let mut state = std::env::var("REVIEW_SEED")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(7u64);
        let mut u = move || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state >> 11) as f64 / (1u64 << 53) as f64
        };
        let (mut n, mut skipped, mut judged, mut refused, mut crossed) = (0, 0, 0, 0, 0);
        let mut wrong = Vec::new();
        let mut sense: Option<bool> = None;
        for body_at in 0..60 {
            let alpha = [0.02, 0.1, 0.5, core::f64::consts::FRAC_PI_4, 1.2, 1.5][body_at % 6];
            let k = f64::tan(alpha);
            let size = 10f64.powf(-3.0 + 5.0 * u());
            let apex = if body_at % 2 == 0 {
                0.0
            } else {
                (u() - 0.5) * 4.0
            };
            let z = if body_at % 3 == 0 {
                (0.0, size)
            } else {
                let w = [0.5, 0.05, 0.9][body_at % 3];
                (size * (1.0 - w), size)
            };
            let (body, face) = if z.0 == 0.0 {
                crate::test_support_fixtures::cone_cap(alpha, size, tol)
            } else {
                crate::test_support_fixtures::seamless_cone_band_on(
                    (apex, k),
                    z.0 + apex,
                    z.1 + apex,
                    tol,
                )
            };
            let apex = if z.0 == 0.0 { 0.0 } else { apex };
            let charts = SolidFaces::of_body(&body).expect("its faces").charts;
            let geo = face_geo(&body, face, &charts, band).expect("the face's geometry");
            let FaceGeo::Cone { region, .. } = &geo else {
                panic!("a cone face's region")
            };
            let ball = region.apex_ball().expect("the ball");
            let r = ball.radius();
            let slant = size / alpha.cos();
            assert!(
                r >= slant * (1.0 - 1e-12) && ball.center() == Point3::new(0.0, 0.0, apex),
                "the ball holds the face: {r} {slant}"
            );
            if body_at < 6 {
                println!("alpha {alpha} size {size:e}: ball over slant {}", r / slant);
            }
            let centre = ball.center();
            for _ in 0..400 {
                let mut g = || {
                    let (a, b) = (u(), u());
                    (-2.0 * (1.0 - a).ln()).sqrt() * (6.283_185_307_179_586 * b).cos()
                };
                let d = Vec3::new(g(), g(), g()).normalize();
                let m = Vec3::new(g(), g(), g()).cross(d).normalize();
                let j =
                    [-30.0, -3.0, -1.0, -0.3, 0.0, 0.3, 1.0, 3.0, 30.0][(u() * 9.0) as usize] * eps;
                let off = match (u() * 5.0) as u32 {
                    0 => 2.0 * r + j,
                    1 => r + j,
                    2 => 2.0 * r * u() * 1.2,
                    3 => 0.9 * r * u(),
                    _ => r * (1.0 + u()),
                };
                let back = [0.0, 0.3 * r, -0.3 * r, r, 3.0 * r, 1e3 * r, 1e6][(u() * 7.0) as usize];
                let q = centre + m * off - d * back;
                let ray = geom::Ray::new(q, geom::stated_direction(d));
                let along = ray.line().dir.get();
                let nearest = ray.line().at((centre - q).dot(along));
                n += 1;
                skipped += usize::from(root_off_the_face(ball, nearest));
                // The exact crossings of the stated face.
                let o = q - centre;
                let kk = k * k;
                let (a, b, c) = (
                    d.x * d.x + d.y * d.y - kk * d.z * d.z,
                    o.x * d.x + o.y * d.y - kk * o.z * d.z,
                    o.x * o.x + o.y * o.y - kk * o.z * o.z,
                );
                let disc = b * b - a * c;
                let mut near = false;
                let mut hits = Vec::new();
                if disc > 0.0 {
                    let w = if b >= 0.0 {
                        -b - disc.sqrt()
                    } else {
                        -b + disc.sqrt()
                    };
                    for t in [w / a, c / w] {
                        let p = o + d * t;
                        let fuzz = 1e-9 * (back.abs() + r) + 100.0 * eps;
                        near |=
                            (p.z - z.0).abs() < fuzz || (p.z - z.1).abs() < fuzz || t.abs() < fuzz;
                        if t > 0.0 && p.z > z.0 && p.z < z.1 {
                            hits.push((t, Vec3::new(p.x, p.y, -kk * p.z).dot(d) > 0.0));
                        }
                    }
                }
                hits.sort_by(|x, y| x.0.total_cmp(&y.0));
                if near {
                    continue;
                }
                let sel = selection_ball(&body, &[face], q, band).expect("the face's ball");
                let geos = [(face, face_geo(&body, face, &charts, band).expect("geo"))];
                let got = cast_ray(
                    &body,
                    &RayFaces::every(&geos),
                    sel,
                    geom::stated_direction(d),
                    band,
                );
                match got {
                    Err(_) => refused += 1,
                    Ok(side) => {
                        judged += 1;
                        let right = match (side, hits.first()) {
                            (None, None) => true,
                            (Some(s), Some(&(_, out))) => {
                                crossed += 1;
                                let inside = s == Strict::In;
                                *sense.get_or_insert(inside == out) == (inside == out)
                            }
                            _ => false,
                        };
                        if !right {
                            wrong.push((alpha, size, z, apex, off / r, back, hits.len(), side));
                        }
                    }
                }
            }
        }
        println!(
            "eps {eps:e}: {n} rays, {skipped} past the ball, {judged} answered, {crossed} crossing, {refused} refused, {} wrong",
            wrong.len()
        );
        for w in wrong.iter().take(8) {
            println!("  {w:?}");
        }
        assert!(wrong.is_empty());
    }

    /// Review draw: a box of rays that the ball sets aside holds none that meets the face.
    #[test]
    fn review_a_box_the_ball_misses_holds_no_crossing() {
        use geom_core::Interval;
        let tol = Tol::witness();
        let band = Band::linear(tol).expect("the band");
        let (mut state, mut counts, mut wrong) = (91u64, [0usize; 4], 0);
        let mut u = move || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state >> 11) as f64 / (1u64 << 53) as f64
        };
        for alpha in [0.05, 0.5, 0.78, 1.3] {
            for size in [0.01, 2.0] {
                let (body, face) =
                    crate::test_support_fixtures::cone_cap_in::<Interval>(alpha, size, tol);
                let charts = SolidFaces::of_body(&body).expect("its faces").charts;
                let geo = face_geo(&body, face, &charts, band).expect("geo");
                let FaceGeo::Cone {
                    axis,
                    slope,
                    region,
                    ..
                } = &geo
                else {
                    panic!("a cone")
                };
                let ball = region.apex_ball().expect("ball");
                let r = size / alpha.cos();
                for _ in 0..1500 {
                    let mut g = || {
                        let (a, b) = (u(), u());
                        (-2.0 * (1.0 - a).ln()).sqrt() * (6.283_185_307_179_586 * b).cos()
                    };
                    let d = Vec3::new(g(), g(), g()).normalize();
                    let m = Vec3::new(g(), g(), g()).cross(d).normalize();
                    let half = r * [1e-9, 1e-3, 0.3, 1.0][(u() * 4.0) as usize];
                    let off = r * (0.5 + 2.5 * u());
                    let back = r * (u() * 6.0 - 3.0);
                    let by = Interval::from_bounds(-half, half);
                    let q0 = Point3::origin() + m * off - d * back;
                    let q = Point3::new(
                        Interval::from_f64(q0.x),
                        Interval::from_f64(q0.y),
                        Interval::from_f64(q0.z),
                    ) + m.map(Interval::from_f64) * by;
                    let ray = geom::Ray::new(q, geom::stated_direction(d.map(Interval::from_f64)));
                    let got = cone_door(&ray, ((*axis, *slope), face), ball, band);
                    let miss = matches!(got, Ok(ConeRoots::Miss));
                    counts[if got.is_err() { 2 } else { usize::from(miss) }] += 1;
                    if !miss {
                        continue;
                    }
                    let kk = alpha.tan().powi(2);
                    for f in 0..=8 {
                        let o = q0 - Point3::origin() + m * (half * (f as f64 / 4.0 - 1.0));
                        let (a, b, c) = (
                            d.x * d.x + d.y * d.y - kk * d.z * d.z,
                            o.x * d.x + o.y * d.y - kk * o.z * d.z,
                            o.x * o.x + o.y * o.y - kk * o.z * o.z,
                        );
                        let disc = b * b - a * c;
                        if disc <= 0.0 {
                            continue;
                        }
                        for s in [1.0, -1.0] {
                            let z = o.z + d.z * (-b + s * disc.sqrt()) / a;
                            if z > 0.0 && z < size {
                                wrong += 1;
                            }
                        }
                    }
                }
            }
        }
        println!(
            "boxes: {} with roots, {} missed, {} refused, {wrong} wrong",
            counts[0], counts[1], counts[2]
        );
        assert_eq!(wrong, 0);
    }
}
