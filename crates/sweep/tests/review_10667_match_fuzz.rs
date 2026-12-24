//! Review probe of PR 10667: random sections matched by struts the test
//! places itself, and every wall's rims read against the sections' own
//! carriers.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::TAU;

use geom_core::{Point2, Tol};
use profile::test_support::bulge_loop;
use profile::{Profile, ProfileLoop, SegmentKind, SketchPlane};
use sweep::test_support::stacked_at;
use sweep::{LoftMatch, Strut, StrutEnd, loft_geometry};
use test_utils::fuzz;

test_utils::gated_to![
    "crates/sweep/src/strut.rs",
    "crates/sweep/src/swept.rs",
    "crates/sweep/src/skin.rs",
];

/// A canonical side: its ends, and an arc's centre and sweep.
struct Side {
    a: Point2<f64>,
    b: Point2<f64>,
    arc: Option<(Point2<f64>, f64)>,
}

impl Side {
    /// The point a part `f` of its length along it.
    fn at(&self, f: f64) -> Point2<f64> {
        let Some((c, sweep)) = self.arc else {
            return Point2::new(
                self.a.x + f * (self.b.x - self.a.x),
                self.a.y + f * (self.b.y - self.a.y),
            );
        };
        let (s, k) = (sweep * f).sin_cos();
        let (x, y) = (self.a.x - c.x, self.a.y - c.y);
        Point2::new(c.x + x * k - y * s, c.y + x * s + y * k)
    }

    /// How far `p` is from its carrier.
    fn off(&self, p: Point2<f64>) -> f64 {
        match self.arc {
            Some((c, _)) => ((p.x - c.x).hypot(p.y - c.y) - self.a.distance(c)).abs(),
            None => {
                let (x, y) = (self.b.x - self.a.x, self.b.y - self.a.y);
                ((p.x - self.a.x) * y - (p.y - self.a.y) * x).abs() / x.hypot(y)
            }
        }
    }
}

/// A closed loop of `2` to `6` sides about the origin, straight or
/// bulged, drawn either way round.
fn outline(r: &mut fuzz::Rng, radius: f64) -> ProfileLoop<f64> {
    let n = 2 + r.below(5);
    let mut gaps: Vec<f64> = (0..n).map(|_| 0.4 + r.unit()).collect();
    let whole: f64 = gaps.iter().sum();
    gaps.iter_mut().for_each(|g| *g *= TAU / whole);
    let mut angle = r.unit() * TAU;
    let mut chain = Vec::new();
    for g in gaps {
        let round = (g / 4.0).tan();
        let bulge = if g > 2.3 || r.unit() < 0.5 {
            round * (0.5 + 0.7 * r.unit())
        } else {
            0.0
        };
        chain.push((
            Point2::new(radius * angle.cos(), radius * angle.sin()),
            bulge,
        ));
        angle += g;
    }
    if r.unit() < 0.5 {
        chain = (0..n)
            .map(|i| (chain[(n - i) % n].0, -chain[(2 * n - 1 - i) % n].1))
            .collect();
    }
    bulge_loop(chain)
}

