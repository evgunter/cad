//! Two surfaces' nets read as one (`crate::one_net`): every spelling of one
//! surface the reading knows, nets apart by each side of the band's two
//! edges, what it leaves undecided, and its two bounds against samples.

#![allow(clippy::unwrap_used, clippy::panic)]

use geom::NurbsSurface;
use geom_core::spline::{KnotVector, Knots};
use geom_core::{Band, Decide, Dual64, Interval, Point3, Tol, Vec3};

use super::{NetsUndecided, OneSurface, hull_clearance, one_surface, surfaces_part};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// `eps` of the run.
fn eps() -> f64 {
    Tol::witness().eps()
}

/// Just past the band, and no nearer than `f64` resolves the direction of
/// a point off a patch a metre across.
fn near_by() -> f64 {
    (20.0 * eps()).max(1e-9)
}

/// A bicubic-by-quadratic wall, bent both ways and like none of its
/// reversals, over interior knots that are no dyadic numbers; the weights
/// one, or not.
fn wall(rational: bool) -> NurbsSurface<f64> {
    let u = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 0.3, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
    let v = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.7, 1.0, 1.0, 1.0], 2).unwrap();
    let (nu, nv) = (5, 4);
    let mut control = Vec::new();
    let mut weights = Vec::new();
    for i in 0..nu {
        for j in 0..nv {
            let (s, t) = (f64::from(i) * 0.4, f64::from(j) * 0.5);
            control.push(Point3::new(s, t, 0.3 * s * s + 0.2 * t * t * s - 0.1 * t));
            weights.push(if rational {
                1.0 + 0.5 * f64::from((i * 3 + j) % 4)
            } else {
                1.0
            });
        }
    }
    NurbsSurface::new(u, v, control, weights).unwrap()
}

/// `s` over the knots `f` and `g` make of its two vectors, the points
/// `move_point` makes of its net.
fn over(
    s: &NurbsSurface<f64>,
    f: impl Fn(f64) -> f64,
    g: impl Fn(f64) -> f64,
    move_point: impl Fn(usize, Point3<f64>) -> Point3<f64>,
) -> NurbsSurface<f64> {
    let through = |k: &Knots<f64>, f: &dyn Fn(f64) -> f64| {
        KnotVector::clamped(k.values().iter().map(|&x| f(x)).collect(), k.degree()).unwrap()
    };
    let control = (s.control().iter().enumerate())
        .map(|(i, &p)| move_point(i, p))
        .collect();
    NurbsSurface::new(
        through(s.knot_values_u(), &f),
        through(s.knot_values_v(), &g),
        control,
        s.weights().to_vec(),
    )
    .unwrap()
}

fn same_net(_: usize, p: Point3<f64>) -> Point3<f64> {
    p
}

/// The surface's distance between two spellings at `n²` pairs of equal
/// fractions of their domains.
fn sampled(a: &NurbsSurface<f64>, b: &NurbsSurface<f64>, n: u32) -> f64 {
    let at = |s: &NurbsSurface<f64>, x: f64, y: f64| {
        let end = |k: &Knots<f64>, x: f64| {
            let v = k.values();
            v[0] + (v[v.len() - 1] - v[0]) * x
        };
        s.eval(end(s.knot_values_u(), x), end(s.knot_values_v(), y))
    };
    let mut far = 0.0_f64;
    for i in 0..=n {
        for j in 0..=n {
            let (x, y) = (f64::from(i) / f64::from(n), f64::from(j) / f64::from(n));
            far = far.max((at(a, x, y) - at(b, x, y)).norm());
        }
    }
    far
}

