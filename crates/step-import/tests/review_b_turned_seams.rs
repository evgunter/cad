//! **A loft's turned seams against an oracle that shares nothing with the
//! reader**: a loft of straight-sided sections is, height by height, a
//! polygon whose corners are blends of the sections' corners.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
#![allow(dead_code)]

use geom_brep::Convexity;
use geom_core::{Point2, Tol};
use profile::{ProfileLoop, RawLoop};
use sweep::test_support::stacked_at;
use sweep::{LoftError, LoftMatch, Lofted, MatchError, SkinError, loft_body};

type P = [f64; 2];
type V = [f64; 3];

fn sub(a: P, b: P) -> P {
    [a[0] - b[0], a[1] - b[1]]
}
fn cross(a: P, b: P) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}
fn dot(a: P, b: P) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

fn polygon(points: &[P]) -> ProfileLoop<f64> {
    ProfileLoop::polygon(points.iter().map(|&[x, y]| Point2::new(x, y)))
}

/// The weights of the sections at `v`, by Lagrange over `at`.
fn weights(at: &[f64], v: f64) -> Vec<f64> {
    (0..at.len())
        .map(|i| {
            (0..at.len())
                .filter(|&j| j != i)
                .map(|j| (v - at[j]) / (at[i] - at[j]))
                .product()
        })
        .collect()
}

/// The slice at `v`, of a wall that interpolates `sections` at `at`.
fn slice(sections: &[Vec<P>], at: &[f64], v: f64) -> Vec<P> {
    let w = weights(at, v);
    (0..sections[0].len())
        .map(|k| {
            let c = |i: usize| w.iter().zip(sections).map(|(w, s)| w * s[k][i]).sum();
            [c(0), c(1)]
        })
        .collect()
}

/// The two ways round at corner `k`: arriving and leaving.
fn ways(p: &[P], k: usize) -> [P; 2] {
    let n = p.len();
    [sub(p[k], p[(k + n - 1) % n]), sub(p[(k + 1) % n], p[k])]
}

/// Each place corner `k`'s turn changes sign, with the cosine there.
fn turns(sections: &[Vec<P>], at: &[f64], (v0, v1): (f64, f64), k: usize) -> Vec<(f64, f64, bool)> {
    let read = |v: f64| {
        let [a, b] = ways(&slice(sections, at, v), k);
        cross(a, b)
    };
    let n = 20_000;
    let v = |i: usize| v0 + (v1 - v0) * (i as f64) / (n as f64);
    let mut out = Vec::new();
    for i in 0..n {
        let (mut lo, mut hi) = (v(i), v(i + 1));
        let (a, b) = (read(lo), read(hi));
        if (a > 0.0) == (b > 0.0) {
            continue;
        }
        for _ in 0..60 {
            let m = 0.5 * (lo + hi);
            if (read(m) > 0.0) == (a > 0.0) {
                lo = m;
            } else {
                hi = m;
            }
        }
        let [p, q] = ways(&slice(sections, at, lo), k);
        let cosine = dot(p, q) / (dot(p, p) * dot(q, q)).sqrt();
        out.push((lo, cosine, b > 0.0));
    }
    out
}

/// Whether a polygon's sides cross, two that share no corner.
fn crosses(p: &[P]) -> bool {
    let n = p.len();
    let side = |a: P, b: P, c: P| cross(sub(b, a), sub(c, a));
    (0..n).any(|i| {
        (i + 1..n).any(|j| {
            if j == i + 1 || (i == 0 && j == n - 1) {
                return false;
            }
            let (a, b, c, d) = (p[i], p[(i + 1) % n], p[j], p[(j + 1) % n]);
            side(a, b, c) * side(a, b, d) < 0.0 && side(c, d, a) * side(c, d, b) < 0.0
        })
    })
}

fn area(p: &[P]) -> f64 {
    let n = p.len();
    0.5 * (0..n).map(|k| cross(p[k], p[(k + 1) % n])).sum::<f64>()
}

fn lofted(
    sections: &[Vec<P>],
    z: &[f64],
    matching: &LoftMatch<f64>,
    degree: usize,
) -> Result<Lofted<f64>, LoftError> {
    let loops: Vec<_> = sections.iter().map(|s| vec![polygon(s)]).collect();
    loft_body::<f64>(&loops, &stacked_at(z), matching, degree, Tol::witness())
}

