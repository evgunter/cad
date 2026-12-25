//! **A loft's turns against the blend of its sections' own sides.** At
//! v-degree 1, and at any degree through three sections, a wall leaves its
//! strut in the interpolation of the ways its rims run there, so where the
//! sine is zero, and whether the walls are flat or folded, is a polynomial
//! that needs nothing of the kernel. Random polygons, matched in order.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_brep::Convexity;
use geom_core::{Point2, Tol};
use profile::{ProfileLoop, RawLoop};
use sweep::test_support::stacked_at;
use sweep::{LoftError, LoftMatch, Lofted, MatchError, Section, SkinError, Strut, StrutEnd};
use sweep::{WallsMeet, loft_body};

type P = [f64; 2];

fn cross(a: P, b: P) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}
fn dot(a: P, b: P) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}
fn sub(a: P, b: P) -> P {
    [a[0] - b[0], a[1] - b[1]]
}

/// A star-shaped polygon of `n` corners round the origin, turned by `spin`.
fn star(rng: &mut test_utils::fuzz::Rng, n: usize, spin: f64, rough: f64) -> Vec<P> {
    let step = core::f64::consts::TAU / n as f64;
    (0..n)
        .map(|k| {
            let a = spin + step * (k as f64 + rng.range(-0.3, 0.3) * rough);
            let r = rng.range(1.0 - 0.7 * rough, 1.0);
            [r * a.cos(), r * a.sin()]
        })
        .collect()
}

/// The Lagrange weights at `v` of the stations `at`.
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

fn blend(sections: &[Vec<P>], at: &[f64], v: f64) -> Vec<P> {
    let w = weights(at, v);
    (0..sections[0].len())
        .map(|k| {
            [0, 1].map(|c| {
                sections
                    .iter()
                    .zip(&w)
                    .map(|(s, w)| w * s[k][c])
                    .sum::<f64>()
            })
        })
        .collect()
}

/// The two walls' ways at strut `k` of a section: arriving, leaving.
fn ways(section: &[P], k: usize) -> (P, P) {
    let n = section.len();
    (
        sub(section[k], section[(k + n - 1) % n]),
        sub(section[(k + 1) % n], section[k]),
    )
}

/// One change of a strut: where, how the ways stand (`dot` over lengths),
/// the shorter way's length, and whether it goes to convex.
#[derive(Debug, Clone, Copy)]
struct Turn {
    v: f64,
    cosine: f64,
    short: f64,
    convex: bool,
}

/// Every change of sign along strut `k`, and the least margin that the
/// sampled sine keeps from a touch, for a caller to leave near ties out.
fn turns(sections: &[Vec<P>], at: &[f64], k: usize) -> Vec<Turn> {
    let sine = |v: f64| {
        let (a, b) = ways(&blend(sections, at, v), k);
        cross(a, b)
    };
    let n = 4000;
    let mut out = Vec::new();
    for i in 0..n {
        let (mut lo, mut hi) = (f64::from(i) / f64::from(n), f64::from(i + 1) / f64::from(n));
        let (s_lo, s_hi) = (sine(lo), sine(hi));
        if (s_lo > 0.0) == (s_hi > 0.0) {
            continue;
        }
        for _ in 0..80 {
            let m = 0.5 * (lo + hi);
            if (sine(m) > 0.0) == (s_lo > 0.0) {
                lo = m;
            } else {
                hi = m;
            }
        }
        let (a, b) = ways(&blend(sections, at, hi), k);
        let (la, lb) = (dot(a, a).sqrt(), dot(b, b).sqrt());
        out.push(Turn {
            v: hi,
            cosine: dot(a, b) / (la * lb),
            short: la.min(lb),
            convex: s_hi > 0.0,
        });
    }
    out
}

fn area(p: &[P]) -> f64 {
    let n = p.len();
    (0..n).map(|k| cross(p[k], p[(k + 1) % n])).sum::<f64>() / 2.0
}

/// Whether two sides of `p` that share no corner cross.
fn crosses(p: &[P]) -> bool {
    let n = p.len();
    let side = |a: P, b: P, c: P| cross(sub(b, a), sub(c, a));
    (0..n).any(|i| {
        (i + 2..n).filter(|&j| (j + 1) % n != i).any(|j| {
            let (a, b, c, d) = (p[i], p[(i + 1) % n], p[j], p[(j + 1) % n]);
            side(a, b, c) * side(a, b, d) < 0.0 && side(c, d, a) * side(c, d, b) < 0.0
        })
    })
}

