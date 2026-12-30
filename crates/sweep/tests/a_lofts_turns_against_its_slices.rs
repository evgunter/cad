//! **A loft's turns against the blend of its sections' own sides**, an
//! oracle that needs nothing of the reader. At
//! v-degree 1, and at any degree through three sections, a wall leaves its
//! strut in the interpolation of the ways its rims run there, so where the
//! sine is zero, and whether the walls are flat or folded, is a polynomial
//! in the height.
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

/// How many turns strut `k` of slab `s` has, and what in them is not as the
/// blend of `sections`, which stand at `at` along the slab, has it.
fn strut_against(
    built: &Lofted<f64>,
    (k, s): (usize, usize),
    sections: &[Vec<P>],
    at: &[f64],
) -> (usize, Vec<String>) {
    let want = turns(sections, at, k);
    let got: Vec<_> = built.seam_edges[0][k][s].own().unwrap().turns().collect();
    // A turn that close to a vertex may be within the band of it.
    let near_end = |t: &Turn| t.v < 1e-5 || t.v > 1.0 - 1e-5;
    if got.len() != want.len() && !want.iter().any(near_end) {
        let wrong = format!("COUNT strut {k} slab {s}: {got:?} against {want:?}");
        return (got.len(), vec![wrong]);
    }
    let mut wrong = Vec::new();
    for (g, w) in got.iter().zip(&want) {
        let vertex = built.body.get_vertex(g.vertex).unwrap();
        let p = built.body.get_point(vertex.point).unwrap();
        let b = blend(sections, at, w.v)[k];
        let off = (p.x - b[0]).hypot(p.y - b[1]);
        if off > 1e-9 {
            wrong.push(format!("PLACE {off:e}"));
        }
        if w.cosine < 0.0 {
            wrong.push(format!("FOLD BUILT {w:?}"));
        }
        if (g.to == Convexity::Convex) != w.convex {
            wrong.push("WAY".to_owned());
        }
    }
    (got.len(), wrong)
}

