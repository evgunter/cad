//! **`wrap` over random convex outlines**, held against each section's own
//! support function, sampled off dense points and not read from a strut.
//! Beside it, the pinned inputs that a search or a reading turned up.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{PI, TAU};

use geom_core::{Point2, Tol};
use profile::test_support::bulge_loop;
use profile::{ProfileLoop, RawLoop, Segment};
use sweep::test_support::stacked_at;
use sweep::{LoftMatch, MatchError, Rim, SkinError, StrutEnd, Struts, loft_body, loft_geometry};
use test_utils::fuzz;

/// Each corner with the bulge of the side that leaves it, counterclockwise.
type Outline = Vec<(f64, f64, f64)>;

const H: f64 = 6.0;

fn tol() -> Tol {
    Tol::witness()
}

fn lp(o: &Outline) -> ProfileLoop<f64> {
    bulge_loop(o.iter().map(|&(x, y, b)| (Point2::new(x, y), b)).collect())
}

fn straight(c: &[(f64, f64)]) -> Outline {
    c.iter().map(|&(x, y)| (x, y, 0.0)).collect()
}

fn moved(o: &Outline, (dx, dy): (f64, f64)) -> Outline {
    o.iter().map(|&(x, y, b)| (x + dx, y + dy, b)).collect()
}

fn from(o: &Outline, k: usize) -> Outline {
    let mut o = o.clone();
    o.rotate_left(k);
    o
}

/// The outline in a mirror, still counterclockwise.
fn mirrored(o: &Outline) -> Outline {
    let n = o.len();
    (0..n)
        .map(|k| {
            let at = o[(n - k) % n];
            (-at.0, at.1, o[n - 1 - k].2)
        })
        .collect()
}

fn circle((x, y): (f64, f64), r: f64, starts: &[f64]) -> Outline {
    (0..starts.len())
        .map(|k| {
            let (a, b) = (
                starts[k],
                starts.get(k + 1).copied().unwrap_or(starts[0] + TAU),
            );
            (x + r * a.cos(), y + r * a.sin(), ((b - a) / 4.0).tan())
        })
        .collect()
}

/// The point `f` of side `k`'s length along it.
fn on_side(o: &Outline, k: usize, f: f64) -> [f64; 2] {
    let (x, y, b) = o[k];
    let (x1, y1, _) = o[(k + 1) % o.len()];
    if b == 0.0 {
        return [x + f * (x1 - x), y + f * (y1 - y)];
    }
    let sweep = 4.0 * b.atan();
    let (dx, dy) = (x1 - x, y1 - y);
    // The centre is off the chord's middle, to its left, by half the chord
    // times the half sweep's cotangent.
    let cot = 1.0 / (sweep / 2.0).tan();
    let c = [
        (x + x1) / 2.0 - dy * cot / 2.0,
        (y + y1) / 2.0 + dx * cot / 2.0,
    ];
    let (s, co) = (f * sweep).sin_cos();
    let (rx, ry) = (x - c[0], y - c[1]);
    [c[0] + co * rx - s * ry, c[1] + s * rx + co * ry]
}

fn dense(o: &Outline, m: usize) -> Vec<[f64; 2]> {
    (0..o.len())
        .flat_map(|k| {
            let m = if o[k].2 == 0.0 { 1 } else { m };
            (0..m).map(move |i| (k, i as f64 / m as f64))
        })
        .map(|(k, f)| on_side(o, k, f))
        .collect()
}

fn area(p: &[[f64; 2]]) -> f64 {
    let o = p[0];
    (0..p.len())
        .map(|k| {
            let (a, b) = (p[k], p[(k + 1) % p.len()]);
            ((a[0] - o[0]) * (b[1] - o[1]) - (b[0] - o[0]) * (a[1] - o[1])) / 2.0
        })
        .sum()
}

