//! **Ops where several wedges of two solids stand on one line**, at fixed
//! seeds: a body of a wall and wedges with an edge on the wall's face, and a
//! tool with an edge on the same line. The wedges rest on the wall as solids
//! of their own, are united with it, or stand a few `ε` off the line. Each
//! result's volume is counted from the pieces' outlines alone.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Point2, Tol};
use std::collections::BTreeMap;
use sweep::test_support::{finished, prism_at};
use topo::{AtRestBody, BooleanError, BooleanResult, ContactRecords};

/// A convex outline, counterclockwise.
type Outline = Vec<(f64, f64)>;

/// Numbers in order from one seed.
struct Draw(u64);

impl Draw {
    fn within(&mut self, lo: f64, hi: f64) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        lo + (hi - lo) * (z >> 11) as f64 / (1_u64 << 53) as f64
    }
}

/// The wall `[-1.4, 1.6] × [-1.7, 0]`, its face `y = 0`.
fn wall() -> Outline {
    vec![(-1.4, -1.7), (1.6, -1.7), (1.6, 0.0), (-1.4, 0.0)]
}

/// The wedge from `lo` to `hi` degrees about the origin, less than half a
/// turn, its sides `0.7` long.
fn wedge(lo: f64, hi: f64) -> Outline {
    let at = |deg: f64| {
        let (sin, cos) = deg.to_radians().sin_cos();
        (0.7 * cos, 0.7 * sin)
    };
    vec![(0.0, 0.0), at(lo), at(hi)]
}

/// The area common to all of `outlines`.
fn common(outlines: &[&Outline]) -> f64 {
    let mut left = outlines[0].clone();
    for clip in &outlines[1..] {
        for k in 0..clip.len() {
            let ((ax, ay), (bx, by)) = (clip[k], clip[(k + 1) % clip.len()]);
            let side = |(x, y): (f64, f64)| (bx - ax) * (y - ay) - (by - ay) * (x - ax);
            let mut kept = Vec::new();
            for i in 0..left.len() {
                let (p, q) = (left[i], left[(i + 1) % left.len()]);
                let (sp, sq) = (side(p), side(q));
                if sp >= 0.0 {
                    kept.push(p);
                }
                if (sp > 0.0 && sq < 0.0) || (sp < 0.0 && sq > 0.0) {
                    let t = sp / (sp - sq);
                    kept.push((p.0 + t * (q.0 - p.0), p.1 + t * (q.1 - p.1)));
                }
            }
            left = kept;
        }
    }
    let twice: f64 = (0..left.len())
        .map(|i| {
            let ((ax, ay), (bx, by)) = (left[i], left[(i + 1) % left.len()]);
            ax * by - ay * bx
        })
        .sum();
    0.5 * twice
}

/// The area that any of `outlines` holds, by inclusion and exclusion.
fn union_area(outlines: &[&Outline]) -> f64 {
    (1..1_usize << outlines.len())
        .map(|set| {
            let of: Vec<&Outline> = (0..outlines.len())
                .filter(|i| set >> i & 1 == 1)
                .map(|i| outlines[i])
                .collect();
            let sign = if of.len() % 2 == 1 { 1.0 } else { -1.0 };
            sign * common(&of)
        })
        .sum()
}

/// `outline`'s prism from `z.0` to `z.1`.
fn upright(outline: &Outline, z: (f64, f64)) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let corners = outline.iter().map(|&(x, y)| (Point2::new(x, y), 0.0));
    finished(
        "a prism",
        prism_at(corners.collect(), z.0, z.1 - z.0, tol),
        tol,
    )
}

/// `outline`'s prism, one high.
fn prism(outline: &Outline) -> AtRestBody<f64> {
    upright(outline, (0.0, 1.0))
}

/// The heights a tool stands over, in turn: as the body's, or with one end or
/// both inside its walls, where the wall's face holds the line's end.
const HEIGHTS: [(f64, f64); 4] = [(0.0, 1.0), (0.3, 1.0), (0.0, 0.6), (0.3, 0.6)];