/// **A strut that turns and turns back within a thousandth of its length is
/// parted at both.** The third section stands almost half a turn round from
/// the first two, so the loft narrows to a few thousandths of its width near
/// 0.773 of the way up, and there two of its corners are turned right round:
/// by 90 degrees over 6 mm, and by 44 over 4 mm. Red if the reader passes
/// over a pair of turns that its cover's shortest pieces do not part.
#[test]
fn a_strut_that_turns_and_turns_back_in_a_thousandth_is_parted_at_both() {
    let sections: [Vec<P>; 3] = [
        [
            [0.017718791275504495, 0.9940432575952283],
            [-0.9909318922894742, 0.016048561447130127],
            [-0.02928171890799679, -0.9960268161393088],
            [0.989022507129038, -0.02193862170513511],
        ],
        [
            [0.11019152103737453, 0.9910721341881026],
            [-0.9828122557397502, 0.1181348528205804],
            [-0.11081029088278561, -0.9832186037383872],
            [0.9916386008964898, -0.10524482115735703],
        ],
        [
            [-0.1662630104654451, -0.9787803265489932],
            [0.9826248398519005, -0.1629077257741897],
            [0.1633741700533414, 0.9804315045649192],
            [-0.9766226578377474, 0.1764454078060639],
        ],
    ]
    .map(|p| p.to_vec());
    let built = loft_body::<f64>(
        &sections.each_ref().map(|s| section(s)),
        &stacked_at(&[0.0, 1.3, 2.6]),
        &LoftMatch::InOrder,
        2,
        Tol::witness(),
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let turned =
        [0, 1, 2, 3].map(|k| strut_against(&built, (k, 0), &sections, &built.section_params));
    assert_eq!(turned, [0, 2, 2, 0].map(|turns| (turns, Vec::new())));
}

/// **So it is however close together the two turns are.** Of three sections a
/// corner stands still, and with `t` from -1/2 to 1/2 up the loft the ways
/// its two sides leave it are `(x, t)` less and more `(0, e)`, where
/// `x = apart + 4t²` and `e = 250(t² - apart²/4)`. So the corner's sine has
/// the sign of `x·e`, and turns `apart` of the strut's length apart about its
/// middle, where each side is `apart` long.
#[test]
fn two_turns_at_any_spacing_part_a_strut_at_both() {
    let band = geom_core::Band::linear(Tol::witness()).unwrap();
    for apart in [1.0 / 300.0, 1.0 / 2000.0, 1.0 / 20_000.0] {
        // How far the corner of the middle section is off straight, which its
        // profile has to tell.
        if 62.5 * apart * apart < 2.0 * band.escalate() {
            test_utils::vacuity::stood_down(
                "two_turns_at_any_spacing_part_a_strut_at_both",
                "the middle section's corner is within the band of straight",
            );
            continue;
        }
        let sections = [-0.5, 0.0, 0.5].map(|t: f64| -> Vec<P> {
            let x = apart + 4.0 * t * t;
            let e = 250.0 * (t * t - 0.25 * apart * apart);
            vec![
                [0.0, 0.0],
                [x, e + t],
                [3.0, 100.0],
                [-3.0, 100.0],
                [-x, e - t],
            ]
        });
        let built = loft_body::<f64>(
            &sections.each_ref().map(|s| section(s)),
            &stacked_at(&[0.0, 100.0, 200.0]),
            &LoftMatch::InOrder,
            2,
            Tol::witness(),
        )
        .unwrap_or_else(|e| panic!("{apart}: {e}"));
        assert!(
            (built.section_params[1] - 0.5).abs() < 1e-14,
            "the middle section is halfway: {:?}",
            built.section_params
        );
        let run = built.seam_edges[0][0][0].own().unwrap();
        let turns: Vec<_> = run
            .turns()
            .map(|t| {
                let vertex = built.body.get_vertex(t.vertex).unwrap();
                (built.body.get_point(vertex.point).unwrap().z, t.to)
            })
            .collect();
        let want = [
            (100.0 * (1.0 - apart), Convexity::Concave),
            (100.0 * (1.0 + apart), Convexity::Convex),
        ];
        assert_eq!(turns.len(), 2, "{apart}: {turns:?}");
        for ((z, to), (at, way)) in turns.into_iter().zip(want) {
            assert_eq!(to, way, "{apart}");
            assert!((z - at).abs() < apart, "{apart}: {z} for {at}");
        }
    }
}

/// **A wall that comes to a point hides no turn there**: beside the point
/// it is a rounding wide, and leans any way. A square wrapped to a circle has
/// eight such walls and no turn. Red if a lean is asked only as the touch
/// levers it, and not for how far it parts the walls.
#[test]
fn a_square_wrapped_to_a_circle_has_no_turn() {
    let quarter = core::f64::consts::FRAC_PI_2;
    for size in [1.0, 10.0] {
        let side = 0.2 * size;
        let square = section(&[[-side, -side], [side, -side], [side, side], [-side, side]]);
        let circle = (0..4).map(|k| {
            let at = quarter * f64::from(k);
            let on = Point2::new(0.15 * size * at.cos(), 0.15 * size * at.sin());
            (on, (quarter / 4.0).tan())
        });
        let circle = vec![profile::test_support::bulge_loop(circle.collect())];
        let built = loft_body::<f64>(
            &[square, circle],
            &stacked_at(&[0.0, 0.3 * size]),
            &LoftMatch::Wrap,
            1,
            Tol::witness(),
        )
        .unwrap();
        let seams = built.seam_edges.iter().flatten().flatten();
        let turns = seams
            .filter_map(sweep::Seam::own)
            .map(|s| s.turns().count());
        assert_eq!(turns.sum::<usize>(), 0, "{size}");
    }
}

/// **Nor does one whose end rounding turns over.** This pentagon
/// wrapped to a square has a strut whose sine keeps its sign down to the
/// wall's point, and rounds to the other within `2^-51` of it. Red if a piece
/// there is a crossing by its lean alone.
#[test]
fn a_pentagon_wrapped_to_a_square_has_no_turn() {
    let pentagon = [
        [0.03625525051005596, 0.022840539165850774],
        [-0.01051915506644878, 0.04153890701043639],
        [-0.04275644587405196, 0.002831917222120206],
        [-0.01590578172186055, -0.03978868591383991],
        [0.03292613215230531, -0.027422677484567445],
    ];
    let r = 0.08043605318155711;
    let square = [
        [r, 0.0],
        [4.925287753242009e-18, r],
        [-r, 9.850575506484019e-18],
        [-1.4775863259726028e-17, -r],
    ];
    let built = loft_body::<f64>(
        &[section(&pentagon), section(&square)],
        &stacked_at(&[0.0, 0.06481936676316893]),
        &LoftMatch::Wrap,
        1,
        Tol::witness(),
    )
    .unwrap();
    let seams = built.seam_edges.iter().flatten().flatten();
    let turns = seams
        .filter_map(sweep::Seam::own)
        .map(|s| s.turns().count());
    assert_eq!(turns.sum::<usize>(), 0);
}

/// **Every turn is found, in order, where the closed form has it; no fold
/// is built; and the match that a fold's refusal offers does not fold.**
#[test]
fn a_random_lofts_turns_are_the_blends() {
    let mut rng = test_utils::fuzz::start("a_turns_oracle");
    let (mut built_n, mut turned, mut folds) = (0, 0, 0);
    let (mut offered, mut multi) = (0, 0);
    let mut bad: Vec<String> = Vec::new();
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
                        let (got, wrong) = strut_against(&built, (k, s), sec, at);
                        multi += usize::from(got > 1);
                        turned += got;
                        bad.extend(wrong.into_iter().map(|w| format!("{w} {}", what())));
                    }
                    // The area is a polynomial of degree at most four in the
                    // height's parameter, and the height is linear in it only
                    // at degree 1.
                    if degree == 1 {
                        let a = |v: f64| area(&blend(sec, at, v));
                        want_volume += 1.3 * (a(0.0) + 4.0 * a(0.5) + a(1.0)) / 6.0;
                    }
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
                // The refusal names the two sides that run most nearly
                // opposite ways, of those that a wall beside the strut
                // joins in the slabs its walls run through.
                let pairs = if degree == 1 { near..far } else { 0..count - 1 };
                let cosine = |pair: usize, side: usize| {
                    let [a, b] = [pair, pair + 1].map(|i| ways(&sections[i], side).1);
                    dot(a, b) / (dot(a, a) * dot(b, b)).sqrt()
                };
                let beside = pairs.flat_map(|pair| [(pair, (strut + n - 1) % n), (pair, strut)]);
                let most = beside
                    .map(|(pair, side)| (pair, side, cosine(pair, side)))
                    .min_by(|a, b| a.2.total_cmp(&b.2))
                    .unwrap();
                let want = (most.2 < 0.0).then_some(([most.0, most.0 + 1], [most.1; 2]));
                if opposed.map(|sides| ([near, far], sides)) != want {
                    bad.push(format!("OPPOSED {opposed:?} for {want:?} {}", what()));
                }
                if let Some(to) = join {
                    offered += 1;
                    // The later sections go round with the second.
                    let strut = |k: usize| Strut {
                        loop_index: 0,
                        ends: (0..count)
                            .map(|i| StrutEnd::Vertex((k + if i >= far { to } else { 0 }) % n))
                            .collect(),
                    };
                    if let Err(e) = loft(&LoftMatch::Struts((0..n).map(strut).collect())) {
                        bad.push(format!("OFFER of {to} REFUSED {} {}", kind(&e), what()));
                    }
                }
            }
            Err(e) => {
                bad.push(format!("OTHER {} {}", kind(&e), what()));
            }
        }
    }
    assert!(
        built_n > 0 && turned > 0 && multi > 0 && folds > 0 && offered > 0,
        "{built_n} built, {turned} turns, {multi} runs of several, {folds} folds, {offered} offers"
    );
    assert!(
        bad.is_empty(),
        "{} against: {:#?} {}",
        bad.len(),
        &bad[..bad.len().min(9)],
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
    for size in [1.0, 100.0] {
        for step in 0..3 {
            for (widths, way) in [3.0, 30.0, 300.0].map(|w| [(w, 1.0), (w, -1.0)]).concat() {
                for fold in [true, false] {
                    let side = if fold { 1.0 } else { -1.0 };
                    let k = 1.1 + 0.11 * f64::from(step);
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
                        Err(LoftError::TurnUndecided { .. } | LoftError::NotFinished { .. }) => {
                            "undecided"
                        }
                        Err(e) => panic!("size {size:e}, {widths} bands: {e}"),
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
    assert!(wrong.is_empty(), "{right} right, of three each: {wrong:#?}");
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
        if out.is_ok() {
            built.push(angle);
        }
    }
    assert!(built.is_empty(), "built with a fold: {built:?}");
}

/// **The match that a refusal offers builds, through three sections too.**
/// Both pairs of these fold as drawn, and some match builds. The refusal
/// names one pair, and offers a vertex of its second section for vertex 0
/// of its first, the section past them going round with the second: or it
/// offers none, where no such match builds.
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
        join,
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
    if let Some(to) = join {
        let carried = with([0, 1, 2].map(|i| if i >= far { to } else { 0 }));
        assert_eq!(carried, Ok(()), "{refusal}");
    }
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
    fn case<T: topo::AtRestPolicy + Decide>(c: T) -> Vec<Vec<geom_core::Point3<T>>> {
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
        // On nets, so that no merge reads the turn's vertex: at the least ε
        // an enclosure there is wider than ε.
        let built = sweep::test_support::loft_body_on_nets_construction::<T>(
            &[ring(n(2.0)), ring(c)],
            &[place(0.0), place(1.0)],
            &LoftMatch::InOrder,
            1,
            Tol::witness(),
        )
        .expect("it builds");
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
                    .own()
                    .unwrap()
                    .turns()
                    .map(|t| at(t.vertex))
                    .collect()
            })
            .collect()
    }
    let plain = case::<f64>(c);
    let dual = case::<Dual64>(Dual64::variable(c));
    let interval = case::<Interval>(Interval::from_f64(c));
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
        &[section(&foot), section(&head)],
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
    blend(&[foot, head], &[0.0, 1.0], h)
}

