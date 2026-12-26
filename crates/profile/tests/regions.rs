//! **A profile's loops bound regions by the even-odd rule**: a loop an
//! even number of others contain is a region's outer boundary, and one
//! an odd number contain is a hole in the region just outside it. Which
//! loops make a region is the same in every written order, and loops
//! that meet or touch are refused whatever regions they would bound.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common;

use common::{chain, circle_h, lift, profile, rect, tol};
use geom_core::{Interval, Point2};
use profile::{
    ContactKind, Decision, ProfileError, ProfileLoop, RegionLoops, StructureRefusal,
    StructureRefusalKind, ValidatedProfile,
};

/// Two plates side by side, the first with two holes, one of them
/// holding an island that has a hole of its own. Written outermost
/// first; [`WANT`] is its regions by written index.
fn forest() -> Vec<ProfileLoop<f64>> {
    vec![
        rect(0.0, 0.0, 20.0, 10.0),
        rect(1.0, 1.0, 8.0, 8.0),
        circle_h(15.0, 5.0, 2.0),
        rect(2.0, 2.0, 6.0, 6.0),
        circle_h(5.0, 5.0, 1.0),
        rect(30.0, 0.0, 4.0, 4.0),
    ]
}

const WANT: [(usize, &[usize]); 3] = [(0, &[1, 2]), (3, &[4]), (5, &[])];

/// Every order of `0..n`.
fn orders(n: usize) -> Vec<Vec<usize>> {
    if n == 0 {
        return vec![Vec::new()];
    }
    orders(n - 1)
        .into_iter()
        .flat_map(|o| {
            (0..n).map(move |at| {
                let mut o = o.clone();
                o.insert(at, n - 1);
                o
            })
        })
        .collect()
}

/// Twice the signed area under the chord polygon: its sign is the way a
/// loop of lines and half turns runs, once each half turn's middle is
/// counted.
fn turns_ccw(lp: &profile::ValidatedLoop<f64>) -> bool {
    let sum: f64 = lp
        .segments()
        .iter()
        .map(|s| {
            let bow = match s.kind {
                profile::SegmentKind::Arc { arc, .. } => {
                    arc.radius * arc.radius * (arc.sweep - arc.sweep.sin())
                }
                profile::SegmentKind::Line { .. } => 0.0,
                profile::SegmentKind::Ellipse { .. } => profile::test_support::no_ellipse_arc(),
            };
            s.start.x * s.end.y - s.start.y * s.end.x + bow
        })
        .sum();
    sum > 0.0
}

#[test]
fn even_depth_is_material_and_odd_depth_a_hole_in_every_written_order() {
    let loops = forest();
    let of = |vp: &ValidatedProfile<f64>| {
        vp.regions()
            .iter()
            .map(|r| {
                assert!(turns_ccw(r.outer()), "an outer boundary runs ccw");
                assert!(r.holes().iter().all(|h| !turns_ccw(h)), "a hole runs cw");
                (r.outer().vertices()[0].to_array(), r.holes().len())
            })
            .collect::<Vec<_>>()
    };
    let starts: Vec<_> = loops.iter().map(|l| l.vertices()[0].to_array()).collect();
    let all = orders(loops.len());
    assert_eq!(all.len(), 720);
    for order in all {
        let written = order.iter().map(|&i| loops[i].clone()).collect();
        let (vp, record) = profile(written).validate_recording(tol()).unwrap();
        // The regions, by the index each loop has in `forest`.
        let mut got: Vec<(usize, Vec<usize>)> = record
            .regions()
            .expect("a validation's record nests")
            .into_iter()
            .map(|RegionLoops { outer, holes }| {
                assert!(holes.is_sorted(), "holes keep the written order");
                let mut holes: Vec<usize> = holes.iter().map(|&h| order[h]).collect();
                holes.sort_unstable();
                (order[outer], holes)
            })
            .collect();
        let written_first: Vec<_> = got.iter().map(|&(o, ref h)| (starts[o], h.len())).collect();
        assert_eq!(
            of(&vp),
            written_first,
            "the form is the record's, in {order:?}"
        );
        got.sort();
        let want: Vec<_> = WANT.iter().map(|&(o, h)| (o, h.to_vec())).collect();
        assert_eq!(got, want, "in the order {order:?}");
    }
}

#[test]
fn canonical_loops_are_counted_region_by_region() {
    let (vp, record) = profile(forest()).validate_recording(tol()).unwrap();
    assert_eq!(
        vp.region_loops(),
        [(0, vec![1, 2]), (3, vec![4]), (5, vec![])]
            .map(|(outer, holes)| RegionLoops { outer, holes })
    );
    // An island written before the hole it stands in is region 1's
    // outer loop still, and the plate's holes come before it.
    let mut loops = forest();
    loops.swap(1, 3);
    let (vp, moved) = profile(loops.clone()).validate_recording(tol()).unwrap();
    assert_eq!(record.canonical_order(), Ok(vec![0, 1, 2, 3, 4, 5]));
    assert_eq!(moved.canonical_order(), Ok(vec![0, 2, 3, 1, 4, 5]));
    for (canonical, written) in moved.canonical_order().unwrap().into_iter().enumerate() {
        assert_eq!(moved.canonical_loop(written), Some(canonical));
        let (read, drawn) = (vp.loops().nth(canonical).unwrap(), &loops[written]);
        assert!(read.vertices()[0].equals_exactly(drawn.vertices()[0]));
    }
    assert_eq!(moved.canonical_loop(6), None);
}

