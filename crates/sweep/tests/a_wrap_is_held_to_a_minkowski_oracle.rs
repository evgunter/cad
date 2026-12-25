//! **`wrap` against an oracle that shares nothing with it**
//! (`crates/sweep/README.md`, "What `wrap` decides"): each outline is
//! sampled to a polygon, and a slab's volume is Simpson's rule, exact for
//! a quadratic, over the areas of the outlines' Minkowski blends. The
//! mesh is then held inside the hull by its support in random directions.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI, TAU};

use geom_core::{Affine3, Point2, Tol, Vec3};
use profile::ProfileLoop;
use profile::test_support::bulge_loop;
use sweep::test_support::{rigid_places, stacked_at, turn_about};
use sweep::{LoftError, LoftMatch, MatchError, SkinError, StrutEnd, loft_body, loft_geometry};
use test_utils::fuzz::{self, Rng};

test_utils::gated_to!(
    "crates/sweep/src/wrap.rs",
    "crates/sweep/src/wrap/",
    "crates/sweep/src/strut.rs",
    "crates/sweep/src/skin.rs",
    "crates/sweep/src/loft.rs",
);

/// Counterclockwise corners, each with the bulge of the side that leaves
/// it.
type Outline = Vec<(f64, f64, f64)>;
type P = [f64; 2];

fn tol() -> Tol {
    Tol::witness()
}

fn lp(outline: &Outline) -> ProfileLoop<f64> {
    bulge_loop(
        outline
            .iter()
            .map(|&(x, y, b)| (Point2::new(x, y), b))
            .collect(),
    )
}

fn poly(corners: &[(f64, f64)]) -> Outline {
    corners.iter().map(|&(x, y)| (x, y, 0.0)).collect()
}

fn rect(w: f64, h: f64) -> Outline {
    let (x, y) = (w / 2.0, h / 2.0);
    poly(&[(-x, -y), (x, -y), (x, y), (-x, y)])
}

fn turned(o: &Outline, angle: f64, (dx, dy): (f64, f64)) -> Outline {
    let (s, c) = angle.sin_cos();
    o.iter()
        .map(|&(x, y, b)| (c * x - s * y + dx, s * x + c * y + dy, b))
        .collect()
}

/// The outline as a polygon, each arc in `n` chords.
fn sampled(o: &Outline, n: usize) -> Vec<P> {
    let mut out = Vec::new();
    for (k, &(x, y, b)) in o.iter().enumerate() {
        let (x1, y1, _) = o[(k + 1) % o.len()];
        out.push([x, y]);
        if b == 0.0 {
            continue;
        }
        let sweep = 4.0 * b.atan();
        // The centre is left of the chord by its half over tan(sweep/2).
        let off = 0.5 / (sweep / 2.0).tan();
        let (cx, cy) = (
            (x + x1) / 2.0 - off * (y1 - y),
            (y + y1) / 2.0 + off * (x1 - x),
        );
        for i in 1..n {
            let (s, c) = (sweep * i as f64 / n as f64).sin_cos();
            let (u, v) = (x - cx, y - cy);
            out.push([cx + c * u - s * v, cy + s * u + c * v]);
        }
    }
    out
}

/// The Minkowski sum of two convex polygons, by merging their edges.
fn sum(a: &[P], b: &[P]) -> Vec<P> {
    let low = |p: &[P]| {
        (0..p.len())
            .min_by(|&i, &j| (p[i][1], p[i][0]).partial_cmp(&(p[j][1], p[j][0])).unwrap())
            .unwrap()
    };
    let (ia, ib) = (low(a), low(b));
    let edges = |p: &[P], from: usize| -> Vec<P> {
        (0..p.len())
            .map(|k| {
                let (u, v) = (p[(from + k) % p.len()], p[(from + k + 1) % p.len()]);
                [v[0] - u[0], v[1] - u[1]]
            })
            .collect()
    };
    let angle = |e: &P| {
        let t = e[1].atan2(e[0]);
        if t < -1e-12 { t + TAU } else { t }
    };
    let mut all = edges(a, ia);
    all.extend(edges(b, ib));
    all.sort_by(|p, q| angle(p).partial_cmp(&angle(q)).unwrap());
    let mut at = [a[ia][0] + b[ib][0], a[ia][1] + b[ib][1]];
    all.iter()
        .map(|e| {
            let here = at;
            at = [at[0] + e[0], at[1] + e[1]];
            here
        })
        .collect()
}