/// **A fold beside a wall's point is refused, however close to it**, down
/// to a lean between the walls of some ten bands: the walls pass each other
/// by half the lean squared, so what is left builds with them far closer
/// than a band.
#[test]
fn a_fold_beside_a_walls_point_is_refused() {
    let zero = geom_core::Band::linear(Tol::witness()).unwrap().zero();
    for by in [0.3, 1e-1, 1e-2, 2e-3, 9e-4, 5e-4, 1e-4, 30.0 * zero] {
        // Halfway from the fold to the point the slice crosses itself.
        let top = 1.0 / (1.0 + by);
        let s = step_slice(by, 0.5 * (top + 1.0));
        let (a, b) = (s[1], s[2]);
        let t = (s[0][0] - a[0]) / (b[0] - a[0]);
        let past = s[0][1] - (a[1] + t * (b[1] - a[1]));
        if by > 1e-4 {
            assert!(crosses(&s) && past > 1e-7, "{by:e}: by {past:e}");
        }
        let out = step_that_folds(by).map(|_| ());
        assert!(
            matches!(
                out,
                Err(LoftError::Skin(SkinError::Match(
                    MatchError::WallsFold { .. }
                )))
            ),
            "{by:e}, whose walls pass {past:e} through each other: {out:?}"
        );
    }
    for bands in [1.0, 0.1] {
        let built = step_that_folds(bands * zero).map(|_| ());
        assert!(built.is_ok(), "{bands} bands: {built:?}");
    }
}

