
/// Reviewer probe: a component's tubes dropped, told as missed or as short.
#[test]
fn rd_lost() {
    use super::ruling::{Uncovered, coverage, coverage_of_either};
    use geom_core::{Point3, Vec3};
    use std::panic::{AssertUnwindSafe, catch_unwind};
    let env = |k: &str, d: f64| {
        std::env::var(k)
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(d)
    };
    let tol = geom_core::Tol::witness();
    let eps = tol.eps();
    let mut st = env("RB_SEED", 1.0) as u64 * 1_000_003;
    let mut next = move || {
        st = st.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = st;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    };
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    let n = env("RB_N", 40.0) as usize;
    for i in 0..n {
        let mut pick = |v: &[f64]| v[(next() * v.len() as f64) as usize];
        let ratio = pick(&[1.0, 2.0, 8.0]);
        let kind = pick(&[0.0, 0.0, 1.0, 2.0]);
        let th = pick(&[0.7, 1.5, 0.3, 2.2]);
        let rel = pick(&[0.15, 0.5, 0.9]);
        let gapk = pick(&[0.0, 0.5, 1.0, 2.0, 3.0]);
        let hair = pick(&[1e-2, 1e-3, 30.0 * eps, 1e3 * eps]);
        let swap = pick(&[0.0, 1.0]) > 0.5;
        let half = 1.0 / ratio;
        let r = rel * half;
        let (up, along) = (Vec3::unit_z(), Vec3::unit_x());
        let across = Vec3::new(f64::cos(th), f64::sin(th), 0.0);
        let e = match gapk as u32 {
            0 => 0.0,
            1 => 0.4 * half,
            2 => half - r - hair * half,
            3 => half - r + hair * half,
            _ => half + r - hair * half,
        };
        let frame = geom::Frame::new(Point3::origin() - along * 0.4, along, up);
        let wall = if ratio == 1.0 {
            geom::Surface::Cylinder {
                frame,
                radius: geom::Radius::fixture(1.0, tol),
            }
        } else {
            geom::Surface::EllipticCylinder {
                frame,
                section: geom::SectionAxes::fixture(half, 1.0, tol),
            }
        };
        let o = Point3::origin() + up * e;
        let partner = if kind == 2.0 {
            let a = pick(&[0.05, 0.2]);
            geom::Surface::Cone {
                frame: geom::Frame::new(o - across * 2.5, across, up),
                slope: geom::ConeSlope::fixture_half_angle(f64::atan(r * a)),
            }
        } else if kind == 1.0 {
            geom::Surface::EllipticCylinder {
                frame: geom::Frame::new(o, across, up),
                section: geom::SectionAxes::fixture(r, r * pick(&[0.4, 3.0]), tol),
            }
        } else {
            geom::Surface::Cylinder {
                frame: geom::Frame::new(o, across, up),
                radius: geom::Radius::fixture(r, tol),
            }
        };
        let what =
            format!("{i} kind {kind} ratio {ratio} th {th} rel {rel} gap {gapk} hair {hair:e}");
        let region = crate::ExtentBall::fixture(Point3::origin(), 3.0 + 3.0 / f64::sin(th));
        let (x, y) = if swap {
            (&partner, &wall)
        } else {
            (&wall, &partner)
        };
        let section =
            match super::pair_section(x, y, Some(region), None::<geom_core::NoLane>, band()) {
                Ok(super::SectionRead::Built(s)) => s,
                o => {
                    println!("unread {what} {:?}", o.err());
                    *tally.entry("unread".into()).or_default() += 1;
                    continue;
                }
            };
        let fitted = match catch_unwind(AssertUnwindSafe(|| march_over_the_ball(&section, band())))
        {
            Err(_) => {
                println!("PANIC {what}");
                *tally.entry("PANIC".into()).or_default() += 1;
                continue;
            }
            Ok(Err(e)) => {
                println!(
                    "march {what} {:?}",
                    format!("{e:?}").chars().take(150).collect::<String>()
                );
                *tally.entry("march refused".into()).or_default() += 1;
                continue;
            }
            Ok(Ok(f)) => f,
        };
        let ball = match section.pose() {
            super::PairPose::CylinderCylinder(p) => p.region(),
            super::PairPose::ConeCylinder(p) => p.region(),
            _ => panic!("pose"),
        };
        let (a, b) = section.pose().operands();
        let boxes: Vec<_> = fitted
            .iter()
            .map(|f| tubes(std::slice::from_ref(f), (a, b)))
            .collect();
        let all: Vec<_> = boxes.iter().flatten().copied().collect();
        let full = coverage_of_either((a, b), ball, &all);
        let tell = |r: &Result<super::ruling::Coverage, Uncovered>| match r {
            Ok(_) => "covered",
            Err(Uncovered::Missed(_)) => "missed",
            Err(Uncovered::Short(_)) => "short",
        };
        let one = [coverage(a, b, ball, &all), coverage(b, a, ball, &all)];
        *tally
            .entry(format!(
                "{} whole: {}",
                if kind == 2.0 { "cone" } else { "cyl" },
                tell(&full)
            ))
            .or_default() += 1;
        if tell(&full) != "covered" {
            println!("WHOLE {what}: {full:?} (either way {one:?})");
        }
        for k in 0..boxes.len() {
            let kept: Vec<_> = boxes
                .iter()
                .enumerate()
                .filter(|(j, _)| *j != k)
                .flat_map(|(_, b)| b)
                .copied()
                .collect();
            let got = coverage_of_either((a, b), ball, &kept);
            *tally
                .entry(format!(
                    "{} lost of {}: {}",
                    if kind == 2.0 { "cone" } else { "cyl" },
                    boxes.len(),
                    tell(&got)
                ))
                .or_default() += 1;
            if tell(&got) != "missed" {
                println!("LOST {what} branch {k} of {}: {got:?}", boxes.len());
            }
        }
    }
    for (k, v) in &tally {
        println!("  {v:5} {k}");
    }
}

