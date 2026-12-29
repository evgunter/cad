//! **Two lofts of square sections, one standing on the other.** Each side
//! wall is a spline surface, and the rim that two walls share is straight:
//! a side row of both, and so their edge, as a round rim is.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, RigidMotion, Tol};
use profile::test_support::bulge_loop;
use sweep::test_support::{brick, finished, stacked_at};
use topo::test_support::{pinned_volume, volume_at};
use topo::{AtRestBody, BooleanError, BooleanResult};

type Op = fn(&AtRestBody<f64>, &AtRestBody<f64>, Tol) -> Result<BooleanResult<f64>, BooleanError>;

fn tol() -> Tol {
    Tol::witness()
}

/// The loft through centred squares of these half-widths at `zs`,
/// quadratic along `z`.
fn loft(halves: [f64; 3], zs: [f64; 3]) -> AtRestBody<f64> {
    let sections = halves.map(|h| {
        let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
        let at = |(x, y): (f64, f64)| (Point2::new(h * x, h * y), 0.0);
        vec![bulge_loop(corners.map(at).to_vec())]
    });
    let lofted = sweep::loft_body::<f64>(
        &sections,
        &stacked_at(&zs),
        &sweep::LoftMatch::InOrder,
        2,
        tol(),
    )
    .expect("it lofts");
    finished("the loft", lofted.body.into_body(), tol())
}

/// The volume of the loft of half-widths `1, 1 + d, 1` over a unit of
/// height: its middle section halves the loft's parameter, so its half-width
/// at height `s` is `1 + 4d·s(1 − s)`, and `4∫(1 + 4d·s(1 − s))² ds` is this.
fn barrel_volume(d: f64) -> f64 {
    4.0 * (1.0 + 4.0 * d / 3.0 + 8.0 * d * d / 15.0)
}

/// `got` is a closed body of `faces` faces and volume `want`.
fn holds(what: &str, got: Result<BooleanResult<f64>, BooleanError>, faces: usize, want: f64) {
    let body = match got {
        Ok(BooleanResult::Body(b)) => b.body,
        other => panic!("{what}: {other:?}"),
    };
    assert_eq!(body.faces().count(), faces, "{what}: faces");
    let v = pinned_volume(what, &body, tol());
    assert!(
        (v.volume - want).abs() <= v.volume_pad + 1e-12,
        "{what}: {} against {want} within {:e}",
        v.volume,
        v.volume_pad
    );
    let mesh = mesh::tessellate(&body, 5e-3, tol()).unwrap_or_else(|e| panic!("{what}: {e:?}"));
    mesh::validate::check_mesh(&mesh).unwrap_or_else(|e| panic!("{what}: mesh {e:?}"));
}

/// Every op of `low` and `high`, bodies of these volumes that meet in one
/// square alone, in both orders: the union is their eight walls and two
/// caps, a difference is what it is taken from, and nothing is common.
fn stacked(what: &str, (low, l): (&AtRestBody<f64>, f64), (high, h): (&AtRestBody<f64>, f64)) {
    for (order, a, b, va) in [("low, high", low, high, l), ("high, low", high, low, h)] {
        let what = |op| format!("{what}, {op} of {order}");
        let run = |op: Op| op(a, b, tol());
        holds(&what("union"), run(topo::union), 10, l + h);
        holds(&what("difference"), run(topo::subtract), 6, va);
        let common = run(topo::intersect);
        assert!(
            matches!(common, Ok(BooleanResult::Empty)),
            "{}: {common:?}",
            what("intersection")
        );
    }
}

/// The two walls at each side of the rim meet at a crease.
#[test]
fn two_square_lofts_stacked_at_a_crease_unite() {
    let low = loft([1.0, 1.3, 1.0], [0.0, 0.5, 1.0]);
    let high = loft([1.0, 1.2, 1.0], [1.0, 1.5, 2.0]);
    stacked(
        "a crease",
        (&low, barrel_volume(0.3)),
        (&high, barrel_volume(0.2)),
    );
}

