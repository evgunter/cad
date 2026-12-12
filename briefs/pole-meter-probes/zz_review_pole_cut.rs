//! Review probe: a plane passing near a hemisphere's pole cuts a cap; whole solids through the
//! Boolean's own finish (tiers 3 and 3'), measured against the closed form.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::oracles::cap_volume;
use crate::common::wrap_tip::{NORTH, hemisphere, one_wrap_edge};
use core::f64::consts::PI;
use geom_core::{Point3, RigidMotion, Tol, UnitVec3, Vec3};
use sweep::test_support::finished;
use topo::{AtRestBody, BooleanResult, intersect, subtract};

fn tol() -> Tol {
    Tol::witness()
}

fn tilted_box(n: Vec3<f64>, off: f64) -> AtRestBody<f64> {
    let b = topo::test_support::brick::<f64>((-3.0, 3.0), (0.0, 3.0), (-3.0, 3.0), tol());
    let turn = if n.z == 0.0 {
        RigidMotion::rotation(UnitVec3::exact_z(), -n.x.atan2(n.y)).unwrap()
    } else {
        RigidMotion::rotation(UnitVec3::exact_x(), n.z.atan2(n.y)).unwrap()
    };
    let b = topo::transform_rigid(&b, &turn).unwrap();
    let unit = n * (1.0 / n.norm());
    let b = topo::transform_rigid(
        &b,
        &RigidMotion::translation((NORTH - Point3::origin()) + unit * off).unwrap(),
    )
    .unwrap();
    finished("the tilted box", b, tol())
}

fn report(r: Result<BooleanResult<f64>, topo::BooleanError>, want: f64) -> String {
    match r {
        Ok(BooleanResult::Body(b)) => {
            let t3 = topo::validate_geometric(&b.body, tol());
            let v = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                topo::test_support::pinned_volume("probe", &b.body, tol())
            }));
            match v {
                Ok(mp) => format!(
                    "Body vol_err={:.3e} pad={:.1e} tier3={}",
                    mp.volume - want,
                    mp.volume_pad,
                    if t3.is_ok() { "ok".to_string() } else { format!("{t3:?}").chars().take(160).collect() }
                ),
                Err(_) => format!("Body volume-PANIC tier3={}", t3.is_ok()),
            }
        }
        Ok(other) => format!("Other {}", format!("{other:?}").chars().take(60).collect::<String>()),
        Err(e) => {
            let s = format!("{e:?}");
            let mut names: Vec<&str> = s
                .split('"')
                .filter(|w| w.starts_with("props_") || w.starts_with("chart_") || w.starts_with("bool_") || w.starts_with("pcurve_"))
                .collect();
            names.sort_unstable();
            names.dedup();
            format!("Err {} names={names:?}", s.chars().take(90).collect::<String>())
        }
    }
}

#[test]
fn zz_review_pole_cut() {
    let Ok(out_path) = std::env::var("REVIEW_OUT") else { return };
    let eps = tol().get().eps;
    let plain = finished("the hemisphere", hemisphere(), tol());
    let tipped = finished("the tipped hemisphere", one_wrap_edge(hemisphere(), true).0, tol());
    let mut out = String::new();
    for n in [Vec3::new(1.0, 2.0, 0.0), Vec3::new(1.0, 5.0, 0.0), Vec3::new(0.0, 3.0, 1.0)] {
        let unit = n * (1.0 / n.norm());
        for k in [0.0, 0.5, -0.5, 3.0, -3.0, 7.0, -7.0, 14.0, -14.0, 60.0, -60.0, 1e4, -1e4] {
            let off = k * eps;
            let cap = cap_volume(1.0, 1.0 - (unit.y + off));
            let tool = tilted_box(n, off);
            for (which, body) in [("plain", &plain), ("tipped", &tipped)] {
                let a = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| report(intersect(body, &tool, tol()), cap)))
                    .unwrap_or_else(|_| "PANIC".into());
                let b = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| report(subtract(body, &tool, tol()), 2.0 * PI / 3.0 - cap)))
                    .unwrap_or_else(|_| "PANIC".into());
                out.push_str(&format!("n={n:?} off={k}eps {which} cap # {a}\n"));
                out.push_str(&format!("n={n:?} off={k}eps {which} rest # {b}\n"));
            }
        }
    }
    std::fs::write(out_path, out).unwrap();
}
