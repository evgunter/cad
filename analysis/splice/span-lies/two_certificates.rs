//! Appended to `crates/geom-brep/src/curve_face/line_run_rows.rs` to run
//! (README.md here), with this in `pose.rs`:
//!
//! ```ignore
//! #[cfg(test)]
//! pub(super) fn within_probe(span: &Span<'_, f64>, surface: &geom::Surface<f64>, band: Band) -> &'static str {
//!     match within(span, surface, band) { Ok(Some(_)) => "in", Ok(None) => "off", Err(PoseRefusal::InBand { .. }) => "gap", Err(_) => "limit" }
//! }
//! ```
#[test]
fn two_certificates() {
    let eps = band().zero();
    let mut seed = 7u64;
    let mut f = |a: f64, b: f64| {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let x = (seed ^ (seed >> 31)).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        a + (b - a) * ((x >> 11) as f64 / (1u64 << 53) as f64)
    };
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    for _ in 0..6000 {
        let (o, n, u) = (frame().origin(), frame().axis(), frame().u_ref());
        let v = n.cross(u);
        let half = core::f64::consts::FRAC_1_SQRT_2;
        let r = 10f64.powf(f(-2.0, 2.0));
        let cone = Surface::Cone(geom::Cone::at_apex(
            frame(),
            geom::ConeSlope::fixture_half_angle(core::f64::consts::FRAC_PI_4),
        ));
        let torus = Surface::Torus {
            frame: frame(),
            ring: geom::RingTorus::fixture(2.0 * r, 0.7 * r, Tol::witness()),
        };
        let (surface, p, normal, t0) = match f(0.0, 4.0) as usize {
            0 => (wall(r), o + u * r + n * 0.4, u, v),
            1 => (ball(r), o + u * r, u, v),
            2 => (cone, o + (u + n) * r, (u - n) * half, v),
            _ => (torus, o + u * (2.7 * r), u, v),
        };
        let yaw = f(0.0, 3.1);
        let along = t0 * yaw.cos() + normal.cross(t0) * yaw.sin();
        let slope = 10f64.powf(f(-6.0, -0.2));
        let dir = along * (1.0 - slope * slope).sqrt() + normal * slope;
        let (c, scale) = if f(0.0, 1.0) < 0.5 {
            (Curve3::line(p, UnitVec3::squared(dir)), 1.0)
        } else {
            let rho = r * 10f64.powf(f(-1.0, 1.0));
            let aside = dir.cross(normal).normalize();
            (
                Curve3::circle(
                    p + aside * rho,
                    aside.cross(dir),
                    geom_core::Size::fixture(rho),
                    -aside,
                ),
                1.0 / rho,
            )
        };
        let reach = (eps / slope).min((eps * r * 2.0).sqrt()) * scale;
        let (a, b) = (f(-1.0, 0.3) * reach, f(0.3, 1.0) * reach);
        let on = |t: f64| {
            super::carrier_distance::foot(&surface, c.eval(t)).is_some_and(|d| d.least.abs() <= eps)
        };
        if !(on(a) && on(b)) {
            continue;
        }
        let run = match run_reading(&surface, &c, Run { root: a, end: b }, band()) {
            RunReading::On => "on",
            RunReading::Off => "off",
            RunReading::Unread => "unread",
            RunReading::EndInGap(_) => "end in gap",
            RunReading::Uncertified(_) => "uncertified",
        };
        let span = Span::new(&c, (a, b));
        let within = super::pose::within_probe(&span, &surface, band());
        let pose = match super::pose(&span, &surface, band()) {
            Ok(Pose::Lies(_)) => "lies",
            Ok(_) => "other",
            Err(_) => "refused",
        };
        *tally
            .entry(format!(
                "{:?} {:?} run {run}, within {within}, pose {pose}",
                c.kind(),
                surface.kind()
            ))
            .or_default() += 1;
    }
    for (k, v) in tally {
        println!("{v:6} {k}");
    }
}
