//! **A line against a screw's wall, read by its flat section and whole**
//! (`super::line_patch`): the crossings that the section's parts give are
//! the ones that the walk of every turn gives, and what the section drops
//! stands off the line.

#![allow(clippy::panic, clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;

use geom::surfaces::screw::general_routes_of;
use geom::surfaces::screw_fit::{fit_section, turn_spans, wall};
use geom::{Curve3, Frame, Screw, Surface, SweptByScrew};
use geom_core::{Band, Interval, Point3, Tol, UnitVec3, Vec3};
use test_utils::fuzz::{self, Rng};

test_utils::gated_to![
    "crates/geom/src/surfaces/screw.rs",
    "crates/geom/src/surfaces/screw_fit.rs",
    "crates/geom/src/surfaces/screw_fit/",
    "crates/geom-brep/src/curve_face/",
    "crates/geom-brep/src/pcurve_cache/spline_incidence.rs",
    "crates/geom-core/src/interval.rs",
    "crates/geom-core/src/k_stats.rs",
    "crates/geom-core/src/predicate.rs",
    "crates/geom-core/src/spline/",
];

use geom_brep::curve_face::line_patch::{
    Measure, PatchCrossing, PatchRefusal, Unread, read_measured, read_on_measured,
};

/// A unit vector, evenly over the sphere.
fn any_way(rng: &mut Rng) -> Vec3<f64> {
    let z = rng.range(-1.0, 1.0);
    let turn = rng.range(0.0, core::f64::consts::TAU);
    let across = (1.0 - z * z).sqrt();
    Vec3::new(across * turn.cos(), across * turn.sin(), z)
}

/// A wall of `turns` turns of a screw of either hand about any axis: a
/// flank or a crest beside the axis' plane, an arc of a wire, or a segment
/// square to the axis that may cross it.
pub(crate) fn any_wall(rng: &mut Rng, turns: f64) -> (Surface<f64>, SweptByScrew<f64>) {
    let axis = any_way(rng);
    let (out, _) = axis.orthonormal_basis();
    let place = Point3::origin() + any_way(rng) * rng.range(0.0, 0.05);
    let frame = Frame::new(place, axis, out);
    let hand = if rng.below(2) == 0 { 1.0 } else { -1.0 };
    let climb = hand * rng.log_uniform(5.0e-4, 5.0e-3);
    let screw = Screw { frame, climb };
    let far = rng.log_uniform(1.0e-3, 1.0e-2);
    let line = |a: (f64, f64, f64), b: (f64, f64, f64)| {
        let (a, b) = (frame.at_local(a), frame.at_local(b));
        let d = b - a;
        (Curve3::line(a, UnitVec3::along(d)), (0.0, d.norm()))
    };
    let size = climb.abs() * rng.range(0.1, 0.45);
    let (curve, span) = match rng.below(5) {
        0 => line((far, 0.0, 0.0), (far - size, 0.0, size * 0.6)),
        1 => line((far, 0.0, 0.0), (far, 0.0, size)),
        2 => line((-0.3 * far, 0.2 * far, 0.0), (far, 0.2 * far, 0.0)),
        kind => {
            let at = Point3::origin() + (frame.at_local((far, 0.0, 0.0)) - Point3::origin());
            let across = if kind == 3 { frame.v_ref() } else { axis };
            let from = rng.range(0.0, 3.0);
            (
                Curve3::circle(
                    at,
                    across,
                    geom_core::Size::fixture(size.min(0.4 * far)),
                    frame.u_ref(),
                ),
                (from, from + rng.range(0.5, 3.0)),
            )
        }
    };
    walled(screw, curve, span, turns)
}