/// The chart's normal in the middle of the wall's own point.
fn normal(s: &NurbsSurface<f64>, near: Point3<f64>) -> Vec3<f64> {
    let ends = |k: &Knots<f64>| (k.values()[0], k.values()[k.values().len() - 1]);
    let ((ua, ub), (va, vb)) = (ends(s.knot_values_u()), ends(s.knot_values_v()));
    let n = 16;
    let mut best = (f64::INFINITY, Vec3::new(0.0, 0.0, 0.0));
    for i in 1..n {
        for j in 1..n {
            let (u, v) = (
                ua + (ub - ua) * f64::from(i) / f64::from(n),
                va + (vb - va) * f64::from(j) / f64::from(n),
            );
            let p = s.eval(u, v);
            let (hu, hv) = ((ub - ua) * 1e-4, (vb - va) * 1e-4);
            let across = (s.eval(u + hu, v) - p).cross(s.eval(u, v + hv) - p);
            let far = (p - near).norm();
            if far < best.0 {
                best = (far, across);
            }
        }
    }
    best.1
}

/// Every reversal and swap of the wall, each over knots moved by an affine
/// map, is the wall, and the charts agree exactly where the normals do.
///
/// *Breaks if* a map is left out of the ones tried, a turn of the normal
/// is dropped, or a domain is compared unmapped.
#[test]
fn every_spelling_of_one_surface_reads_one() {
    for rational in [false, true] {
        let a = wall(rational);
        let (mid_u, mid_v) = (0.45, 0.4);
        let near = a.eval(mid_u, mid_v);
        for turns in 0..8 {
            let mut b = a.clone();
            if turns & 1 != 0 {
                b = b.reversed_u();
            }
            if turns & 2 != 0 {
                b = b.reversed_v();
            }
            if turns & 4 != 0 {
                b = b.transposed();
            }
            for (scale, shift) in [(1.0, 0.0), (3.7, -11.3), (0.01, 0.3)] {
                let b = over(
                    &b,
                    |u| u * scale + shift,
                    |v| v * (scale + 0.1) - shift,
                    same_net,
                );
                let one = one_surface(&a, &b, band())
                    .unwrap_or_else(|e| panic!("turns {turns}, scale {scale}: {e:?}"));
                let agree = normal(&a, near).dot(normal(&b, near)) > 0.0;
                assert_eq!(one.charts_agree, agree, "turns {turns}, scale {scale}");
            }
        }
    }
}

/// **The reading is the same whichever net is named first**, to the bit of
/// its margin, over knots whose reversal and map onto `[0, 1]` round, with
/// the nets a random share of the band apart about its edges.
///
/// *Breaks if* one net alone is turned, or the charge is levered at one
/// net's size.
#[test]
fn either_net_may_be_named_first() {
    let mut seed = 0x9e37_79b9_7f4a_7c15_u64;
    let mut unit = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        #[allow(clippy::cast_precision_loss)]
        let x = (seed >> 11) as f64 / (1_u64 << 53) as f64;
        x
    };
    let mut said = std::collections::BTreeSet::new();
    for round in 0..64 {
        let a = wall(round % 2 == 0);
        let (scale, shift) = (0.01 + 10.0 * unit(), 100.0 * unit() - 50.0);
        let widths = if round % 4 < 2 {
            0.9 + 0.2 * unit()
        } else {
            12.0 * unit()
        };
        let by = Vec3::new(0.0, 0.0, widths * eps());
        let mut b = over(
            &a,
            |u| u * scale + shift,
            |v| v * 0.3 - shift,
            |_, p| p + by,
        );
        b = if round & 4 != 0 { b.reversed_u() } else { b };
        b = if round & 8 != 0 { b.reversed_v() } else { b };
        b = if round & 16 != 0 { b.transposed() } else { b };
        let (one, other) = (one_surface(&a, &b, band()), one_surface(&b, &a, band()));
        assert_eq!(one, other, "round {round}, {widths} widths");
        said.insert(word(one));
        for agree in [true, false] {
            assert_eq!(surfaces_part(&a, &b, agree), surfaces_part(&b, &a, agree));
        }
    }
    assert_eq!(
        said.into_iter().collect::<Vec<_>>(),
        ["in band", "one", "past"]
    );
}