#[test]
fn a_profile_of_no_loops_has_no_regions() {
    let vp = profile(Vec::new()).validate(tol()).unwrap();
    assert!(vp.regions().is_empty());
    assert_eq!(vp.region_loops(), []);
}

/// The scalar and the plane a form crosses to leave its regions alone,
/// and validating at an interval finds the same ones.
#[test]
fn every_mint_of_the_form_keeps_the_regions() {
    let raw = profile(forest());
    let (vp, record) = raw.validate_recording(tol()).unwrap();
    let want = vp.region_loops();
    assert_eq!(vp.value_channel().unwrap().region_loops(), want);
    assert_eq!(
        vp.clone()
            .on_plane(profile::SketchPlane::xy())
            .region_loops(),
        want
    );
    let boxed = lift::<Interval>(&raw);
    assert_eq!(boxed.validate(tol()).unwrap().region_loops(), want);
    assert_eq!(
        boxed
            .validate_guided(tol(), &record)
            .unwrap()
            .region_loops(),
        want
    );
}

/// A record that puts a loop elsewhere than this pass finds it refuses
/// at the containment it got wrong.
#[test]
fn a_guided_pass_refuses_a_record_of_other_regions() {
    let raw = profile(vec![rect(0.0, 0.0, 2.0, 2.0), rect(5.0, 0.0, 1.0, 1.0)]);
    let (_, mut record) = raw.validate_recording(tol()).unwrap();
    record.loops[1].inside = vec![0];
    assert_eq!(
        record.regions(),
        Ok(vec![RegionLoops {
            outer: 0,
            holes: vec![1]
        }])
    );
    let Err(ProfileError::Structure(StructureRefusal { decision, kind })) =
        raw.validate_guided(tol(), &record)
    else {
        panic!("the record and the pass disagree");
    };
    assert_eq!(
        decision,
        Decision::Containment {
            loop_: 1,
            against: 0
        }
    );
    assert!(matches!(kind, StructureRefusalKind::Flipped { .. }));
}

/// Containments that are no nesting order no loops: a loop inside one
/// it contains, one inside a loop the record does not hold, and one
/// directly inside two that are not inside each other.
#[test]
fn a_record_that_does_not_nest_names_its_stray_hole() {
    let (_, record) = profile(vec![
        rect(0.0, 0.0, 2.0, 2.0),
        rect(5.0, 0.0, 1.0, 1.0),
        rect(8.0, 0.0, 1.0, 1.0),
    ])
    .validate_recording(tol())
    .unwrap();
    for (inside, stray) in [
        ([vec![1], vec![0], vec![]], 0),
        ([vec![], vec![7], vec![]], 1),
        ([vec![], vec![], vec![0, 1, 9]], 2),
    ] {
        let mut broken = record.clone();
        for (l, inside) in broken.loops.iter_mut().zip(inside) {
            l.inside = inside;
        }
        assert_eq!(broken.regions(), Err(stray));
        assert_eq!(broken.canonical_order(), Err(stray));
        assert_eq!(broken.canonical_loop(0), None);
        assert_eq!(broken.canonical_vertex(0, 0), None);
    }
}

/// Two loops side by side, and a loop inside another's hole: the gap
/// between them, in units of ε.
fn side_by_side(gap: f64) -> Vec<ProfileLoop<f64>> {
    vec![rect(0.0, 0.0, 1.0, 1.0), rect(1.0 + gap, 0.25, 1.0, 0.5)]
}

fn island(gap: f64) -> Vec<ProfileLoop<f64>> {
    vec![
        rect(-1.0, -1.0, 4.0, 4.0),
        rect(0.0, 0.0, 1.0, 1.0),
        rect(0.25, 0.25, 0.75 - gap, 0.5),
    ]
}

/// Loops within ε of each other touch, and loops well past it are
/// apart, however small ε is: whether two regions are apart is the
/// contact verdict every pair of loops gets.
#[test]
fn regions_that_touch_refuse_and_regions_apart_validate() {
    let eps = tol().eps();
    for (name, scene, n) in [
        ("side by side", side_by_side as fn(f64) -> _, 2),
        ("island", island, 2),
    ] {
        for touching in [0.0, 0.5 * eps] {
            let err = profile(scene(touching)).validate(tol()).unwrap_err();
            assert!(
                matches!(
                    err,
                    ProfileError::NonSimple {
                        kind: ContactKind::Overlap | ContactKind::Touch,
                        ..
                    }
                ),
                "{name} at {touching:e}: {err:?}"
            );
        }
        let apart = profile(scene(100.0 * eps)).validate(tol()).unwrap();
        assert_eq!(apart.regions().len(), n, "{name}");
        let boxed = lift::<Interval>(&profile(scene(100.0 * eps)))
            .validate(tol())
            .unwrap();
        assert_eq!(boxed.regions().len(), n, "{name}, boxed");
    }
}

