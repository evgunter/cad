    #[test]
    fn zz_probe_knots() {
        let tol = Tol::witness();
        let file = FileBand::with_run(tol.eps(), tol.eps(), tol.k()).unwrap();
        let eps = file.run_eps();
        let mut s = 7u64;
        let mut u = move || { s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); (s >> 33) as f64 / (1u64 << 31) as f64 };
        let (mut n, mut err, mut off, mut sliver, mut kept, mut same) = (0, std::collections::BTreeMap::<String, u32>::new(), 0, 0, 0, 0);
        for round in 0..400 {
            let m = 12 + (u() * 40.0) as usize;
            let size = 10f64.powf(u() * 4.0 - 2.0);
            let pts: Vec<_> = (0..m).map(|k| { let a = core::f64::consts::TAU * (k as f64 + 0.6 * u()) / m as f64; let r = size * (1.0 + 0.1 * u()); Point3::new(r * a.cos(), 0.7 * r * a.sin(), 0.05 * r * u()) }).collect();
            let Ok(c) = geom::PeriodicNurbs3::interpolate(&pts) else { continue };
            let c = c.base_opening();
            let ks: Vec<f64> = c.knot_values().breakpoints().collect();
            for _ in 0..20 {
                let i = 1 + (u() * (ks.len() - 4) as f64) as usize;
                let j = match (u() * 4.0) as u32 { 0 => i, 1 => i + 1, _ => i + 1 + (u() * (ks.len() - 2 - i) as f64) as usize }.min(ks.len() - 2);
                let mut near = |k: f64| { let s = if u() < 0.5 { 1.0 } else { -1.0 }; let d = s * eps * 10f64.powf(-5.0 * u()) * 0.12; k + d / c.deriv(k).norm() };
                
                let (a, b) = (near(ks[i]), near(ks[j]));
                if a >= b { continue }
                let mut shift = || { let v = Vec3::new(u() - 0.5, u() - 0.5, u() - 0.5); v / v.norm() * (eps * 0.999 * u().sqrt()) };
                let ends = (c.eval(a) + shift(), c.eval(b) + shift());
                n += 1;
                let carrier = Curve3::Nurbs(std::sync::Arc::new(c.clone()));
                match params(7, carrier, ends, false, false, (tol, file)) {
                    Err(e) => *err.entry(format!("{}{}", if i == j { "same knot: " } else { "" }, e.render().chars().take(110).collect::<String>())).or_default() += 1,
                    Ok((Curve3::Nurbs(p), t0, t1)) => {
                        if p.eval(t0).distance(ends.0) > eps || p.eval(t1).distance(ends.1) > eps { off += 1; }
                        let at: Vec<f64> = p.knot_values().breakpoints().collect();
                        let first = p.eval(at[0]).distance(p.eval(at[1]));
                        let last = p.eval(at[at.len() - 1]).distance(p.eval(at[at.len() - 2]));
                        let _ = (t0, t1);
                        if first.min(last) < eps / 16.0 { if i == j { same += 1 } else {
                            let bad = |t: f64, v: Point3<f64>| knot_beside(&c, t, Some(v), file).is_none();
                            if first < eps / 16.0 || last < eps / 16.0 { if bad(a, ends.0) || bad(b, ends.1) { kept += 1 } else { sliver += 1 } } } }
                    }
                    Ok(_) => unreachable!(),
                }
            }
        }
        println!("PROBE n {n} off-vertex {off} sliver-unexplained {sliver} sliver-kept-for-the-vertex {kept} same-knot-short {same} err {err:#?}");
    }
