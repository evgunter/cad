//! **A loft's turned seams against an oracle that shares nothing with the
//! reader**: a loft of straight-sided sections is, height by height, a
//! polygon whose corners are blends of the sections' corners.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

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
                        // A turn in an edge's last 1/1024 is left whole, and filed.
                        let clear = places.iter().all(|p| (1e-3..=1.0 - 1e-3).contains(&p.0));
                        if ways != expect && clear {
                            bad += 1;
                            println!(
                                "[{tag}] MISCOUNT seed {seed} slab {s} corner {c}: got {ways:?} want {places:?}"
                            );
                            continue;
                        }
                        if ways != expect {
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
    assert_eq!((bad, other), (0, 0), "{tag}: the lines above say which");
}

#[test]
fn stacks_of_two_turn_as_their_slices_do() {
    fuzz(200, 2, 1, "two");
}
#[test]
fn ruled_stacks_of_three_turn_as_their_slices_do() {
    fuzz(80, 3, 1, "three1");
}
#[test]
fn curved_stacks_of_three_turn_as_their_slices_do() {
    fuzz(120, 3, 2, "three2");
}

/// Smooth seams at size, where rounding could read as a turn.
#[test]
fn a_smooth_seam_turns_at_no_size() {
    for r in [0.01, 1.0, 8.0, 100.0] {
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
                        assert_eq!((seams, rims), (0, 0), "r {r} x{ratio} turned {turned}");
                    }
                    Err(e) => panic!("r {r} x{ratio} turned {turned}: {e}"),
                }
            }
        }
    }
}