/// A gap between ε and the definite margin decides nothing, and refuses
/// as undecided.
#[test]
fn a_gap_inside_the_band_escalates() {
    let gap = 5.0 * tol().eps();
    for scene in [side_by_side(gap), island(gap)] {
        let err = profile(scene).validate(tol()).unwrap_err();
        assert!(matches!(err, ProfileError::Escalated { .. }), "{err:?}");
    }
}

/// Two loops that cross are no regions, whichever is written first.
#[test]
fn crossing_loops_refuse() {
    let a = rect(0.0, 0.0, 2.0, 2.0);
    let b = chain(&[
        (1.0, 1.0, 0.0),
        (3.0, 1.0, 0.0),
        (3.0, 3.0, 0.0),
        (1.0, 3.0, 0.0),
    ]);
    for loops in [vec![a.clone(), b.clone()], vec![b, a]] {
        let err = profile(loops).validate(tol()).unwrap_err();
        assert!(matches!(err, ProfileError::NonSimple { .. }), "{err:?}");
    }
}

/// Rings one in another, seven deep: the even-odd rule holds at every
/// depth, in every rotation of the written order.
#[test]
fn rings_nest_to_any_depth() {
    let ring = |d: usize| {
        let at = d as f64;
        rect(at, at, 20.0 - 2.0 * at, 20.0 - 2.0 * at)
    };
    for turn in 0..7 {
        let mut depths: Vec<usize> = (0..7).collect();
        depths.rotate_left(turn);
        let vp = profile(depths.iter().map(|&d| ring(d)).collect())
            .validate_recording(tol())
            .unwrap();
        let written = |d: usize| depths.iter().position(|&at| at == d).unwrap();
        let mut want: Vec<RegionLoops> = [0, 2, 4, 6]
            .map(|d| RegionLoops {
                outer: written(d),
                holes: (d < 6).then(|| written(d + 1)).into_iter().collect(),
            })
            .to_vec();
        want.sort_by_key(|r| r.outer);
        assert_eq!(vp.1.regions(), Ok(want), "written from depth {turn}");
    }
}

/// **A loop's containers are a chain at every depth**: a loop inside two
/// that are not inside each other is refused where it would be a hole's
/// island as where it would be a hole.
#[test]
fn containers_that_are_no_chain_refuse_at_either_parity() {
    let (_, record) = profile(
        (0..5)
            .map(|k| rect(3.0 * f64::from(k), 0.0, 1.0, 1.0))
            .collect(),
    )
    .validate_recording(tol())
    .unwrap();
    for (inside, stray) in [
        // Even depth: inside two loops that stand side by side.
        (vec![vec![], vec![], vec![0, 1], vec![], vec![]], 2),
        // Even depth, one of the two at the depth above, but inside a
        // third loop that does not hold this one.
        (vec![vec![], vec![], vec![0], vec![1, 2], vec![]], 3),
        // Odd depth: the loop just outside is inside one that does not
        // hold this one.
        (vec![vec![], vec![0], vec![], vec![], vec![1, 0, 2]], 4),
        (vec![vec![], vec![], vec![0], vec![2, 1, 0], vec![]], 3),
    ] {
        let mut broken = record.clone();
        for (l, inside) in broken.loops.iter_mut().zip(inside) {
            l.inside = inside;
        }
        assert_eq!(broken.regions(), Err(stray));
    }
}

/// **A refusal of some of a profile's loops names them by their places
/// in the whole profile**.
#[test]
fn loops_wrong_among_others_are_named_by_their_places() {
    let square = |x: f64, w: f64| {
        let square = profile::Step::Rectangle {
            centre: Point2::new(x, x),
            width: w,
            height: w,
        };
        profile::replay(&[square], tol()).unwrap()
    };
    // The third runs across the first, and the second stands apart.
    let loops = vec![square(0.0, 2.0), square(9.0, 1.0), square(1.0, 2.0)];
    let crossing = profile::ConstructedProfile::new(profile::SketchPlane::xy(), loops);
    let wrong = |at: &[usize]| match crossing.wrong_among(at, tol()) {
        Some(ProfileError::NonSimple { first, second, .. }) => {
            [first.loop_index, second.loop_index]
        }
        other => panic!("the first and the third cross: {other:?}"),
    };
    let own = wrong(&[0, 1, 2]);
    assert_eq!(own, [0, 2]);
    assert_eq!(wrong(&[3, 5, 8]), [3, 8]);
}