/// What the reading says, for a table of rows.
fn word(read: Result<OneSurface, NetsUndecided>) -> &'static str {
    match read {
        Ok(_) => "one",
        Err(NetsUndecided::NoBasis) => "no basis",
        Err(NetsUndecided::InBand(_)) => "in band",
        Err(NetsUndecided::Past(_)) => "past",
        Err(NetsUndecided::Folded(_)) => "folded",
    }
}

/// Nets apart by each side of the band's two edges, at one control point
/// and at all: one within the zero, in band between the edges, and past
/// them undecided, never two.
///
/// *Breaks if* a control point is skipped, or the farthest pair is not the
/// one decided.
#[test]
fn nets_apart_read_by_the_farthest_pair() {
    for rational in [false, true] {
        let a = wall(rational);
        let count = a.control().len();
        for (widths, want) in [
            (0.0, "one"),
            (0.5, "one"),
            (0.99, "one"),
            (1.01, "in band"),
            (9.9, "in band"),
            (10.1, "past"),
        ] {
            // A direction of length one with no component zero.
            let by = Vec3::new(2.0, -1.0, 2.0) * (widths * eps() / 3.0);
            for only in (0..count).map(Some).chain([None]) {
                let b = over(
                    &a,
                    |u| u,
                    |v| v,
                    |i, p| {
                        if only.is_none_or(|only| only == i) {
                            p + by
                        } else {
                            p
                        }
                    },
                );
                for b in [b.clone(), b.reversed_u().transposed()] {
                    assert_eq!(
                        word(one_surface(&a, &b, band())),
                        want,
                        "{widths} widths at {only:?}, rational {rational}"
                    );
                }
            }
        }
    }
}

/// One surface on two nets that no map of the parameters carries to each
/// other is undecided: a knot inserted, a degree raised, and every weight
/// scaled by one factor, which no reading compares yet.
#[test]
fn one_surface_on_unrelated_nets_is_undecided() {
    let a = wall(true);
    let others = [
        a.insert_knot_u(0.5, 1).unwrap(),
        a.insert_knot_v(0.2, 1).unwrap(),
        a.elevate_degree_u(1).unwrap(),
        a.elevate_degree_v(1).unwrap(),
    ];
    for b in others {
        assert!(sampled(&a, &b, 12) < 1e-13);
        assert_eq!(word(one_surface(&a, &b, band())), "no basis");
        assert!(surfaces_part(&a, &b, true).is_none());
    }
    let heavier = NurbsSurface::new(
        a.knot_values_u().clone(),
        a.knot_values_v().clone(),
        a.control().to_vec(),
        a.weights().iter().map(|w| w * 2.0).collect(),
    )
    .unwrap();
    assert_eq!(word(one_surface(&a, &heavier, band())), "no basis");
}

/// A patch smaller than the band is itself under a map that turns its
/// normal over, so it has no side and is undecided: where that map is
/// decided to fit, and where it is in band.
///
/// *Breaks if* the first map that fits answers alone, or one left open is
/// taken not to fit, whichever way it turns the normal.
#[test]
fn a_patch_within_the_band_of_itself_folded_is_undecided() {
    let a = wall(false);
    let middle = a.eval(0.5, 0.5);
    for (size, folds_in_band) in [(0.05, false), (0.5, true)] {
        let small = over(
            &a,
            |u| u,
            |v| v,
            |_, p| middle + (p - middle) * (size * eps()),
        );
        let part = surfaces_part(&small, &small, false).unwrap() / eps();
        assert_eq!(part > 1.1 && part < 9.0, folds_in_band, "{part}");
        for b in [small.clone(), small.reversed_u()] {
            assert_eq!(word(one_surface(&small, &b, band())), "folded", "{size}");
        }
    }
}