/// **A strut that turns twice, once 1.3/1024 along it, is in three
/// pieces.** Read over the whole strut that turn is close to its end, and
/// read over the piece that the second turn's cut leaves it is less so.
#[test]
fn a_piece_that_a_cut_leaves_does_not_turn() {
    // Each hole's vertices, with the bulge of the side that leaves each.
    let holes = [
        [
            (0.602012427413155, -0.36970762232858545, 0.5773502691896257),
            (0.019169979202720594, 0.7062118666980203, 0.5773502691896257),
            (-0.6211824066158755, -0.3365042443694346, 0.5773502691896257),
        ],
        [
            (0.7842813576007064, 0.6707703141109322, 0.5773502691896257),
            (-0.973044810924888, 0.34382242234129357, 0.5773502691896257),
            (0.18876345332418124, -1.0145927364522258, 0.5773502691896257),
        ],
        [
            (0.9103433661663223, 0.3758235681465622, 0.1910807906275865),
            (
                -0.7504445366935409,
                0.0030456045239307694,
                0.047809381742887874,
            ),
            (
                0.22283628094853372,
                -0.7635735226890626,
                0.23813245662955992,
            ),
        ],
    ];
    let ring = |points: Vec<(f64, f64, f64)>| {
        let points = points.into_iter();
        profile::test_support::bulge_loop(points.map(|(x, y, b)| (Point2::new(x, y), b)).collect())
    };
    let quarter = core::f64::consts::FRAC_PI_2;
    let outer = || {
        let at = |k: u32| 0.1 + quarter * f64::from(k);
        let bulge = (quarter / 4.0).tan();
        ring(
            (0..4)
                .map(|k| (5.0 * at(k).cos(), 5.0 * at(k).sin(), bulge))
                .collect(),
        )
    };
    let sections = holes.map(|hole| vec![outer(), ring(hole.to_vec())]);
    let places = stacked_at(&[0.0, 1.3, 3.0]);
    let built = loft_body::<f64>(&sections, &places, &LoftMatch::InOrder, 2, Tol::witness())
        .unwrap_or_else(|e| panic!("{e}"));
    let seams = built.seam_edges.iter().flatten().flatten();
    let most = seams
        .filter_map(sweep::Seam::own)
        .map(|run| run.turns().count())
        .max();
    assert!(most >= Some(2), "{most:?}");
}