fn area(p: &[P]) -> f64 {
    let o = p[0];
    (0..p.len())
        .map(|k| {
            let (a, b) = (p[k], p[(k + 1) % p.len()]);
            ((a[0] - o[0]) * (b[1] - o[1]) - (b[0] - o[0]) * (a[1] - o[1])) / 2.0
        })
        .sum()
}

/// The hull's volume between two outlines `h` apart, extrapolated over
/// the sampling, whose error is a square.
fn hull_volume(a: &Outline, b: &Outline, h: f64) -> f64 {
    let at = |n: usize| {
        let (a, b) = (sampled(a, n), sampled(b, n));
        h * (area(&a) + area(&sum(&a, &b)) + area(&b)) / 6.0
    };
    let (one, two) = (at(1500), at(3000));
    two + (two - one) / 3.0
}

fn random_polygon(rng: &mut Rng) -> Outline {
    let n = 3 + rng.below(7);
    let (r, s) = (rng.range(1.0, 6.0), rng.range(0.3, 1.0));
    let from = rng.range(0.0, TAU);
    // Points of an ellipse, no gap past a half turn, and none tiny.
    let mut at: Vec<f64> = (0..n)
        .map(|k| from + TAU * (k as f64 + rng.range(-0.3, 0.3)) / n as f64)
        .collect();
    at.sort_by(|a, b| a.partial_cmp(b).unwrap());
    poly(
        &at.iter()
            .map(|t| (r * t.cos(), s * r * t.sin()))
            .collect::<Vec<_>>(),
    )
}

/// `o` with each corner rounded to a random radius, of a polygon.
fn random_rounding(rng: &mut Rng, o: &Outline) -> Outline {
    let n = o.len();
    let mut out = Vec::new();
    for k in 0..n {
        let (a, p, b) = (o[(k + n - 1) % n], o[k], o[(k + 1) % n]);
        let unit = |q: (f64, f64, f64)| {
            let (x, y) = (q.0 - p.0, q.1 - p.1);
            let l = x.hypot(y);
            (x / l, y / l, l)
        };
        let (u, v) = (unit(a), unit(b));
        if rng.unit() < 0.3 {
            out.push((p.0, p.1, 0.0));
            continue;
        }
        let back = rng.range(0.05, 0.45) * u.2.min(v.2);
        let turn = PI - (u.0 * v.0 + u.1 * v.1).clamp(-1.0, 1.0).acos();
        out.push((p.0 + back * u.0, p.1 + back * u.1, (turn / 4.0).tan()));
        out.push((p.0 + back * v.0, p.1 + back * v.1, 0.0));
    }
    out
}

fn random_circle(rng: &mut Rng) -> Outline {
    let r = rng.range(0.5, 6.0);
    let n = 2 + rng.below(4);
    let from = rng.range(0.0, TAU);
    let mut at: Vec<f64> = (0..n)
        .map(|k| from + TAU * (k as f64 + rng.range(-0.3, 0.3)) / n as f64)
        .collect();
    at.sort_by(|a, b| a.partial_cmp(b).unwrap());
    (0..n)
        .map(|k| {
            let end = at.get(k + 1).copied().unwrap_or(at[0] + TAU);
            (
                r * at[k].cos(),
                r * at[k].sin(),
                ((end - at[k]) / 4.0).tan(),
            )
        })
        .collect()
}

/// A circle cut by a chord, its arc from a little to nearly a whole turn.
fn random_d(rng: &mut Rng) -> Outline {
    let (r, half) = (rng.range(1.0, 5.0), rng.range(0.4, 2.7));
    vec![
        (r * half.cos(), -r * half.sin(), (half / 2.0).tan()),
        (r * half.cos(), r * half.sin(), 0.0),
    ]
}