/// What the knots' difference is charged is no less than it moves the
/// surface, and a difference past the band by its charge is not one. The
/// last nets are the bound's worst: a light point on a knot beside a short
/// run, its neighbours heavy and a diagonal away. They move by half the
/// charge.
///
/// *Breaks if* the charge is dropped, or loses its weight ratio, its short
/// run or its factor.
#[test]
fn the_knots_charge_holds_what_they_move() {
    for rational in [false, true] {
        let a = wall(rational);
        for by in [1e-2, 1e-4, 1e-7] {
            let nudge = |x: f64| if x > 0.0 && x < 1.0 { x + by } else { x };
            for b in [
                over(&a, nudge, |v| v, same_net),
                over(&a, |u| u, nudge, same_net),
            ] {
                let bound = surfaces_part(&a, &b, true).unwrap();
                let moved = sampled(&a, &b, 40);
                assert!(moved > 0.0 && moved <= bound, "{moved:e} against {bound:e}");
                if by > 1e-3 {
                    assert_eq!(word(one_surface(&a, &b, band())), "past");
                }
            }
        }
    }
    let knots = |inner: &[f64]| {
        let k = [&[0.0, 0.0][..], inner, &[1.0, 1.0]].concat();
        KnotVector::clamped(k, 1).unwrap()
    };
    let (run, heavy) = (0.01, 10.0);
    let tent = |inner: f64| {
        let control = [1.0, 0.0, 1.0]
            .iter()
            .flat_map(|&x| [0.0, 1e-3].map(|y| Point3::new(x, y, 0.0)))
            .collect();
        let weights = [heavy, 1.0, heavy].iter().flat_map(|&w| [w; 2]).collect();
        NurbsSurface::new(knots(&[inner]), knots(&[]), control, weights).unwrap()
    };
    let (a, b) = (tent(run), tent(run + 1e-7));
    for (a, b) in [(a.clone(), b.clone()), (a.transposed(), b.transposed())] {
        let bound = surfaces_part(&a, &b, true).unwrap();
        // The knot is one of the samples.
        let moved = sampled(&a, &b, 100);
        assert!(moved <= bound, "{moved:e} against {bound:e}");
        assert!(bound <= 2.1 * moved, "{bound:e} against {moved:e}");
    }
}

/// The hull's clearance is no more than the distance to the patch, is
/// positive beside it, and is not positive on it.
///
/// *Breaks if* the bound is read at one control point and not at the
/// least of them, or the turns stall beside a side of the patch.
#[test]
fn a_points_clearance_is_under_its_distance() {
    for rational in [false, true] {
        let a = wall(rational);
        let nearest = |p: Point3<f64>| {
            let mut near = f64::INFINITY;
            for i in 0..=40 {
                for j in 0..=40 {
                    let q = a.eval(f64::from(i) / 40.0, f64::from(j) / 40.0);
                    near = near.min((p - q).norm());
                }
            }
            near
        };
        for (p, off) in [
            (Point3::new(-1.0, 0.5, 0.0), true),
            (Point3::new(0.8, 3.0, 0.4), true),
            (Point3::new(1.8, 0.2, 2.0), true),
            (Point3::new(0.8, 0.7, 4.0), true),
            (a.eval(0.0, 0.5) + Vec3::new(-near_by(), 0.0, 0.0), true),
            (a.eval(1.0, 0.3) + Vec3::new(near_by(), 0.0, 0.0), true),
            (a.eval(0.4, 0.0) + Vec3::new(0.0, -near_by(), 0.0), true),
            (a.eval(0.4, 0.6), false),
            (a.eval(0.0, 0.0), false),
        ] {
            let read = hull_clearance(&a, p);
            assert!(read <= nearest(p) + 1e-15, "{p:?}: {read:e}");
            assert_eq!(read > 1e-15, off, "{p:?}: {read:e}");
        }
    }
}