/// The prisms of `outlines` as solids of one body, their touches recorded.
fn at_rest(outlines: &[Outline]) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let mut body = prism(&outlines[0]).into_body();
    for outline in &outlines[1..] {
        topo::instance::graft_disjoint(&mut body, &prism(outline).into_body()).unwrap();
    }
    let groups: BTreeMap<_, u32> = body.solids().map(|(s, _)| s).zip(0..).collect();
    let recorded = topo::record_at_rest(
        &body,
        &ContactRecords::default(),
        |records| {
            let census = topo::validate_pseudomanifold(&body, records, tol);
            census.err().unwrap_or_default()
        },
        &|s| groups.get(&s).copied(),
        Band::linear(tol).unwrap(),
    );
    assert!(recorded.findings.is_empty(), "{:?}", recorded.findings);
    topo::finish(topo::Built::of(body).recording(recorded.records), tol).unwrap()
}

/// The prisms of `outlines`, united in order.
fn united(outlines: &[Outline]) -> AtRestBody<f64> {
    outlines[1..]
        .iter()
        .fold(prism(&outlines[0]), |body, outline| {
            match topo::union(&body, &prism(outline), Tol::witness()) {
                Ok(BooleanResult::Body(built)) => built.body.clone(),
                got => panic!("the body: {got:?}"),
            }
        })
}

/// What the ops of a table gave: how many built, and what is wrong.
#[derive(Default)]
struct Said {
    built: usize,
    wrong: Vec<String>,
}

impl Said {
    /// Asserts that nothing is wrong, and that `built` ops or more built.
    #[track_caller]
    fn holds(&self, built: usize) {
        assert!(self.wrong.is_empty(), "{}", self.wrong.join("\n"));
        assert!(self.built >= built, "{} built, of {built}", self.built);
    }
}

/// Whether an op may refuse so: a limit of the Boolean, or a reading in band,
/// and not a fault of the kernel's.
fn is_a_limit(refused: &BooleanError) -> bool {
    !matches!(
        refused,
        BooleanError::ClassificationInvariant { .. } | BooleanError::JoinDesync { .. }
    )
}

/// Runs each op on `body`, made of `pieces`, and `tool`: a body of its
/// closed-form volume, to `slack`, that the census passes where it is `held`
/// to one, or a limit ([`is_a_limit`]).
fn run(
    said: &mut Said,
    tag: &str,
    (body, pieces): (&AtRestBody<f64>, &[Outline]),
    (tool, z): (&Outline, (f64, f64)),
    (slack, held): (f64, bool),
) {
    let tol = Tol::witness();
    let solid = upright(tool, z);
    let of_body: Vec<&Outline> = pieces.iter().collect();
    let all: Vec<&Outline> = pieces.iter().chain([tool]).collect();
    let (whole, own, both) = (union_area(&of_body), common(&[tool]), union_area(&all));
    let high = z.1 - z.0;
    let (inside, outside) = (high * (whole + own - both), high * (both - whole));
    for (op, got, want) in [
        (
            "body ∪ tool",
            topo::union(body, &solid, tol),
            whole + outside,
        ),
        (
            "tool ∪ body",
            topo::union(&solid, body, tol),
            whole + outside,
        ),
        (
            "body ∖ tool",
            topo::subtract(body, &solid, tol),
            whole - inside,
        ),
        ("tool ∖ body", topo::subtract(&solid, body, tol), outside),
        ("body ∩ tool", topo::intersect(body, &solid, tol), inside),
        ("tool ∩ body", topo::intersect(&solid, body, tol), inside),
    ] {
        let wrong = match got {
            Err(refused) if is_a_limit(&refused) => continue,
            Ok(BooleanResult::Empty) if want.abs() <= slack => None,
            Ok(BooleanResult::Body(built)) => {
                let volume = topo::test_support::pinned_volume(tag, &built.body, tol).volume;
                let census = topo::validate_pseudomanifold(&built.body, built.contacts(), tol);
                ((volume - want).abs() > slack || held && census.is_err())
                    .then(|| format!("volume {volume} against {want}, census {census:?}"))
            }
            got => Some(format!("{got:?}, not {want}")),
        };
        said.built += usize::from(wrong.is_none());
        said.wrong
            .extend(wrong.map(|wrong| format!("{tag}, {op}: {wrong}")));
    }
}