/// Twice the mixed area over two: `½ Σ` of `b`'s chords by `a`'s reach.
fn mixed(a: &[[f64; 2]], b: &[[f64; 2]]) -> f64 {
    let o = a[0];
    (0..b.len())
        .map(|k| {
            let (p, q) = (b[k], b[(k + 1) % b.len()]);
            let n = [q[1] - p[1], p[0] - q[0]];
            a.iter()
                .map(|x| (x[0] - o[0]) * n[0] + (x[1] - o[1]) * n[1])
                .fold(f64::NEG_INFINITY, f64::max)
        })
        .sum::<f64>()
        / 2.0
}

/// The point of a rim at `u`, by arc length, `step` past the wall's start.
fn along(o: &Outline, rim: &Rim<f64>, u: f64) -> [f64; 2] {
    let at = |e: &StrutEnd<f64>| match *e {
        StrutEnd::Vertex(v) => on_side(o, v, 0.0),
        StrutEnd::Within { side, fraction } => on_side(o, side, fraction),
    };
    match rim {
        Rim::Point(p) => at(p),
        Rim::Side { side, from, to } => {
            let f = |e: &StrutEnd<f64>, end: f64| match *e {
                StrutEnd::Vertex(_) => end,
                StrutEnd::Within { fraction, .. } => fraction,
            };
            let (a, b) = (f(from, 0.0), f(to, 1.0));
            on_side(o, *side, a + u * (b - a))
        }
    }
}

/// The slice half way between sections `s` and `s + 1`, by the struts.
fn half_way(struts: &Struts<f64>, o: [&Outline; 2], s: usize, m: usize) -> Vec<[f64; 2]> {
    let mut out = Vec::new();
    for k in 0..struts.walls(0) {
        let rims = [0, 1].map(|i| struts.round(0, s + i).rim(k));
        for i in 0..m {
            let u = i as f64 / m as f64;
            let [p, q] = [0, 1].map(|j| along(o[j], &rims[j], u));
            out.push([(p[0] + q[0]) / 2.0, (p[1] + q[1]) / 2.0]);
        }
    }
    out
}

fn matched(sections: &[&Outline]) -> Result<Struts<f64>, SkinError> {
    let zs: Vec<f64> = (0..sections.len()).map(|i| H * i as f64).collect();
    let params: Vec<f64> = (0..sections.len())
        .map(|i| i as f64 / (sections.len() - 1) as f64)
        .collect();
    let s: Vec<_> = sections.iter().map(|s| vec![lp(s)]).collect();
    loft_geometry(&s, &stacked_at(&zs), &LoftMatch::Wrap, 1, &params, tol()).map(|g| g.struts)
}

/// How far each slab's half-way slice is from the hull's, in area over the
/// hull's own.
fn off_the_hull(struts: &Struts<f64>, sections: &[&Outline]) -> f64 {
    (0..sections.len() - 1)
        .map(|s| {
            let (a, b) = (sections[s], sections[s + 1]);
            let (da, db) = (dense(a, 700), dense(b, 700));
            let want = (area(&da) + area(&db)) / 4.0 + (mixed(&da, &db) + mixed(&db, &da)) / 4.0;
            let got = area(&half_way(struts, [a, b], s, 60));
            ((got - want) / want).abs()
        })
        .fold(0.0, f64::max)
}

/// `n` angles once round, no two closer than a fifth of their mean.
fn angles(r: &mut fuzz::Rng, n: usize) -> Vec<f64> {
    let gaps: Vec<f64> = (0..n).map(|_| r.range(0.25, 1.0)).collect();
    let sum: f64 = gaps.iter().sum();
    let mut at = r.range(0.0, TAU);
    gaps.iter()
        .map(|g| {
            at += TAU * g / sum;
            at
        })
        .collect()
}