/// **Where two maps fit and turn the normal alike, the closer is read**: a
/// flat patch is itself turned half round, up to one corner half a band
/// width off. Turned, it reads the margin that it reads of itself.
///
/// *Breaks if* the first map that fits is read.
#[test]
fn the_closer_of_two_maps_is_read() {
    let k = || Knots::from(KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap());
    let corner = |x: f64, y: f64, z: f64| Point3::new(x, y, z);
    let net = vec![
        corner(0.0, 0.0, 0.5 * eps()),
        corner(0.0, 1.0, 0.0),
        corner(1.0, 0.0, 0.0),
        corner(1.0, 1.0, 0.0),
    ];
    let a = NurbsSurface::new(k(), k(), net, vec![1.0; 4]).unwrap();
    // The same points named from the far corner.
    let b = a.reversed_u().reversed_v();
    let held = one_surface(&a, &a, band()).unwrap();
    assert_eq!(one_surface(&a, &b, band()).unwrap(), held);
    let half_round = over(
        &a,
        |u| u,
        |v| v,
        |_, p| Point3::new(1.0 - p.x, 1.0 - p.y, p.z),
    );
    let read = one_surface(&a, &half_round, band()).unwrap();
    assert!(read.charts_agree && read.margin != held.margin);
}

/// **A wall that curls round a point parts from it**, where no one plane
/// parts the point from the wall's whole net: one cubic span round three
/// sides of it, and three quarter turns on three spans. On the wall the
/// clearance is not positive.
///
/// *Breaks if* the clearance is read off the whole patch's net, or a span is
/// not halved.
#[test]
fn a_wall_that_curls_round_a_point_parts_from_it() {
    let up = || Knots::from(KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap());
    let raised = |ring: &[(f64, f64)]| {
        (ring.iter())
            .flat_map(|&(x, y)| [Point3::new(x, y, 0.0), Point3::new(x, y, 2.0)])
            .collect::<Vec<_>>()
    };
    let ring = [(1.0, 0.0), (4.0, 6.0), (-4.0, 6.0), (-1.0, 0.0)];
    let k = Knots::from(KnotVector::clamped([[0.0; 4], [1.0; 4]].concat(), 3).unwrap());
    let cubic = NurbsSurface::new(k, up(), raised(&ring), vec![1.0; 8]).unwrap();
    let s = 0.5_f64.sqrt();
    let turns = [
        (1.0, 0.0),
        (1.0, 1.0),
        (0.0, 1.0),
        (-1.0, 1.0),
        (-1.0, 0.0),
        (-1.0, -1.0),
        (0.0, -1.0),
    ];
    let third = |i: u32| f64::from(i) / 3.0;
    let knots = [0, 0, 0, 1, 1, 2, 2, 3, 3, 3].map(third).to_vec();
    let weights = (0..7).flat_map(|i| [if i % 2 == 0 { 1.0 } else { s }; 2]);
    let k = Knots::from(KnotVector::clamped(knots, 2).unwrap());
    let arcs = NurbsSurface::new(k, up(), raised(&turns), weights.collect()).unwrap();
    for (wall, inside, distance) in [
        (&cubic, Point3::new(0.0, 1.0, 1.0), 1.0),
        (&arcs, Point3::new(0.0, 0.0, 1.0), 1.0),
        (&arcs, Point3::new(0.8, 0.0, 0.3), 0.2),
    ] {
        let read = hull_clearance(wall, inside);
        assert!(read > 0.0 && read <= 2.0 * distance, "{inside:?}: {read:e}");
        assert!(read >= 0.2 * distance, "{inside:?}: {read:e}");
        let on = wall.eval(0.4, 0.7);
        assert!(hull_clearance(wall, on) <= 1e-15);
    }
}