fn section(points: &[P]) -> Section {
    vec![ProfileLoop::polygon(
        points.iter().map(|&[x, y]| Point2::new(x, y)),
    )]
}

fn volume(built: &Lofted<f64>) -> (f64, f64) {
    let tol = Tol::witness();
    let r = topo::mass_properties(&built.body, tol, topo::test_support::pinned_resolution(tol))
        .expect("it is measured")
        .enclosure;
    (r.volume, r.volume_pad)
}

fn kind(e: &LoftError) -> String {
    let s = format!("{e:?}");
    s.chars().take(110).collect()
}

/// **Every turn is found, in order, where the closed form has it; no fold
/// is built; and the match that a fold's refusal offers does not fold.**
#[test]
fn a_random_lofts_turns_are_the_blends() {
    let mut rng = test_utils::fuzz::start("a_turns_oracle");
    let (mut built_n, mut turned, mut folds, mut other, mut crossed) = (0, 0, 0, 0, 0);
    let (mut offered, mut multi) = (0, 0);
    let mut bad: Vec<String> = Vec::new();
    let mut tail: std::collections::BTreeMap<String, usize> = Default::default();
    for case in 0..test_utils::fuzz::scaled(300) {
        let n = 3 + rng.below(4);
        let count = 2 + rng.below(2);
        let degree = if count == 3 && rng.unit() < 0.6 { 2 } else { 1 };
        let rough = rng.range(0.0, 1.0);
        let twist = rng.range(0.0, 2.6);
        let sections: Vec<Vec<P>> = (0..count)
            .map(|_| {
                let spin = rng.range(-twist, twist);
                star(&mut rng, n, spin, rough)
            })
            .collect();
        let zs: Vec<f64> = (0..count).map(|i| 1.3 * i as f64).collect();
        let profiles: Vec<Section> = sections.iter().map(|s| section(s)).collect();
        let places = stacked_at(&zs);
        let tol = Tol::witness();
        let loft = |m: &LoftMatch<f64>| loft_body::<f64>(&profiles, &places, m, degree, tol);
        let what = || format!("case {case} n {n} degree {degree} {sections:?}");
        let even: Vec<f64> = (0..count).map(|i| i as f64 / (count - 1) as f64).collect();
        // Each slab as its own pair at degree 1, the whole at 2.
        let spans = |at: &[f64]| -> Vec<(Vec<Vec<P>>, Vec<f64>)> {
            if degree == 1 {
                (0..count - 1)
                    .map(|s| (sections[s..s + 2].to_vec(), vec![0.0, 1.0]))
                    .collect()
            } else {
                vec![(sections.clone(), at.to_vec())]
            }
        };
        match loft(&LoftMatch::InOrder) {
            Ok(built) => {
                built_n += 1;
                let at = if degree == 2 {
                    built.section_params.clone()
                } else {
                    even
                };
                let slabs = spans(&at);
                let mut want_volume = 0.0;
                for (s, (sec, at)) in slabs.iter().enumerate() {
                    for k in 0..n {
                        let want = turns(sec, at, k);
                        let run = built.seam_edges[0][k][s].as_ref().unwrap();
                        let got: Vec<_> = run.turns().collect();
                        multi += usize::from(got.len() > 1);
                        turned += got.len();
                        // A turn in an edge's last 1/1024 is left uncut
                        // (`work/loftmatch/only-a-lofts-edges-end-where-their-faces-turn.md`).
                        let near_end = |t: &Turn| t.v < 2e-3 || t.v > 1.0 - 2e-3;
                        if got.len() != want.len() && !want.iter().any(near_end) {
                            bad.push(format!(
                                "COUNT strut {k} slab {s}: {got:?} against {want:?} {}",
                                what()
                            ));
                            continue;
                        }
                        for (g, w) in got.iter().zip(&want) {
                            let vertex = built.body.get_vertex(g.vertex).unwrap();
                            let p = built.body.get_point(vertex.point).unwrap();
                            let b = blend(sec, at, w.v)[k];
                            let off = (p.x - b[0]).hypot(p.y - b[1]);
                            if off > 1e-9 {
                                bad.push(format!("PLACE {off:e} {}", what()));
                            }
                            if w.cosine < 0.0 {
                                bad.push(format!("FOLD BUILT {w:?} {}", what()));
                            }
                            if (g.to == Convexity::Convex) != w.convex {
                                bad.push(format!("WAY {}", what()));
                            }
                        }
                    }
                    // The area is a polynomial of degree at most four in the
                    // height's parameter, and the height is linear in it only
                    // at degree 1.
                    if degree == 1 {
                        let a = |v: f64| area(&blend(sec, at, v));
                        want_volume += 1.3 * (a(0.0) + 4.0 * a(0.5) + a(1.0)) / 6.0;
                    }
                    let m = 400;
                    crossed += usize::from(
                        (0..=m).any(|i| crosses(&blend(sec, at, f64::from(i) / f64::from(m)))),
                    );
                }
                if degree == 1 {
                    let (v, pad) = volume(&built);
                    if (v - want_volume).abs() > pad + 1e-9 {
                        bad.push(format!(
                            "VOLUME {v} ± {pad} against {want_volume} {}",
                            what()
                        ));
                    }
                }
            }
            Err(LoftError::Skin(SkinError::Match(MatchError::WallsFold {
                sections: [near, far],
                at: WallsMeet::Strut { strut },
                pinched,
                opposed,
                join,
                ..
            }))) => {
                folds += 1;
                // Where the loft puts its stations, as it spells them.
                let stations =
                    sweep::test_support::loft_body_unparted::<f64>(&profiles, &places, degree, tol)
                        .map_or(even, |whole| whole.section_params);
                let slabs = spans(&stations);
                let any = slabs.iter().any(|(sec, at)| {
                    (0..n).any(|k| {
                        turns(sec, at, k)
                            .iter()
                            .any(|t| t.cosine < 0.0 || t.short < 1e-6)
                    })
                });
                if !any {
                    bad.push(format!(
                        "NO FOLD THERE {near} {far} {strut} {pinched} {}",
                        what()
                    ));
                }
                if let Some([a, b]) = opposed {
                    let way = |i: usize, side: usize| ways(&sections[i], side).1;
                    if dot(way(near, a), way(far, b)) >= 0.0 {
                        bad.push(format!("OPPOSED {a} {b} {}", what()));
                    }
                } else {
                    *tail.entry("fold, no opposed".into()).or_default() += 1;
                }
                if let Some(to) = join {
                    offered += 1;
                    // The two readings of "the others in order round from
                    // there" for a third section: left as it was joined to
                    // the first, or to the second.
                    let struts = |carry: bool| -> LoftMatch<f64> {
                        LoftMatch::Struts(
                            (0..n)
                                .map(|k| Strut {
                                    loop_index: 0,
                                    ends: (0..count)
                                        .map(|i| {
                                            let shift = if i == far || (carry && i > far) {
                                                to
                                            } else {
                                                0
                                            };
                                            StrutEnd::Vertex((k + shift) % n)
                                        })
                                        .collect(),
                                })
                                .collect(),
                        )
                    };
                    let read =
                        [false, true].map(|c| loft(&struts(c)).map(|_| ()).map_err(|e| kind(&e)));
                    let worked = read.iter().filter(|r| r.is_ok()).count();
                    let key =
                        format!("offered, {count} sections degree {degree}: {worked} of 2 build");
                    *tail.entry(key).or_default() += 1;
                    if count == 2 && read[0].is_err() {
                        bad.push(format!("OFFER of {to} REFUSED {:?} {}", read[0], what()));
                    }
                }
            }
            Err(e) => {
                other += 1;
                println!("OTHER {} {}", kind(&e), what());
                let name: String = kind(&e).chars().take(60).collect();
                *tail.entry(name).or_default() += 1;
            }
        }
    }
    println!(
        "built {built_n}, turns {turned} ({multi} runs of several), folds {folds} ({offered} offered), other {other}, crossed far off {crossed}"
    );
    for (k, n) in &tail {
        println!("  {n:5} {k}");
    }
    for b in bad.iter().take(15) {
        println!("BAD {b}");
    }
    assert!(
        bad.is_empty(),
        "{} against: {}",
        bad.len(),
        test_utils::fuzz::replay()
    );
}

