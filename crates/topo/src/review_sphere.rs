//! Review probe: the sphere's cap, this reading against the old.
#![allow(clippy::all, clippy::pedantic)]
use super::*;
use crate::region::as_mutant;

#[test]
fn review_sphere_old_and_new() {
    let t0 = std::time::Instant::now();
    let (mut n, mut legs, mut wrong, mut lost, mut new, mut differ) = (0, 0, 0, 0, 0, 0);
    'all: for eps in [1e-6, 1e-9, 1e-11] { for band in [Band::new(0.5 * eps, eps).unwrap(), Band::new(eps, 10.0 * eps).unwrap()] {
        for psi in RADII { for moved in [0.0, 0.9 * eps, -0.9 * eps] {
        if t0.elapsed().as_secs() > 45 { println!("cut at {eps} {psi}"); break 'all }
        let region = cap(1.0, moved, false);
        for (q, target, first_forward, want) in paths(1.0, moved, psi, band) {
            let door = |m| as_mutant(m, || region.contains(q, band)).ok().flatten();
            let mut note = |now: Option<bool>, old: Option<bool>| {
                wrong += usize::from(now == Some(!want));
                lost += usize::from(now.is_none() && old.is_some());
                new += usize::from(now.is_some() && old.is_none());
                differ += usize::from(now.is_some() && old.is_some() && now != old);
            };
            n += 1; note(door(0), door(1));
            for then_forward in [true, false] {
                let path = Path::Aimed { target, first: LegFamily::Crossing, first_forward, then_forward };
                let foot = QueryFoot::read(region.charted.surface(), q, band);
                let leg = |m| as_mutant(m, || read_path(&region, foot, path, band)).ok();
                legs += 1; note(leg(0), leg(1));
            }
        }
    }}}}
    println!("sphere: {n} doors, {legs} paths, {wrong} wrong, {lost} lost, {new} new, {differ} differ");
    assert_eq!(wrong + differ, 0);
}
