// Appended to crates/topo/src/rim_wedge.rs at 6b71a57559.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stdout)]
mod zz_rev_probes {
    use super::*;
    use crate::test_support_fixtures::{half_disc_cap, prism_z};
    use geom_core::{Interval, Tol, Vec3};

    fn unit<T: Real>() -> Rim<T> {
        Rim::of_circle(&geom::Circle::new(
            geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            geom_core::Size::fixture(T::one()),
        ))
    }

    /// A point in the band's gap beside the zero.
    #[test]
    fn zz_holds_beside_a_zero_no_stretch_stops_at() {
        use geom_core::Sign::Positive;
        let band = Band::linear(Tol::witness()).unwrap();
        let rim = unit::<f64>();
        let p = rim.point_at(3.0 * band.zero());
        let whole = Touch::of(rim, Stretch::Whole, Positive);
        println!("ZZ whole, beside the only cut: {:?}", whole.holds(p, band).is_err());
        let stop = |s: f64| Stop { at: rim.point_at(s), angle: s };
        let off = Touch {
            round: Some(Round::from(rim, rim.point_at(0.0))),
            pieces: vec![(Stretch::Between(stop(1.0), stop(2.0)), Positive)],
        };
        println!("ZZ zero off the touch: {:?}", off.holds(p, band).is_err());
    }

    /// Two cuts at one angle, each on the rim to within the zero.
    #[test]
    fn zz_two_cuts_at_one_angle_off_the_rim() {
        let band = Band::linear(Tol::witness()).unwrap();
        let z = band.zero();
        for (a, b, c) in [(0.0, 0.7, 0.8), (-0.5, 0.6, 0.0), (0.0, 0.7, 0.0), (0.0, 0.9, 0.0)] {
            let cuts = [
                Point3::new(1.0 + a * z, 0.0, 0.0),
                Point3::new(1.0 + b * z, c * z, 0.0),
            ];
            let on: Vec<_> = cuts.iter().map(|&p| on_rim(unit(), p, band).is_ok_and(|x| x)).collect();
            println!("ZZ {a} {b} {c}: on {on:?} places {:?}", Places::over(unit(), &cuts, band).map(|p| p.of_cut).map_err(|e| e.decision()));
        }
    }

    /// How often a box decided apart from the zero reads the whole turn.
    #[test]
    fn zz_the_angle_over_a_box() {
        use geom_core::{Bounds as _, SpanLocate as _};
        let tol = Tol::witness();
        let mut u = 0x9e37_79b9_u64;
        let mut draw = || {
            u = u.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            ((u >> 33) as f64) / ((1u64 << 31) as f64)
        };
        for k in [2.05, 3.0, 10.0] {
            let z = tol.eps();
            let band = Band::new(z, k * z).unwrap();
            for r in [5.0 * z, 0.05, 1e3] {
                let (mut apart, mut full, mut wrong) = (0, 0, 0);
                for _ in 0..20000 {
                    let th = draw() * 6.28;
                    let gap = k * z * (1.0 + 3.0 * draw()) / r;
                    if gap > 2.0 { continue; }
                    let w = z * 3.0 * draw() * draw();
                    let c = |t: f64, off: f64, w: f64| {
                        let at = |v: f64| Interval::from_bounds(v - w, v + w);
                        Point3::new(at((r + off) * t.cos()), at((r + off) * t.sin()), Interval::from_f64(0.0))
                    };
                    let rim = Rim::of_circle(&geom::Circle::new(
                        geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                        geom_core::Size::fixture(Interval::from_f64(r)),
                    ));
                    let zero = c(th, 0.9 * z * (2.0 * draw() - 1.0), w);
                    let p = c(th + gap, 0.9 * z * (2.0 * draw() - 1.0), w * draw());
                    if crate::validate::decide(RimWedgeRead::CoverPlace, Margin::norm3(p - zero), band) != Ok(geom_core::Sign::Positive) {
                        continue;
                    }
                    apart += 1;
                    let a = Round::from(rim, zero).angle(p);
                    let Some((lo, hi)) = a.ends().map(|e| (e.lo(), e.hi())) else { full += 1; continue };
                    if hi - lo > 3.0 { full += 1; }
                    if !(lo <= gap + 1e-12 && gap <= hi + 1e-12) { wrong += 1; }
                }
                println!("ZZ K={k} r={r:e}: apart {apart}, whole-turn {full}, not holding {wrong}");
            }
        }
    }

    /// One face open at a piece the other is definitely off.
    #[test]
    fn zz_an_open_piece_the_other_face_is_off() {
        let tol = Tol::witness();
        let zero = Band::linear(tol).unwrap().zero();
        let (body, cap, end) = half_disc_cap(0.0, tol);
        let q = end + Vec3::new(-0.95 * zero, 0.95 * zero, 0.0);
        let narrow = Band::new(zero, 1.25 * zero).unwrap();
        let delta = -(1.0 - q.y * q.y).sqrt() - q.x;
        let h = 0.1;
        let (left, _cross) = (q.x - delta, q.x + delta);
        let rim = Rim::of_circle(&geom::Circle::new(
            geom::Frame::new(q + Vec3::unit_y(), Vec3::unit_z(), Vec3::unit_x()),
            geom_core::Size::fixture(1.0),
        ));
        let block = prism_z::<f64>(
            &[(left - h, q.y - h), (left, q.y - h), (left, q.y + h), (left - h, q.y + h)],
            -1.0, 0.0, tol,
        );
        let (bb, bf) = (&block.body, block.top_face);
        println!("ZZ open+off: {:?}", departures(&body, cap, bb, bf, rim, narrow));
        println!("ZZ off+open: {:?}", departures(bb, bf, &body, cap, rim, narrow));
        println!("ZZ block holds the piece: {:?}", contains((bb, bf, PairSide::First), q, narrow));
    }
}