fn volume(built: &Lofted<f64>) -> (f64, f64) {
    let tol = Tol::witness();
    let m = topo::mass_properties(&built.body, tol, topo::test_support::pinned_resolution(tol))
        .unwrap()
        .enclosure;
    (m.volume, m.volume_pad)
}

fn census(built: &Lofted<f64>) -> String {
    let none = topo::ContactRecords::default();
    match topo::validate_pseudomanifold(&built.body, &none, Tol::witness()) {
        Ok(()) => "ok".into(),
        Err(e) => {
            let s = format!("{e:?}");
            format!("REFUSED {}", s.chars().take(160).collect::<String>())
        }
    }
}

fn short(e: &impl core::fmt::Debug) -> String {
    format!("{e:?}").chars().take(300).collect()
}

/// On a hosted machine a passing row's lines are not shown.
fn done() {
    assert!(
        std::env::var_os("GITHUB_ACTIONS").is_none(),
        "the lines above are the report"
    );
}

/// A plain counter-based generator (splitmix), the seed in the row.
struct Rng(u64);
impl Rng {
    fn unit(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn within(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.unit()
    }
    fn star(&mut self, n: usize, turned: f64) -> Vec<P> {
        let step = core::f64::consts::TAU / n as f64;
        (0..n)
            .map(|k| {
                let a = turned + step * (k as f64 + self.within(-0.35, 0.35));
                let r = self.within(0.3, 1.5);
                [r * a.cos(), r * a.sin()]
            })
            .collect()
    }
}

/// Random stacks, each against its slices.
fn fuzz(count: u64, k: usize, degree: usize, tag: &str) {
    let z: Vec<f64> = (0..k).map(|i| i as f64).collect();
    let (mut ok, mut folds, mut offered, mut other, mut bad) = (0, 0, 0, 0, 0);
    let base: u64 = std::env::var("RB_SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(1);
    for case in 0..count {
        let seed = base * 1_000_003 + case;
        let mut rng = Rng(seed);
        let n = 3 + (rng.unit() * 4.0) as usize;
        let sections: Vec<Vec<P>> = (0..k)
            .map(|_| {
                let t = rng.within(-1.6, 1.6);
                rng.star(n, t)
            })
            .collect();
        if sections.iter().any(|s| crosses(s) || area(s) < 0.0) {
            continue;
        }
        // Slabs at degree 1, one wall through all sections past it.
        let slabs: Vec<(Vec<Vec<P>>, usize)> = if degree == 1 {
            (0..k - 1)
                .map(|i| (sections[i..=i + 1].to_vec(), i))
                .collect()
        } else {
            vec![(sections.clone(), 0)]
        };
        let built = lofted(&sections, &z, &LoftMatch::InOrder, degree);
        // [slab][corner] -> changes
        let read = |at: &dyn Fn(usize) -> Vec<f64>| -> Vec<Vec<Vec<(f64, f64, bool)>>> {
            slabs
                .iter()
                .map(|(s, i)| (0..n).map(|c| turns(s, &at(*i), (0.0, 1.0), c)).collect())
                .collect()
        };
        let params = |i: usize| -> Vec<f64> {
            if degree == 1 {
                vec![0.0, 1.0]
            } else {
                let _ = i;
                match &built {
                    Ok(b) => {
                        let p = &b.section_params;
                        p.iter().map(|x| (x - p[0]) / (p[k - 1] - p[0])).collect()
                    }
                    Err(_) => {
                        // The walls' own stations, off the same skin.
                        let loops: Vec<_> = sections.iter().map(|s| vec![polygon(s)]).collect();
                        let b = sweep::test_support::loft_body_unparted::<f64>(
                            &loops,
                            &stacked_at(&z),
                            degree,
                            Tol::witness(),
                        )
                        .unwrap();
                        let p = &b.section_params;
                        p.iter().map(|x| (x - p[0]) / (p[k - 1] - p[0])).collect()
                    }
                }
            }
        };
        let want = read(&params);
        let not_flat: Vec<_> = want
            .iter()
            .flatten()
            .flatten()
            .filter(|t| t.1 < 0.0)
            .collect();
        match &built {
            Ok(b) => {
                ok += 1;
                for (s, corners) in want.iter().enumerate() {
                    for (c, places) in corners.iter().enumerate() {
                        let run = b.seam_edges[0][c][s].as_ref().unwrap();
                        let got: Vec<_> = run.turns().collect();
                        let ways: Vec<bool> =
                            got.iter().map(|t| t.to == Convexity::Convex).collect();
                        let expect: Vec<bool> = places.iter().map(|p| p.2).collect();
                        if ways != expect {
                            bad += 1;
                            println!(
                                "[{tag}] MISCOUNT seed {seed} slab {s} corner {c}: got {ways:?} want {places:?}"
                            );
                            continue;
                        }
                        for (t, place) in got.iter().zip(places) {
                            let vertex = b.body.get_vertex(t.vertex).unwrap();
                            let p = b.body.get_point(vertex.point).unwrap();
                            let q = slice(&slabs[s].0, &params(s), place.0)[c];
                            let off = (p.x - q[0]).hypot(p.y - q[1]);
                            if off > 1e-9 {
                                bad += 1;
                                println!(
                                    "[{tag}] MISPLACED seed {seed} slab {s} corner {c} by {off:e} at {place:?}"
                                );
                            }
                        }
                    }
                }
                if !not_flat.is_empty() {
                    bad += 1;
                    println!(
                        "[{tag}] FOLD BUILT seed {seed}: {not_flat:?} census {}",
                        census(b)
                    );
                }
                if degree == 1 {
                    let v: f64 = slabs
                        .iter()
                        .map(|(s, _)| {
                            let a = |h: f64| area(&slice(s, &[0.0, 1.0], h));
                            (a(0.0) + 4.0 * a(0.5) + a(1.0)) / 6.0
                        })
                        .sum();
                    let (got, pad) = volume(b);
                    if (got - v).abs() > pad + 1e-9 {
                        bad += 1;
                        println!("[{tag}] VOLUME seed {seed}: {got} ± {pad} for {v}");
                    }
                }
            }
            Err(LoftError::Skin(SkinError::Match(
                e @ MatchError::WallsFold {
                    sections: pair,
                    join,
                    opposed,
                    pinched,
                    ..
                },
            ))) => {
                folds += 1;
                if not_flat.is_empty() {
                    let near: Vec<_> = want.iter().flatten().flatten().collect();
                    bad += 1;
                    println!("[{tag}] FALSE FOLD seed {seed}: {e:?} want {near:?}");
                }
                if degree == 1 && want[pair[0]].iter().flatten().all(|t| t.1 >= 0.0) {
                    bad += 1;
                    println!("[{tag}] WRONG PAIR seed {seed}: {e:?} want {want:?}");
                }
                if let Some([a, b]) = opposed {
                    let side = |s: usize, j: usize| {
                        let p = &sections[s];
                        sub(p[(j + 1) % n], p[j])
                    };
                    if dot(side(pair[0], *a), side(pair[1], *b)) >= 0.0 {
                        bad += 1;
                        println!("[{tag}] NOT OPPOSED seed {seed}: {e:?}");
                    }
                }
                let _ = pinched;
                if let Some(to) = join {
                    offered += 1;
                    let ends: Vec<usize> = (0..n).collect();
                    let far: Vec<usize> = (0..n).map(|j| j + to).collect();
                    let mut stack: Vec<(usize, &[usize])> = vec![(n, &ends); k];
                    // Follow the words: vertex 0 of the near section goes to
                    // `to` of the far one; the sections below as they were,
                    // those above in order with the far one.
                    for row in stack.iter_mut().skip(pair[1]) {
                        *row = (n, &far);
                    }
                    let out = lofted(
                        &sections,
                        &z,
                        &sweep::test_support::vertex_struts(&[&stack]),
                        degree,
                    );
                    if let Err(e2) = &out {
                        let again = matches!(e2, LoftError::Skin(SkinError::Match(MatchError::WallsFold { sections: p2, .. })) if p2 != pair);
                        println!(
                            "[{tag}] OFFER MOVES seed {seed}: {pair:?} join {to} then {}",
                            short(e2)
                        );
                        if k == 2 || !again {
                            bad += 1;
                            println!("[{tag}] OFFER FAILS seed {seed}: {e:?} then {}", short(e2));
                        }
                    }
                }
            }
            Err(e) => {
                other += 1;
                let simple = (0..=200).all(|i| {
                    slabs
                        .iter()
                        .all(|(s, j)| !crosses(&slice(s, &params(*j), i as f64 / 200.0)))
                });
                println!(
                    "[{tag}] OTHER seed {seed} simple {simple} notflat {} : {}",
                    not_flat.len(),
                    short(e)
                );
            }
        }
    }
    println!("[{tag}] ok {ok} folds {folds} (offered {offered}) other {other} BAD {bad}");
}

#[test]
fn rb_fuzz_two() {
    fuzz(400, 2, 1, "two");
    done();
}
#[test]
fn rb_fuzz_three_ruled() {
    fuzz(150, 3, 1, "three1");
    done();
}
#[test]
fn rb_fuzz_three_curved() {
    fuzz(250, 3, 2, "three2");
    done();
}

/// A square's strut to a triangle's corner that a wall comes to a point at,
/// its neighbour's side running back `(-1, -by)`.
#[test]
fn rb_fold_near_a_point() {
    for sign in [-1.0, 1.0] {
        for by in [1.0, 1e-1, 2e-3, 1e-3, 5e-4, 1e-4, 1e-5, 1e-6, 0.0] {
            let square = [[0.0, 0.0], [2.0, 0.0], [2.0, 2.0], [0.0, 2.0]];
            let p = [1.0, 1.5];
            let head = [p, [p[0] + sign, p[1] - by], [1.0, 3.0]];
            let head2 = if sign > 0.0 {
                [p, [2.0, 1.5 - by], [1.0, 2.5]]
            } else {
                [p, [0.0, 1.5 - by], [2.0, 1.0]]
            };
            for (w, head) in [("a", head), ("b", head2)] {
                let ar = area(&head);
                let ends: [(usize, &[usize]); 2] = [(4, &[0, 1, 2, 3]), (3, &[0, 0, 1, 2])];
                let out = loft_body::<f64>(
                    &[vec![polygon(&square)], vec![polygon(&head)]],
                    &stacked_at(&[0.0, 1.0]),
                    &sweep::test_support::vertex_struts(&[&ends]),
                    1,
                    Tol::witness(),
                );
                match out {
                    Ok(b) => {
                        let t = b.seam_edges[0][1][0].as_ref().unwrap().turns().count();
                        println!(
                            "[pt] {sign} {w} by {by:e} area {ar}: BUILT turns {t} census {}",
                            census(&b)
                        );
                    }
                    Err(e) => println!("[pt] {sign} {w} by {by:e} area {ar}: {}", short(&e)),
                }
            }
        }
    }
    done();
}

/// A notch whose tip is `gap` wide over its depth, opened out into a
/// square's outward corner: its walls lie against each other near the
/// notch, and fold through each other `gap`-near its section.
#[test]
fn rb_a_narrow_notch_opens_into_a_corner() {
    for gap in [
        0.5, 1e-1, 1e-2, 4e-3, 2e-3, 1e-3, 5e-4, 1e-4, 1e-5, 1e-6, 1e-7,
    ] {
        // Tip at (2, 1): sides arrive going down and leave going up.
        for (w, tip_in) in [("up", true), ("down", false)] {
            let notch = vec![
                [0.0, 0.0],
                [4.0, 0.0],
                [4.0, 3.0],
                [2.0 + gap, 3.0],
                [2.0, 1.0],
                [2.0 - gap, 3.0],
                [0.0, 3.0],
            ];
            let plain = vec![
                [0.0, 0.0],
                [4.0, 0.0],
                [4.0, 3.0],
                [3.0, 3.5],
                [2.0, 5.0],
                [1.0, 3.5],
                [0.0, 3.0],
            ];
            let s = if tip_in {
                [notch, plain]
            } else {
                [plain, notch]
            };
            let want = turns(&s, &[0.0, 1.0], (0.0, 1.0), 4);
            match lofted(&s, &[0.0, 1.0], &LoftMatch::InOrder, 1) {
                Ok(b) => {
                    let t = b.seam_edges[0][4][0].as_ref().unwrap().turns().count();
                    println!(
                        "[notch] {w} {gap:e}: BUILT turns {t} want {want:?} census {}",
                        census(&b)
                    );
                }
                Err(e) => println!("[notch] {w} {gap:e}: want {want:?} {}", short(&e)),
            }
        }
    }
    done();
}

/// Smooth seams at size, where rounding could read as a turn.
#[test]
fn rb_smooth_seams_at_size() {
    for r in [0.01, 1.0, 8.0, 100.0, 1000.0, 10000.0] {
        for ratio in [1.0, 0.5, 0.123] {
            for turned in [0.0, 0.3] {
                let circle = |r: f64, start: f64| {
                    let q = core::f64::consts::FRAC_PI_2;
                    profile::test_support::bulge_loop(
                        (0..4)
                            .map(|k| {
                                let a = start + q * f64::from(k);
                                (Point2::new(r * a.cos(), r * a.sin()), (q / 4.0).tan())
                            })
                            .collect(),
                    )
                };
                let s = [vec![circle(r, 0.1)], vec![circle(r * ratio, 0.1 + turned)]];
                match loft_body::<f64>(
                    &s,
                    &stacked_at(&[0.0, r]),
                    &LoftMatch::InOrder,
                    1,
                    Tol::witness(),
                ) {
                    Ok(b) => {
                        let seams = b.seam_edges[0]
                            .iter()
                            .flatten()
                            .flatten()
                            .filter(|r| r.is_parted())
                            .count();
                        let rims = b.rim_edges[0]
                            .iter()
                            .flatten()
                            .flatten()
                            .flatten()
                            .filter(|r| r.is_parted())
                            .count();
                        println!(
                            "[smooth] r {r} x{ratio} turned {turned}: built, parted {seams} seams {rims} rims"
                        );
                    }
                    Err(e) => println!("[smooth] r {r} x{ratio} turned {turned}: {}", short(&e)),
                }
            }
        }
    }
    done();
}

fn d3(a: V, b: V) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// **A circle's elbow at random tilts**: its wall leaves a rim point along
/// the chord to the other circle's point at one parameter. Where that chord
/// goes through the cap's plane the rim turns: flat where it runs out of
/// the disc, a fold where it runs in over it.
#[test]
fn rb_elbows() {
    use geom_core::{Affine3, Point3, Vec3};
    let tol = Tol::witness();
    let base: u64 = std::env::var("RB_SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(1);
    let (mut ok, mut turned, mut fold, mut bad) = (0, 0, 0, 0);
    let mut other: std::collections::BTreeMap<String, usize> = Default::default();
    for case in 0..500 {
        let seed = 7_000_000 * base + case;
        let mut rng = Rng(seed);
        let q = core::f64::consts::FRAC_PI_2;
        let start = rng.within(0.0, 1.5);
        let r2 = rng.within(0.5, 1.6);
        let circle = |r: f64| {
            profile::test_support::bulge_loop(
                (0..4)
                    .map(|k| {
                        let a = start + q * f64::from(k);
                        (Point2::new(r * a.cos(), r * a.sin()), (q / 4.0).tan())
                    })
                    .collect(),
            )
        };
        let way = rng.within(0.0, 6.28);
        let d = rng.within(0.8, 2.5);
        let tilt = rng.within(0.05, 1.5);
        let m = Affine3::rotation_about_axis(
            Point3::new(d * way.cos(), d * way.sin(), 0.0),
            Vec3::new(-way.sin(), way.cos(), 0.0),
            tilt,
        );
        let world = |a: f64| {
            let p = m.transform_point(Point3::new(r2 * a.cos(), r2 * a.sin(), 0.0));
            [p.x, p.y, p.z]
        };
        let n = m.transform_vec(Vec3::new(0.0, 0.0, 1.0));
        let n = [n.x, n.y, n.z];
        let out2 = |a: f64| {
            let v = m.transform_vec(Vec3::new(a.cos(), a.sin(), 0.0));
            [v.x, v.y, v.z]
        };
        let chord = |a: f64| {
            let p = world(a);
            [p[0] - a.cos(), p[1] - a.sin(), p[2]]
        };
        // At each rim, the chord's rise out of the cap and its run outward.
        let rims = [0, 1].map(|end: usize| {
            let read = |a: f64| {
                let c = chord(a);
                if end == 0 {
                    (c[2], d3(c, [a.cos(), a.sin(), 0.0]))
                } else {
                    (d3(c, n), -d3(c, out2(a)))
                }
            };
            let steps = 20_000;
            let at = |i: usize| start + 4.0 * q * i as f64 / steps as f64;
            (0..steps)
                .filter(|&i| (read(at(i)).0 > 0.0) != (read(at(i + 1)).0 > 0.0))
                .map(|i| (at(i), read(at(i)).1))
                .collect::<Vec<_>>()
        });
        let place = |m: &Affine3<f64>| {
            profile::SketchPlane::from_frame(geom_core::test_support::rigid(m, tol))
        };
        let places = [place(&Affine3::identity()), place(&m)];
        let sections = [vec![circle(1.0)], vec![circle(r2)]];
        let folds = rims.iter().flatten().filter(|t| t.1 < 0.0).count();
        match loft_body::<f64>(&sections, &places, &LoftMatch::InOrder, 1, tol) {
            Ok(b) => {
                ok += 1;
                let got = [0, 1].map(|e: usize| {
                    b.rim_edges[0]
                        .iter()
                        .flatten()
                        .filter_map(|r| r[e].as_ref())
                        .map(|r| r.turns().count())
                        .sum::<usize>()
                });
                let want = [rims[0].len(), rims[1].len()];
                turned += usize::from(want != [0, 0]);
                let c = census(&b);
                if got != want || folds > 0 || c != "ok" {
                    bad += 1;
                    println!(
                        "[elbow] seed {seed} got {got:?} want {rims:?} d {d} tilt {tilt} r2 {r2} census {c}"
                    );
                }
            }
            Err(LoftError::Skin(SkinError::Match(e @ MatchError::WallsFold { .. }))) => {
                fold += 1;
                if let MatchError::WallsFold { join: Some(to), .. } = &e {
                    let ends: [(usize, &[usize]); 2] =
                        [(4, &[0, 1, 2, 3]), (4, &[*to, to + 1, to + 2, to + 3])];
                    let offered = sweep::test_support::vertex_struts(&[&ends]);
                    let out = loft_body::<f64>(&sections, &places, &offered, 1, tol);
                    println!(
                        "[elbow] seed {seed} offered {to}: {}",
                        out.map_or_else(|e| format!("REFUSED {e}"), |_| "builds".into())
                    );
                }
                if folds == 0 {
                    bad += 1;
                    println!("[elbow] FALSE FOLD seed {seed} {rims:?} {e:?}");
                } else if fold < 4 {
                    println!("[elbow] fold says: {e}");
                }
            }
            Err(e) => {
                let s: String = short(&e).chars().take(60).collect();
                *other.entry(s).or_default() += 1;
            }
        }
    }
    println!("[elbow] ok {ok} (turned {turned}) folds {fold} BAD {bad}; {other:?}");
    done();
}

/// The rectangle under the split circle beside its pinches, by phase.
#[test]
fn rb_phases_beside_a_pinch() {
    let sides: [P; 4] = [[40.0, 0.0], [0.0, 30.0], [-40.0, 0.0], [0.0, -30.0]];
    for centre in [0.0_f64, 90.0] {
        for off in [
            1e-1_f64, 1e-4, 1e-5, 5e-6, 3e-6, 2e-6, 1e-6, 7e-7, 5e-7, 3e-7, 1e-7,
        ] {
            for sign in [-1.0, 1.0] {
                let phase = centre + sign * off;
                let quarter = core::f64::consts::FRAC_PI_2;
                let speed = 2.0 * 8.0 * (quarter / 2.0).sin();
                let mut want = Vec::new();
                for k in 0..4 {
                    let (a, b) = (sides[(k + 3) % 4], sides[k]);
                    let at = phase.to_radians() + quarter * k as f64;
                    let t = [-speed * at.sin(), speed * at.cos()];
                    let (c0, c1) = (cross(a, b), cross(sub(a, b), t));
                    let h = c0 / (c0 - c1);
                    let l = |s: P| [(1.0 - h) * s[0] + h * t[0], (1.0 - h) * s[1] + h * t[1]];
                    let (p, q) = (l(a), l(b));
                    let least = dot(p, p).sqrt().min(dot(q, q).sqrt());
                    want.push((
                        if dot(p, q) > 0.0 { "flat" } else { "fold" },
                        format!("{least:.1e}"),
                    ));
                }
                let (s, places) = sweep::test_support::rectangle_to_split_circle(phase);
                let got =
                    match loft_body::<f64>(&s, &places, &LoftMatch::InOrder, 1, Tol::witness()) {
                        Ok(b) => format!("BUILT {}", census(&b)),
                        Err(LoftError::Skin(SkinError::Match(MatchError::WallsFold {
                            pinched,
                            ..
                        }))) => {
                            format!("fold, pinched {pinched}")
                        }
                        Err(e) => short(&e),
                    };
                println!(
                    "[pinch] {centre} {}{off:e}: {got} want {want:?}",
                    if sign > 0.0 { '+' } else { '-' }
                );
            }
        }
    }
    done();
}

/// What a person does next with the turned loft.
#[test]
fn rb_downstream() {
    let tol = Tol::witness();
    let (s, places) = sweep::test_support::rectangle_to_split_circle(-30.0);
    let b = loft_body::<f64>(&s, &places, &LoftMatch::InOrder, 1, tol).unwrap();
    let body = topo::test_support::finished("turned", b.body.clone().into_body(), tol);
    let rim = |section: usize| b.rim_edges[0][0][0][section].as_ref().unwrap().first();
    for (what, edge) in [
        ("base rim", rim(0)),
        ("top rim", rim(1)),
        (
            "convex piece",
            b.seam_edges[0][0][0]
                .as_ref()
                .unwrap()
                .pieces()
                .next()
                .unwrap(),
        ),
        (
            "concave piece",
            b.seam_edges[0][0][0]
                .as_ref()
                .unwrap()
                .pieces()
                .last()
                .unwrap(),
        ),
    ] {
        match sweep::blend::fillet_edges(&body, &[edge], 0.2, tol) {
            Ok(_) => println!("[down] fillet {what}: ok"),
            Err(e) => println!("[down] fillet {what}: {e}"),
        }
    }
    match topo::shell(&body, 0.2, tol, geom_core::WorkAllowance::ONE) {
        Ok(_) => println!("[down] shell: ok"),
        Err(e) => println!("[down] shell: {}", short(&e)),
    }
    // A cut whose plane passes through the turns themselves.
    for k in 0..2 {
        let t = b.seam_edges[0][k][0]
            .as_ref()
            .unwrap()
            .turns()
            .next()
            .unwrap();
        let (_, at) = body.vertex_points().find(|&(v, _)| v == t.vertex).unwrap();
        let over = topo::test_support::finished(
            "a brick",
            topo::test_support::brick::<f64>((-60.0, 60.0), (-60.0, 60.0), (at.z, 60.0), tol),
            tol,
        );
        match topo::subtract(&body, &over, tol) {
            Ok(topo::BooleanResult::Body(c)) => {
                let m =
                    topo::mass_properties(&c.body, tol, topo::test_support::pinned_resolution(tol))
                        .unwrap();
                println!("[down] cut at the turn {k}: {:?}", m.enclosure.volume);
            }
            Ok(_) => println!("[down] cut at the turn {k}: another result"),
            Err(e) => println!("[down] cut at the turn {k}: {}", short(&e)),
        }
    }
    done();
}

/// **A step that shrinks to a corner, and whose next side turns back past
/// it.** The step's tread keeps its way, `(1, 0)`, and the riser's side
/// blends from `(0, 2)` to `(-2, -2·by)`, so the two run opposite ways at
/// `1 / (1 + by)` of the height, and from there to the tread's point the
/// riser's side passes through the wall below the tread.
fn step_that_folds(by: f64) -> Result<Lofted<f64>, LoftError> {
    let foot = [[0.0, 0.0], [2.0, 0.0], [2.0, 2.0], [-3.0, 2.0], [0.0, -1.0]];
    let head = [[1.0, 1.0], [-1.0, 1.0 - 2.0 * by], [-2.0, 0.0], [1.0, -1.0]];
    let ends: [(usize, &[usize]); 2] = [(5, &[0, 1, 2, 3, 4]), (4, &[0, 0, 1, 2, 3])];
    loft_body::<f64>(
        &[vec![polygon(&foot)], vec![polygon(&head)]],
        &stacked_at(&[0.0, 1.0]),
        &sweep::test_support::vertex_struts(&[&ends]),
        1,
        Tol::witness(),
    )
}

/// The slice of [`step_that_folds`] at `h`.
fn step_slice(by: f64, h: f64) -> Vec<P> {
    let foot = vec![[0.0, 0.0], [2.0, 0.0], [2.0, 2.0], [-3.0, 2.0], [0.0, -1.0]];
    let p = [1.0, 1.0];
    let head = vec![p, p, [-1.0, 1.0 - 2.0 * by], [-2.0, 0.0], [1.0, -1.0]];
    slice(&[foot, head], &[0.0, 1.0], h)
}

#[test]
fn rb_a_fold_beside_a_walls_point_is_refused() {
    for by in [
        0.3, 1e-1, 1e-2, 3e-3, 2e-3, 1e-3, 9e-4, 5e-4, 1e-4, 1e-5, 1e-6, 0.0, -1e-3,
    ] {
        let top = 1.0 / (1.0 + by);
        let h = 0.5 * (top + 1.0);
        let s = step_slice(by, h);
        // How far the riser's side passes below the tread's start.
        let (a, b) = (s[1], s[2]);
        let t = (s[0][0] - a[0]) / (b[0] - a[0]);
        let below = s[0][1] - (a[1] + t * (b[1] - a[1]));
        let said = match step_that_folds(by) {
            Ok(b) => {
                let run = b.seam_edges[0][1][0].as_ref().unwrap();
                let (v, pad) = volume(&b);
                format!(
                    "BUILT turns {} volume {v} ± {pad} census {}",
                    run.turns().count(),
                    census(&b)
                )
            }
            Err(e) => format!("{e}"),
        };
        println!(
            "[step] by {by:e}: folds at {top}, {below:e} past at {h}, crosses {}: {said}",
            crosses(&s)
        );
    }
    done();
}

/// What the refusals beside a pinch say.
#[test]
fn rb_words_beside_a_pinch() {
    for phase in [-1e-6, -1e-7, 90.0 + 1e-5] {
        let (s, places) = sweep::test_support::rectangle_to_split_circle(phase);
        match loft_body::<f64>(&s, &places, &LoftMatch::InOrder, 1, Tol::witness()) {
            Ok(_) => println!("[words] {phase:e}: builds"),
            Err(e) => println!("[words] {phase:e}: {e}"),
        }
    }
    // The step again, ten and a hundred times as large.
    for size in [1.0, 10.0, 50.0] {
        let by = 9e-4;
        let grown = |s: &[P]| -> Vec<P> { s.iter().map(|p| [p[0] * size, p[1] * size]).collect() };
        let foot = grown(&[[0.0, 0.0], [2.0, 0.0], [2.0, 2.0], [-3.0, 2.0], [0.0, -1.0]]);
        let head = grown(&[[1.0, 1.0], [-1.0, 1.0 - 2.0 * by], [-2.0, 0.0], [1.0, -1.0]]);
        let ends: [(usize, &[usize]); 2] = [(5, &[0, 1, 2, 3, 4]), (4, &[0, 0, 1, 2, 3])];
        let built = loft_body::<f64>(
            &[vec![polygon(&foot)], vec![polygon(&head)]],
            &stacked_at(&[0.0, size]),
            &sweep::test_support::vertex_struts(&[&ends]),
            1,
            Tol::witness(),
        );
        println!(
            "[words] step size {size}: {}",
            built.map_or_else(
                |e| format!("{e}"),
                |b| format!("BUILT census {}", census(&b))
            )
        );
    }
    done();
}