/// Two sections whose first corner stands at the origin, 1 apart by `z`.
fn pair(near: &[P], far: &[P], z: f64) -> Result<Lofted<f64>, LoftError> {
    loft_body::<f64>(
        &[section(near), section(far)],
        &stacked_at(&[0.0, z]),
        &LoftMatch::InOrder,
        1,
        Tol::witness(),
    )
}

/// **A flat turn and a fold beside a pinch are told apart, or left
/// undecided, however large the loft.** The side that arrives at the first
/// corner, the origin, stands `size` off it across the leaving side's way,
/// and passes it: so it is level there at `level` to one side, exactly, and
/// by the sign of that it is flat (behind the corner) or a fold (over the
/// leaving side). It passes leftward or rightward. Red if the way is read
/// where the halved bracket ends and not where the sine is zero.
#[test]
fn a_fold_beside_a_pinch_is_not_read_flat() {
    let zero = geom_core::Band::linear(Tol::witness()).unwrap().zero();
    let mut wrong = std::collections::BTreeMap::<String, usize>::new();
    let mut right = 0;
    for size in [1.0, 30.0, 300.0, 1e4] {
        for step in 0..12 {
            for (widths, way) in [3.0, 30.0, 100.0, 300.0]
                .map(|w| [(w, 1.0), (w, -1.0)])
                .concat()
            {
                for fold in [true, false] {
                    let side = if fold { 1.0 } else { -1.0 };
                    let k = 1.1 + 0.0274 * f64::from(step);
                    let drop = k * size;
                    let level = side * widths * zero;
                    let at = |p: &[P]| -> Vec<P> {
                        p.iter().map(|q| [q[0] * size, q[1] * size]).collect()
                    };
                    let mut near =
                        at(&[[0.0, 0.0], [2.0, 0.0], [3.0, 2.0], [1.0, 3.0], [-0.5, 2.5]]);
                    let mut far = at(&[
                        [0.0, 0.0],
                        [2.0, 0.0],
                        [3.0, 2.0],
                        [-3.0, 3.0],
                        [-3.0, -4.0],
                    ]);
                    near.push([-way * size, size]);
                    far.push([way * drop + level * (1.0 + k), -drop]);
                    let out = pair(&near, &far, size);
                    let read = match &out {
                        Ok(_) => "flat",
                        Err(LoftError::Skin(SkinError::Match(MatchError::WallsFold {
                            pinched: false,
                            ..
                        }))) => "a fold",
                        _ => "undecided",
                    };
                    if (fold && read == "flat") || (!fold && read == "a fold") {
                        let is = if fold { "a fold" } else { "flat" };
                        let key = format!("size {size:e}, {is} by {widths} bands, read {read}");
                        *wrong.entry(key).or_default() += 1;
                    } else if read != "undecided" {
                        right += 1;
                    }
                }
            }
        }
    }
    assert!(right > 0, "some are decided");
    assert!(
        wrong.is_empty(),
        "{right} right, of twelve each: {wrong:#?}"
    );
}