/// A convex outline: a polygon in an ellipse, that with its sides bowed,
/// one with its corners rounded, a circle in arcs, or a D.
fn outline(r: &mut fuzz::Rng) -> Outline {
    let size = r.log_uniform(0.1, 10.0);
    let o = match r.below(5) {
        kind @ 0..=2 => {
            let n = 3 + r.below(6);
            let (a, b) = (size, size * r.range(0.3, 1.0));
            let p: Vec<(f64, f64)> = angles(r, n)
                .iter()
                .map(|t| (a * t.cos(), b * t.sin()))
                .collect();
            let dir = |k: usize| {
                let (p, q) = (p[k % n], p[(k + 1) % n]);
                (q.1 - p.1).atan2(q.0 - p.0)
            };
            let turn = |k: usize| (dir(k + n) - dir(k + n - 1)).rem_euclid(TAU);
            match kind {
                0 => straight(&p),
                1 => (0..n)
                    .map(|k| {
                        let most = 0.45 * turn(k).min(turn(k + 1));
                        let half = if r.unit() < 0.3 {
                            0.0
                        } else {
                            most * r.range(0.2, 1.0)
                        };
                        (p[k].0, p[k].1, (half / 2.0).tan())
                    })
                    .collect(),
                _ => {
                    // The polygon thickened by `q`: a quarter turn right of
                    // each side, and an arc at each corner.
                    let q = size * r.range(0.05, 1.0);
                    (0..n)
                        .flat_map(|k| {
                            let off = |d: f64| (q * d.sin(), -q * d.cos());
                            let (a, b) = (off(dir(k)), p[(k + 1) % n]);
                            [
                                (p[k].0 + a.0, p[k].1 + a.1, 0.0),
                                (b.0 + a.0, b.1 + a.1, (turn(k + 1) / 4.0).tan()),
                            ]
                        })
                        .collect()
                }
            }
        }
        3 => {
            let n = 2 + r.below(3);
            let at = angles(r, n);
            circle((0.0, 0.0), size, &at)
        }
        _ => {
            // A chord, and an arc of up to 5/6 of a turn.
            let (sweep, at) = (r.range(0.4, 5.2), r.range(0.0, TAU));
            vec![
                (size * at.cos(), size * at.sin(), (sweep / 4.0).tan()),
                (size * (at + sweep).cos(), size * (at + sweep).sin(), 0.0),
            ]
        }
    };
    let by = 12.0;
    let o = moved(&o, (r.range(-by, by), r.range(-by, by)));
    let k = r.below(o.len());
    from(&o, k)
}

/// **Every slab's slice is the hull's**, two sections and three, wherever
/// the outlines stand and start.
#[test]
fn a_random_loft_slices_as_its_hull_does() {
    test_utils::gated_to!("crates/sweep/src/wrap.rs");
    let mut r = fuzz::start("sweep::wrap_slices");
    for i in 0..60 * fuzz::effort() {
        let n = 2 + (i as usize % 2);
        let far = if i % 5 == 0 { 1e4 } else { 0.0 };
        let o: Vec<Outline> = (0..n)
            .map(|_| moved(&outline(&mut r), (far, -far)))
            .collect();
        let s: Vec<&Outline> = o.iter().collect();
        let struts = matched(&s).unwrap_or_else(|e| panic!("{e}\n{o:?}\n{}", fuzz::replay()));
        let off = off_the_hull(&struts, &s);
        assert!(off < 2e-5, "off by {off:e}\n{o:?}\n{}", fuzz::replay());
    }
}