/// The upper loft is turned over, so its walls' charts run along the rim
/// against the lower ones'.
#[test]
fn a_square_loft_turned_over_unites_with_the_one_below() {
    let low = loft([1.0, 1.3, 1.0], [0.0, 0.5, 1.0]);
    let up = loft([1.0, 1.2, 1.0], [-2.0, -1.5, -1.0]).into_body();
    let over = topo::transform_rigid(&up, &RigidMotion::half_turn_x()).unwrap();
    let high = finished("the loft turned over", over, tol());
    stacked(
        "turned over",
        (&low, barrel_volume(0.3)),
        (&high, barrel_volume(0.2)),
    );
}

/// The walls run on from one another within 1.5° of smoothly. Their middle
/// sections do not halve the lofts' parameters, so the union is held to the
/// two volumes as measured.
#[test]
fn two_square_lofts_stacked_almost_smoothly_unite() {
    let low = loft([0.7, 0.9, 1.0], [0.0, 0.5, 1.0]);
    let high = loft([1.0, 1.0, 0.9], [1.0, 1.5, 2.0]);
    let volume = |what, b| pinned_volume(what, b, tol()).volume;
    let (l, h) = (volume("low", &low), volume("high", &high));
    stacked("almost smooth", (&low, l), (&high, h));
}

/// The lower loft of a smooth pair, and the upper one whose middle
/// half-width is `d` off running on from it exactly smoothly: the walls
/// lean in at slopes `4·0.2` and `4·(0.2 − d)` at the rim.
fn run_on(d: f64) -> [(AtRestBody<f64>, f64); 2] {
    [
        (loft([1.0, 1.2, 1.0], [0.0, 0.5, 1.0]), barrel_volume(0.2)),
        (
            loft([1.0, 0.8 + d, 1.0], [1.0, 1.5, 2.0]),
            barrel_volume(d - 0.2),
        ),
    ]
}

/// The walls run on into one another smoothly, exactly or off it by a
/// rounding or a hundredth of ε to either side. The seam reads smooth, and
/// it is the row both walls share, so it is described as that.
#[test]
fn two_square_lofts_stacked_smoothly_unite() {
    for d in [0.0, 1e-16, -1e-16, 1e-2 * tol().eps(), -1e-2 * tol().eps()] {
        let [(low, l), (high, h)] = run_on(d);
        stacked(&format!("smooth but for {d:e}"), (&low, l), (&high, h));
    }
}

/// **An operation after the smooth union reads its seam like any other
/// edge**: a cut through the rim takes the united body into two parts whose
/// volumes make it up, by a slab that crosses two of the rim's sides and by
/// a brick in the middle of one.
#[test]
fn a_smooth_union_is_cut_across_its_seam() {
    let [(low, l), (high, h)] = run_on(0.0);
    let Ok(BooleanResult::Body(whole)) = topo::union(&low, &high, tol()) else {
        panic!("the smooth pair unites");
    };
    for (what, x, y, z) in [
        ("a slab", (-3.0, 3.0), (-3.0, 0.1), (-1.0, 3.0)),
        ("a brick", (0.5, 3.0), (0.2, 0.5), (0.7, 1.3)),
    ] {
        let cut = finished(what, brick::<f64>(x, y, z, tol()), tol());
        let parts = [topo::subtract as Op, topo::intersect as Op].map(|op| {
            match op(&whole.body, &cut, tol()) {
                Ok(BooleanResult::Body(b)) => volume_at(what, &b.body, tol(), 1e-4),
                other => panic!("{what}: {other:?}"),
            }
        });
        let [a, b] = &parts;
        let gap = (a.volume + b.volume - (l + h)).abs();
        assert!(
            a.volume > 0.0 && b.volume > 0.0 && gap <= a.volume_pad + b.volume_pad,
            "{what}: {} and {} against {}",
            a.volume,
            b.volume,
            l + h
        );
    }
}

/// The upper loft's section at the rim is wider by 100 ε, so no wall's row
/// is within ε of the other's: every op refuses, in both orders.
#[test]
fn square_lofts_whose_rims_are_apart_refuse() {
    let low = loft([1.0, 1.3, 1.0], [0.0, 0.5, 1.0]);
    let high = loft([1.0 + 100.0 * tol().eps(), 1.2, 1.0], [1.0, 1.5, 2.0]);
    for (order, a, b) in [("low, high", &low, &high), ("high, low", &high, &low)] {
        let got = topo::union(a, b, tol());
        assert!(got.is_err(), "union of {order}: {got:?}");
    }
}