/// The reading at `T`: one for the wall and its reversal, in band and past
/// at the widths `f64` reads so.
fn reads_at<T: Decide>(of: impl Fn(f64) -> T + Copy) {
    let lift = |s: &NurbsSurface<f64>| {
        let knots = |k: &Knots<f64>| {
            Knots::from(KnotVector::clamped(k.values().to_vec(), k.degree()).unwrap())
                .fixture_at(of)
        };
        NurbsSurface::new(
            knots(s.knot_values_u()),
            knots(s.knot_values_v()),
            (s.control().iter())
                .map(|p| Point3::new(of(p.x), of(p.y), of(p.z)))
                .collect(),
            s.weights().iter().map(|&w| of(w)).collect(),
        )
        .unwrap()
    };
    let a = wall(true);
    for (widths, want) in [(0.0, "one"), (0.5, "one"), (5.0, "in band"), (20.0, "past")] {
        let by = Vec3::new(0.0, 0.0, widths * eps());
        let b = over(&a, |u| 0.3 * u - 7.0, |v| v, |_, p| p + by).reversed_v();
        let read = one_surface(&lift(&a), &lift(&b), band());
        if let Ok(one) = read {
            assert!(!one.charts_agree);
        }
        assert_eq!(word(read), want, "{widths} widths");
    }
    let off = hull_clearance(&lift(&a), Point3::new(of(-1.0), of(0.5), of(0.0)));
    assert!(
        geom_core::k_stats::decide_reported(
            super::OneNetRead::OffPatch,
            geom_core::Margin::of(off),
            band()
        )
        .is_ok_and(|read| read.sign == geom_core::Sign::Positive)
    );
}

/// **A point close over a patch keeps its clearance.** Points some 1e-9 of
/// a patch's size over a flat one, askew in space, over its inside, its
/// edges and its corners: each reads at least a fifth of its height, and no more
/// than all of it. Red where a tie between an edge's foot and a triangle's
/// goes to the edge's, whose direction is lost so near.
#[test]
fn a_point_close_over_a_patch_keeps_its_clearance() {
    let (x, y) = (Vec3::new(0.36, 0.48, 0.8), Vec3::new(-0.8, 0.6, 0.0));
    let n = x.cross(y);
    let at = |s: f64, t: f64| Point3::new(0.3, -0.7, 0.2) + x * (110.0 * s) + y * (90.0 * t);
    let kv = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let net = vec![at(0.0, 0.0), at(0.0, 1.0), at(1.0, 0.0), at(1.0, 1.0)];
    let patch = NurbsSurface::new(kv(), kv(), net, vec![1.0; 4]).unwrap();
    let height = 2e-7;
    for k in 0..121 {
        let (s, t) = (f64::from(k / 11) * 0.1, f64::from(k % 11) * 0.1);
        let read = hull_clearance(&patch, at(s, t) + n * height);
        assert!(read > 0.2 * height, "{s}, {t}: {read:e}");
        assert!(read < 1.01 * height, "{s}, {t}: {read:e}");
    }
}

/// **A point close over a corner is parted**, as it leans inward by ever less
/// of its height: 1e-6 of a unit patch's size off, and 3e-8. Red where a tie
/// between the corner and the foot beside it goes to the corner, whose
/// direction names the far points for ever.
#[test]
fn a_point_close_over_a_corner_is_parted() {
    let (x, y) = (Vec3::new(0.36, 0.48, 0.8), Vec3::new(-0.8, 0.6, 0.0));
    let n = x.cross(y);
    let kv = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let corner = Point3::new(0.3, -0.7, 0.2);
    let net = vec![corner, corner + y, corner + x, corner + x + y];
    let patch = NurbsSurface::new(kv(), kv(), net, vec![1.0; 4]).unwrap();
    for height in [1e-6, 3e-8] {
        for k in 0..64 {
            let lean = 1e-5 * 0.8_f64.powi(k);
            for along in [x, y, x + y * 0.5] {
                let read = hull_clearance(&patch, corner + (n + along * lean) * height);
                assert!(read > 0.2 * height, "{height:e}, {lean:e}: {read:e}");
                assert!(read < 1.01 * height, "{height:e}, {lean:e}: {read:e}");
            }
        }
    }
}