/// The thin rod by the cone, each branch dropped in turn.
#[test]
fn rd_rod() {
    use super::ruling::{coverage, coverage_of_either};
    use geom_core::{Point3, Vec3};
    let tol = geom_core::Tol::witness();
    let e = |k: &str| {
        std::env::var(k)
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(0.0f64)
    };
    let (t1, t2) = (e("RB_T1"), e("RB_T2"));
    let cone = geom::Surface::Cone {
        frame: geom::Frame::new(
            Point3::new(0.0, 2.0, 0.0),
            -Vec3::unit_y(),
            Vec3::unit_x() * t1.cos() + Vec3::unit_z() * t1.sin(),
        ),
        slope: geom::ConeSlope::fixture_half_angle(0.5f64.atan()),
    };
    let normal = Vec3::new(1.0, 0.5, 0.0).normalize();
    let generator = Vec3::new(1.0, -2.0, 0.0).normalize();
    let axis = Vec3::unit_z() * 0.6f64.cos() + generator * 0.6f64.sin();
    let r = 0.05;
    let foot = Point3::new(0.5, 1.0, 0.0) - normal * (r + 30.0 * tol.eps());
    let rod = geom::Surface::Cylinder {
        frame: geom::Frame::new(
            foot - axis,
            axis,
            axis.orthonormal_basis().0 * t2.cos()
                + axis.cross(axis.orthonormal_basis().0) * t2.sin(),
        ),
        radius: geom::Radius::fixture(r, tol),
    };
    let region = crate::ExtentBall::fixture(Point3::new(0.0, 1.0, 0.0), 1.5);
    let section =
        match super::pair_section(&cone, &rod, Some(region), None::<geom_core::NoLane>, band()) {
            Ok(super::SectionRead::Built(s)) => s,
            o => panic!("{o:?}"),
        };
    let fitted = march_over_the_ball(&section, band()).expect("the march");
    let (a, b) = section.pose().operands();
    let super::PairPose::ConeCylinder(p) = section.pose() else {
        panic!("cone")
    };
    let boxes: Vec<_> = fitted
        .iter()
        .map(|f| tubes(std::slice::from_ref(f), (a, b)))
        .collect();
    println!(
        "branches {} boxes {:?}",
        boxes.len(),
        boxes.iter().map(Vec::len).collect::<Vec<_>>()
    );
    for k in 0..=boxes.len() {
        let kept: Vec<_> = boxes
            .iter()
            .enumerate()
            .filter(|(j, _)| *j != k)
            .flat_map(|(_, b)| b)
            .copied()
            .collect();
        println!(
            "dropped {k}: either {:?}; cone {:?}; rod {:?}",
            coverage_of_either((a, b), p.region(), &kept),
            coverage(a, b, p.region(), &kept),
            coverage(b, a, p.region(), &kept)
        );
    }
}