/// **A smooth seam turns at no size**, where rounding could read as a
/// turn: circles of any size, matched as they lie or turned.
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
                let places = stacked_at(&[0.0, r]);
                let built = loft_body::<f64>(&s, &places, &LoftMatch::InOrder, 1, Tol::witness())
                    .unwrap_or_else(|e| panic!("r {r} x{ratio} turned {turned}: {e}"));
                let seams = built.seam_edges[0].iter().flatten();
                let rims = built.rim_edges[0].iter().flatten().flatten().flatten();
                let mut runs = seams.filter_map(sweep::Seam::own).chain(rims);
                assert!(
                    runs.all(|run| !run.is_parted()),
                    "r {r} x{ratio} turned {turned}"
                );
            }
        }
    }
}

/// A circle's elbow: a unit circle of four arcs lofted to one of radius
/// `far`, both started at `start`, whose plane is turned by `tilt` about a
/// line `d` off the axis on the side `way`.
#[derive(Clone, Copy, Debug)]
struct Elbow {
    start: f64,
    far: f64,
    way: f64,
    d: f64,
    tilt: f64,
}

/// What an elbow is.
#[derive(Debug, PartialEq, Eq)]
enum ElbowIs {
    /// Built, its two cap rims with so many turns each.
    Built([usize; 2]),
    /// Refused, for a wall that folds through a cap.
    Folds,
    /// Refused by the stacking door, which reads the sections before the
    /// walls.
    NotStacked,
}

/// **`elbow`, held to where its chords leave the caps.** Its wall leaves a
/// rim point along the chord to the other circle's point at one parameter.
/// Where that chord goes through the cap's plane the rim turns: flat where
/// it runs out of the disc, a fold where it runs in over it.
fn elbow_against_its_chords(elbow: Elbow) -> ElbowIs {
    use geom_core::{Affine3, Point3, Vec3};
    let Elbow {
        start,
        far,
        way,
        d,
        tilt,
    } = elbow;
    let tol = Tol::witness();
    let quarter = core::f64::consts::FRAC_PI_2;
    let circle = |r: f64| {
        let at = |k: u32| start + quarter * f64::from(k);
        let point = |k| Point2::new(r * at(k).cos(), r * at(k).sin());
        let bulge = (quarter / 4.0).tan();
        profile::test_support::bulge_loop((0..4).map(|k| (point(k), bulge)).collect())
    };
    let moved = Affine3::rotation_about_axis(
        Point3::new(d * way.cos(), d * way.sin(), 0.0),
        Vec3::new(-way.sin(), way.cos(), 0.0),
        tilt,
    );
    // At `angle` of each rim, how far the chord rises out of the cap, and how
    // far it runs outward.
    let up = moved.transform_vec(Vec3::new(0.0, 0.0, 1.0));
    let read = |end: usize, angle: f64| {
        let out = Vec3::new(angle.cos(), angle.sin(), 0.0);
        let near = Point3::new(out.x, out.y, 0.0);
        let there = Point3::new(far * out.x, far * out.y, 0.0);
        let chord = moved.transform_point(there) - near;
        if end == 0 {
            (chord.z, chord.dot(out))
        } else {
            (chord.dot(up), -chord.dot(moved.transform_vec(out)))
        }
    };
    let steps = 20_000_u32;
    let at = |i: u32| start + 4.0 * quarter * f64::from(i) / f64::from(steps);
    let want = [0, 1].map(|end| -> Vec<f64> {
        (0..steps)
            .filter(|&i| (read(end, at(i)).0 > 0.0) != (read(end, at(i + 1)).0 > 0.0))
            .map(|i| read(end, at(i)).1)
            .collect()
    });
    let fold = want.iter().flatten().any(|&outward| outward < 0.0);
    let place =
        |m: &Affine3<f64>| profile::SketchPlane::from_frame(geom_core::test_support::rigid(m, tol));
    let places = [place(&Affine3::identity()), place(&moved)];
    let sections = [vec![circle(1.0)], vec![circle(far)]];
    match loft_body::<f64>(&sections, &places, &LoftMatch::InOrder, 1, tol) {
        Ok(built) => {
            let got = [0, 1].map(|end: usize| -> usize {
                let rims = built.rim_edges[0].iter().flatten();
                let runs = rims.filter_map(|rim| rim[end].as_ref());
                runs.map(|run| run.turns().count()).sum()
            });
            assert!(!fold, "{elbow:?}: a fold builds");
            assert_eq!(got, want.map(|turns| turns.len()), "{elbow:?}");
            ElbowIs::Built(got)
        }
        Err(LoftError::Skin(SkinError::Match(
            e @ MatchError::WallsFold {
                at: WallsMeet::Cap { .. },
                join,
                ..
            },
        ))) => {
            assert!(fold, "{elbow:?}: {e}");
            assert_eq!(join, None, "{elbow:?}: no match changes a tilt");
            ElbowIs::Folds
        }
        Err(
            LoftError::ReversedStacking { .. }
            | LoftError::DegenerateStacking { .. }
            | LoftError::FarSectionNotForward { .. }
            | LoftError::StackingEscalated { .. }
            | LoftError::FarStackingEscalated { .. },
        ) => ElbowIs::NotStacked,
        Err(e) => panic!("{elbow:?}: {e}"),
    }
}