fn d3(a: V, b: V) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// **A circle's elbow at random tilts**: its wall leaves a rim point along
/// the chord to the other circle's point at one parameter. Where that chord
/// goes through the cap's plane the rim turns: flat where it runs out of
/// the disc, a fold where it runs in over it.
fn elbows(offers: bool) {
    use geom_core::{Affine3, Point3, Vec3};
    let tol = Tol::witness();
    let base: u64 = std::env::var("RB_SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(1);
    let (mut ok, mut turned, mut fold, mut bad, mut untrue) = (0, 0, 0, 0, 0);
    let mut other: std::collections::BTreeMap<String, usize> = Default::default();
    for case in 0..200 {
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
                if let (true, MatchError::WallsFold { join: Some(to), .. }) = (offers, &e) {
                    let ends: [(usize, &[usize]); 2] =
                        [(4, &[0, 1, 2, 3]), (4, &[*to, to + 1, to + 2, to + 3])];
                    let offered = sweep::test_support::vertex_struts(&[&ends]);
                    let out = loft_body::<f64>(&sections, &places, &offered, 1, tol);
                    if let Err(e) = out {
                        untrue += 1;
                        println!("[elbow] seed {seed} offered {to}: {e}");
                    }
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
    println!(
        "[elbow] ok {ok} (turned {turned}) folds {fold} BAD {bad}; {other:?}; {untrue} offers refused"
    );
    if offers {
        assert_eq!(untrue, 0, "a match that is offered builds");
    } else {
        assert_eq!(bad, 0, "the lines above say which");
    }
}

#[test]
fn an_elbows_rims_turn_where_its_chords_leave_the_caps() {
    elbows(false);
}

/// A match that is offered builds, where the wall folds through a cap too.
#[test]
fn the_match_an_elbow_is_offered_builds() {
    elbows(true);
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
fn a_fold_beside_a_walls_point_is_refused() {
    for by in [0.3, 1e-1, 1e-2, 2e-3, 9e-4, 5e-4] {
        let top = 1.0 / (1.0 + by);
        let s = step_slice(by, 0.5 * (top + 1.0));
        let (a, b) = (s[1], s[2]);
        let t = (s[0][0] - a[0]) / (b[0] - a[0]);
        let past = s[0][1] - (a[1] + t * (b[1] - a[1]));
        assert!(
            crosses(&s) && past > 1e-7,
            "{by:e}: the slice crosses itself by {past:e}"
        );
        let out = step_that_folds(by);
        assert!(
            out.is_err(),
            "{by:e}: a body whose walls pass {past:e} through each other is built; the census: {}",
            census(&out.unwrap())
        );
    }
}

fn arcs(rng: &mut Rng, n: u32, r: f64, start: f64, jag: f64, bulged: bool) -> ProfileLoop<f64> {
    let step = core::f64::consts::TAU / f64::from(n);
    profile::test_support::bulge_loop(
        (0..n)
            .map(|k| {
                let a = start + step * (f64::from(k) + rng.within(-0.2, 0.2) * jag);
                let r = r * (1.0 + rng.within(-0.4, 0.4) * jag);
                let b = if bulged && jag == 0.0 {
                    (step / 4.0).tan()
                } else if bulged {
                    rng.within(-0.1, 0.3)
                } else {
                    0.0
                };
                (Point2::new(r * a.cos(), r * a.sin()), b)
            })
            .collect(),
    )
}

/// A drawn stack that keeps a mixed edge.
#[test]
fn rb_stack_22() {
    let mut rng = Rng(900_022);
    let n = 3 + (rng.unit() * 4.0) as u32;
    let k = 2 + (rng.unit() * 2.0) as usize;
    let degree = if k == 3 {
        1 + (rng.unit() * 2.0) as usize
    } else {
        1
    };
    let hole = rng.unit() < 0.25;
    let twist = if rng.unit() < 0.5 { 0.2 } else { 1.2 };
    let sections: Vec<Vec<ProfileLoop<f64>>> = (0..k)
        .map(|_| {
            let (r, t) = (rng.within(0.6, 1.4), rng.within(-twist, twist));
            let jag = if rng.unit() < 0.5 { 1.0 } else { 0.0 };
            let bulged = rng.unit() < 0.5;
            println!("[s22] r {r} t {t} jag {jag} bulged {bulged}");
            let inner = arcs(&mut rng, n, r, t, jag, bulged);
            if hole {
                vec![arcs(&mut rng, 4, 5.0, 0.1, 0.0, true), inner]
            } else {
                vec![inner]
            }
        })
        .collect();
    println!("[s22] n {n} k {k} degree {degree} hole {hole}");
    let z: Vec<f64> = (0..k)
        .map(|i| 1.3 * i as f64 + if i == 2 { 0.4 } else { 0.0 })
        .collect();
    let tol = Tol::witness();
    match loft_body::<f64>(&sections, &stacked_at(&z), &LoftMatch::InOrder, degree, tol) {
        Ok(_) => println!("[s22] builds"),
        Err(e) => println!("[s22] {e} :: {e:?}"),
    }
    let whole =
        sweep::test_support::loft_body_unparted::<f64>(&sections, &stacked_at(&z), degree, tol)
            .unwrap();
    // The inner loop's walls about each strut: the sine and the cosine of
    // the turn, off the walls' own jets.
    println!("[s22] params {:?}", whole.section_params);
    let cut = sweep::test_support::loft_body_construction::<f64>(
        &sections,
        &stacked_at(&z),
        &LoftMatch::InOrder,
        degree,
        tol,
    )
    .unwrap();
    let mut findings = Vec::new();
    if let Err(e) = topo::validate_geometric(&cut.body, tol) {
        findings.push(short(&e));
    }
    println!("[s22] findings {findings:?}");
    for (l, struts) in cut.seam_edges.iter().enumerate() {
        for (j, slabs) in struts.iter().enumerate() {
            let run = slabs[0].as_ref().unwrap();
            for e in run.pieces() {
                let (a, b) = cut.body.edge_vertices(e).unwrap();
                let at = |v| cut.body.vertex_points().find(|p| p.0 == v).unwrap().1;
                println!(
                    "[s22] seam {l} {j}: {e:?} z {:.6} to {:.6}",
                    at(a).z,
                    at(b).z
                );
            }
        }
    }
    let band = geom_core::Band::linear(tol).unwrap();
    for (j, slabs) in cut.seam_edges[1].iter().enumerate() {
        let run = slabs[0].as_ref().unwrap();
        for e in run.pieces() {
            println!(
                "[t22] {j}: {e:?} {:?}",
                topo::edge_wedge(&cut.body, e, band)
            );
        }
        for t in run.turns() {
            println!(
                "[t22] {j}: turn {:?} at {:?}",
                t.to,
                cut.body.vertex_points().find(|p| p.0 == t.vertex)
            );
        }
        let m = whole.side_faces[1].len();
        let chart = |w: usize, last: bool| {
            let parts = &whole.side_faces[1][w];
            let f = if last { parts.last() } else { parts.first() }.unwrap()[0].unwrap();
            whole
                .body
                .get_surface(whole.body.get_face(f).unwrap().surface)
                .unwrap()
                .clone()
        };
        let (a, b) = (chart((j + m - 1) % m, true), chart(j, false));
        println!(
            "[t22] {j}: walls start {:?} {:?}",
            a.jet(1.0, 0.0).point,
            b.jet(0.0, 0.0).point
        );
        let mut row = String::new();
        for i in 0..=48 {
            let v = f64::from(i * i) / 48.0 / 48.0 * 0.06;
            let (p, q) = (a.jet(1.0, v).du, b.jet(0.0, v).du);
            let sine = (p.x * q.y - p.y * q.x) / (p.norm() * q.norm());
            row += &format!("{:.6}:{sine:.2e} ", 3.0 * v);
        }
        println!("[t22] {j}: by height {row}");
        let near = |w: usize, last: bool| {
            let parts = &cut.side_faces[1][w];
            let f = if last { parts.last() } else { parts.first() }.unwrap()[0].unwrap();
            cut.body
                .get_surface(cut.body.get_face(f).unwrap().surface)
                .unwrap()
                .clone()
        };
        for (name, w, last) in [("a", (j + m - 1) % m, true), ("b", j, false)] {
            if let geom::Surface::Nurbs(n) = near(w, last) {
                println!(
                    "[net] {j} {name} {} parts: {:?}",
                    cut.side_faces[1][w].len(),
                    n
                );
            }
        }
        for e in run.pieces() {
            let c = cut.body.edge(e).unwrap().certified().unwrap();
            println!("[car] {j} {e:?} {:?} {:?}", c.params(), c.carrier());
        }
        if let geom::Surface::Nurbs(n) = &a {
            println!(
                "[t22] {j}: a u {:?} v {:?}",
                n.knots_u_f64_interim(),
                n.knots_v_f64_interim()
            );
        }
    }
    for l in 0..2 {
        for j in 0..whole.side_faces[l].len() {
            let m = whole.side_faces[l].len();
            let chart = |w: usize, last: bool| {
                let parts = &whole.side_faces[l][w];
                let f = if last { parts.last() } else { parts.first() }.unwrap()[0].unwrap();
                let surface = whole
                    .body
                    .get_surface(whole.body.get_face(f).unwrap().surface)
                    .unwrap()
                    .clone();
                surface
            };
            let (a, b) = (chart((j + m - 1) % m, true), chart(j, false));
            let mut row = Vec::new();
            let mut last = 0.0;
            for i in 0..=4000 {
                let v = f64::from(i) / 4000.0;
                let (p, q) = (a.jet(1.0, v).du, b.jet(0.0, v).du);
                let sine = (p.x * q.y - p.y * q.x) / (p.norm() * q.norm());
                if i > 0 && (sine > 0.0) != (last > 0.0) || i % 500 == 0 {
                    row.push(format!(
                        "{v:.4}: {sine:.3e} cos {:.2}",
                        p.dot(q) / (p.norm() * q.norm())
                    ));
                }
                last = sine;
            }
            println!("[s22] loop {l} strut {j}: {row:?}");
        }
    }
    panic!("report");
}