/// Whether a double holds the angles of a part of a hundredth's size, or of
/// one hundreds away, to the band. At the least ε it does not: 300 m off,
/// the pieces of a 40 mm circle meet at angles rounded by 1e-12.
fn holds_small_and_far() -> bool {
    tol().eps() > 1e-11
}

/// Whether a finished body may have sides of a few millimetres on faces
/// that curve by metres. What it reads of an edge between them is near a
/// side squared, 4e-6 for one of 2 mm, and that is in the band at 1e-6.
fn takes_small_sides() -> bool {
    tol().eps() < 1e-7
}

fn random_outline(rng: &mut Rng) -> Outline {
    let base = match rng.below(5) {
        0 => random_polygon(rng),
        1 => {
            let p = random_polygon(rng);
            random_rounding(rng, &p)
        }
        2 => random_circle(rng),
        3 => random_d(rng),
        _ => rect(rng.range(1.0, 9.0), rng.range(1.0, 9.0)),
    };
    let scale = if rng.unit() < 0.2 && holds_small_and_far() && takes_small_sides() {
        0.02
    } else {
        1.0
    };
    let base: Outline = base
        .iter()
        .map(|&(x, y, b)| (scale * x, scale * y, b))
        .collect();
    // Half the time a turn by a right angle or none, so that sides face
    // alike.
    let angle = if rng.unit() < 0.5 {
        FRAC_PI_2 * rng.below(4) as f64
    } else {
        rng.range(0.0, TAU)
    };
    let far = if rng.unit() < 0.3 && holds_small_and_far() {
        40.0
    } else {
        3.0
    };
    let mut o = turned(&base, angle, (rng.range(-far, far), rng.range(-far, far)));
    let n = o.len();
    o.rotate_left(rng.below(n));
    o
}

/// Whether a match is in the band: two directions or points of the drawn
/// outlines lie nearer than ten ε and no nearer than one. At 1e-6 a random
/// draw does by chance, and to refuse it is right. A row passes over
/// [`NEAR`] of them at most.
fn in_the_band(e: &SkinError) -> bool {
    matches!(
        e,
        SkinError::Match(
            MatchError::FacingUndecided {
                source: Some(_),
                ..
            } | MatchError::StationUndecided {
                source: Some(_),
                ..
            }
        )
    )
}

/// How many draws of one run may lie in the band.
const NEAR: usize = 3;

/// `n` random outlines whose match is not [`in_the_band`].
fn random_sections(rng: &mut Rng, n: usize) -> Vec<Outline> {
    for _ in 0..=NEAR {
        let all: Vec<Outline> = (0..n).map(|_| random_outline(rng)).collect();
        let near = walls(&all.iter().collect::<Vec<_>>())
            .err()
            .filter(in_the_band);
        match near {
            None => return all,
            Some(e) => println!("drawn again: {e}"),
        }
    }
    panic!("over {NEAR} draws in the band, {}", fuzz::replay())
}

/// The body over `outlines`, each at its height, all moved by one rigid
/// map, checked against the oracle.
fn hold(rng: &mut Rng, what: &str, outlines: &[Outline]) {
    let mut zs = vec![0.0];
    for _ in 1..outlines.len() {
        zs.push(zs[zs.len() - 1] + rng.range(0.5, 9.0));
    }
    let away = if rng.unit() < 0.3 && holds_small_and_far() {
        300.0
    } else {
        5.0
    };
    let map = Affine3::translation(Vec3::new(away, -away, 0.5 * away))
        * turn_about(
            [0.0; 3],
            [rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), 1.0],
            rng.range(0.0, TAU),
        );
    // Each section in a frame of its own about the normal, its outline
    // written in it.
    let mut maps = Vec::new();
    let mut sections = Vec::new();
    for (o, &z) in outlines.iter().zip(&zs) {
        let spin = rng.range(0.0, TAU);
        maps.push(
            map * Affine3::translation(Vec3::new(0.0, 0.0, z))
                * turn_about([0.0; 3], [0.0, 0.0, 1.0], spin),
        );
        sections.push(vec![lp(&turned(o, -spin, (0.0, 0.0)))]);
    }
    let places = rigid_places(&maps, tol());
    let l = match loft_body::<f64>(&sections, &places, &LoftMatch::Wrap, 1, tol()) {
        Ok(l) => l,
        // Two slabs that turn from a ridge to a valley along the ring
        // between them: any loft of three sections refuses it.
        Err(LoftError::NotFinished { .. }) if outlines.len() > 2 => {
            println!("{what}: the slabs meet tangent somewhere on a ring");
            return;
        }
        Err(e) => panic!("{what}: {e} ({e:?}) {outlines:?} {}", fuzz::replay()),
    };
    let want: f64 = (1..zs.len())
        .map(|i| hull_volume(&outlines[i - 1], &outlines[i], zs[i] - zs[i - 1]))
        .sum();
    let m = topo::mass_properties(&l.body, tol(), topo::test_support::pinned_resolution(tol()))
        .unwrap_or_else(|e| panic!("{what}: {e} {outlines:?}"))
        .enclosure;
    let slack = if away > 100.0 { 1e-6 } else { 1e-7 };
    assert!(
        (m.volume - want).abs() <= m.volume_pad + slack * want,
        "{what}: {} ± {} and {want}: {outlines:?} {}",
        m.volume,
        m.volume_pad,
        fuzz::replay()
    );
}