/// The wall that `curve` leaves over `turns` turns of `screw`.
fn walled(
    screw: Screw<f64>,
    curve: Curve3<f64>,
    span: (f64, f64),
    turns: f64,
) -> (Surface<f64>, SweptByScrew<f64>) {
    let s = SweptByScrew {
        screw,
        curve,
        span,
        rise: screw.climb.abs() * turns,
    };
    let tol = Tol::witness();
    let section = fit_section(&s, tol).expect("the section fits");
    let spans = turn_spans(&s.screw, s.rise, section.reach(), tol).expect("the turn fits");
    let spec = wall(&s, &section, spans).expect("the net stands");
    let surface = Surface::Approx(Arc::new(geom::ApproxSurface::new(spec)));
    (surface, s)
}

/// A line of any way, or aimed at the wall across it, along its flank, or
/// nearly along the axis.
fn any_line(rng: &mut Rng, surface: &Surface<f64>, s: &SweptByScrew<f64>) -> geom::Line<f64> {
    let chart = surface.spline_chart().unwrap();
    let (_, end) = chart.knot_values_v().domain();
    let (u, v) = (rng.range(0.0, 1.0), rng.range(0.0, end));
    let jet = chart.ders(u, v);
    let mix = |a: Vec3<f64>, by: f64, rng: &mut Rng| a.normalize() + any_way(rng) * by;
    let axis = s.screw.frame.axis();
    let dir = match rng.below(6) {
        0 | 1 => any_way(rng),
        2 => jet.du.cross(jet.dv),
        3 => mix(axis, 0.2, rng),
        4 => mix(axis, 1.0e-3, rng),
        _ => {
            let along = jet.du.normalize() * rng.range(-1.0, 1.0)
                + jet.dv.normalize() * rng.range(-1.0, 1.0);
            let by = rng.log_uniform(1.0e-3, 1.0);
            mix(along, by, rng)
        }
    };
    geom::Line {
        origin: jet.point + any_way(rng) * rng.log_uniform(1.0e-9, 1.0e-3),
        dir: UnitVec3::along(dir),
    }
}

fn found(read: &Result<Vec<PatchCrossing<f64>>, PatchRefusal<f64>>) -> Vec<(f64, geom_core::Sign)> {
    let all = match read {
        Ok(found) | Err(PatchRefusal::Stretches { found, .. }) => found.as_slice(),
        Err(PatchRefusal::Whole(_)) => &[],
    };
    let mut out: Vec<_> = all
        .iter()
        .map(|c| {
            let (lo, hi) = c.advance.ends();
            (0.5 * (lo + hi), c.incidence)
        })
        .collect();
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    out
}

/// **Where the line meets the chart in `rect`, by Newton's method** from
/// `(u, v)`, each step held to it: the line's parameter there and the side
/// that it crosses to, with no part of the reading's own arithmetic.
fn solved(
    line: &geom::Line<f64>,
    chart: &geom::NurbsSurface<f64>,
    [u0, u1, v0, v1]: [f64; 4],
    (mut u, mut v): (f64, f64),
) -> Option<(f64, f64)> {
    let (o, d) = (line.origin, line.dir.get());
    for _ in 0..40 {
        let jet = chart.ders(u, v);
        let det = d.dot(jet.du.cross(jet.dv));
        let off = o - jet.point;
        u = (u + d.dot(off.cross(jet.dv)) / det).clamp(u0, u1);
        v = (v + d.dot(jet.du.cross(off)) / det).clamp(v0, v1);
    }
    let jet = chart.ders(u, v);
    let t = (jet.point - o).dot(d);
    let met = (o + d * t - jet.point).norm() < 1.0e-14;
    met.then(|| (t, d.dot(jet.du.cross(jet.dv))))
}

