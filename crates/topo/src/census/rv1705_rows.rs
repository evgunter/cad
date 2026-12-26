//! Review probes of the solid pairs shown apart: a drawn hunt, a box against
//! its members, main's rule against the head's; and touches on record that
//! the pair's record reading does not see. Never merged.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stderr)]

use super::*;
use crate::fixtures::refile_shells;
use crate::test_support_fixtures::{
    FaceGeometry, describe_as_intersections, holed_block, prism_ops, seamless_drum,
};
use crate::tier3_tests::{cube_solid, solids_of};
use geom_core::k_stats::{CandidateRead, MarkItem, Recorded};
use geom_core::{Interval, ParamSymbol, RigidMotion, Sym, SymBudget};
use std::collections::BTreeMap;

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

fn census_of<T: Decide + crate::props::AtRestPolicy + Bounds>(
    body: &Body<T>,
    contacts: &ContactRecords,
) -> (Vec<ValidationError>, Recorded) {
    let lane = T::region_lane();
    let (found, log) =
        k_stats::detached(|| census_and_certify(body, contacts, band(), Tol::witness(), lane));
    (found, log.recorded().clone())
}

fn over_box<R>((lo, hi): (f64, f64), read: impl FnOnce(Sym<Interval>) -> R) -> R {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let slid = || Sym::param_over(ParamSymbol::new(1), Interval::from_bounds(lo, hi), lo, hi);
    geom_core::sym::with_session(budget, || read(slid())).0
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Step {
    Said(geom_core::Predicate, Sign),
    Named(&'static str, CandidateRead, [u32; 2]),
    Closed(&'static str),
}

/// The record as the certificate compares it.
fn walk(left: &Recorded) -> Vec<Step> {
    let mut marks = left.marks.iter().peekable();
    let mut out = Vec::new();
    let push = |m: &k_stats::Mark, out: &mut Vec<Step>| match m.item {
        MarkItem::Named(read, at) => out.push(Step::Named(m.site.name, read, at)),
        MarkItem::Closed => out.push(Step::Closed(m.site.name)),
        _ => {}
    };
    for (k, v) in left.verdicts.iter().enumerate() {
        while let Some(m) = marks.next_if(|m| m.before <= k) {
            push(m, &mut out);
        }
        out.push(Step::Said(v.predicate, v.sign));
    }
    for m in marks {
        push(m, &mut out);
    }
    out
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Beside {
    Agree,
    Name(&'static str),
    Sign,
    Parted,
}

fn beside(member: &Recorded, leaf: &Recorded) -> Beside {
    let (a, b) = (walk(member), walk(leaf));
    let at = (0..a.len().max(b.len())).find(|&k| a.get(k) != b.get(k));
    let Some(k) = at else { return Beside::Agree };
    match (a.get(k), b.get(k)) {
        (Some(Step::Named(site, ..)), _) | (_, Some(Step::Named(site, ..))) => Beside::Name(site),
        (Some(Step::Said(p, _)), Some(Step::Said(q, _))) if p == q => Beside::Sign,
        _ => Beside::Parted,
    }
}

fn pair_names(left: &Recorded) -> Vec<CandidateRead> {
    (left.marks.iter())
        .filter_map(|m| match m.item {
            MarkItem::Named(read, _) if m.site.name == "census_backstop_solids" => Some(read),
            _ => None,
        })
        .collect()
}

/// Whether the drive reads nothing left undecided on `left`.
fn settled(left: &Recorded) -> bool {
    left.escalations.is_empty()
        && !(left.marks.iter()).any(|m| m.candidate().is_some_and(|(read, _)| !read.answered()))
}

struct Draw(u64);
impl Draw {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn pick<X: Copy>(&mut self, of: &[X]) -> X {
        of[(self.next() % of.len() as u64) as usize]
    }
}

const SQUARE: &[(f64, f64)] = &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
const HALF: &[(f64, f64)] = &[(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)];
const NOTCH: &[(f64, f64)] = &[
    (0.0, 0.0),
    (1.0, 0.0),
    (1.0, 0.4),
    (0.4, 0.4),
    (0.4, 1.0),
    (0.0, 1.0),
];
const CUP: &[(f64, f64)] = &[
    (0.0, 0.0),
    (1.0, 0.0),
    (1.0, 1.0),
    (0.7, 1.0),
    (0.7, 0.3),
    (0.3, 0.3),
    (0.3, 1.0),
    (0.0, 1.0),
];

/// The outer part: a prism of an outline, a holed block, a drum or two lumps.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Outer {
    Prism(&'static [(f64, f64)]),
    Holed,
    Drum,
    Lumps,
}

/// The moved part, scaled and turned.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Inner {
    Prism(&'static [(f64, f64)]),
    Drum,
}

#[derive(Clone, Copy, Debug)]
struct Pose {
    outer: Outer,
    inner: Inner,
    /// The inner part's low corner, its size, and its turn about `x`, `z`.
    at: [f64; 3],
    size: [f64; 3],
    turn: [f64; 2],
    /// The way it slides.
    way: [f64; 3],
    swapped: bool,
}

fn turned(p: &Pose, [x, y, z]: [f64; 3]) -> [f64; 3] {
    let [x, y, z] = [x * p.size[0], y * p.size[1], z * p.size[2]];
    let [(sa, ca), (sb, cb)] = p.turn.map(f64::sin_cos);
    let (y, z) = (y * ca - z * sa, y * sa + z * ca);
    [x * cb - y * sb + p.at[0], x * sb + y * cb + p.at[1], z + p.at[2]]
}

fn outer_body<T: crate::props::AtRestPolicy>(of: Outer) -> Body<T> {
    let (tol, c) = (Tol::witness(), T::from_f64);
    let prism = |outline, x0: f64| {
        let mut b = Body::<T>::new();
        let at = |x, y, z| Point3::new(c(x + x0), c(y), c(z));
        prism_ops(&mut b, outline, (0.0, 1.0), at, FaceGeometry::Certified, tol);
        describe_as_intersections(&mut b, tol);
        b
    };
    match of {
        Outer::Prism(outline) => prism(outline, 0.0),
        Outer::Holed => {
            let mut b = holed_block(2.0, &[1.0], tol);
            describe_as_intersections(&mut b, tol);
            b
        }
        Outer::Drum => seamless_drum(0.5, 1.0, tol),
        Outer::Lumps => {
            let mut b = prism(NOTCH, 0.0);
            crate::graft_disjoint_all_keyed(&mut b, &prism(SQUARE, 1.5)).unwrap();
            b.merge_all_solids().unwrap();
            b
        }
    }
}

fn pose_body<T: crate::props::AtRestPolicy>(p: &Pose, by: T) -> Body<T> {
    let (tol, c) = (Tol::witness(), T::from_f64);
    let moved = |q: [f64; 3]| {
        let [x, y, z] = [0, 1, 2].map(|k| {
            if p.way[k] == 0.0 {
                c(q[k])
            } else {
                c(q[k]) + by * c(p.way[k])
            }
        });
        Point3::new(x, y, z)
    };
    let inner = match p.inner {
        Inner::Prism(outline) => {
            let mut b = Body::<T>::new();
            let at = |x, y, z| moved(turned(p, [x, y, z]));
            prism_ops(&mut b, outline, (0.0, 1.0), at, FaceGeometry::Certified, tol);
            describe_as_intersections(&mut b, tol);
            b
        }
        Inner::Drum => {
            let q = moved(p.at);
            let to = Vec3::new(q.x, q.y, q.z);
            let drum = seamless_drum::<T>(p.size[0] * 0.5, p.size[2], tol);
            crate::transform::transform_rigid(&drum, &RigidMotion::translation(to).unwrap()).unwrap()
        }
    };
    let outer = outer_body::<T>(p.outer);
    let (mut body, other) = if p.swapped { (inner, outer) } else { (outer, inner) };
    crate::graft_disjoint_all_keyed(&mut body, &other).unwrap();
    body
}

fn in_outline(outline: &[(f64, f64)], (x, y): (f64, f64)) -> bool {
    let mut odd = false;
    for k in 0..outline.len() {
        let ((ax, ay), (bx, by)) = (outline[k], outline[(k + 1) % outline.len()]);
        if (ay > y) != (by > y) && x < ax + (y - ay) / (by - ay) * (bx - ax) {
            odd = !odd;
        }
    }
    odd
}

/// Whether the outer part holds `q` in its material.
fn outer_holds(of: Outer, [x, y, z]: [f64; 3]) -> bool {
    let tall = z > 0.0 && z < 1.0;
    let sq = |x0: f64, s: f64| x > x0 && x < x0 + s && y > 0.0 && y < s;
    match of {
        Outer::Prism(outline) => tall && in_outline(outline, (x, y)),
        Outer::Holed => {
            z > 0.0
                && z < 2.0
                && sq(0.0, 2.0)
                && !(x > 0.5 && x < 1.5 && y > 0.5 && y < 1.5)
        }
        Outer::Drum => tall && x.hypot(y) < 0.5,
        Outer::Lumps => tall && (in_outline(NOTCH, (x, y)) || sq(1.5, 1.0)),
    }
}

/// The share of points drawn in the inner part that the outer holds.
fn shared(p: &Pose, by: f64, draw: &mut Draw) -> usize {
    (0..400)
        .filter(|_| {
            let [x, y, z] = [draw.unit(), draw.unit(), draw.unit()];
            let q = match p.inner {
                Inner::Prism(outline) if !in_outline(outline, (x, y)) => return false,
                Inner::Prism(_) => turned(p, [x, y, z]),
                Inner::Drum => {
                    let (r, a) = (p.size[0] * 0.5 * x.sqrt(), y * core::f64::consts::TAU);
                    [p.at[0] + r * a.cos(), p.at[1] + r * a.sin(), p.at[2] + z * p.size[2]]
                }
            };
            outer_holds(p.outer, [0, 1, 2].map(|k| q[k] + by * p.way[k]))
        })
        .count()
}

fn pose(draw: &mut Draw) -> (Pose, (f64, f64)) {
    let outer = draw.pick(&[
        Outer::Prism(SQUARE),
        Outer::Prism(HALF),
        Outer::Prism(NOTCH),
        Outer::Prism(NOTCH),
        Outer::Prism(CUP),
        Outer::Holed,
        Outer::Holed,
        Outer::Drum,
        Outer::Lumps,
    ]);
    let inner = draw.pick(&[
        Inner::Prism(SQUARE),
        Inner::Prism(SQUARE),
        Inner::Prism(HALF),
        Inner::Prism(NOTCH),
        Inner::Drum,
        Inner::Drum,
    ]);
    let eps = band().zero();
    let grid = [0.0, 0.2, 0.3, 0.4, 0.5, 0.55, 0.65, 0.7, 0.8, 1.0, 1.3, 1.5, 2.0, -0.3];
    let gaps = [0.0, 0.0, 0.0, 0.5, 5.0, 9.5, 12.0, 40.0, 1e3, 1e6, 3e7].map(|g| g * eps);
    let mut at = [0.0; 3];
    for c in &mut at {
        let to = if draw.unit() < 0.3 { draw.unit() * 1.6 - 0.2 } else { draw.pick(&grid) };
        *c = to + draw.pick(&gaps) * draw.pick(&[-1.0, 1.0]);
    }
    let sizes = [0.1, 0.2, 0.3, 0.5, 0.6, 0.75, 1.0, 1.6];
    let size = [0; 3].map(|_| draw.pick(&sizes));
    let turn = [0; 2].map(|_| {
        let any = draw.unit() * 3.0;
        draw.pick(&[0.0, 0.0, 0.0, core::f64::consts::FRAC_PI_4, any])
    });
    let way = draw.pick(&[
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, 0.0, 1.0],
        [0.0, 0.0, -1.0],
        [0.6, 0.8, 0.0],
        [0.0, 0.6, 0.8],
        [0.3, -0.4, 0.5],
    ]);
    let wide = draw.pick(&[0.1 * eps, 0.6 * eps, 3.0 * eps, 60.0 * eps, 1e-6, 1e-3, 0.02, 0.1, 0.3]);
    let from = draw.pick(&[-0.5, 0.0, -1.0, -0.3]) * wide;
    let swapped = draw.unit() < 0.5;
    let pose = Pose { outer, inner, at, size, turn, way, swapped };
    (pose, (from, from + wide))
}

/// The hunt: `RV_SEED`, `RV_COUNT`.
#[test]
fn rv1705_hunt() {
    let from = |name: &str, or: u64| {
        std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(or)
    };
    let (seed, count) = (from("RV_SEED", 1), from("RV_COUNT", 200));
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    let mut said: BTreeMap<String, usize> = BTreeMap::new();
    let mut tell = |what: &str, text: String| {
        let n = said.entry(what.to_owned()).or_default();
        *n += 1;
        if *n <= 6 {
            eprintln!("## {what}: {text}");
        }
    };
    std::panic::set_hook(Box::new(|_| {}));
    for k in 0..count {
        let mut draw = Draw(seed.wrapping_mul(1_000_003).wrapping_add(k));
        let (p, range) = pose(&mut draw);
        let mut count = |what: String| *tally.entry(what).or_default() += 1;
        let nothing = ContactRecords::default();
        let run = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            over_box(range, |by| {
                let body = pose_body(&p, by);
                ["main", ""].map(|rule| {
                    rv_set(rule);
                    census_of(&body, &nothing)
                })
            })
        }));
        let Ok([main_leaf, leaf]) = run else {
            count("box does not build".to_owned());
            continue;
        };
        if main_leaf.0 != leaf.0 {
            tell("BOX FINDINGS DIFFER", format!("#{k} {p:?} {range:?}\n {:?}\n {:?}", main_leaf.0, leaf.0));
        }
        let names = [&main_leaf, &leaf].map(|l| pair_names(&l.1));
        count(format!("box pair main {:?} head {:?}, found {}", names[0], names[1], !leaf.0.is_empty()));
        let clear = names[1].is_empty();
        for part in [0.0, 0.13, 0.37, 0.5, 0.61, 0.88, 1.0] {
            let by = range.0 + (range.1 - range.0) * part;
            let run = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let body = pose_body(&p, by);
                ["main", ""].map(|rule| {
                    rv_set(rule);
                    census_of(&body, &nothing)
                })
            }));
            let Ok([main_at, at]) = run else {
                count("member does not build".to_owned());
                continue;
            };
            let here = || format!("#{k} at {by:e} of {range:?}: {p:?}");
            if main_at.0 != at.0 {
                tell("MEMBER FINDINGS DIFFER", here());
            }
            let held = shared(&p, by, &mut draw);
            if at.0.is_empty() && held > 0 {
                tell("OVERLAP PASSED AT A MEMBER", format!("{held} {}", here()));
            }
            if clear && leaf.0.is_empty() {
                count(format!("member of a clear, valid box: valid {}", at.0.is_empty()));
                if held > 0 {
                    tell("BOX CLEAR, MEMBER OVERLAPS", format!("{held} {}", here()));
                }
                if !at.0.is_empty() {
                    tell("BOX CLEAR, MEMBER FOUND", format!("{} {:?}", here(), at.0));
                }
                if !pair_names(&at.1).is_empty() {
                    tell("BOX CLEAR, MEMBER NAMES THE PAIR", format!("{} {:?}", here(), at.0));
                }
            }
            for (rule, leaf, at) in [("main", &main_leaf, &main_at), ("head", &leaf, &at)] {
                let read = beside(&at.1, &leaf.1);
                let calm = settled(&leaf.1);
                count(format!("{rule} settled {calm} box-valid {} {read:?}", leaf.0.is_empty()));
                if calm && read == Beside::Parted {
                    let (a, b) = (walk(&at.1), walk(&leaf.1));
                    let at = (0..).find(|&k| a.get(k) != b.get(k)).unwrap();
                    tell(&format!("{rule} PARTED"), format!("{} {:?} {:?}", here(), a.get(at), b.get(at)));
                }
                if calm && read == Beside::Sign {
                    tell(&format!("{rule} SIGN TURNED"), here());
                }
                if calm && read == Beside::Name("census_backstop_solids") {
                    tell(
                        &format!("{rule} settled box, pair turns"),
                        format!("{} box {:?} member {:?} found {:?}", here(), pair_names(&leaf.1), pair_names(&at.1), leaf.0),
                    );
                }
            }
        }
    }
    let _ = std::panic::take_hook();
    for (what, n) in &tally {
        eprintln!("{n:7} {what}");
    }
    eprintln!("said {said:#?}");
}