/// **A fold close to a strut's end is refused.** The first corner is a
/// needle `angle` wide whose sides pass each other just above it.
#[test]
fn a_fold_close_to_a_struts_end_is_refused() {
    let mut built = Vec::new();
    for angle in [1e-1, 1e-2, 3e-3, 1e-3, 3e-4, 1e-4, 1e-5] {
        let near = [
            [0.0, 0.0],
            [1.0, 0.0],
            [2.0, 1.0],
            [1.8, 2.0],
            [1.5, 2.0],
            [0.9, 0.9 * angle],
        ];
        let far = [
            [0.0, 0.0],
            [1.0, 0.0],
            [2.0, 1.0],
            [-2.0, 2.0],
            [-2.0, -2.0],
            [0.9, -1.0],
        ];
        let out = pair(&near, &far, 1.0);
        println!(
            "{angle:e}: {:?}",
            out.as_ref().map(|_| "BUILT").map_err(kind)
        );
        if let Ok(b) = &out {
            let census = topo::validate_pseudomanifold(
                &b.body,
                &topo::ContactRecords::default(),
                Tol::witness(),
            );
            println!(
                "   census {:?}",
                census.map_err(|e| format!("{e:?}").chars().take(120).collect::<String>())
            );
            built.push(angle);
        }
    }
    assert!(built.is_empty(), "built with a fold: {built:?}");
}