/// **Two outlines, whatever they are, are their hull.**
#[test]
fn two_random_outlines_are_their_hull() {
    let mut rng = fuzz::start("two_random_outlines_are_their_hull");
    for i in 0..fuzz::scaled(4) {
        let two = random_sections(&mut rng, 2);
        hold(&mut rng, &format!("pair {i}"), &two);
    }
}

/// **Three or four outlines are their hulls, slab by slab.**
#[test]
fn random_stacks_are_their_hulls() {
    let mut rng = fuzz::start("random_stacks_are_their_hulls");
    for i in 0..fuzz::scaled(3) {
        let n = 3 + rng.below(2);
        let all = random_sections(&mut rng, n);
        hold(&mut rng, &format!("stack {i}"), &all);
    }
}

fn walls(outlines: &[&Outline]) -> Result<sweep::Struts<f64>, SkinError> {
    let sections: Vec<_> = outlines.iter().map(|o| vec![lp(o)]).collect();
    let zs: Vec<f64> = (0..sections.len()).map(|i| 5.0 * i as f64).collect();
    let params: Vec<f64> = zs.iter().map(|z| z / zs[zs.len() - 1]).collect();
    loft_geometry(
        &sections,
        &stacked_at(&zs),
        &LoftMatch::Wrap,
        1,
        &params,
        tol(),
    )
    .map(|g| g.struts)
}

/// A quadrilateral about the origin whose bottom side is `w` long and
/// faces `angle` from straight down, its other sides facing as no other
/// width's do.
fn leaning(w: f64, angle: f64, skew: f64) -> Outline {
    let (s, c) = angle.sin_cos();
    let h = w / 2.0;
    poly(&[
        (-h * c, -h - h * s),
        (h * c, -h + h * s),
        (h * (0.6 + skew), h),
        (-h * (0.7 - skew), h * (1.0 + skew)),
    ])
}

/// **A third section's side that faces as each of two others, where those
/// two do not agree, refuses whatever the order of the directions**
/// (README: "So does a third section that agrees with each of two others
/// where they do not agree").
#[test]
fn a_side_that_agrees_with_two_that_differ_refuses_wherever_it_lies() {
    let eps = tol().eps();
    // The long sides are 100 bands apart by their length; the short one,
    // a thousandth as long, faces as both do.
    let (long, short) = (8.0, 8e-3);
    let theta = 100.0 * eps / long;
    let (a, b) = (leaning(long, 0.0, 0.0), leaning(long, theta, 0.05));
    let mut got = Vec::new();
    for at in [-0.5, 0.5, 1.5] {
        let c = leaning(short, at * theta, 0.1);
        got.push(match walls(&[&a, &b, &c]) {
            Err(SkinError::Match(MatchError::FacingUndecided { source: None, .. })) => {
                "refused".to_owned()
            }
            Ok(s) => format!("{} walls", s.walls(0)),
            Err(e) => format!("{e:?}"),
        });
    }
    assert!(got.iter().all(|g| g == "refused"), "{got:?}");
}