/// Two bars, one on its ridge across the other's: they touch at one point,
/// where two edges cross, and no corner is on either.
fn crossed<T: crate::props::AtRestPolicy>(along: T, up: f64) -> Body<T> {
    let (tol, c) = (Tol::witness(), T::from_f64);
    let mut low = Body::<T>::new();
    let at = |x, y, z: f64| Point3::new(c((z - 0.5) * 4.0), c(x), c(y));
    prism_ops(&mut low, &[(-0.5, -0.5), (0.5, -0.5), (0.0, 0.0)], (0.0, 1.0), at, FaceGeometry::Certified, tol);
    describe_as_intersections(&mut low, tol);
    let mut high = Body::<T>::new();
    let at = |x: f64, y: f64, z: f64| {
        Point3::new(c(x) + along, c((0.5 - z) * 4.0), c(-y + up))
    };
    prism_ops(&mut high, &[(-0.5, -0.5), (0.5, -0.5), (0.0, 0.0)], (0.0, 1.0), at, FaceGeometry::Certified, tol);
    describe_as_intersections(&mut high, tol);
    crate::graft_disjoint_all_keyed(&mut low, &high).unwrap();
    low
}

/// A ridge laid across the top of a block, its ends past the block.
fn ridged<T: crate::props::AtRestPolicy>(along: T) -> Body<T> {
    let (tol, c) = (Tol::witness(), T::from_f64);
    let mut low = Body::<T>::new();
    let at = |x, y, z| Point3::new(c(x), c(y), c(z - 1.0));
    prism_ops(&mut low, &[(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)], (0.0, 1.0), at, FaceGeometry::Certified, tol);
    describe_as_intersections(&mut low, tol);
    let mut high = Body::<T>::new();
    let at = |x: f64, y: f64, z: f64| Point3::new(c(x) + along, c((0.5 - z) * 4.0), c(-y));
    prism_ops(&mut high, &[(-0.5, -0.5), (0.5, -0.5), (0.0, 0.0)], (0.0, 1.0), at, FaceGeometry::Certified, tol);
    describe_as_intersections(&mut high, tol);
    crate::graft_disjoint_all_keyed(&mut low, &high).unwrap();
    low
}