/// **No choice reads a tie's rounding for a sign.** A flat patch, askew in
/// space, seen from points where candidates tie by construction: over its
/// middle, and on it at a quarter's middle. At `Sym` the algebra proves such a margin zero, and
/// no choice of the clearance's may have read a sign there. Red where a
/// choice asks which of two is less with no gain to clear, or a threshold is
/// a share that halving a net meets exactly.
#[test]
fn no_choice_reads_a_tie_by_its_rounding() {
    use geom_core::sym::{contradiction, revalue::record, with_session};
    use geom_core::{Real, Sym, SymBudget};
    type S = Sym<f64>;
    let c = S::from_f64;
    let at = |s: f64, t: f64, lift: f64| {
        let (o, x) = ([0.3, -0.7, 0.2], [0.6, 0.0, 0.8]);
        let (y, n) = ([0.0, 1.0, 0.0], [-0.8, 0.0, 0.6]);
        let k = |k: usize| c(o[k]) + c(x[k]) * c(s) + c(y[k]) * c(t) + c(n[k]) * c(lift);
        Point3::new(k(0), k(1), k(2))
    };
    let budget = SymBudget {
        max_terms: 64,
        max_degree: 8,
    };
    with_session(budget, || {
        let ((), decisions) = record(|| {
            let ends = |k: usize| core::num::NonZeroUsize::new(k).unwrap();
            let knots = || Knots::new(vec![(c(0.0), ends(3)), (c(1.0), ends(3))], 2).unwrap();
            let net = (0..9)
                .map(|k| (f64::from(k / 3), f64::from(k % 3)))
                .map(|(i, j)| at(1.1 * i, 0.9 * j, 0.0))
                .collect();
            let patch = NurbsSurface::new(knots(), knots(), net, vec![c(1.0); 9]).unwrap();
            for (s, t, lift) in [(1.1, 0.9, 1.3), (0.55, 0.45, 0.0)] {
                let _ = hull_clearance(&patch, at(s, t, lift));
            }
        });
        let report = contradiction::check(&decisions).unwrap();
        assert!(report.checked > 0, "{report:?}");
        assert!(report.contradictions.is_empty(), "{report:?}");
    });
}

/// The nets read alike at every scalar.
#[test]
fn the_nets_read_alike_at_every_scalar() {
    reads_at::<f64>(|x| x);
    reads_at::<Interval>(|x| Interval::from_bounds(x, x));
    reads_at::<Dual64>(|x| Dual64::new(x, 1.0));
}

/// **Two walls of one net whose weights are intervals are not decided
/// one**: a member may give each its own numbers from the same brackets.
/// With weights that are numbers, the net's points as wide, they are.
/// *Breaks if* two weights are read as one by their brackets.
#[test]
fn walls_of_equal_weight_brackets_are_not_decided_one() {
    let s = wall(true);
    let hold = |half: f64| {
        let knots = |k: &Knots<f64>| {
            Knots::from(KnotVector::clamped(k.values().to_vec(), k.degree()).unwrap())
                .fixture_at(<Interval as geom_core::Real>::from_f64)
        };
        let about = |x: f64, half: f64| Interval::from_bounds(x - half, x + half);
        NurbsSurface::new(
            knots(s.knot_values_u()),
            knots(s.knot_values_v()),
            (s.control().iter())
                .map(|p| p.map(|x| about(x, 1e-3 * eps())))
                .collect(),
            s.weights().iter().map(|&w| about(w, half)).collect(),
        )
        .unwrap()
    };
    let (numbers, wide) = (hold(0.0), hold(1e-3 * eps()));
    let read = |a: &NurbsSurface<Interval>| one_surface(a, &a.clone(), band());
    assert!(read(&numbers).is_ok(), "{:?}", read(&numbers));
    assert_eq!(read(&wide), Err(NetsUndecided::NoBasis));
}