/// **A wall runs between the points its struts name, on the sections'
/// own curves**, for random outlines and holes on two or three sections,
/// drawn either way round, the struts listed in any order.
#[test]
fn a_matched_wall_runs_between_the_points_its_struts_name() {
    let tol = Tol::witness();
    let mut r = fuzz::start("review-10667-match");
    for case in 0..fuzz::scaled(24) {
        let what = format!("case {case}; {}", fuzz::replay());
        let k = 2 + r.below(2);
        let holes = r.unit() < 0.4;
        let sections: Vec<Vec<ProfileLoop<f64>>> = (0..k)
            .map(|_| {
                let radius = 4.0 + 3.0 * r.unit();
                let mut loops = vec![outline(&mut r, radius)];
                if holes {
                    loops.push(outline(&mut r, 0.8));
                }
                loops
            })
            .collect();
        let sides: Option<Vec<Vec<Vec<Side>>>> = sections
            .iter()
            .map(|loops| {
                let profile = Profile {
                    plane: SketchPlane::xy(),
                    loops: loops.clone(),
                };
                let valid = profile.validate(tol).ok()?;
                let side = |s: &profile::ValidatedSegment<f64>| Side {
                    a: s.start,
                    b: s.end,
                    arc: match s.kind {
                        SegmentKind::Arc { arc, .. } => Some((arc.centre, arc.sweep)),
                        _ => None,
                    },
                };
                Some(
                    valid
                        .loops()
                        .iter()
                        .map(|lp| lp.segments().iter().map(side).collect())
                        .collect(),
                )
            })
            .collect();
        // An outline that crosses itself is no section.
        let Some(sides) = sides else { continue };

        let mut list = Vec::new();
        // `[loop][strut][section]`: the side, and the part along it.
        let mut placed: Vec<Vec<Vec<(usize, f64)>>> = Vec::new();
        for l in 0..sides[0].len() {
            // A hole is walked clockwise.
            let way = if l == 0 { 1.0 } else { -1.0 };
            let turn = |p: Point2<f64>| (way * p.y.atan2(p.x)).rem_euclid(TAU);
            let mut turns: Vec<f64> = sides
                .iter()
                .flat_map(|s| s[l].iter().map(|side| turn(side.a)))
                .collect();
            turns.extend((0..r.below(3)).map(|_| r.unit() * TAU));
            turns.sort_by(f64::total_cmp);
            turns.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
            let on = |section: usize, t: f64| {
                let found = sides[section][l].iter().enumerate().find_map(|(j, s)| {
                    let whole = (turn(s.b) - turn(s.a)).rem_euclid(TAU);
                    let along = (t - turn(s.a)).rem_euclid(TAU);
                    let along = if along > TAU - 1e-9 { 0.0 } else { along };
                    (along < whole - 1e-9)
                        .then(|| (j, if along < 1e-9 { 0.0 } else { along / whole }))
                });
                found.expect("every turn is over a side")
            };
            let struts: Vec<Vec<(usize, f64)>> = turns
                .iter()
                .map(|&t| (0..k).map(|section| on(section, t)).collect())
                .collect();
            list.extend(struts.iter().map(|ends| {
                Strut {
                    loop_index: l,
                    ends: ends
                        .iter()
                        .map(|&(side, fraction)| match fraction {
                            0.0 => StrutEnd::Vertex(side),
                            _ => StrutEnd::Within { side, fraction },
                        })
                        .collect(),
                }
            }));
            placed.push(struts);
        }
        for i in (1..list.len()).rev() {
            list.swap(i, r.below(i + 1));
        }
        let z: Vec<f64> = (0u8..).take(k).map(f64::from).collect();
        let params: Vec<f64> = z.iter().map(|at| at / z[k - 1]).collect();
        let loft = loft_geometry(
            &sections,
            &stacked_at(&z),
            &LoftMatch::Struts(list),
            1,
            &params,
            tol,
        )
        .unwrap_or_else(|e| panic!("{what}: {e}"));
        for (l, struts) in placed.iter().enumerate() {
            let n = struts.len();
            assert_eq!(loft.sections[l].len(), n, "{what}: a wall a strut");
            let start = loft.sections[l][0][0].eval(0.0);
            let first = (0..n)
                .find(|&s| {
                    let (side, f) = struts[s][0];
                    let p = sides[0][l][side].at(f);
                    (p.x - start.x).hypot(p.y - start.y) < 1e-9
                })
                .unwrap_or_else(|| panic!("{what}: the first wall starts at no strut"));
            for (w, rims) in loft.sections[l].iter().enumerate() {
                for (section, rim) in rims.iter().enumerate() {
                    let [from, to] = [w, w + 1].map(|s| struts[(first + s) % n][section]);
                    let side = &sides[section][l][from.0];
                    let to = &sides[section][l][to.0].at(to.1);
                    let from = side.at(from.1);
                    let near = |u: f64, p: Point2<f64>| {
                        let q = rim.eval(u);
                        (p.x - q.x).hypot(p.y - q.y) < 1e-11
                    };
                    assert!(
                        near(0.0, from) && near(1.0, *to),
                        "{what}: loop {l} wall {w} section {section} runs from {from:?} to {to:?}"
                    );
                    for u in [0.2, 0.5, 0.9] {
                        let q = rim.eval(u);
                        assert!(
                            side.off(Point2::new(q.x, q.y)) < 1e-11,
                            "{what}: loop {l} wall {w} section {section} leaves its curve at {u}"
                        );
                    }
                }
            }
        }
    }
}