/// **The match that a refusal offers builds, through three sections too.**
/// Both pairs of these fold as drawn. The refusal names one pair, and
/// offers a vertex of its second section for vertex 0 of its first, "and
/// the others in order round from there", as if the third were not there:
/// whether a section past the pair is carried round with it or left as it
/// was, a pair still folds. Some match builds.
#[test]
fn a_match_offered_between_two_of_three_sections_builds() {
    let of = [
        [[1.0, 3.0], [-1.0, -2.0], [3.0, 3.0]],
        [[2.0, -3.0], [4.0, -2.0], [-4.0, 3.0]],
        [[4.0, 1.0], [-2.0, 0.0], [-4.0, -3.0]],
    ];
    let sections = of.map(|p| section(&p));
    let places = stacked_at(&[0.0, 5.0, 10.0]);
    let loft = |m: &LoftMatch<f64>| loft_body::<f64>(&sections, &places, m, 1, Tol::witness());
    let refusal = loft(&LoftMatch::InOrder)
        .map(|_| ())
        .expect_err("they fold");
    let LoftError::Skin(SkinError::Match(MatchError::WallsFold {
        sections: [_, far],
        join: Some(to),
        ..
    })) = refusal
    else {
        panic!("{refusal:?}")
    };
    let with = |shifts: [usize; 3]| {
        let strut = |k: usize| Strut {
            loop_index: 0,
            ends: shifts.map(|s| StrutEnd::Vertex((k + s) % 3)).to_vec(),
        };
        loft(&LoftMatch::Struts((0..3).map(strut).collect()))
            .map(|_| ())
            .map_err(|e| e.to_string())
    };
    let builds = (0..9).filter(|k| with([0, k / 3, k % 3]).is_ok()).count();
    assert!(builds > 0, "some match builds");
    let left = with([0, 1, 2].map(|i| if i == far { to } else { 0 }));
    let carried = with([0, 1, 2].map(|i| if i >= far { to } else { 0 }));
    assert!(
        left.is_ok() || carried.is_ok(),
        "{refusal}\nleft as it was: {left:?}\ncarried: {carried:?}\n{builds} matches build"
    );
}

/// **A loft at a dual or an interval has its value's edges, and the vertex where a seam
/// turns moves as the closed form says.** The square's corner at (2, 2)
/// goes in to `(c, c)` a unit up, and its strut turns at the height
/// `1/(2 − c)`: so by `1/(2 − c)²` to a unit of `c`, where it stands at
/// (1, 1) whatever `c` is. Red if the dual's strut stays whole, or a place
/// has its value's own bracket and no derivative.
#[test]
fn a_turns_vertex_moves_with_the_corner_it_comes_from() {
    use geom_core::{Decide, Dual64, Interval, Real};
    let c = 0.83;
    let h = 1.0 / (2.0 - c);
    fn case<T: topo::AtRestPolicy + Decide>(c: T, what: &str) -> Vec<Vec<geom_core::Point3<T>>> {
        let n = T::from_f64;
        let ring = |c: T| {
            let at = |x: T, y: T| Point2::new(x, y);
            vec![ProfileLoop::polygon([
                at(n(0.0), n(0.0)),
                at(n(2.0), n(0.0)),
                at(c, c),
                at(n(0.0), n(2.0)),
            ])]
        };
        let place =
            |z: f64| profile::SketchPlane::xy_at(geom_core::Point3::new(n(0.0), n(0.0), n(z)));
        let built = sweep::test_support::loft_body_construction::<T>(
            &[ring(n(2.0)), ring(c)],
            &[place(0.0), place(1.0)],
            &LoftMatch::InOrder,
            1,
            Tol::witness(),
        )
        .expect("it builds");
        println!("{what}: on one wall {:?}", built.one_wall_junctions);
        let at = |v| {
            *built
                .body
                .get_point(built.body.get_vertex(v).unwrap().point)
                .unwrap()
        };
        built.seam_edges[0]
            .iter()
            .map(|slabs| {
                slabs[0]
                    .as_ref()
                    .unwrap()
                    .turns()
                    .map(|t| at(t.vertex))
                    .collect()
            })
            .collect()
    }
    let plain = case::<f64>(c, "f64");
    let dual = case::<Dual64>(Dual64::variable(c), "dual");
    let interval = case::<Interval>(Interval::from_f64(c), "interval");
    assert_eq!(plain.iter().map(Vec::len).collect::<Vec<_>>(), [0, 0, 1, 0]);
    assert_eq!(
        interval.iter().map(Vec::len).collect::<Vec<_>>(),
        [0, 0, 1, 0],
        "the interval's edges are its value's"
    );
    assert_eq!(
        dual.iter().map(Vec::len).collect::<Vec<_>>(),
        [0, 0, 1, 0],
        "the dual's edges are its value's"
    );
    let p = dual[2][0];
    for (what, got, value, slope) in [
        ("x", p.x, 1.0, 0.0),
        ("y", p.y, 1.0, 0.0),
        ("z", p.z, h, h * h),
    ] {
        assert!((got.value - value).abs() < 1e-12, "{what}: {got:?}");
        assert!(
            (got.deriv - slope).abs() < 1e-9,
            "{what}: {got:?}, for a slope of {slope}"
        );
    }
}
