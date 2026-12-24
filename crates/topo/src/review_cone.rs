//! Review probe: the cone's strip, this reading against the old.
#![allow(clippy::all, clippy::pedantic)]
use super::*;
use crate::region::as_mutant;

#[test]
fn review_cone_old_and_new() {
    let t0 = std::time::Instant::now();
    let (mut n, mut wrong, mut lost, mut new, mut differ) = (0, 0, 0, 0, 0);
    'all: for eps in [1e-6, 1e-9, 1e-11] { for band in bands(eps) { for edges in [Edges::Circles, Edges::Ellipses] { for deg in HALF_ANGLES { for moved in stands(eps) {
        if t0.elapsed().as_secs() > 45 { println!("cut at {eps} {deg}"); break 'all }
        let pose = Pose { half_angle: deg.to_radians(), edges, moved };
        let region = pose.region(LEVELS);
        for ((u, v), want) in pose.stations(LEVELS, band) {
            let p = region.charted.surface().eval(u, v);
            let now = region.contains(p, band).ok().flatten();
            let old = as_mutant(1, || region.contains(p, band)).ok().flatten();
            n += 1; wrong += usize::from(now == Some(!want));
            lost += usize::from(now.is_none() && old.is_some());
            new += usize::from(now.is_some() && old.is_none());
            differ += usize::from(now.is_some() && old.is_some() && now != old);
        }
    }}}}}
    println!("cone: {n} asked, {wrong} wrong, {lost} lost, {new} new, {differ} differ");
    assert_eq!(wrong + lost + differ, 0);
}