/// Every meeting that Newton's method finds is one of the reading's
/// crossings, on the side that it says, or in a stretch that it did not
/// read; and every crossing is one of those.
fn meets_what_newton_does(
    line: &geom::Line<f64>,
    span: (f64, f64),
    surface: &Surface<f64>,
    band: Band,
    read: &Result<Vec<PatchCrossing<f64>>, PatchRefusal<f64>>,
) -> Result<usize, String> {
    let chart = surface.spline_chart().unwrap();
    let (crossings, unread) = match read {
        Ok(found) => (found.as_slice(), [].as_slice()),
        Err(PatchRefusal::Stretches { found, unread }) => (found.as_slice(), unread.as_slice()),
        Err(PatchRefusal::Whole(_)) => return Ok(0),
    };
    let near = kept(line, span, surface, band.escalate());
    let ku = chart.knot_values_u().breakpoint_values().unwrap();
    let kv = chart.knot_values_v().breakpoint_values().unwrap();
    let across = |(a, b): (f64, f64)| [0.1, 0.5, 0.9].map(|x| a + (b - a) * x);
    let whole = [ku[0], ku[ku.len() - 1], kv[0], kv[kv.len() - 1]];
    let mut met: Vec<(f64, f64)> = Vec::new();
    for &(i, j) in &near {
        for u in across((ku[i], ku[i + 1])) {
            for v in across((kv[j], kv[j + 1])) {
                met.extend(solved(line, chart, whole, (u, v)));
            }
        }
    }
    for c in crossings {
        let [u0, u1, v0, v1] = c.rect;
        // A line that grazes the wall throws a step from far off out to the
        // rectangle's side and back, so some start is near the crossing.
        for u in (0..8).map(|k| u0 + (u1 - u0) * (f64::from(k) + 0.5) / 8.0) {
            for v in (0..8).map(|k| v0 + (v1 - v0) * (f64::from(k) + 0.5) / 8.0) {
                met.extend(solved(line, chart, c.rect, (u, v)));
            }
        }
    }
    let gap = 2.0 * band.escalate();
    let at = |t: f64, c: &PatchCrossing<f64>| {
        let (lo, hi) = c.advance.ends();
        lo - gap <= t && t <= hi + gap
    };
    let says = |side: f64, c: &PatchCrossing<f64>| {
        (side > 0.0) == (c.incidence == geom_core::Sign::Positive)
    };
    for &(t, side) in &met {
        let inside = span.0 + gap < t && t < span.1 - gap;
        let held = crossings.iter().any(|c| at(t, c) && says(side, c))
            || unread
                .iter()
                .any(|s| s.window.0 - gap <= t && t <= s.window.1 + gap);
        if inside && !held {
            return Err(format!("the meeting at {t:e} is not read"));
        }
    }
    for c in crossings {
        if !met.iter().any(|&(t, side)| at(t, c) && says(side, c)) {
            return Err(format!("nothing is met at {c:?}"));
        }
    }
    Ok(met.len())
}

/// Whether each of `a` lies along the line beside one of `b`. How many
/// regions a graze is cut into turns on the last bit of a cell's points,
/// which the two cuts round apart.
fn alongside(a: &[Unread<f64>], b: &[Unread<f64>], band: Band) -> bool {
    let gap = band.escalate();
    a.iter().all(|a| {
        b.iter()
            .any(|b| a.window.0 - gap <= b.window.1 && b.window.0 - gap <= a.window.1)
    })
}

/// The parts of the chart, as places along `u` and `v`, that the section
/// keeps for `line`.
fn kept(
    line: &geom::Line<f64>,
    over: (f64, f64),
    surface: &Surface<f64>,
    within: f64,
) -> Vec<(usize, usize)> {
    let net = surface.approx().unwrap().screw_net().unwrap();
    let point = |x: f64| Interval::from_bounds(x, x);
    let line = (line.origin.map(point), line.dir.get().map(point));
    net.near_line(line, over, within).expect("finite")
}