/// **Two short sides that face alike by their own length are held to what a
/// large arc makes of the angle between them** (README: "the wall leaves
/// the surface that touches both by `R·sin²θ/2`"): `q` bands of that build
/// under one, refuse as undecided over it, and refuse past ten, in any
/// order of the sections.
#[test]
fn a_big_arc_tells_two_short_sides_apart_by_its_bulge() {
    let eps = tol().eps();
    let r = 10.0;
    let disc: Outline = vec![(r, 0.0, 1.0), (-r, 0.0, 1.0)];
    let refusal = |q: f64| {
        // Half a band out of parallel by their length, so that each is half
        // the angle from their mean.
        let short = 0.5 * (r * eps / (8.0 * q)).sqrt();
        let theta = 0.5 * eps / short;
        // The other sides lean far enough to be apart by this short length
        // at every tolerance.
        let (a, b) = (leaning(short, 0.0, 0.0), leaning(short, theta, 0.5));
        let got: Vec<String> = [[&a, &b, &disc], [&b, &a, &disc], [&disc, &a, &b]]
            .iter()
            .map(|order| match walls(order) {
                Ok(_) => "built".to_owned(),
                Err(SkinError::Match(MatchError::FacingUndecided { source, .. })) => {
                    format!("refused by {:?}", source.map(|s| s.predicate))
                }
                Err(e) => format!("{e:?}"),
            })
            .collect();
        assert!(got.iter().all(|g| *g == got[0]), "{q}: {got:?}");
        got[0].clone()
    };
    assert_eq!(refusal(0.3), "built");
    assert_eq!(
        refusal(3.0),
        r#"refused by Some(Some("sweep::WrapRead::Bulge"))"#
    );
    assert_eq!(refusal(40.0), "refused by None");
}

/// **A long side is not turned by a short one that faces as it does**: the
/// strut stands on a circle where the long one faces, by their lengths,
/// and not half way to the short one's direction.
#[test]
fn the_longer_side_says_where_a_shared_strut_stands() {
    let eps = tol().eps();
    let (r, short) = (4.0, 1e-3);
    let disc: Outline = vec![(r, 0.0, 1.0), (-r, 0.0, 1.0)];
    // A third of a band out of parallel by the short one's length.
    let theta = eps / 3.0 / short;
    let (a, b) = (leaning(8.0, 0.0, 0.0), leaning(short, theta, 0.05));
    for order in [[&a, &b, &disc], [&b, &disc, &a], [&disc, &a, &b]] {
        let struts = walls(&order).unwrap_or_else(|e| panic!("builds, got {e}"));
        let at = order.iter().position(|o| core::ptr::eq(*o, &disc)).unwrap();
        // The lower half's middle is where a level side faces.
        let off = (struts.round(0, at).points().iter())
            .filter_map(|p| match *p {
                StrutEnd::Within { side: 1, fraction } => Some((fraction - 0.5) * PI * r),
                _ => None,
            })
            .min_by(|a, b| a.abs().total_cmp(&b.abs()))
            .unwrap();
        // Half way between the two would be over 600 bands off.
        assert!(off.abs() < 5.0 * eps, "{off} off, {} bands", off / eps);
    }
}

/// **Which section comes first does not decide how many struts a straight
/// run has** (README: a vertex goes "to the vertex there").
#[test]
fn vertices_along_three_runs_meet_alike_in_any_order() {
    let eps = tol().eps();
    // A square of side `w` whose bottom is cut `part` of the way.
    let cut = |w: f64, part: f64| {
        let h = w / 2.0;
        poly(&[(-h, -h), (w * part - h, -h), (h, -h), (h, h), (-h, h)])
    };
    // The long runs' cuts are 80 bands apart, the short run's on both.
    let part = 80.0 * eps / 8.0;
    let (a, b, c) = (
        cut(8.0, 0.25),
        cut(8e-3, 0.25 + part / 2.0),
        cut(8.0, 0.25 + part),
    );
    // The short run's vertex meets both of the others, which do not meet.
    for order in [[&a, &b, &c], [&b, &a, &c], [&a, &c, &b], [&c, &b, &a]] {
        let got = walls(&order);
        assert!(
            matches!(
                got,
                Err(SkinError::Match(MatchError::StationUndecided {
                    source: None,
                    ..
                }))
            ),
            "{got:?}"
        );
    }
}