#[test]
fn probe_sweep() {
    let e = tol().eps();
    let mut ds = vec![0.0];
    for k in [1e-2, 0.1, 0.3, 0.5, 1.0, 3.0, 10.0, 30.0, 1e2, 1e3, 1e4] {
        ds.push(k * e);
    }
    ds.extend([1e-5, 1e-4, 1e-3, 1e-2]);
    for d in ds {
        for d in [d, -d] {
            let [(low, l), (high, h)] = run_on(d);
            let show = |got: Result<BooleanResult<f64>, BooleanError>, want: f64| match got {
                Ok(BooleanResult::Body(b)) => {
                    let v = pinned_volume("probe", &b.body, tol());
                    format!(
                        "BUILT {} faces off {:e} pad {:e}",
                        b.body.faces().count(),
                        v.volume - want,
                        v.volume_pad
                    )
                }
                other => format!("{other:?}").chars().take(230).collect(),
            };
            println!(
                "P spline d {d:e} lh {}",
                show(topo::union(&low, &high, tol()), l + h)
            );
            println!(
                "P spline d {d:e} hl {}",
                show(topo::union(&high, &low, tol()), l + h)
            );
            let slab = |y0: f64, w0: f64, y1: f64, w1: f64| {
                let at = |x, y| (Point2::new(x, y), 0.0);
                let sec = vec![at(-w0, y0), at(w0, y0), at(w1, y1), at(-w1, y1)];
                finished(
                    "slab",
                    sweep::test_support::prism::<f64>(sec, 1.0, tol()),
                    tol(),
                )
            };
            let (pl, ph) = (
                slab(-0.5, 1.4, 0.0, 1.0),
                slab(0.0, 1.0, 0.5, 0.6 + 2.0 * d),
            );
            println!(
                "P plane d {d:e} lh {}",
                show(topo::union(&pl, &ph, tol()), 1.2 + 0.8 + d)
            );
            println!(
                "P plane d {d:e} hl {}",
                show(topo::union(&ph, &pl, tol()), 1.2 + 0.8 + d)
            );
        }
    }
}

#[test]
fn probe_rejoin() {
    let [(low, l), (high, h)] = run_on(0.0);
    let Ok(BooleanResult::Body(whole)) = topo::union(&low, &high, tol()) else {
        panic!()
    };
    println!(
        "P whole v {} e {} f {}",
        whole.body.vertices().count(),
        whole.body.edges().count(),
        whole.body.faces().count()
    );
    let cut = finished(
        "cut",
        brick::<f64>((-3.0, 3.0), (-3.0, 0.1), (-1.0, 3.0), tol()),
        tol(),
    );
    let part = |op: Op| match op(&whole.body, &cut, tol()) {
        Ok(BooleanResult::Body(b)) => b.body,
        o => panic!("{o:?}"),
    };
    let (a, b) = (part(topo::subtract), part(topo::intersect));
    for (a, b) in [(&a, &b), (&b, &a)] {
        match topo::union(a, b, tol()) {
            Ok(BooleanResult::Body(x)) => println!(
                "P rejoin v {} e {} f {} off {:e}",
                x.body.vertices().count(),
                x.body.edges().count(),
                x.body.faces().count(),
                pinned_volume("r", &x.body, tol()).volume - l - h
            ),
            o => println!("P rejoin {o:?}"),
        }
    }
}

#[test]
fn probe_over() {
    let low = loft([1.0, 1.2, 1.0], [0.0, 0.5, 1.0]);
    let up = loft([1.0, 0.8, 1.0], [-2.0, -1.5, -1.0]).into_body();
    let high = finished(
        "over",
        topo::transform_rigid(&up, &RigidMotion::half_turn_x()).unwrap(),
        tol(),
    );
    stacked(
        "smooth, turned over",
        (&low, barrel_volume(0.2)),
        (&high, barrel_volume(-0.2)),
    );
}