/// Whether a stretch that the section's walk does not have is one of a part
/// that the section left out: such a part passes the stretch, and no point
/// of one there is within the band of the line.
fn left_out(
    stretch: &Unread<f64>,
    line: &geom::Line<f64>,
    over: (f64, f64),
    surface: &Surface<f64>,
    band: Band,
) -> bool {
    let chart = surface.spline_chart().unwrap();
    let kept = kept(line, over, surface, band.escalate());
    let ku = chart.knot_values_u().breakpoint_values().unwrap();
    let kv = chart.knot_values_v().breakpoint_values().unwrap();
    let (o, d) = (line.origin, line.dir.get());
    let mut passes = false;
    for i in 0..ku.len() - 1 {
        for j in 0..kv.len() - 1 {
            if kept.binary_search(&(i, j)).is_ok() {
                continue;
            }
            let at = |(a, b): (f64, f64), k: u32| a + (b - a) * f64::from(k) / 24.0;
            let feet: Vec<(f64, f64)> = (0..=24)
                .flat_map(|a| (0..=24).map(move |b| (a, b)))
                .map(|(a, b)| {
                    let p = chart.eval(at((ku[i], ku[i + 1]), a), at((kv[j], kv[j + 1]), b));
                    let t = (p - o).dot(d);
                    (t, (p - (o + d * t.clamp(over.0, over.1))).norm())
                })
                .collect();
            let (lo, hi) = feet
                .iter()
                .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), (t, _)| {
                    (lo.min(*t), hi.max(*t))
                });
            passes |= lo <= stretch.window.1 && stretch.window.0 <= hi;
            if feet.iter().any(|(_, off)| *off <= band.escalate()) {
                return false;
            }
        }
    }
    passes
}

/// What a sweep of lines read.
#[derive(Default, Debug)]
struct Read {
    met: usize,
    crossed: usize,
    left_out: usize,
    whole: Measure,
    near: Measure,
}

/// One line read by the section and over every turn. Every crossing that
/// the walk of every turn finds, the section finds, on the same side; what
/// the section finds Newton's method does; and a stretch that the section
/// leaves out is one of a part that stands further than the band from the
/// line, which the longer walk may stop on before it shows it clear.
fn read_both(
    line: &geom::Line<f64>,
    span: (f64, f64),
    eps: f64,
    (surface, s): &(Surface<f64>, SweptByScrew<f64>),
    read: &mut Read,
) {
    let chart = surface.spline_chart().unwrap();
    let band = Band::linear_at(Tol::witness(), eps).unwrap();
    let every = read_measured(line, span, chart, band, &mut read.whole);
    let (own, general) =
        general_routes_of(|| read_on_measured(line, span, surface, band, &mut read.near));
    assert!(general.is_empty(), "the section answers: {general:?}");
    let what = || {
        format!(
            "{line:?} over {span:?} at {eps:e} against {s:?}: {every:?} for {own:?}; {}",
            fuzz::replay()
        )
    };
    read.met += meets_what_newton_does(line, span, surface, band, &own)
        .unwrap_or_else(|e| panic!("{e}: {}", what()));
    let unread = |read: &Result<_, PatchRefusal<f64>>| match read {
        Err(PatchRefusal::Stretches { unread, .. }) => Some(unread.clone()),
        Err(PatchRefusal::Whole(_)) => None,
        Ok::<Vec<PatchCrossing<f64>>, _>(_) => Some(Vec::new()),
    };
    // A walk of every turn that runs out of cells says nothing to hold the
    // section to.
    let Some(every_unread) = unread(&every) else {
        return;
    };
    let own_unread = unread(&own).unwrap_or_else(|| panic!("refused whole: {}", what()));
    assert!(alongside(&own_unread, &every_unread, band), "{}", what());
    for stretch in &every_unread {
        if !alongside(core::slice::from_ref(stretch), &own_unread, band) {
            let over = (
                span.0 - 2.0 * band.escalate(),
                span.1 + 2.0 * band.escalate(),
            );
            assert!(
                left_out(stretch, line, over, surface, band),
                "{stretch:?} is not told: {}",
                what()
            );
            read.left_out += 1;
        }
    }
    let (a, b) = (found(&every), found(&own));
    read.crossed += a.len();
    assert!(
        a.iter().all(|a| b
            .iter()
            .any(|b| a.1 == b.1 && (a.0 - b.0).abs() <= band.escalate())),
        "{}",
        what()
    );
}

