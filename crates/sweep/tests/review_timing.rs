//! Reviewer timing of PR 10724 (never merged): a tap and a die over the
//! turns, stage by stage.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, dead_code, unused_imports)]

#[path = "screw_walls_cut_square.rs"]
mod screw_walls_cut_square;
#[path = "sections_swept_along_a_screw.rs"]
mod sections_swept_along_a_screw;

use std::time::Instant;

use screw_walls_cut_square::Pose;
use sections_swept_along_a_screw::{P, m6_climb, tol};
use topo::BooleanResult;

fn best<R>(reps: usize, mut f: impl FnMut() -> R) -> (f64, R) {
    let mut least = f64::INFINITY;
    let mut out = None;
    for _ in 0..reps {
        let t = Instant::now();
        let r = f();
        least = least.min(t.elapsed().as_secs_f64());
        out = Some(r);
    }
    (least, out.unwrap())
}

#[test]
fn review_times() {
    let reps = 2;
    let pose = Pose::upright();
    let turns_list: Vec<f64> = std::env::var("RVW_TURNS")
        .map(|s| s.split(',').map(|x| x.parse().unwrap()).collect())
        .unwrap_or_else(|_| vec![5.0, 10.0, 20.0, 40.0]);
    println!("turns | what | sweep | cut | validate_geometric | mass | pseudomanifold | mesh");
    for turns in turns_list {
        let (len, over, room) = (turns * P, 0.6 * P, 0.3 * P);
        let (t_sweep, tap) = best(reps, || pose.thread((0.1 * P, 1.0), (-over, len + over)));
        let (t_rod, rod) = best(1, || {
            topo::validate_pseudomanifold(&tap, &topo::ContactRecords::default(), tol()).map_err(|e| format!("{e:?}").chars().take(160).collect::<String>())
        });
        println!("      the uncut thread of {turns} + 1.2 turns: pseudomanifold in {t_rod:.3}: {rod:?}");
        let plate = pose.plate((0.0, len));
        let ring = pose.bar(4.0e-3, (-room, len + room));
        for (what, blank) in [("tap", &plate), ("die", &ring)] {
            let (t_cut, made) = best(reps, || match topo::subtract(blank, &tap, tol()).unwrap() {
                BooleanResult::Body(b) => b,
                BooleanResult::Empty => panic!("empty"),
            });
            let (t_val, ()) = best(reps, || topo::validate_geometric(&made.body, tol()).unwrap());
            let at = topo::test_support::pinned_resolution(tol());
            let (t_mass, _) = best(reps, || topo::mass_properties(&made.body, tol(), at).unwrap().enclosure.volume);
            let (t_pm, pm) = best(1, || {
                topo::validate_pseudomanifold(&made.body, made.contacts(), tol()).map_err(|e| format!("{e:?}").chars().take(160).collect::<String>())
            });
            let want = if what == "tap" { 1.0e-4 * len - turns * m6_climb() } else { core::f64::consts::PI * 16.0e-6 * (len + 2.0 * room) - (len + 2.0 * room) / P * m6_climb() };
            let m = topo::mass_properties(&made.body, tol(), at).unwrap().enclosure;
            println!("      volume {:e} for {want:e} (off {:.1e}); pseudomanifold {pm:?}", m.volume, (m.volume - want) / want);
            let (t_mesh, _) = best(reps, || mesh::tessellate(&made.body, 1.0e-4, tol()).unwrap().positions.len());
            println!(
                "{turns:5} | {what} | {t_sweep:.3} | {t_cut:.3} | {t_val:.3} | {t_mass:.3} | {t_pm:.3} | {t_mesh:.3}"
            );
        }
    }
}