/// A half-disc bar on a sharp edge across the top of a block, its ends past
/// it: the edge is where a flat side and a round one meet.
fn round_ridged() -> Body<f64> {
    use geom_core::{Turns, UnitVec3};
    let tol = Tol::witness();
    let mut low = Body::<f64>::new();
    let at = |x, y, z: f64| Point3::new(x, y, z - 1.0);
    prism_ops(&mut low, &[(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)], (0.0, 1.0), at, FaceGeometry::Certified, tol);
    describe_as_intersections(&mut low, tol);
    let (r, h) = (0.4, 4.0);
    let mut bar = crate::tier3_tests::half_disc(r, h, (0.0, 0.0, 0.0), false, tol);
    let down = r * core::f64::consts::FRAC_1_SQRT_2;
    for by in [
        RigidMotion::turned(Point3::origin(), UnitVec3::exact_z(), Turns::new(-1, 8).unwrap()),
        RigidMotion::turned(Point3::origin(), UnitVec3::exact_x(), Turns::quarters(1)),
        RigidMotion::translation(Vec3::new(-down + 0.1, 0.5 * h, down)).unwrap(),
    ] {
        bar = crate::transform::transform_rigid(&bar, &by).unwrap();
    }
    crate::graft_disjoint_all_keyed(&mut low, &bar).unwrap();
    low
}