/// Two bearings within `lo` to `hi` degrees, `15` to `150` apart.
fn bearings(draw: &mut Draw, lo: f64, hi: f64) -> (f64, f64) {
    loop {
        let (a, b) = (draw.within(lo, hi), draw.within(lo, hi));
        if (15.0..150.0).contains(&(b - a)) {
            return (a, b);
        }
    }
}

/// **A block that rests on its body's wall by a face, or by an edge, is read
/// with it**: two solids of one body, a tool about their line.
#[test]
fn a_wedge_at_rest_on_a_wall_meets_a_tool_on_its_line() {
    let mut said = Said::default();
    for seed in 0..24 {
        let mut draw = Draw(seed);
        let (lo, hi) = bearings(&mut draw, 0.0, 180.0);
        let lo = if seed % 3 == 2 { lo } else { 0.0 };
        let pieces = [wall(), wedge(lo, hi)];
        let from = draw.within(0.0, 360.0);
        let (a, b) = bearings(&mut draw, from, from + 180.0);
        let tag = format!("seed {seed}: {lo} to {hi}, tool {a} to {b}");
        let body = at_rest(&pieces);
        run(
            &mut said,
            &tag,
            (&body, &pieces),
            (&wedge(a, b), HEIGHTS[seed as usize % 4]),
            (1e-9, true),
        );
    }
    said.holds(1000);
}

/// **Two wedges united with a wall at one line meet a tool there**, which can
/// cut both and leave its edge as an edge of each.
#[test]
fn two_wedges_on_a_wall_meet_a_tool_on_their_line() {
    let mut said = Said::default();
    for seed in 0..16 {
        let mut draw = Draw(100 + seed);
        let split = draw.within(60.0, 120.0);
        let (a, b) = (
            draw.within(5.0, 0.5 * split),
            draw.within(0.6, 0.95) * split,
        );
        let (c, d) = (
            draw.within(split, split + 20.0),
            draw.within(split + 30.0, 175.0),
        );
        let pieces = [wall(), wedge(a, b), wedge(c, d)];
        let from = draw.within(0.0, 360.0);
        let (e, f) = bearings(&mut draw, from, from + 180.0);
        let tag = format!("seed {seed}: {a} to {b}, {c} to {d}, tool {e} to {f}");
        let body = united(&pieces);
        run(
            &mut said,
            &tag,
            (&body, &pieces),
            (&wedge(e, f), HEIGHTS[seed as usize % 4]),
            (1e-9, true),
        );
    }
    // A tool that crosses both wedges, its edge left in each.
    let pieces = [wall(), wedge(20.0, 60.0), wedge(100.0, 160.0)];
    let tag = "a tool across both";
    let tool = wedge(40.0, 130.0);
    run(
        &mut said,
        tag,
        (&united(&pieces), &pieces),
        (&tool, HEIGHTS[0]),
        (1e-9, true),
    );
    said.holds(1000);
}

/// **A tool a little off the line, from a fraction of `ε` to a thousand, gives
/// its volume or refuses**, and is no kernel fault. The census is not asked: it
/// leaves a sliver as thin as the shift undecided.
#[test]
fn a_tool_shifted_off_the_line_builds_or_refuses_in_band() {
    let eps = Tol::witness().eps();
    let mut said = Said::default();
    for (k, shift) in [0.3, 0.9, 3.0, 1000.0].into_iter().enumerate() {
        for seed in 0..5 {
            let mut draw = Draw(1000 * (k as u64 + 1) + seed);
            let (lo, hi) = bearings(&mut draw, 5.0, 175.0);
            let pieces = [wall(), wedge(lo, hi)];
            let from = draw.within(0.0, 360.0);
            let (a, b) = bearings(&mut draw, from, from + 180.0);
            let (sin, cos) = draw.within(0.0, core::f64::consts::TAU).sin_cos();
            let (dx, dy) = (shift * eps * cos, shift * eps * sin);
            let tool = wedge(a, b).iter().map(|&(x, y)| (x + dx, y + dy)).collect();
            let tag = format!("{shift} ε, seed {seed}: {lo} to {hi}, tool {a} to {b}");
            let slack = 1e-9 + 10.0 * shift * eps;
            run(
                &mut said,
                &tag,
                (&united(&pieces), &pieces),
                (&tool, HEIGHTS[seed as usize % 4]),
                (slack, false),
            );
        }
    }
    said.holds(1000);
}