/// The body of a random loft: measured, and watertight.
#[test]
#[ignore = "slow: cargo test -p sweep --test all a_random_lofts_body -- --ignored"]
fn a_random_lofts_body_holds_its_hulls_volume() {
    let mut r = fuzz::start("sweep::wrap_bodies");
    let mut said = Vec::new();
    let rounds = 12 * fuzz::effort() as usize;
    for i in 0..rounds {
        let n = 2 + i % 2;
        let o: Vec<Outline> = (0..n).map(|_| outline(&mut r)).collect();
        let zs: Vec<f64> = (0..n).map(|i| H * i as f64).collect();
        let s: Vec<_> = o.iter().map(|s| vec![lp(s)]).collect();
        let l = match loft_body::<f64>(&s, &stacked_at(&zs), &LoftMatch::Wrap, 1, tol()) {
            Ok(l) => l,
            Err(e) => {
                said.push(format!("{i}: refused {e}\n   {o:?}"));
                continue;
            }
        };
        let want: f64 = (0..n - 1)
            .map(|s| {
                let (a, b) = (dense(&o[s], 1500), dense(&o[s + 1], 1500));
                H * (area(&a) + (mixed(&a, &b) + mixed(&b, &a)) / 2.0 + area(&b)) / 3.0
            })
            .sum();
        match topo::mass_properties(&l.body, tol(), topo::test_support::pinned_resolution(tol())) {
            Ok(m) => {
                let m = m.enclosure;
                if (m.volume - want).abs() > m.volume_pad + 1e-5 * want {
                    said.push(format!(
                        "{i}: volume {} ± {} for {want}\n   {o:?}",
                        m.volume, m.volume_pad
                    ));
                }
            }
            Err(e) => said.push(format!("{i}: no volume {e}\n   {o:?}")),
        }
        match mesh::tessellate(&l.body, 5e-2, tol()) {
            Ok(m) => {
                if let Err(e) = mesh::validate::check_mesh(&m) {
                    said.push(format!("{i}: mesh {e:?}\n   {o:?}"));
                }
            }
            Err(e) => said.push(format!("{i}: no mesh {e}\n   {o:?}")),
        }
    }
    assert!(
        said.is_empty(),
        "{} of {rounds}\n{}\n{}",
        said.len(),
        said.join("\n"),
        fuzz::replay()
    );
}

/// What a match said, in short.
fn short(got: &Result<Struts<f64>, SkinError>) -> String {
    match got {
        Ok(s) => format!("{} walls", s.walls(0)),
        Err(SkinError::Match(e)) => format!("{e:?}").chars().take(170).collect(),
        Err(e) => format!("other: {e}"),
    }
}

/// `n` struts apart by section `s`'s points.
fn ends(s: &Struts<f64>, section: usize) -> Vec<StrutEnd<f64>> {
    s.round(0, section).points().to_vec()
}

/// **A side `t` long facing `angle` up from the bottom**, under a wide top.
fn tiny_side(t: f64, angle: f64) -> Outline {
    straight(&[
        (0.0, 0.0),
        (t * angle.cos(), t * angle.sin()),
        (5.0, 5.0),
        (-5.0, 5.0),
    ])
}

fn long_side(l: f64, angle: f64) -> Outline {
    straight(&[
        (0.0, 0.0),
        (l * angle.cos(), l * angle.sin()),
        (l, 5.0),
        (0.0, 5.0),
    ])
}

/// **Three sections that disagree refuse, in a mirror as well**: a tiny
/// side faces as both long ones do, and they do not face alike.
#[test]
fn three_that_disagree_refuse_in_a_mirror_too() {
    let eps = tol().eps();
    let turn = 100.0 * eps;
    let t = 0.5 * eps / turn;
    let (a, c, b) = (
        long_side(10.0, 0.0),
        long_side(10.0, turn / 2.0),
        tiny_side(t, turn),
    );
    let mut said = Vec::new();
    for (what, o) in [
        ("as drawn", [&a, &b, &c].map(Clone::clone)),
        ("mirrored", [&a, &b, &c].map(mirrored)),
    ] {
        for order in [[0, 1, 2], [2, 1, 0], [0, 2, 1], [1, 0, 2]] {
            let s = order.map(|i| &o[i]);
            said.push(format!("{what} {order:?}: {}", short(&matched(&s))));
        }
    }
    println!("{}", said.join("\n"));
    let refused = said.iter().filter(|s| s.contains("Undecided")).count();
    assert!(refused == 0 || refused == said.len(), "{}", said.join("\n"));
}