fn recorded_rest(body: &Body<f64>) -> RecordedAtRest {
    let solids = solids_of(body);
    let lane = <f64 as crate::AtRestPolicy>::region_lane();
    record_at_rest(
        body,
        &ContactRecords::default(),
        |held| census_and_certify(body, held, band(), Tol::witness(), lane),
        &|s| solids.iter().position(|&t| t == s).map(|k| k as u32),
        band(),
    )
}

/// **Touches on record that the pair's record reading does not see.**
#[test]
fn rv1705_edge_records() {
    for (what, body) in [("crossed bars", crossed(0.1, 0.0)), ("a ridge on a block", ridged(0.1)), ("a round ridge", round_ridged())] {
        let rest = recorded_rest(&body);
        eprintln!("{what}: records {:?}, findings {:?}", rest.records.kinds().collect::<Vec<_>>(), rest.findings);
        for rule in ["main", ""] {
            rv_set(rule);
            let (found, left) = census_of(&body, &rest.records);
            let all: Vec<_> = left.marks.iter().filter_map(|m| m.candidate().map(|c| (m.site.name, c))).collect();
            eprintln!("  rule {rule:?}: found {found:?}, pair {:?}, names {all:?}", pair_names(&left));
            if what == "a round ridge" {
                continue;
            }
            let (found, left) = over_box((0.05, 0.15), |x| {
                let body = if what == "crossed bars" { crossed(x, 0.0) } else { ridged(x) };
                census_of(&body, &rest.records)
            });
            eprintln!("  over a box: found {found:?}, pair {:?} esc {}", pair_names(&left), left.escalations.len());
        }
    }
}