/// `walls` walls and a dozen lines at each, all drawn, those that `asks`
/// picks read.
fn sweep(rng: &mut Rng, walls: usize, asks: impl Fn(usize) -> bool) -> Read {
    let mut read = Read::default();
    for wall in 0..walls {
        let turns = rng.range(0.4, 5.0);
        let wall_of = any_wall(rng, turns);
        for k in 0..12 {
            let line = any_line(rng, &wall_of.0, &wall_of.1);
            let eps = [1.0e-6, 1.0e-9, 1.37e-12][rng.below(3)];
            let span = (rng.range(-0.03, 0.0), rng.range(0.0, 0.03));
            if asks(12 * wall + k) {
                read_both(&line, span, eps, &wall_of, &mut read);
            }
        }
    }
    read
}

/// *Red where* the section drops a part that the line crosses, a part's own
/// cell is not the chart's, or a region is taken for one-to-one that is
/// not.
#[test]
fn the_section_reads_what_the_walk_of_every_turn_does() {
    let read = sweep(&mut fuzz::start(A_LINE), fuzz::scaled(24), |_| true);
    assert!(read.crossed > 0 && read.met > 0, "no line crossed a wall");
    println!("{read:?}");
}

/// The label of [`the_section_reads_what_the_walk_of_every_turn_does`]'s
/// stream.
const A_LINE: &str = "a line against a screw's wall";

/// **A draw of [`the_section_reads_what_the_walk_of_every_turn_does`] that
/// meets nothing where the walk crosses a patch**, pinned red at the 1e-6 row,
/// the one the stream draws this line at (the line is read at the least ε,
/// which the sweep draws): on seed
/// `0xc98f414877de00c1` a line's walk crosses a patch and the section meets
/// nothing there
/// (`work/finethread/a-screw-walls-section-meets-nothing-where-the-walk-crosses-a-patch.md`).
/// The random row meets it only on that seed.
#[test]
fn the_section_reads_what_the_walk_of_every_turn_does_on_a_found_seed() {
    test_utils::pinned_red::row(
        Tol::witness().eps(),
        &[1e-6],
        "a line's section against a screw's wall",
        &[
            "nothing is met at PatchCrossing",
            "Line { origin: Point3 { x: 0.014425572120368012, y: -0.0011935779869267386",
        ],
        || {
            sweep(
                &mut fuzz::pinned_sweep(A_LINE, 0xc98f_4148_77de_00c1),
                fuzz::scaled(24),
                |_| true,
            );
        },
    );
}

/// Two lines that the sweep has drawn. On one, the walk of every turn stops
/// on a stretch of a part that the section leaves out. The other grazes a
/// round wall, where Newton's method finds the crossing from a start near it
/// and from no other.
#[test]
fn a_stretch_of_a_part_that_stands_off_the_line_is_not_the_sections() {
    let one = |stream: u64, line: usize| {
        let mut rng = Rng::from_seed(stream);
        sweep(&mut rng, line / 12 + 1, |k| k == line)
    };
    let (off, grazing) = (
        one(0x7f4f_7720_e363_05a6, 30),
        one(0x7f4f_7720_e363_0183, 94),
    );
    if Tol::witness().eps() == 1.0e-9 {
        assert_eq!((off.left_out, grazing.crossed), (1, 1));
    } else {
        test_utils::vacuity::stood_down(
            "a wall is fitted at the run's tolerance",
            "that these two lines meet the walls that they were drawn against",
        );
    }
}