/// **Where the first outline starts moves nothing**, though the direction
/// it starts at meets one point of a small circle with the last.
#[test]
fn a_start_between_two_sides_near_in_line_moves_nothing() {
    let eps = tol().eps();
    let mut bad = Vec::new();
    for (what, r) in [
        ("within the band", 0.005),
        ("in the band", 0.03),
        ("past", 0.5),
    ] {
        let bend = 100.0 * eps;
        // Two sides, 10 long each, near in line at the bottom.
        let a = straight(&[
            (0.0, 0.0),
            (10.0, 10.0 * bend),
            (10.0, 8.0),
            (-10.0, 8.0),
            (-10.0, 0.0),
        ]);
        let b = circle((0.0, 4.0), r, &[0.3, 2.5]);
        let got: Vec<String> = (0..a.len())
            .map(|k| short(&matched(&[&from(&a, k), &b])))
            .collect();
        println!("{what}: {got:#?}");
        let head = |s: &String| s.split([' ', '{']).next().unwrap().to_owned();
        if got.iter().any(|g| head(g) != head(&got[0])) {
            bad.push(format!("{what}: {got:#?}"));
        }
        for k in 0..a.len() {
            let l = loft_body::<f64>(
                &[vec![lp(&from(&a, k))], vec![lp(&b)]],
                &stacked_at(&[0.0, H]),
                &LoftMatch::Wrap,
                1,
                tol(),
            );
            println!(
                "  body from {k}: {}",
                match l {
                    Ok(l) => format!("{} faces", l.body.faces().count()),
                    Err(e) => e.to_string(),
                }
            );
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// **The order of the sections moves no strut**: two tiny sides that are
/// one direction, and a circle a million times as large as they.
#[test]
fn listing_two_near_sides_in_another_order_moves_no_strut() {
    let eps = tol().eps();
    let turn = 100.0 * eps;
    let t = 0.5 * eps / turn;
    let (a, b) = (tiny_side(t, 0.0), tiny_side(t, turn));
    let disc = circle((0.0, 0.0), 10.0, &[0.3, 2.5]);
    let at = |order: [&Outline; 3], s: usize| {
        let m = matched(&order).unwrap_or_else(|e| panic!("{e}"));
        let mut p: Vec<[f64; 2]> = ends(&m, s)
            .iter()
            .filter_map(|e| match *e {
                StrutEnd::Within { side, fraction } => Some(on_side(&disc, side, fraction)),
                StrutEnd::Vertex(_) => None,
            })
            .collect();
        p.sort_by(|p, q| p[0].total_cmp(&q[0]));
        p
    };
    let (p, q) = (at([&a, &b, &disc], 2), at([&b, &a, &disc], 2));
    assert_eq!(p.len(), q.len());
    let most = p
        .iter()
        .zip(&q)
        .map(|(p, q)| (p[0] - q[0]).hypot(p[1] - q[1]))
        .fold(0.0, f64::max);
    assert!(most <= 10.0 * eps, "a strut moved by {:.0} eps", most / eps);
}

fn with_holes(holes: [[&Outline; 2]; 2], v_degree: usize) -> Result<(), SkinError> {
    let plate = straight(&[
        (-100.0, -100.0),
        (100.0, -100.0),
        (100.0, 100.0),
        (-100.0, 100.0),
    ]);
    let ring = circle((0.0, 0.0), 100.0, &[0.0, 2.0, 4.0]);
    let outer = if v_degree == 1 { plate } else { ring };
    let s = holes.map(|two| vec![lp(&outer), lp(two[0]), lp(two[1])]);
    loft_geometry(
        &s,
        &stacked_at(&[0.0, H]),
        &LoftMatch::Wrap,
        v_degree,
        &[0.0, 1.0],
        tol(),
    )
    .map(|_| ())
}

/// **Two holes half apart build, whatever a step between the sections
/// is**: two slots side by side, one moved by a few ε.
#[test]
fn holes_far_apart_build_though_one_moves_by_a_few_bands() {
    let eps = tol().eps();
    let slot = straight(&[(-5.0, -0.5), (5.0, -0.5), (5.0, 0.5), (-5.0, 0.5)]);
    let beside = |dx: f64| moved(&slot, (8.0 + dx, 1.5));
    let mut said = Vec::new();
    for by in [0.0, 0.5, 2.0, 3.0, 5.0, 9.0, 20.0, 1e4] {
        let got = with_holes([[&slot, &beside(0.0)], [&slot, &beside(by * eps)]], 1);
        println!("{by}: {:?}", got.as_ref().map_err(ToString::to_string));
        if let Err(e) = got {
            said.push(format!("moved by {by} eps: {e}"));
        }
    }
    assert!(said.is_empty(), "{}", said.join("\n"));
}

/// **The hole test against a search of directions**, over holes of arcs,
/// lines and both, of unlike sizes.
#[test]
fn random_holes_part_as_a_search_of_directions_says() {
    test_utils::gated_to!("crates/sweep/src/wrap.rs");
    let mut r = fuzz::start("sweep::wrap_holes");
    let reach = |p: &[[f64; 2]], n: [f64; 2]| {
        p.iter()
            .map(|x| x[0] * n[0] + x[1] * n[1])
            .fold(f64::NEG_INFINITY, f64::max)
    };
    let gap = |a: &[[f64; 2]], b: &[[f64; 2]], n: [f64; 2]| -reach(a, n) - reach(b, [-n[0], -n[1]]);
    let widest = |p: &[[Vec<[f64; 2]>; 2]]| {
        let of = |t: f64| {
            let n = [t.cos(), t.sin()];
            p.iter()
                .map(|[a, b]| gap(a, b, n))
                .fold(f64::INFINITY, f64::min)
        };
        let at = (0..720)
            .map(|i| f64::from(i) * TAU / 720.0)
            .max_by(|a, b| of(*a).total_cmp(&of(*b)))
            .unwrap();
        (-200..=200)
            .map(|i| of(at + f64::from(i) * TAU / 720.0 / 200.0))
            .fold(f64::NEG_INFINITY, f64::max)
    };
    let (mut clear, mut crossed, mut tried) = (0, 0, 0);
    while tried < 60 * fuzz::effort() {
        let o = [0; 4].map(|_| outline(&mut r));
        let d: Vec<Vec<[f64; 2]>> = o.iter().map(|o| dense(o, 200)).collect();
        let each = [[d[0].clone(), d[1].clone()], [d[2].clone(), d[3].clone()]];
        if each.iter().any(|p| widest(std::slice::from_ref(p)) < 0.05) {
            continue;
        }
        let want = widest(&each);
        if want.abs() < 0.02 {
            continue;
        }
        tried += 1;
        match with_holes([[&o[0], &o[1]], [&o[2], &o[3]]], 1) {
            Ok(()) if want > 0.0 => clear += 1,
            Err(SkinError::Match(MatchError::HolesCross { .. })) if want < 0.0 => crossed += 1,
            got => panic!(
                "gap {want}, got {:?}\n{o:?}\n{}",
                got.map_err(|e| e.to_string()),
                fuzz::replay()
            ),
        }
    }
    println!("{clear} clear, {crossed} crossed");
}

/// What a person gets where holes swap at v-degree 2 (nothing checks it).
#[test]
fn probe_holes_that_swap_at_degree_two() {
    let ring = circle((0.0, 0.0), 20.0, &[0.0, 2.0, 4.0]);
    let hole = |x: f64| circle((x, 0.0), 2.0, &[0.0, 2.0, 4.0]);
    let s: Vec<_> = [[-6.0, 6.0], [0.5, 9.0], [6.0, -6.0]]
        .iter()
        .map(|x| vec![lp(&ring), lp(&hole(x[0])), lp(&hole(x[1]))])
        .collect();
    let l = loft_body::<f64>(
        &s,
        &stacked_at(&[0.0, H, 2.0 * H]),
        &LoftMatch::Wrap,
        2,
        tol(),
    );
    println!(
        "degree 2: {}",
        match l {
            Ok(l) => format!("BUILDS, {} faces", l.body.faces().count()),
            Err(e) => e.to_string(),
        }
    );
}

/// **Nothing panics**: outlines of one vertex and two, by twos and threes,
/// needles, and a chain of short sides that drifts round.
#[test]
fn small_and_thin_outlines_build_or_refuse() {
    let eps = tol().eps();
    let one = |x: f64, r: f64| {
        RawLoop::new([(
            Point2::new(x + r, 0.0),
            Segment::Arc(geom_core::Arc2 {
                centre: Point2::new(x, 0.0),
                radius: r,
                sweep: TAU,
            }),
        )])
    };
    let drift = |bend: f64, side: f64| {
        let mut p = vec![(0.0, 0.0)];
        let mut at = (0.0f64, 0.0f64);
        for k in 0..40 {
            let d = bend * f64::from(k);
            at = (at.0 + side * d.cos(), at.1 + side * d.sin());
            p.push(at);
        }
        p.extend([(at.0, 5.0), (0.0, 5.0)]);
        straight(&p)
    };
    let square = straight(&[(-3.0, -3.0), (3.0, -3.0), (3.0, 3.0), (-3.0, 3.0)]);
    let lens = circle((0.0, 0.0), 2.0, &[0.0, PI]);
    let needle = |t: f64| straight(&[(0.0, 0.0), (9.0, t), (0.0, 2.0 * t)]);
    let run = |what: &str, s: Vec<Vec<ProfileLoop<f64>>>| {
        let zs: Vec<f64> = (0..s.len()).map(|i| H * i as f64).collect();
        let l = loft_body::<f64>(&s, &stacked_at(&zs), &LoftMatch::Wrap, 1, tol());
        println!(
            "{what}: {}",
            match l {
                Ok(l) => format!(
                    "{} walls, {} faces",
                    l.struts.walls(0),
                    l.body.faces().count()
                ),
                Err(e) => e.to_string().chars().take(260).collect(),
            }
        );
    };
    run(
        "one, one, square",
        vec![vec![one(0.0, 4.0)], vec![one(1.0, 2.0)], vec![lp(&square)]],
    );
    run(
        "square, square, one",
        vec![vec![lp(&square)], vec![lp(&square)], vec![one(1.0, 2.0)]],
    );
    run(
        "one, one, one",
        vec![
            vec![one(0.0, 4.0)],
            vec![one(1.0, 2.0)],
            vec![one(0.0, 3.0)],
        ],
    );
    run(
        "holes of one",
        vec![vec![one(0.0, 9.0), one(-3.0, 1.0), one(3.0, 1.0)]; 2],
    );
    run("lens, lens, lens", vec![vec![lp(&lens)]; 3]);
    run("square x4", vec![vec![lp(&square)]; 4]);
    for t in [1e-2, 1e-4, 1e-6, 30.0 * eps] {
        run(
            &format!("needle {t:e}"),
            vec![vec![lp(&needle(t))], vec![lp(&square)]],
        );
        run(
            &format!("needles {t:e}"),
            vec![vec![lp(&needle(t))], vec![lp(&needle(t))]],
        );
    }
    for (what, bend) in [("outward", 1.0), ("inward", -1.0)] {
        let s = drift(bend * eps, 0.5);
        run(
            &format!("drift {what}"),
            vec![vec![lp(&s)], vec![lp(&square)]],
        );
    }
}