/// A block hung in a void: cubes in cubes, whose shells are of both roles.
#[test]
fn rv1705_voids() {
    let tol = Tol::witness();
    let mut body = Body::<f64>::new();
    cube_solid(&mut body, (0.0, 0.0, 0.0), 1.0, false, tol);
    cube_solid(&mut body, (0.1, 0.1, 0.1), 0.8, true, tol);
    let [keeper, void] = solids_of(&body)[..] else { panic!() };
    refile_shells(&mut body, void, keeper);
    cube_solid(&mut body, (0.2, 0.2, 0.2), 0.6, false, tol);
    let island = *solids_of(&body).last().unwrap();
    cube_solid(&mut body, (0.3, 0.3, 0.3), 0.4, true, tol);
    let hole = *solids_of(&body).last().unwrap();
    refile_shells(&mut body, hole, island);
    for (what, at, side) in [
        ("nothing", 9.0, 0.1),
        ("a kernel in the inner void", 0.4, 0.2),
        ("between the two", 0.12, 0.05),
        ("in the inner wall", 0.22, 0.05),
        ("in the outer wall", 0.02, 0.05),
    ] {
        let mut body = body.clone();
        cube_solid(&mut body, (at, at, at), side, false, tol);
        let mut seen = Vec::new();
        for rule in ["main", ""] {
            rv_set(rule);
            let (found, left) = census_of(&body, &ContactRecords::default());
            seen.push((found, pair_names(&left)));
        }
        eprintln!("{what}: same findings {}, {:?}", seen[0].0 == seen[1].0, seen);
        assert_eq!(seen[0].0, seen[1].0, "{what}");
    }
}
