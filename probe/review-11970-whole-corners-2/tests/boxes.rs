//! Claim 7: whole records and outcomes, a box against its members.
#![allow(clippy::all)]
use geom_core::k_stats::Recorded;
use geom_core::{Band, Decide, Interval, Point2, Point3, Tol, Vec3};
use std::fmt::Write as _;

fn lcg(s: &mut u64) -> f64 { *s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); ((*s >> 11) as f64) / ((1u64 << 53) as f64) }

const POSES: usize = 9;

fn run<T>(pose: usize, p: T, q: T) -> (Result<String, String>, Recorded)
where T: Decide + geom_core::Bounds + topo::AtRestPolicy,
{
    let tol = Tol::witness();
    let k = T::from_f64;
    let pt = |x: f64, y: f64| (Point2::new(k(x), k(y)), k(0.0));
    let l = || vec![pt(0.0, 0.0), pt(4.0, 0.0), pt(4.0, 3.0), pt(2.0, 3.0), pt(2.0, 1.0), pt(0.0, 1.0)];
    let dart = || vec![pt(0.0, 0.0), pt(2.0, 1.0), pt(0.0, 2.0), pt(0.6, 1.0)];
    let (verts, h, origin, normal): (Vec<(Point2<T>, T)>, f64, Point3<T>, Vec3<T>) = match pose {
        // a plane turning through one side of a dart's reflex corner, about its strut; q leans it
        0 => (dart(), 2.0, Point3::new(k(0.6), k(1.0), k(0.0)), Vec3::new(k(1.0) - p * k(0.6), k(-0.6) - p, q)),
        // the same about the other side
        1 => (dart(), 2.0, Point3::new(k(0.6), k(1.0), k(0.0)), Vec3::new(k(1.0) - p * k(0.6), k(0.6) + p, q)),
        // a plane moving through the L's inner top vertex
        2 => (l(), 2.0, Point3::new(k(2.0), k(1.0), k(2.0) + p), Vec3::new(k(1.0), k(2.0), k(3.0) + q)),
        // a plane along the L's lid moving through it and leaning
        3 => (l(), 2.0, Point3::new(k(2.0), k(1.0), k(2.0) + p), Vec3::new(q, k(0.0), k(1.0))),
        // the L's inner corner itself moves against the plane y = 1
        4 => (vec![pt(0.0, 0.0), pt(4.0, 0.0), pt(4.0, 3.0), pt(2.0, 3.0), (Point2::new(k(2.0), k(1.0) + p), k(0.0)), pt(0.0, 1.0)], 2.0, Point3::new(k(0.0), k(1.0), k(0.0)), Vec3::new(q, k(1.0), k(0.0))),
        // a plane grazing an arc wall at a vertex: a lens side from (0,0) bulging out, tangent there
        5 | 6 => {
            let b = if pose == 5 { 0.3 } else { -0.2 };
            let verts = vec![(Point2::new(k(0.0), k(0.0)), k(b)), pt(3.0, 0.0), pt(3.0, 2.5), pt(0.0, 2.5)];
            // tangent at (0,0) of the arc to (3,0) of bulge b: turned from +x by -(2 atan b)
            let a = -2.0 * f64::atan(b);
            let (t, n) = ((a.cos(), a.sin()), (a.sin(), -a.cos()));
            (verts, 2.0, Point3::new(k(n.0) * p, k(n.1) * p, k(1.0) * k(0.0)), Vec3::new(k(n.0) + q * k(t.0), k(n.1) + q * k(t.1), k(0.0)))
        }
        // a plane through the dart's reflex strut turning through the middle of the corner
        7 => (dart(), 2.0, Point3::new(k(0.6), k(1.0), k(0.0)), Vec3::new(p, k(1.0), q)),
        // a plane holding the L's inner edge and the lid's line at once: along x through (2,1,2)
        _ => (l(), 2.0, Point3::new(k(2.0), k(1.0), k(2.0)), Vec3::new(p, k(1.0), k(1.0) + q)),
    };
    let body = sweep::test_support::prism_at(verts, k(0.0), k(h), tol);
    let body = topo::test_support::finished("the body", body, tol);
    let plane = topo::test_support::split_plane(origin, normal, tol);
    let (built, run) = geom_core::k_stats::detached(|| {
        topo::split(&body, &plane, tol).map(|r| format!("{}{}", r.above.body().is_some() as u8, r.below.body().is_some() as u8)).map_err(|e| { let s = format!("{e:?}"); s.chars().take(60).filter(|c| !c.is_ascii_digit()).collect() })
    });
    (built, run.recorded().clone())
}