/// Lines from inside a rod out through its thread, at the coarsest
/// tolerance that a body is built at: the wall's two directions meet at
/// about the angle that it climbs at, so a region is shown one-to-one while
/// it is still wider than the band only by its partials turning together,
/// and one beside the line is told clear of it early only by its own planes
/// through the line. *Red where* either test goes: without the first no
/// crossing is found, and without the second about twice the regions are
/// read. One line may cost twenty times another, so the bound is on what
/// 60 of them cost together: 3,100 to 6,500 regions over 30 seeds, and at
/// this row's own seed 12,000 without the second.
#[test]
fn a_line_out_through_a_thread_is_read_in_few_regions() {
    let mut rng = fuzz::pinned("a line out through a thread", 5);
    let frame = Frame::new(
        Point3::origin(),
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
    );
    let screw = Screw {
        frame,
        climb: 1.0e-3,
    };
    let (a, b) = (
        frame.at_local((3.0e-3, 0.0, 1.25e-4)),
        frame.at_local((2.458_734_123e-3, 0.0, 4.375e-4)),
    );
    let flank = Curve3::line(a, UnitVec3::along(b - a));
    let (surface, _) = walled(screw, flank, (0.0, (b - a).norm()), 40.0);
    let band = Band::linear_at(Tol::witness(), 1.0e-6).unwrap();
    let (mut crossed, mut cost) = (0, Measure::default());
    for k in 0..60 {
        let (lean, turn) = (
            10.0_f64.to_radians(),
            rng.range(0.0, core::f64::consts::TAU),
        );
        let line = geom::Line {
            origin: Point3::new(
                rng.range(0.0, 0.02),
                rng.range(-1.0e-3, 1.0e-3),
                rng.range(-1.0e-3, 1.0e-3),
            ),
            dir: UnitVec3::along(Vec3::new(
                lean.cos(),
                lean.sin() * turn.cos(),
                lean.sin() * turn.sin(),
            )),
        };
        let read = read_on_measured(&line, (0.0, 0.1), &surface, band, &mut cost);
        if k < 12 {
            meets_what_newton_does(&line, (0.0, 0.1), &surface, band, &read)
                .unwrap_or_else(|e| panic!("{e}: {line:?}"));
        }
        crossed += found(&read).len();
    }
    if Tol::witness().eps() < 1.0e-9 {
        test_utils::vacuity::stood_down(
            "a wall fitted so close has cells narrower than this band",
            "how many crossings are told, and in how many regions",
        );
        return;
    }
    assert!(crossed >= 150, "{crossed} crossings");
    assert!(cost.visits <= 8_000, "{cost:?}");
}

/// *Red where* a wall read whole does not say so.
#[test]
fn a_wall_whose_section_does_not_answer_is_read_whole_and_says_so() {
    let mut rng = fuzz::pinned("a line with no end", 3);
    let (surface, s) = any_wall(&mut rng, 2.0);
    let chart = surface.spline_chart().unwrap();
    let line = any_line(&mut rng, &surface, &s);
    let band = Band::linear_at(Tol::witness(), 1.0e-9).unwrap();
    let span = (-0.03, f64::INFINITY);
    let (own, general) = general_routes_of(|| {
        read_on_measured(&line, span, &surface, band, &mut Measure::default())
    });
    assert_eq!(general, ["a line across a face"]);
    let every = read_measured(&line, span, chart, band, &mut Measure::default());
    assert_eq!(found(&own), found(&every));
}

