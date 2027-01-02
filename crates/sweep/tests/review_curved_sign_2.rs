//! **The second review of PR 11018**: rays shallower to a curved edge than
//! `review_curved_sign` draws them, at poses stated from the review's draws.
//! Every row here is red at c10eb8b77fa but the flat arc's.
//!
//! `topo::test_support::ray_at` casts its ray 10° off the `normal` it is
//! handed, so a row that hands it a direction shallow to an edge casts a ray
//! at a sine of 0.06 or more to it. The `normal`s below are the ones whose
//! cast ray is the shallow one.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::k_stats::Bracket;
use geom_core::{Affine3, Band, Interval, Point2, Point3, Real, Tol, Vec3};
use sweep::test_support::{bored_cylinder, boss, finished, prism};
use topo::Body;

/// What `ray` reads of the solid of `body`'s first face, from far outside:
/// its net count, or why it reads nothing.
fn net(body: &Body<f64>, q: [f64; 3], d: [f64; 3], band: Band) -> Result<i32, String> {
    let ray = geom::Ray::starting(
        Point3::new(q[0], q[1], q[2]),
        geom::stated_direction(Vec3::new(d[0], d[1], d[2])),
        -50.0,
    );
    let (face, _) = body.faces().next().unwrap();
    let hits = topo::test_support::ray_counts(body, face, &ray, band, (0, false))?;
    if hits.iter().any(|h| h.3) {
        return Err(format!("a mark among {hits:?}"));
    }
    Ok(hits.iter().map(|h| h.2).sum())
}

/// **A ray passing a rim in band at a sine of 7e-5 to 4e-4 is read**, no
/// corner within 1e7 ε of it. Main reads each. Red where a search that rounding
/// keeps from settling within ε/4 sets the ray aside.
#[test]
fn a_ray_shallow_to_a_rim_is_read() {
    let tol = Tol::witness();
    if tol.eps() != 1e-9 {
        return;
    }
    let band = Band::linear(tol).unwrap();
    let boss = boss(true, tol);
    let bored = bored_cylinder(0.3, 0.4, 0.7, tol);
    let rays = [
        (
            &boss,
            [
                0.9369733020763494,
                1.0919188625884598e-8,
                -0.34940092942358764,
            ],
            [
                -0.3493017392387388,
                5.2788038673775455e-5,
                -0.9370102945956438,
            ],
        ),
        (
            &boss,
            [-0.3485494027635979, 0.9999999902753507, 0.35848750729804907],
            [
                -0.7169834867947479,
                4.379587791564935e-6,
                -0.6970901517339525,
            ],
        ),
        (
            &boss,
            [0.8786026600616941, 0.9999999923151797, 0.47755350517794104],
            [
                0.4773289291091191,
                5.411920732773799e-5,
                -0.8787246955142738,
            ],
        ),
        (
            &bored,
            [
                0.47637743062663485,
                -0.29011461199131894,
                0.9999999974913487,
            ],
            [
                0.9669753470406924,
                0.25486992007595427,
                -4.534323427651083e-5,
            ],
        ),
        (
            &bored,
            [
                -0.7006482869727079,
                0.7135068042863725,
                1.1235418977255883e-9,
            ],
            [
                -0.7134278479953442,
                -0.7007286882664904,
                -0.00010557014634252833,
            ],
        ),
    ];
    let read: Vec<_> = rays.iter().map(|(b, q, d)| net(b, *q, *d, band)).collect();
    assert!(read.iter().all(|r| *r == Ok(0)), "{read:#?}");
}

/// **A ray beside a flat arc is read at the least ε**, the rim of a lens whose
/// sides turn on a radius of 12.5. There rounding moves the distance by more than
/// the search's last steps do, so the nearest place can read no nearer than the
/// one before it. Main reads each. Red where the search steps only to a place
/// that brings the ray nearer.
#[test]
fn a_ray_beside_a_flat_arc_is_read_at_the_least_eps() {
    let tol = Tol::witness();
    if tol.eps() != 1.37e-12 {
        return;
    }
    let band = Band::linear(tol).unwrap();
    let v = |x: f64| (Point2::new(x, 0.0), 0.02);
    let lens = prism(vec![v(0.0), v(1.0)], 1.0, tol);
    let rays = [
        (
            [
                0.584536641362205,
                -0.009714253279525218,
                -2.6738474839625966e-11,
            ],
            [
                0.9930445071322088,
                0.009554875957546444,
                -0.11735123007444073,
            ],
        ),
        (
            [
                0.2834437121859952,
                -0.008124744405983412,
                -1.122713758723974e-12,
            ],
            [0.99984998275869, -0.01732072313769671, 6.728621635688265e-5],
        ),
        (
            [
                0.6625127686209099,
                0.008943961801541122,
                -1.2465572833775302e-11,
            ],
            [
                -0.9941415937287399,
                0.010326784648929166,
                -0.10759112016005745,
            ],
        ),
    ];
    let read = rays.map(|(q, d)| net(&lens, q, d, band));
    assert!(read.iter().all(|r| *r == Ok(0)), "{read:#?}");
}

/// The body, the aim, the `normal`, what the box moves the aim along.
type Pose = (usize, [f64; 3], [f64; 3], [f64; 3]);