fn holed(holes: [[Outline; 2]; 2]) -> Result<(), SkinError> {
    let plate = rect(200.0, 200.0);
    let sections = holes.map(|two| {
        let mut out = vec![lp(&plate)];
        out.extend(two.iter().map(lp));
        out
    });
    loft_geometry(
        &sections,
        &stacked_at(&[0.0, 5.0]),
        &LoftMatch::Wrap,
        1,
        &[0.0, 1.0],
        tol(),
    )
    .map(|_| ())
}

/// **Two slots that stay a whole width apart build**, however little one
/// moves between the sections.
#[test]
fn slots_well_apart_build_however_little_one_moves() {
    let eps = tol().eps();
    // Side by side and staggered, so that the line between their middles
    // does not part them.
    let slot = |dx: f64, dy: f64| turned(&rect(1.0, 10.0), 0.0, (dx, dy));
    let refused: Vec<String> = [0.0, 0.1, 3.0, 30.0, 1e6]
        .iter()
        .filter_map(|k| {
            let got = holed([
                [slot(0.0, 0.0), slot(2.0, 6.0)],
                [slot(0.0, 0.0), slot(2.0 + k * eps, 6.0)],
            ]);
            got.err().map(|e| format!("{k} eps: {e}"))
        })
        .collect();
    assert!(refused.is_empty(), "the slots are 1 apart: {refused:#?}");
}

/// **The hole test against sampled slices**, over every kind of outline.
#[test]
fn random_holes_part_as_their_slices_do() {
    let mut rng = fuzz::start("random_holes_part_as_their_slices_do");
    let mut near = 0;
    let support = |p: &[P], n: P| {
        p.iter()
            .map(|q| q[0] * n[0] + q[1] * n[1])
            .fold(f64::NEG_INFINITY, f64::max)
    };
    for _ in 0..fuzz::scaled(80) {
        // Drawn near each other, so that some pass and some meet.
        let mut hole = || loop {
            let o = random_outline(&mut rng);
            if o.iter().all(|&(x, y, _)| x.hypot(y) < 12.0) {
                return o;
            }
        };
        let holes = [[hole(), hole()], [hole(), hole()]];
        let flat = holes.clone().map(|two| two.map(|o| sampled(&o, 200)));
        let fan: Vec<P> = (0..3600)
            .map(|i| {
                let (s, c) = (f64::from(i) * TAU / 3600.0).sin_cos();
                [c, s]
            })
            .collect();
        let reach: Vec<[f64; 2]> = fan
            .iter()
            .map(|&n| {
                let far = [-n[0], -n[1]];
                [0, 1].map(|s| -support(&flat[s][0], n) - support(&flat[s][1], far))
            })
            .collect();
        let apart = |t: f64| {
            reach
                .iter()
                .map(|[a, b]| (1.0 - t) * a + t * b)
                .fold(f64::NEG_INFINITY, f64::max)
        };
        if apart(0.0).min(apart(1.0)) < 0.05 {
            continue;
        }
        let least = (0..=400)
            .map(|i| apart(f64::from(i) / 400.0))
            .fold(f64::INFINITY, f64::min);
        if least.abs() < 0.03 {
            continue;
        }
        let got = holed(holes.clone());
        let ok = match &got {
            Ok(()) => least > 0.0,
            Err(e) if in_the_band(e) => {
                near += 1;
                near <= NEAR
            }
            Err(SkinError::Match(MatchError::HolesCross { .. })) => least < 0.0,
            Err(_) => false,
        };
        assert!(ok, "{least}: {got:?} {holes:?} {}", fuzz::replay());
    }
}