/// *Red where* a part that the section drops comes within what it was
/// asked for of the line, on the stored net.
#[test]
fn what_the_section_drops_stands_off_the_line() {
    let mut rng = fuzz::start("the parts a line is dropped from");
    let point = |x: f64| Interval::from_bounds(x, x);
    for _ in 0..fuzz::scaled(24) {
        let turns = rng.range(0.4, 5.0);
        let (surface, s) = any_wall(&mut rng, turns);
        let chart = surface.spline_chart().unwrap();
        let net = surface.approx().unwrap().screw_net().unwrap();
        let (ku, kv) = (
            chart.knot_values_u().breakpoint_values().unwrap(),
            chart.knot_values_v().breakpoint_values().unwrap(),
        );
        for _ in 0..8 {
            let line = any_line(&mut rng, &surface, &s);
            let (o, d) = (line.origin, line.dir.get());
            let over = (rng.range(-0.03, 0.0), rng.range(0.0, 0.03));
            let within = rng.log_uniform(1.0e-9, 1.0e-3);
            let near = net
                .near_line((o.map(point), d.map(point)), over, within)
                .expect("finite");
            for i in 0..ku.len() - 1 {
                for j in 0..kv.len() - 1 {
                    if near.binary_search(&(i, j)).is_ok() {
                        continue;
                    }
                    for _ in 0..3 {
                        let p =
                            chart.eval(rng.range(ku[i], ku[i + 1]), rng.range(kv[j], kv[j + 1]));
                        let t = (p - o).dot(d).clamp(over.0, over.1);
                        let off = (p - (o + d * t)).norm();
                        assert!(
                            off > within,
                            "part ({i}, {j}) at {off:e} of {line:?} over {over:?}, {within:e} asked, on {s:?}"
                        );
                    }
                }
            }
        }
    }
}

/// A wall drawn wider than [`any_wall`] draws one: a climb from a hundredth
/// of the radius to thirty times it, up to forty turns, up to a hundred
/// metres from the origin.
fn any_reach(rng: &mut Rng) -> Option<(Surface<f64>, SweptByScrew<f64>, f64)> {
    let turns = [rng.range(0.05, 1.0), rng.range(1.0, 6.0), 40.0][rng.below(3)];
    let off = [0.0, 0.05, 1.0, 100.0][rng.below(4)];
    let axis = any_way(rng);
    let (out, _) = axis.orthonormal_basis();
    let frame = Frame::new(Point3::origin() + any_way(rng) * off, axis, out);
    let hand = if rng.below(2) == 0 { 1.0 } else { -1.0 };
    let far = rng.log_uniform(5.0e-4, 5.0e-2);
    let climb = hand * far * rng.log_uniform(1.0e-2, 30.0);
    let screw = Screw { frame, climb };
    let line = |a: (f64, f64, f64), b: (f64, f64, f64)| {
        let (a, b) = (frame.at_local(a), frame.at_local(b));
        let d = b - a;
        (Curve3::line(a, UnitVec3::along(d)), (0.0, d.norm()))
    };
    let size = (climb.abs() * rng.range(0.1, 0.45)).min(0.8 * far);
    let (curve, span) = match rng.below(5) {
        0 => line((far, 0.0, 0.0), (far - size, 0.0, size * 0.6)),
        1 => line((far, 0.0, 0.0), (far, 0.0, size)),
        2 => line((-0.3 * far, 0.2 * far, 0.0), (far, 0.2 * far, 0.0)),
        3 => line((-far, 0.0, 0.0), (0.7 * far, 0.0, 0.0)),
        _ => {
            let from = rng.range(0.0, 3.0);
            let across = if rng.below(2) == 0 {
                frame.v_ref()
            } else {
                axis
            };
            let radius = geom_core::Size::fixture(size.min(0.4 * far));
            let at = frame.at_local((far, 0.0, 0.0));
            (
                Curve3::circle(at, across, radius, frame.u_ref()),
                (from, from + rng.range(0.5, 3.0)),
            )
        }
    };
    let s = SweptByScrew {
        screw,
        curve,
        span,
        rise: climb.abs() * turns,
    };
    // A draw that no fit is made of says nothing of a line against one.
    let tol = Tol::witness();
    let section = fit_section(&s, tol).ok()?;
    let spans = turn_spans(&s.screw, s.rise, section.reach(), tol).ok()?;
    let spec = wall(&s, &section, spans).ok()?;
    let surface = Surface::Approx(Arc::new(geom::ApproxSurface::new(spec)));
    Some((surface, s, off))
}