/// **A box of rays shallow to a rim that certifies holds no member that
/// refuses**: the box answers `Out` with nothing open, as its middle does, and
/// a member's own search settles nowhere, for rounding, and sets its ray aside.
#[test]
fn a_certified_box_of_shallow_rays_holds_no_member_that_refuses() {
    fn lens<T: topo::AtRestPolicy + geom_core::Bounds>(which: usize, tol: Tol) -> Body<T> {
        let c = T::from_f64;
        let v = |x: f64, b: f64| (Point2::new(c(x), c(0.0)), c(b));
        let sides = [[v(0.0, 0.5), v(1.0, -0.49)], [v(0.5, 1.0), v(-0.5, 0.0)]];
        prism(sides[which].to_vec(), T::one(), tol)
    }
    fn read<T: geom_brep::ScalarLanes>(
        body: &Body<T>,
        face: topo::FaceKey,
        aim: Point3<T>,
        n: Vec3<f64>,
        band: Band,
    ) -> (String, usize) {
        let c = T::from_f64;
        let frame = Bracket::open();
        let says =
            topo::test_support::ray_at(body, face, aim, Vec3::new(c(n.x), c(n.y), c(n.z)), band);
        (says, frame.finish().escalations.len())
    }
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let eps = tol.eps();
    let iv = <Interval as Real>::from_f64;
    let poses: &[Pose] = if eps == 1e-9 {
        &[
            (
                0,
                [0.9123167800157146, -0.0922014577115227, -5e-9],
                [0.6644993468332971, 0.7379027380610492, -0.11806848529615348],
                [-0.6516739698252992, 0.7584992004294631, 0.0],
            ),
            (
                1,
                [0.12779580538259872, 0.48339242559913265, -5e-9],
                [
                    -0.9846399366728573,
                    0.12850002381902156,
                    -0.11820295676243787,
                ],
                [-0.25559160820928134, -0.9667848415304169, 0.0],
            ),
        ]
    } else if eps == 1.37e-12 {
        &[(
            0,
            [0.16780197859120688, -0.1507742647162989, 1.00000000000685],
            [
                0.9065133550169489,
                -0.40565600940436664,
                -0.11694759172398485,
            ],
            [-0.5250448528031889, -0.85107455757112, 0.0],
        )]
    } else {
        &[]
    };
    let mut bad = Vec::new();
    for &(which, q, n, along) in poses {
        let [q, n, along] = [q, n, along].map(|v| Vec3::new(v[0], v[1], v[2]));
        let (at, over) = (lens::<f64>(which, tol), lens::<Interval>(which, tol));
        let (face, _) = at.faces().next().unwrap();
        let one = |x: f64| read(&at, face, Point3::origin() + q + along * x, n, band);
        for half in [1e-4, 2e-4, 3e-4, 4e-4, 5e-4, 6e-4, 7e-4, 8e-4, 9e-4] {
            let half = half * eps;
            let v = |v: Vec3<f64>| Vec3::new(iv(v.x), iv(v.y), iv(v.z));
            let aim =
                Point3::<Interval>::origin() + v(q) + v(along) * Interval::from_bounds(-half, half);
            let (says, open) = read(&over, face, aim, n, band);
            if !says.contains("Side(Out)") || open > 0 || !one(0.0).0.contains("Side(Out)") {
                continue;
            }
            let refuse = (0..=200)
                .filter(|&i| {
                    one((f64::from(i) / 100.0 - 1.0) * half)
                        .0
                        .contains("SetAside")
                })
                .count();
            if refuse > 0 {
                bad.push(format!(
                    "body {which} ±{:.0e} ε: {refuse} of 201 members refuse",
                    half / eps
                ));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// **A ray that meets a spline edge and answers leaves nothing of which
/// crossing the edge stands for**, at `f64`: the crossing is read from no
/// distance at all to the gap at its foot (15 ε to 34 ε), since a spline has no
/// closed-form lower bound, so one past the band is never read past it. The
/// edge is where a rod of radius 0.6 leaves one of radius 1.
#[test]
fn a_ray_that_meets_a_spline_edge_leaves_its_crossing_decided() {
    let tol = Tol::witness();
    if tol.eps() != 1e-9 {
        return;
    }
    let band = Band::linear(tol).unwrap();
    let rod = |r: f64, z0: f64, z1: f64| {
        let v = vec![(Point2::new(r, 0.0), 1.0), (Point2::new(-r, 0.0), 1.0)];
        sweep::test_support::prism_at(v, z0, z1 - z0, tol)
    };
    let moved = |b: &Body<f64>, m: Affine3<f64>| {
        topo::transform_rigid(b, &geom_core::test_support::rigid(&m, tol)).unwrap()
    };
    let turn = |axis, by| Affine3::rotation_about_axis(Point3::origin(), axis, by);
    let through = moved(&rod(1.0, -2.0, 2.0), turn(Vec3::unit_z(), 0.4));
    let branch = moved(
        &rod(0.6, 0.0, 2.0),
        turn(Vec3::unit_x(), -core::f64::consts::FRAC_PI_2),
    );
    let branch = moved(&branch, Affine3::translation(Vec3::new(0.1, 0.0, 0.0)));
    let cut = topo::subtract(
        &finished("through", through, tol),
        &finished("branch", branch, tol),
        tol,
    )
    .unwrap();
    let body = topo::FinishedBody::into_body(cut.body().unwrap().body.clone());
    let frame = Bracket::open();
    let read = net(
        &body,
        [0.6472998270119474, 0.7622354834446586, 0.24589204020381933],
        [-0.3862790311214776, 0.34203673771402066, 0.8566209080858364],
        band,
    );
    let open: Vec<_> = frame
        .finish()
        .escalations
        .iter()
        .map(|e| format!("{:?}", e.source))
        .filter(|e| e.contains("MetEdgeRepresents"))
        .collect();
    assert_eq!(read, Ok(0));
    assert!(open.is_empty(), "{open:#?}");
}