/// **Every outline that `wrap` meets builds or refuses, and none panics**,
/// near coincidences of every size included.
#[test]
fn nothing_near_a_boundary_panics_or_gives_a_third_body() {
    let mut rng = fuzz::start("nothing_near_a_boundary_panics_or_gives_a_third_body");
    let eps = tol().eps();
    let (mut built, mut refused) = (0, 0);
    for _ in 0..fuzz::scaled(3) {
        let base = random_outline(&mut rng);
        // The same outline turned by about a band over its size, and one
        // more of another size.
        let nudge = |rng: &mut Rng| rng.log_uniform(0.01, 1e4) * eps;
        let mut all = vec![base.clone()];
        for _ in 0..=rng.below(2) {
            let (angle, scale) = (nudge(&mut rng), rng.range(0.3, 2.0));
            let o: Outline = base
                .iter()
                .map(|&(x, y, b)| (scale * x, scale * y, b))
                .collect();
            all.push(turned(&o, angle, (0.0, 0.0)));
        }
        let sections: Vec<_> = all.iter().map(|o| vec![lp(o)]).collect();
        let zs: Vec<f64> = (0..all.len()).map(|i| 4.0 * i as f64).collect();
        match loft_body::<f64>(&sections, &stacked_at(&zs), &LoftMatch::Wrap, 1, tol()) {
            Err(LoftError::Skin(SkinError::Match(_))) => refused += 1,
            Err(e) => {
                println!("another refusal: {e} {all:?}");
                refused += 1;
            }
            Ok(l) => {
                built += 1;
                let want: f64 = (1..all.len())
                    .map(|i| hull_volume(&all[i - 1], &all[i], 4.0))
                    .sum();
                let m = topo::mass_properties(
                    &l.body,
                    tol(),
                    topo::test_support::pinned_resolution(tol()),
                )
                .unwrap_or_else(|e| panic!("{e} {all:?} {}", fuzz::replay()))
                .enclosure;
                assert!(
                    (m.volume - want).abs() <= m.volume_pad + 1e-6 * want,
                    "{} and {want}: {all:?} {}",
                    m.volume,
                    fuzz::replay()
                );
            }
        }
    }
    println!("{built} built and {refused} refused");
}

/// **Every kind of direction is needed by some pair of holes**: square to
/// a slot's own side, where the other section leaves room to spare, and
/// away from a corner.
#[test]
fn holes_parted_by_a_side_or_a_corner_alone_build() {
    let eps = tol().eps();
    // Long slots side by side and staggered, a hundredth apart. The second
    // section holds the same two much further apart along the same way.
    let slot = |x: f64, y: f64| turned(&rect(1.0, 10.0), 0.0, (x, y));
    let by_a_side = holed([
        [slot(0.0, 0.0), slot(1.01, 6.0)],
        [slot(0.0, 0.0), slot(30.0, 6.5)],
    ]);
    assert!(by_a_side.is_ok(), "{by_a_side:?}");
    // Two needles tip to tip, 40 bands apart, on both sections. Square to
    // their long sides they part by a tenth of a hundredth of that, so only
    // the way from tip to tip shows it. Their backs are cut aslant, or the
    // way square to those would show it too.
    let needle = |tip: f64, way: f64| {
        let back = |long: f64| tip + long * way;
        let mut o = poly(&[
            (tip, 0.0),
            (back(10.0), 0.01 * way),
            (back(12.0), -0.01 * way),
        ]);
        o.reverse();
        o
    };
    let two = || [needle(0.0, -1.0), needle(40.0 * eps, 1.0)];
    let by_a_corner = holed([two(), two()]);
    assert!(by_a_corner.is_ok(), "{by_a_corner:?}");
}

/// **Every two holes are tested**, and not neighbours in the list alone.
#[test]
fn the_first_hole_and_the_third_cross() {
    let plate = rect(40.0, 40.0);
    let peg = |x: f64, y: f64| lp(&turned(&rect(2.0, 2.0), 0.0, (x, y)));
    let sections = [(-5.0, 5.0), (5.0, -5.0)]
        .map(|(a, b)| vec![lp(&plate), peg(a, 0.0), peg(0.0, 15.0), peg(b, 0.0)]);
    let got = loft_geometry(
        &sections,
        &stacked_at(&[0.0, 5.0]),
        &LoftMatch::Wrap,
        1,
        &[0.0, 1.0],
        tol(),
    )
    .map(|_| ());
    assert!(
        matches!(
            got,
            Err(SkinError::Match(MatchError::HolesCross {
                holes: [1, 3],
                slab: 0
            }))
        ),
        "{got:?}"
    );
}