/// **A circle's elbow turns where its chords leave the caps**, at random
/// tilts ([`elbow_against_its_chords`]).
#[test]
fn an_elbows_rims_turn_where_its_chords_leave_the_caps() {
    let mut rng = test_utils::fuzz::start("an_elbows_rims");
    for _ in 0..test_utils::fuzz::scaled(40) {
        elbow_against_its_chords(Elbow {
            start: rng.range(0.0, 1.5),
            far: rng.range(0.5, 1.6),
            way: rng.range(0.0, core::f64::consts::TAU),
            d: rng.range(0.8, 2.5),
            tilt: rng.range(0.05, 1.5),
        });
    }
}

/// **One elbow that turns twice along a cap's rim, and one that folds
/// there**: a draw each of the sweep above.
#[test]
fn an_elbow_that_turns_is_parted_and_one_that_folds_is_refused() {
    let turns = Elbow {
        start: 0.74,
        far: 1.32,
        way: 0.62,
        d: 1.24,
        tilt: 0.55,
    };
    assert_eq!(elbow_against_its_chords(turns), ElbowIs::Built([2, 0]));
    let folds = Elbow {
        start: 1.31,
        far: 1.49,
        way: 1.54,
        d: 0.96,
        tilt: 0.35,
    };
    assert_eq!(elbow_against_its_chords(folds), ElbowIs::Folds);
}