fn shut(run: &Recorded) -> bool {
    let unread = |m: &geom_core::k_stats::Mark| m.candidate().is_some_and(|(c, _)| !c.answered());
    run.escalations.is_empty() && !run.marks.iter().any(unread)
}

#[test]
fn a_box_against_its_members() {
    let band = Band::linear(Tol::witness()).unwrap();
    let (zero, clear) = (band.zero(), band.escalate());
    let mut log = String::new();
    let centres = [0.0, 0.3 * zero, -0.3 * zero, 0.95 * zero, 1.05 * zero, -1.05 * zero, 0.5 * (zero + clear), 0.95 * clear, 1.05 * clear, -1.05 * clear, 30.0 * clear, -30.0 * clear, 1e-3, -1e-3, 0.2, -0.2];
    let widths = [0.0, 1e-13, 1e-10, 1e-7];
    let (mut closed, mut parted) = (0, 0);
    for pose in 0..POSES {
        for &c in &centres {
            for &qc in &[0.0, 0.3 * zero, 40.0 * clear, -1e-3] {
                for &w in &widths {
                    let label = format!("pose {pose} p {:+.3}z q {:+.3}z w {w:e}", c / zero, qc / zero);
                    let bx = |m: f64| Interval::from_bounds(m - w, m + w);
                    let got = std::panic::catch_unwind(|| run(pose, bx(c), bx(qc)));
                    let Ok((built, over)) = got else { writeln!(log, "{label}: PANIC").unwrap(); continue; };
                    let closes = built.is_ok() && shut(&over);
                    if !closes { writeln!(log, "{label}: OPEN {}", built.clone().err().unwrap_or_else(|| "open".into())).unwrap(); continue; }
                    closed += 1;
                    let mut seed = pose as u64 * 1000 + 17;
                    let mut ms = vec![(c - w, qc - w), (c, qc), (c + w, qc + w), (c - w, qc + w), (c + w, qc - w)];
                    for _ in 0..4 { ms.push((c - w + 2.0 * w * lcg(&mut seed), qc - w + 2.0 * w * lcg(&mut seed))); }
                    let mut verdict = String::from("same");
                    for (mp, mq) in ms {
                        let (mb, member) = match std::panic::catch_unwind(|| run(pose, mp, mq)) { Ok(r) => r, Err(_) => { verdict = format!("MEMBER PANIC at {mp:e},{mq:e}"); break; } };
                        if mb != built { verdict = format!("PARTS outcome at {mp:e},{mq:e}: box {built:?} member {mb:?}"); break; }
                        if member.verdicts != over.verdicts || member.marks != over.marks {
                            let at = member.verdicts.iter().zip(&over.verdicts).position(|(a, b)| a != b);
                            verdict = format!("PARTS record at {mp:e},{mq:e}: verdict {at:?} of {} / {}", member.verdicts.len(), over.verdicts.len());
                            break;
                        }
                    }
                    if verdict != "same" { parted += 1; }
                    writeln!(log, "{label}: CLOSED {} {verdict}", built.unwrap()).unwrap();
                }
            }
        }
    }
    let path = std::env::var("PROBE_OUT").unwrap_or_else(|_| "boxes.out".into());
    std::fs::write(&path, &log).unwrap();
    println!("closed {closed}, parted {parted}; log at {path}");
}
