//! **A near run's pieces and its low end against sampled points**, over
//! random carriers of every curved kind, and that a cut never lowers it.

test_utils::gated_to![
    "crates/geom-brep/src/extent/near_run.rs",
    "crates/geom-brep/src/extent/locus_fuzz.rs",
    "crates/geom/src/cover.rs",
    "crates/geom/src/cover/",
    "crates/geom/src/curves.rs",
    "crates/geom/src/curves/",
    "crates/geom-core/src/spline/",
    "crates/geom-core/src/interval.rs",
    "crates/geom-core/src/linalg/unit_vec.rs",
];

use geom_core::Interval;
use geom_core::test_support::RawEnds as _;
use test_utils::fuzz::{self, Rng};

use super::rows::{cut_to_the_floor, held, is_bare, lifted, run_edge, shifted};
use super::*;

/// `q`'s distance from the segment `a..b`.
fn off_segment(q: Point3<f64>, a: Point3<f64>, b: Point3<f64>) -> f64 {
    let (d, w) = (b - a, q - a);
    let t = if d.dot(d) > 0.0 {
        (w.dot(d) / d.dot(d)).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (w - d * t).norm()
}

/// The carrier of `trial`'s kind and place (at the origin, or a hundred
/// units out) and a stretch of its edge, from a millionth of it to all of
/// it. `None` where the draw builds none.
fn stretch(r: &mut Rng, trial: usize) -> Option<(Curve3<f64>, (f64, f64))> {
    let (c, (a, b)) = super::super::locus_fuzz::carrier(r, trial % 5)?;
    let (a, b) = (a.min(b), a.max(b));
    let out = if (trial / 5).is_multiple_of(2) {
        0.0
    } else {
        100.0
    };
    let c = shifted(&c, Vec3::new(out, -out, out));
    let length = (b - a) * r.log_uniform(1e-6, 1.0);
    let start = a + (b - a - length) * r.unit();
    let end = (start + length).min(b);
    (start < end).then_some((c, (start, end)))
}

/// **Every piece lies within its bulge of its segment, and no low end
/// is past a sampled distance**, at `Interval`, over random carriers
/// of every curved kind (ellipses held at the centre and on the arc,
/// spiric ovals, rational splines, periodic loops), at the origin and
/// a hundred units out, over pieces from a millionth of the edge to
/// all of it, a turn and more among them:
/// - **the piece**: its points, sampled, stand no farther from the
///   segment than its bulge. With the piece's ends given as boxes, a
///   member's points stand so from that member's own chord, wherever
///   the piece runs one way;
/// - **the low end**, whole and after each of a few cuts: no more than
///   the least distance between sampled points of the two edges.
///
/// No slack is given: each bound encloses the operations the sampling
/// rounds in, so it stands past the sampled value by its own width.
///
/// Red where the run-on is dropped with no sign asked, and where the
/// bulge is dropped from a piece that runs one way.
#[test]
fn no_piece_leaves_its_bulge_and_no_low_end_passes_a_sampled_distance() {
    const SAMPLES: u32 = 48;
    let mut r = fuzz::start("near_run_pieces");
    let middle = |q: Point3<Interval>| q.map(|x| 0.5 * (x.lo() + x.hi()));
    let (mut one_way, mut run_on, mut members, mut lows) = ([0usize; 5], [0usize; 5], 0, 0);
    for trial in 0..fuzz::scaled(200) {
        let kind = trial % 5;
        let (ours, theirs, share) = (stretch(&mut r, trial), stretch(&mut r, trial), r.unit());
        let (Some((c, span)), Some((d, other))) = (ours, theirs) else {
            continue;
        };
        let between =
            |(a, b): (f64, f64), k: u32| (a + (b - a) * f64::from(k) / f64::from(SAMPLES)).min(b);
        let points = |c: &Curve3<f64>, span: (f64, f64)| -> Vec<Point3<f64>> {
            (0..=SAMPLES).map(|k| c.eval(between(span, k))).collect()
        };
        let ours = points(&c, span);
        let curve = lifted(&c);
        let piece = |(t0, t1): (Interval, Interval)| {
            let cover = curve.cover_over(ParamWindow::new(t0, t1)).ok();
            let chord = Chord::curved(&curve, (t0, t1), cover);
            let along = is_bare(&chord, &curve, (t0, t1));
            (chord, along)
        };
        let (chord, along) = piece(held(span));
        if let Some(bulge) = chord.bulge {
            let (a, b) = (middle(chord.a), middle(chord.b));
            let count = if along { &mut one_way } else { &mut run_on };
            count[kind] += 1;
            for q in &ours {
                let off = off_segment(*q, a, b);
                assert!(
                    off <= bulge.hi(),
                    "trial {trial}, {c:?} over {span:?}, one way {along}: {off:e} off the \
                     segment under a bulge of {bulge:?}; {}",
                    fuzz::replay()
                );
            }
        }
        // The ends as boxes, each a share of the piece wide.
        let pad = 0.2 * share * (span.1 - span.0);
        let wide = (
            Interval::from_bounds(span.0, span.0 + pad),
            Interval::from_bounds(span.1 - pad, span.1),
        );
        let (chord, along) = piece(wide);
        if let (Some(bulge), true) = (chord.bulge, along) {
            members += 1;
            for (s, t) in [(0.0, 0.0), (1.0, 1.0), (share, 1.0 - share)] {
                let member = (span.0 + pad * s, span.1 - pad * t);
                let (a, b) = (c.eval(member.0), c.eval(member.1));
                for q in points(&c, member) {
                    let off = off_segment(q, a, b);
                    assert!(
                        off <= bulge.hi(),
                        "trial {trial}, {c:?}, the member over {member:?}: {off:e} off its \
                         chord under a bulge of {bulge:?}; {}",
                        fuzz::replay()
                    );
                }
            }
        }
        let theirs = points(&d, other);
        let least = ours
            .iter()
            .flat_map(|q| theirs.iter().map(move |s| (*q - *s).norm()))
            .fold(f64::INFINITY, f64::min);
        let target = lifted(&d);
        with_near_run_start((trial % 3) as u32, || {
            let from = RunFrom::Edge(&run_edge(&curve, held(span)));
            let mut run = NearRun::of(from, &[RunPart::Edge(&run_edge(&target, held(other)))])
                .unwrap_or_else(|| unreachable!("a run against one edge"));
            for cut in 0..12 {
                let low = key_lo(run.low());
                assert!(
                    low <= least,
                    "trial {trial}, {c:?} over {span:?} against {d:?} over {other:?} after \
                     {cut} cuts: {low:e} past a sampled {least:e}; {}",
                    fuzz::replay()
                );
                lows += 1;
                if !run.step() {
                    break;
                }
            }
        });
    }
    println!(
        "[fuzz] pieces per kind, one way {one_way:?}, run on {run_on:?}; boxed ends \
         {members}; low ends {lows}"
    );
}

/// **A cut never lowers the low end**: random pairs of stretches, cut
/// until no cut is left or 120 are made, at `Interval`.
///
/// Red where a cut pair's low is not passed to its halves, and where a
/// cut makes a half with no direction.
#[test]
fn no_cut_lowers_a_low_end() {
    let mut r = fuzz::start("near_run_low_ends");
    let (mut runs, mut floors) = (0, 0);
    for trial in 0..fuzz::scaled(60) {
        let (Some((c, span)), Some((d, other))) = (stretch(&mut r, trial), stretch(&mut r, trial))
        else {
            continue;
        };
        let (curve, target) = (lifted(&c), lifted(&d));
        let mut run = NearRun::of(
            RunFrom::Edge(&run_edge(&curve, held(span))),
            &[RunPart::Edge(&run_edge(&target, held(other)))],
        )
        .unwrap_or_else(|| unreachable!("a run against one edge"));
        cut_to_the_floor(&mut run, 120, || {
            format!(
                "trial {trial}, {c:?} over {span:?} against {d:?} over {other:?}; {}",
                fuzz::replay()
            )
        });
        runs += 1;
        floors += usize::from(!run.step());
    }
    println!("[fuzz] {runs} runs, {floors} of them to their floor");
}