/// **An edge that is refused is left in a body that stands**, with the
/// pieces that were cut before the refusal: a caller that goes on with the
/// body (a Boolean, which leaves the edge for its description to say what
/// is wrong) finds each a legal split. Read at bands of millimetres, where
/// a seam of these sections is cut and one of its pieces is then not told.
#[test]
fn a_refused_edge_leaves_a_body_that_stands() {
    use topo::construction::Construct;
    // Each section's vertices, with the bulge of the side that leaves each.
    let sections = [
        [
            (
                -0.058680058278384455,
                -0.472478315847987,
                0.3896470637849351,
            ),
            (0.670393253708654, 0.2812225755297753, 0.4277544805117923),
            (0.0913629575645837, 0.8887282091335024, 0.3228409671071488),
            (
                -0.7160039831435463,
                -0.31030201200901847,
                0.14785595341536112,
            ),
        ],
        [
            (0.5984477756048123, -0.6242527867347598, 0.07021140433553003),
            (0.5642594055144103, 0.5553487159765973, 0.3613835025656351),
            (-0.7355089200915915, 0.4165969332250509, 0.13390441785883445),
            (
                -0.38684524941560017,
                -0.8451974064552747,
                0.26600320743224026,
            ),
        ],
        [
            (0.5183145631244688, -0.821376827408453, 0.29157100308275585),
            (0.6050666704098481, 0.391106072572362, 0.2371299767533983),
            (-0.4795218544027667, 0.5620649640138009, 0.41057921976682843),
            (
                -0.4787194929106797,
                -0.40807656741917003,
                0.21959920632633423,
            ),
        ],
    ]
    .map(|ring| {
        let points = ring.map(|(x, y, b)| (Point2::new(x, y), b));
        vec![profile::test_support::bulge_loop(points.to_vec())]
    });
    let tol = Tol::witness();
    let places = stacked_at(&[0.0, 1.3, 2.6]);
    let lofted = sweep::test_support::loft_body_unparted::<f64>(&sections, &places, 2, tol)
        .unwrap_or_else(|e| panic!("{e}"));
    let mut cut = 0;
    for step in 0..12 {
        let band = geom_core::Band::linear_at(tol, 1e-3 + 1.4e-4 * f64::from(step));
        let band = band.expect("a band wider than the run's");
        let mut body = lofted.body.clone();
        for seam in lofted.seam_edges[0].iter().flatten() {
            let Some(run) = seam.own() else { continue };
            let edges = body.edges().count();
            let Err(stopped) = body.part_at_changes(run.first(), band, tol) else {
                continue;
            };
            let made = body.edges().count() - edges;
            assert_eq!(stopped.run.turns().count(), made, "every cut is told");
            cut += usize::from(made > 0);
            // The pieces, end to end, with a turn between each two.
            assert_eq!(stopped.run.first(), run.first());
            let mut ends = stopped.run.pieces().map(|piece| {
                let (from, to) = body.edge_vertices(piece).expect("a piece of the body");
                [from, to]
            });
            let mut last = ends.next().expect("a first piece")[1];
            for (turn, [from, to]) in stopped.run.turns().zip(ends) {
                assert_eq!([last, from], [turn.vertex; 2]);
                last = to;
            }
            topo::validate_closed(&body).expect("the body stands");
        }
    }
    assert!(cut > 0, "no edge is refused after a cut");
}

/// A riser over a tread as [`step_that_folds`] has them, the loft `height`
/// tall, whose walls fold over the last `bands` bands of the strut from the
/// tread's near end, with its two sections corner for corner. The riser's side is `wide` bands wide
/// at its point, so it turns through the tread's way fast, and the walls lean
/// by far more than a band where the strut ends; and the tread is `tread`
/// wide at its foot, so it is still tens of bands wide where the fold starts.
/// So neither the lean nor the wall's width leaves the edge whole.
///
/// A wall that is flat is a plane as the loft stores it, and a net
/// `on_nets`: the tread is, and the riser is not.
fn folding_at_a_struts_end(
    on_nets: bool,
    height: f64,
    [tread, wide]: [f64; 2],
    bands: f64,
) -> (Result<Lofted<f64>, LoftError>, [Vec<P>; 2]) {
    let zero = geom_core::Band::linear(Tol::witness()).unwrap().zero();
    let wide = wide * zero;
    // The riser's side runs the tread's way back at `wide * lean / 2` of the
    // strut from its end.
    let strut = (height * height + 2.0).sqrt();
    let lean = 2.0 * bands * zero / (strut * wide);
    assert!(lean > 100.0 * zero, "a lean the reading tells");
    let foot = [
        [2.0 - tread, 0.0],
        [2.0, 0.0],
        [2.0, 2.0],
        [-3.0 - tread, 2.0],
        [2.0 - tread, -1.0],
    ];
    let head = [
        [1.0, 1.0],
        [1.0 - wide, 1.0 - wide * lean],
        [-2.0, 0.0],
        [1.0, -1.0],
    ];
    let ends: [(usize, &[usize]); 2] = [(5, &[0, 1, 2, 3, 4]), (4, &[0, 0, 1, 2, 3])];
    let loft = if on_nets {
        sweep::test_support::loft_body_on_nets::<f64>
    } else {
        loft_body::<f64>
    };
    let out = loft(
        &[section(&foot), section(&head)],
        &stacked_at(&[0.0, height]),
        &sweep::test_support::vertex_struts(&[&ends]),
        1,
        Tol::witness(),
    );
    let [apex, past, far, low] = head;
    (out, [foot.to_vec(), vec![apex, apex, past, far, low]])
}