/// **Two 64-sided holes that no plain line parts are told apart in time**
/// to be asked of every edit.
#[test]
fn holes_of_many_sides_are_held_in_time() {
    let many = |x: f64, y: f64| -> Outline {
        poly(
            &(0..64)
                .map(|k| {
                    let (s, c) = (TAU * (f64::from(k) + 0.3) / 64.0).sin_cos();
                    (x + c, y + s)
                })
                .collect::<Vec<_>>(),
        )
    };
    // One goes half way round the other, close by.
    let from = std::time::Instant::now();
    let got = holed([
        [many(0.0, 0.0), many(3.0, 0.0)],
        [many(0.0, 0.0), many(-2.0, 2.4)],
    ]);
    println!("{:?}: {got:?}", from.elapsed());
    assert!(
        matches!(got, Err(SkinError::Match(MatchError::HolesCross { .. }))),
        "{got:?}"
    );
}

/// **Holes are tested in every slab**, and the refusal says which.
#[test]
fn holes_that_cross_in_the_second_slab_refuse_there() {
    let plate = rect(40.0, 40.0);
    let peg = |x: f64| lp(&turned(&rect(2.0, 2.0), 0.0, (x, 0.0)));
    let sections =
        [(-5.0, 5.0), (-5.0, 5.0), (5.0, -5.0)].map(|(a, b)| vec![lp(&plate), peg(a), peg(b)]);
    let got = loft_geometry(
        &sections,
        &stacked_at(&[0.0, 5.0, 10.0]),
        &LoftMatch::Wrap,
        1,
        &[0.0, 0.5, 1.0],
        tol(),
    )
    .map(|_| ());
    assert!(
        matches!(
            got,
            Err(SkinError::Match(MatchError::HolesCross {
                holes: [1, 2],
                slab: 1
            }))
        ),
        "{got:?}"
    );
}

/// **Two sides are parallel by the shorter's length**: a side of 8 and
/// one of 8 thousandths, 30 bands apart by the longer.
#[test]
fn two_sides_are_parallel_by_the_shorter() {
    let theta = 30.0 * tol().eps() / 8.0;
    let (a, b) = (leaning(8.0, 0.0, 0.0), leaning(8e-3, theta, 0.05));
    // Four sides each, one pair of them parallel.
    let struts = walls(&[&a, &b]).expect("the shorter's band holds them parallel");
    assert_eq!(struts.walls(0), 7);
}

/// **An arc's end and another's are one by the larger radius**: 0.5 bands
/// apart by the smaller circle, and 50 by the larger, they are two struts,
/// and on the smaller circle one point.
#[test]
fn two_arcs_ends_are_apart_by_the_larger() {
    let theta = 50.0 * tol().eps() / 8.0;
    let halves = |r: f64, from: f64| -> Outline {
        let (s, c) = from.sin_cos();
        vec![(r * c, r * s, 1.0), (-r * c, -r * s, 1.0)]
    };
    let struts = walls(&[&halves(8.0, 0.0), &halves(0.08, theta)]).expect("they are decided");
    // Two on each side of the larger circle, and the smaller's two vertices.
    assert_eq!(struts.walls(0), 4);
    assert_eq!(struts.round(0, 0).points().len(), 4);
    assert_eq!(struts.round(0, 1).points().len(), 2);
}

/// **A vertex part way along a run goes to the end of a short one that it is
/// within a band of**: a flat wall comes to that corner.
#[test]
fn a_vertex_near_a_short_runs_end_goes_to_its_corner() {
    let eps = tol().eps();
    let long = poly(&[
        (-4.0, -4.0),
        (-4.0 + 100.0 * eps, -4.0),
        (4.0, -4.0),
        (4.0, 4.0),
        (-4.0, 4.0),
    ]);
    let short = rect(0.02, 0.02);
    let struts = walls(&[&long, &short]).expect("the short run has the corner there");
    assert_eq!(struts.walls(0), 5);
    assert_eq!(struts.round(0, 1).points().len(), 4);
}