/// **A part that a line comes within reach of is listed**: a line put a
/// millionth nearer than what is asked to a point of the wall, a corner, an
/// edge or the inside of a part, off it along the wall's normal, the axis,
/// out from the axis or any way, its stretch ending at the point's foot or
/// running past it. *Red where* a part's reach leaves out how far the
/// turned section's hull comes in or goes out past its poles, or the half
/// of the climb over a span; or a stretch is read as ending short.
#[test]
fn a_part_that_a_line_comes_near_is_listed() {
    let mut rng = fuzz::start("a line at the reach of a part");
    let (mut walls, mut few) = (0, 0);
    let mut asked = 0;
    while walls < fuzz::scaled(60) {
        let Some((surface, s, off)) = any_reach(&mut rng) else {
            continue;
        };
        walls += 1;
        let chart = surface.spline_chart().unwrap();
        let ku = chart.knot_values_u().breakpoint_values().unwrap();
        let kv = chart.knot_values_v().breakpoint_values().unwrap();
        for _ in 0..400 {
            let last = kv.len() - 2;
            let (i, j) = (
                rng.below(ku.len() - 1),
                [0, last, rng.below(last + 1)][rng.below(3)],
            );
            let mut place = |a: f64, b: f64| match rng.below(4) {
                0 => a,
                1 => b,
                _ => rng.range(a, b),
            };
            let (u, v) = (place(ku[i], ku[i + 1]), place(kv[j], kv[j + 1]));
            let jet = chart.ders(u, v);
            let (p, axis) = (jet.point, s.screw.frame.axis());
            let out = p - s.screw.frame.origin();
            let mixed = |rng: &mut Rng| {
                jet.du.normalize() * rng.range(-1.0, 1.0)
                    + jet.dv.normalize() * rng.range(-1.0, 1.0)
            };
            let d = match rng.below(7) {
                0 => any_way(&mut rng),
                1 => axis,
                2 => axis + any_way(&mut rng) * rng.log_uniform(1.0e-9, 1.0e-2),
                3 => jet.dv,
                4 => jet.du,
                5 => axis.cross(out),
                _ => mixed(&mut rng).normalize() + any_way(&mut rng) * rng.log_uniform(1.0e-6, 1.0),
            }
            .normalize();
            let n = match rng.below(4) {
                0 => jet.du.cross(jet.dv).normalize(),
                1 => axis,
                2 => axis.cross(axis.cross(out)),
                _ => any_way(&mut rng),
            } * [1.0, -1.0][rng.below(2)];
            let n = n - d * n.dot(d);
            if n.norm() <= 1.0e-9 {
                continue;
            }
            let n = n.normalize();
            // About an axis far off, `f64` holds the point to less.
            let within = rng.log_uniform(1.0e-11, 1.0e-3).max(off * 1.0e-12);
            let hair = 1.0e-6 + off * 1.0e-14 / within;
            let t = rng.range(-0.05, 0.05);
            // The end of the stretch, short of the foot by a share of what
            // is asked.
            let short = [0.0, 0.0, 0.6][rng.below(3)];
            let reach = within * (1.0 - hair) * (1.0_f64 - short * short).sqrt();
            let gap = within * (1.0 - hair) * short;
            let origin = p + n * reach - d * t;
            let long = rng.log_uniform(1.0e-9, 0.1);
            let over = match rng.below(3) {
                0 => (t + gap, t + gap + long),
                1 => (t - gap - long, t - gap),
                _ => (t - long, t + long),
            };
            let line = geom::Line {
                origin,
                dir: UnitVec3::along(d),
            };
            let near = kept(&line, over, &surface, within);
            asked += 1;
            few += usize::from(near.len() * 20 < (ku.len() - 1) * (kv.len() - 1));
            assert!(
                near.binary_search(&(i, j)).is_ok(),
                "part ({i}, {j}) is left out at ({u}, {v}), {within:e} asked of {line:?} \
                 over {over:?} against {s:?}; {}",
                fuzz::replay()
            );
        }
    }
    println!("{asked} asked, under a twentieth listed of {few}");
}
