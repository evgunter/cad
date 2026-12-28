//! Claim 7's last sentence: the four poses of the row on a conic's branch cut.
#![allow(clippy::all)]
use geom_core::k_stats::Recorded;
use geom_core::{Decide, Interval, Point2, Point3, Tol, Vec3};

fn run<T>(pose: usize, dx: T) -> (Result<String, String>, Recorded)
where T: Decide + geom_core::Bounds + topo::AtRestPolicy,
{
    let tol = Tol::witness();
    let k = T::from_f64;
    let (prof, turn, v, n): (&[(f64, f64)], Option<f64>, [f64; 3], [f64; 3]) = match pose {
        0 => (&[(0.0, 0.0), (3.0, 0.0), (1.0, 2.0), (1.0, 3.0), (0.0, 3.0)], None, [1.0, 2.0, 0.0], [1.0, 1.0, 1.0]),
        1 => (&[(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)], Some(4.0), [2.0, 0.0, 0.0], [-1.0, -2.0, -2.0]),
        2 => (&[(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)], Some(5.5), [0.0, 2.0, 0.0], [-0.5, 0.5, 0.0]),
        _ => (&[(0.0, 0.0), (2.0, 0.0), (2.0, 3.0), (1.0, 3.0), (0.0, 1.0)], Some(4.0), [0.0, 1.0, 0.0], [-0.5, 1.0, -1.0]),
    };
    let verts: Vec<(Point2<T>, T)> = prof.iter().map(|&(x, y)| (Point2::new(k(x), k(y)), k(0.0))).collect();
    let rev = match turn { None => sweep::Revolution::Full, Some(t) => sweep::Revolution::Partial(k(t)) };
    let body = sweep::test_support::revolved_about_y_at(verts, rev, tol);
    let body = topo::test_support::finished("the body", body, tol);
    let plane = topo::test_support::split_plane(Point3::new(k(v[0]) + dx, k(v[1]), k(v[2])), Vec3::new(k(n[0]), k(n[1]), k(n[2])), tol);
    let (built, run) = geom_core::k_stats::detached(|| topo::split(&body, &plane, tol).map(|r| format!("{}{}", r.above.body().is_some() as u8, r.below.body().is_some() as u8)).map_err(|e| format!("{e:?}").chars().take(100).collect::<String>()));
    (built, run.recorded().clone())
}

fn shut(run: &Recorded) -> bool {
    let unread = |m: &geom_core::k_stats::Mark| m.candidate().is_some_and(|(c, _)| !c.answered());
    run.escalations.is_empty() && !run.marks.iter().any(unread)
}

#[test]
fn the_rows_four_poses() {
    for pose in 0..4 {
        for w in [0.0, 1e-13, 1e-10] {
            let (built, over) = run(pose, Interval::from_bounds(-w, w));
            let closes = built.is_ok() && shut(&over);
            let mut line = format!("pose {pose} w {w:e}: {} {:?} escalations {} verdicts {}", if closes { "CLOSED" } else { "OPEN" }, built, over.escalations.len(), over.verdicts.len());
            if !closes {
                if let Some(e) = over.escalations.first() { line.push_str(&format!(" first escalation {}", format!("{e:?}").chars().take(160).collect::<String>())); }
            }
            for at in [-w, 0.0, w] {
                let (mb, member) = run(pose, at);
                let at_ = member.verdicts.iter().zip(&over.verdicts).position(|(a, b)| a != b);
                let same = member.verdicts == over.verdicts && member.marks == over.marks;
                line.push_str(&format!(" | member {at:e} {:?} {}", mb.as_ref().map(|s| s.as_str()).map_err(|e| &e[..e.len().min(30)]), if same { "same".to_string() } else { format!("PARTS at {at_:?} of {}: {}", member.verdicts.len(), at_.map(|i| format!("{:?} vs {:?}", member.verdicts[i], over.verdicts[i]).chars().take(200).collect::<String>()).unwrap_or_default()) }));
            }
            println!("{line}");
        }
    }
}
