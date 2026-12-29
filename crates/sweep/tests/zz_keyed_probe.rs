#![allow(
    clippy::all,
    clippy::pedantic,
    clippy::disallowed_methods,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic
)]
use geom_core::Tol;
use sweep::test_support::keyed_shaft::{OUT, Shaft, Slot, Turned, keyway};
fn go(label: &str, body: topo::AtRestBody<f64>, want: f64, t: f64) {
    let tol = Tol::witness();
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        match topo::shell(&body, t, tol, geom_core::WorkAllowance::ONE) {
            Ok(o) => {
                let v = o
                    .body
                    .measure(topo::test_support::pinned_resolution::<f64>(tol))
                    .unwrap()
                    .enclosure;
                let said = topo::test_support::SaidOrigins::of_shell(&o.naming);
                let st = topo::test_support::origins_stand(&body, &o.body, &said, 5.0 * t, tol);
                format!(
                    "OK rel {:.1e} pad {:.1e} tier3 {} origins {:?}",
                    (v.volume - want) / want,
                    v.volume_pad / want,
                    topo::validate_geometric(&o.body, tol).is_ok(),
                    st.err()
                )
            }
            Err(e) => format!("REFUSED {:.200} || {e}", format!("{e:?}")),
        }
    }));
    println!("{label}: {}", r.unwrap_or("PANIC".into()));
}
#[test]
fn probe() {
    let tol = Tol::witness();
    let k = 1e-3;
    let step = [
        (10.0 * k, -30.0 * k),
        (10.0 * k, 0.0),
        (8.5 * k, 0.0),
        (8.5 * k, 30.0 * k),
    ];
    let chamf = [
        (8.0 * k, -30.0 * k),
        (10.0 * k, -28.0 * k),
        (10.0 * k, 28.0 * k),
        (8.0 * k, 30.0 * k),
    ];
    let taper = [(12.0 * k, -30.0 * k), (9.0 * k, 30.0 * k)];
    let slot = Slot {
        half: Some(2.5 * k),
        floor: 5.5 * k,
        turn: 0.0,
        span: (-12.0 * k, 12.0 * k),
    };
    let out = |s: Slot| Slot {
        span: (s.span.0, OUT),
        ..s
    };
    let which = std::env::var("WHICH").unwrap_or_default();
    for (name, profile, slot) in [
        ("step", &step[..], slot),
        ("step-out", &step[..], out(slot)),
        ("chamfer-out", &chamf[..], out(keyway(0.0))),
        ("taper", &taper[..], keyway(0.0)),
        ("taper-out", &taper[..], out(keyway(0.0))),
    ] {
        if !which.is_empty() && which != name {
            continue;
        }
        for seam in (std::env::var("FROM").map_or(1, |s| s.parse().unwrap())
            ..=std::env::var("TO").map_or(45, |s| s.parse::<i32>().unwrap()))
        {
            let s = Turned {
                profile,
                seam: f64::from(seam),
                slots: &[slot],
            };
            match s.inset(0.0, tol) {
                Ok(b) => go(&format!("{name} {seam}"), b, s.volume(0.0) - s.volume(k), k),
                Err(e) => println!("{name} {seam}: NOBODY {e:?}"),
            }
        }
    }
    if which.is_empty() || which == "side" {
        let w5 = Slot {
            half: Some(5.0 * k),
            ..keyway(0.0)
        };
        let flat = Slot {
            half: None,
            floor: 5.0 * k,
            turn: 0.0,
            span: (-12.0 * k, 12.0 * k),
        };
        for (name, slot, seam) in [
            ("w5", w5, 30.0),
            ("w5-", w5, -30.0),
            ("w5-out", out(w5), 30.0),
            ("flat", flat, 60.0),
            ("own", keyway(0.0), (0.3f64).asin().to_degrees()),
            ("moved", keyway(0.0), (4.0f64 / 9.0).asin().to_degrees()),
        ] {
            for arcs in [1, 2] {
                let s = Shaft {
                    arcs,
                    seam,
                    slots: &[slot],
                };
                match s.inset(0.0, tol) {
                    Ok(b) => go(
                        &format!("{name} {seam} arcs {arcs}"),
                        b,
                        s.volume(0.0) - s.volume(k),
                        k,
                    ),
                    Err(e) => println!("{name}: NOBODY {e:?}"),
                }
            }
        }
    }
}