/// How the strut of [`folding_at_a_struts_end`]'s loft reads.
fn fold_at_a_struts_end(on_nets: bool, height: f64, wide: [f64; 2], bands: f64) -> String {
    match folding_at_a_struts_end(on_nets, height, wide, bands).0 {
        Ok(built) => {
            let mut seams = built.seam_edges.iter().flatten().flatten();
            let whole = seams.all(|seam| seam.own().is_none_or(|run| !run.is_parted()));
            if whole { "whole" } else { "cut" }.to_owned()
        }
        Err(LoftError::Skin(SkinError::Match(MatchError::WallsFold { .. }))) => "folds".to_owned(),
        Err(e) => e.to_string(),
    }
}

/// **A fold that lasts no farther than a band along the strut is its
/// vertex's, and one that lasts farther is refused**, as is one whose length
/// is not decided within the band.
#[test]
fn a_fold_within_a_band_of_a_struts_end_is_its_vertexs() {
    for on_nets in [false, true] {
        assert_eq!(
            [0.2, 0.5, 2.0, 30.0].map(|bands| fold_at_a_struts_end(
                on_nets,
                1.0,
                [100.0, 1e3],
                bands
            )),
            ["whole", "whole", "folds", "folds"],
            "on nets: {on_nets}"
        );
    }
}

/// **So it is on a strut nearly as long as the session box is wide**, between
/// nets. Red at the least tolerance if the reading stops farther from the
/// vertex than a band there, as it does at `2^-40` of the strut.
#[test]
fn a_fold_at_the_end_of_a_long_strut_is_refused() {
    assert_eq!(
        [30.0, 300.0].map(|bands| fold_at_a_struts_end(true, 900.0, [900.0, 300.0], bands)),
        ["folds"; 2]
    );
}

/// **Beside a plane it is refused once the walls pass each other by more
/// than the band.** They lean `2·bands / (strut·wide)` apart where the strut
/// ends, and the riser is `wide` bands wide there, so they pass by
/// `2·bands / strut` of a band at most. The tread's normal is one all along,
/// so that length is decided. Between nets it is not: the tread's net comes
/// to a point at the strut's end, with no normal there to bound a lean by.
/// Red if a plane's edge is not asked for its turns, or is asked for the lean
/// alone.
#[test]
fn a_fold_beside_a_plane_is_told_by_how_far_the_walls_pass() {
    // The walls pass by 0.07, 0.7 and 67 bands.
    assert_eq!(
        [30.0, 300.0, 3e4].map(|bands| fold_at_a_struts_end(false, 900.0, [900.0, 300.0], bands)),
        ["whole", "whole", "folds"]
    );
}

/// **What builds beside the plane there is a sound body.** Its volume is its
/// slices' and the checks at rest pass it. A slab across the thin end is
/// refused by name, for a net's edge whose crossing with the slab is not
/// settled.
#[test]
fn a_loft_whose_walls_pass_by_less_than_a_band_stands() {
    const HEIGHT: f64 = 900.0;
    let tol = Tol::witness();
    let side = (-20.0, 20.0);
    let slab = sweep::test_support::brick::<f64>(side, side, (HEIGHT - 1.0, HEIGHT + 1.0), tol);
    let slab = sweep::test_support::finished("the slab", slab, tol);
    for bands in [30.0, 300.0] {
        let (built, sections) = folding_at_a_struts_end(false, HEIGHT, [900.0, 300.0], bands);
        let body = built.unwrap_or_else(|e| panic!("{bands}: {e}")).body;
        // A slice's area is a quadratic in its height.
        let at = |v: f64| area(&blend(&sections, &[0.0, 1.0], v));
        let want = HEIGHT * (at(0.0) + 4.0 * at(0.5) + at(1.0)) / 6.0;
        assert_eq!(topo::validate_geometric(&body, tol), Ok(()), "{bands}");
        let read = topo::mass_properties(&body, tol, topo::test_support::pinned_resolution(tol));
        let read = read.unwrap_or_else(|e| panic!("{bands}: {e}")).enclosure;
        // A band over the loft's skin, some 1e7 square metres.
        let slack = read.volume_pad + 1e7 * tol.eps() + 1e-12 * want;
        assert!(
            (read.volume - want).abs() <= slack,
            "{bands} bands: {} ± {:e} for {want}",
            read.volume,
            read.volume_pad
        );
        for (what, got) in [
            ("in the slab", topo::intersect(&body, &slab, tol)),
            ("less the slab", topo::subtract(&body, &slab, tol)),
        ] {
            assert!(
                matches!(got, Err(topo::BooleanError::SplineCrossingUnsettled { .. })),
                "{bands} bands, {what}: {got:?}"
            );
        }
    }
}
