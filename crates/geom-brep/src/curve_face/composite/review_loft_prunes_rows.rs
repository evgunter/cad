//! Review of PR 11030: boxes that leave nothing open against their
//! members, over families whose readings are exact at the box, so that the
//! box is clean where `member_rows`' slides are not.
#![allow(clippy::unwrap_used, clippy::cast_precision_loss, clippy::all)]

use geom::{Curve3, NurbsCurve3, Surface};
use geom_core::k_stats::Bracket;
use geom_core::spline::KnotVector;
use geom_core::test_support::RawEnds;
use geom_core::{Band, Interval, Point3};
use test_utils::fuzz;

use super::fuzz_rows::surface;
use crate::curve_face::{OnSpan, Place, cross};
use crate::curve_pair::{Span, SpanEnd};

type Kind = Vec<&'static str>;

fn on<V>(at: &OnSpan<V>) -> &'static str {
    match at {
        OnSpan::Inside => "inside",
        OnSpan::End(SpanEnd::Start) => "start",
        OnSpan::End(SpanEnd::Stop) => "stop",
        OnSpan::Joined {
            end: SpanEnd::Start,
            ..
        } => "joined start",
        OnSpan::Joined {
            end: SpanEnd::Stop, ..
        } => "joined stop",
    }
}

struct Got {
    ans: Result<(Kind, Vec<(f64, f64)>, Vec<Option<(f64, f64)>>), String>,
    open: Vec<String>,
    verdicts: Vec<(String, geom_core::Sign)>,
}

fn read<T: crate::ScalarLanes>(
    net: NurbsCurve3<T>,
    span: (T, T),
    face: &Surface<T>,
    band: Band,
    outer: impl Fn(T::Value, T::Value) -> (f64, f64),
) -> Got {
    let curve = Curve3::Nurbs(std::sync::Arc::new(net));
    let b = Bracket::open();
    let found = cross(&Span::new(&curve, span), face, band);
    let rec = b.finish();
    let open = rec
        .escalations
        .iter()
        .map(|e| format!("{:?}", e.source.predicate))
        .collect();
    let verdicts = rec
        .verdicts
        .iter()
        .map(|v| (format!("{:?}", v.predicate), v.sign))
        .collect();
    let ans = match found {
        Err(e) => Err(format!("{:?}", e.leading().why)),
        Ok(f) => {
            let kinds = f.meetings.iter().map(|m| on(&m.on_span)).collect();
            let at = f
                .meetings
                .iter()
                .map(|m| match &m.place {
                    Place::Proposed(p) => {
                        let (a, b) = p.bracket();
                        outer(a, b)
                    }
                    Place::Solved { .. } => outer(m.place.value(), m.place.value()),
                })
                .collect();
            let runs = f
                .meetings
                .iter()
                .map(|m| m.place.end_run().map(|(a, b)| outer(a, b)))
                .collect();
            Ok((kinds, at, runs))
        }
    };
    Got {
        ans,
        open,
        verdicts,
    }
}

fn stated(x: f64) -> Interval {
    Interval::from_bounds(x, x)
}

/// Heights `h + x·d` (and `y·e`) over a clamped net.
#[derive(Clone, Debug)]
struct Pose {
    degree: usize,
    h: Vec<f64>,
    d: Vec<f64>,
    e: Vec<f64>,
    w: Vec<f64>,
    form: usize,
}

impl Pose {
    fn knots(&self) -> KnotVector {
        let (p, n) = (self.degree, self.h.len());
        let mut knots = vec![0.0; p + 1];
        knots.extend((1..n - p).map(|k| k as f64 / (n - p) as f64));
        knots.extend(vec![1.0; p + 1]);
        KnotVector::clamped(knots, p).unwrap()
    }
    fn at(&self, x: f64, y: f64) -> NurbsCurve3<f64> {
        let n = self.h.len();
        let c = (0..n)
            .map(|i| {
                Point3::new(
                    i as f64 / (n - 1) as f64,
                    0.0,
                    self.h[i] + self.d[i] * x + self.e[i] * y,
                )
            })
            .collect();
        NurbsCurve3::new(self.knots(), c, self.w.clone()).unwrap()
    }
    fn over(&self, x: Interval, y: Interval) -> NurbsCurve3<Interval> {
        let k = std::cell::Cell::new(0);
        self.at(0.0, 0.0).fixture_at(stated).map_points(|q| {
            let i = k.replace(k.get() + 1);
            let mut z = stated(self.h[i]);
            // A coefficient the family does not move stays a point.
            if self.d[i] != 0.0 {
                z = z + stated(self.d[i]) * x;
            }
            if self.e[i] != 0.0 {
                z = z + stated(self.e[i]) * y;
            }
            Point3::new(q.x, q.y, z)
        })
    }
}

#[derive(Default, Debug)]
struct Tally {
    boxes: usize,
    answered: usize,
    clean: usize,
    clean_met: usize,
    same_record: usize,
    otherwise: Vec<String>,
    refused: Vec<String>,
    refused_and_certified: Vec<String>,
    /// Of the refused, the members no pose reads past the box.
    refused_posed: Vec<String>,
    /// Of the refused, those whose box holds the witness's record but for
    /// the pose's verdicts.
    refused_but_for_pose: Vec<String>,
    same_but_for_pose: usize,
    mute: Vec<String>,
    run_out: Vec<String>,
    open: std::collections::BTreeMap<String, usize>,
    parted: std::collections::BTreeMap<String, usize>,
}

impl Tally {
    fn one(&mut self, p: &Pose, eps: f64, (x, hx): (f64, f64), (y, hy): (f64, f64)) {
        let band = Band::new(eps, 10.0 * eps).unwrap();
        let face = surface(p.form);
        let iface = face.fixture_at(geom_core::lift::Stated(&stated));
        let over = read(
            p.over(
                Interval::from_bounds(x - hx, x + hx),
                Interval::from_bounds(y - hy, y + hy),
            ),
            (stated(0.0), stated(1.0)),
            &iface,
            band,
            |a, b| (a.lo(), b.hi()),
        );
        let point = |x: f64, y: f64| read(p.at(x, y), (0.0, 1.0), &face, band, |a, b| (a, b));
        self.boxes += 1;
        self.answered += usize::from(over.ans.is_ok());
        for o in &over.open {
            if over.ans.is_ok() {
                *self.open.entry(o.clone()).or_default() += 1;
            }
        }
        if !over.open.is_empty() {
            return;
        }
        let steps = [-1.0, -0.75, -0.5, -0.25, 0.0, 0.25, 0.5, 0.75, 1.0];
        let ys: &[f64] = if hy > 0.0 {
            &[-1.0, -0.5, 0.0, 0.5, 1.0]
        } else {
            &[0.0]
        };
        let Ok(over_ans) = &over.ans else {
            if steps.iter().all(|k| point(x + hx * k, y).ans.is_ok()) {
                self.mute
                    .push(format!("{p:?} eps {eps:e} x {x:e}±{hx:e} {:?}", over.ans));
            }
            return;
        };
        self.clean += 1;
        self.clean_met += usize::from(!over_ans.0.is_empty());
        let witness = point(x, y);
        let same = witness.verdicts == over.verdicts && witness.open.is_empty();
        self.same_record += usize::from(same);
        // The two records but for the pose, which no enclosure is asked.
        let unposed = |v: &Vec<(String, geom_core::Sign)>| -> Vec<_> {
            v.iter()
                .filter(|(n, _)| !n.contains("Posed"))
                .cloned()
                .collect()
        };
        let but_for_pose =
            unposed(&witness.verdicts) == unposed(&over.verdicts) && witness.open.is_empty();
        self.same_but_for_pose += usize::from(but_for_pose);
        if !same {
            let bag = |v: &Vec<(String, geom_core::Sign)>| {
                let mut m = std::collections::BTreeMap::<String, i64>::new();
                for (n, _) in v {
                    *m.entry(n.clone()).or_default() += 1;
                }
                m
            };
            let (a, b) = (bag(&witness.verdicts), bag(&over.verdicts));
            for k in a
                .keys()
                .chain(b.keys())
                .collect::<std::collections::BTreeSet<_>>()
            {
                if a.get(k) != b.get(k) {
                    *self.parted.entry(k.clone()).or_default() += 1;
                }
            }
        }
        for &ky in ys {
            for k in steps {
                let (mx, my) = (x + hx * k, y + hy * ky);
                let got = point(mx, my);
                let say = |what: &str| {
                    format!(
                        "{what}: {p:?} eps {eps:e} x {x:e}±{hx:e} y {y:e}±{hy:e} box {over_ans:?}; at {mx:e},{my:e} {:?} open {:?}",
                        got.ans, got.open
                    )
                };
                match &got.ans {
                    Err(_) => {
                        self.refused.push(say("refuses"));
                        let unposed_member = got
                            .verdicts
                            .iter()
                            .any(|(n, s)| n.contains("Posed") && *s == geom_core::Sign::Negative);
                        if !unposed_member {
                            self.refused_posed.push(say("refuses, posed"));
                        }
                        if but_for_pose {
                            self.refused_but_for_pose
                                .push(say("refuses, the pose alone on the record"));
                        }
                        if same {
                            self.refused_and_certified.push(say("refuses, certified"));
                        }
                    }
                    Ok(a) => {
                        if a.0 != over_ans.0
                            || a.1
                                .iter()
                                .zip(&over_ans.1)
                                .any(|(r, h)| r.1 < h.0 - 1e-12 || r.0 > h.1 + 1e-12)
                        {
                            self.otherwise.push(say("otherwise"));
                        }
                        if a.2.iter().zip(&over_ans.2).any(|(r, h)| match (r, h) {
                            (Some(r), Some(h)) => r.0 < h.0 - 1e-12 || r.1 > h.1 + 1e-12,
                            (a, b) => a.is_some() != b.is_some(),
                        }) {
                            self.run_out.push(say("run"));
                        }
                    }
                }
            }
        }
    }

    fn turns(&mut self, p: &Pose, eps: f64, (lo, hi): (f64, f64), steps: u32) {
        let band = Band::new(eps, 10.0 * eps).unwrap();
        let face = surface(p.form);
        let kind = |x: f64| {
            let g = read(p.at(x, 0.0), (0.0, 1.0), &face, band, |a, b| (a, b));
            g.ans.map(|a| a.0).ok()
        };
        let at = |k: u32| lo + (hi - lo) * f64::from(k) / f64::from(steps);
        for k in 0..steps {
            let (mut a, mut b) = (at(k), at(k + 1));
            // A box in the open, for what is clean away from a turn.
            for half in [0.3 * eps, 100.0 * eps] {
                self.one(p, eps, (0.5 * (a + b), half), (0.0, 0.0));
            }
            let from = kind(a);
            if from == kind(b) {
                continue;
            }
            for _ in 0..60 {
                let m = 0.5 * (a + b);
                if kind(m) == from { a = m } else { b = m }
            }
            for half in [0.3, 4.0, 100.0, 1e4].map(|k| k * eps) {
                for off in [
                    -3.0, -1.01, -1.0, -0.99, -0.6, -0.2, 0.0, 0.4, 0.8, 0.99, 1.0, 1.01, 3.0,
                ] {
                    self.one(p, eps, (b + off * half, half), (0.0, 0.0));
                    self.one(p, eps, (b + off * half, half), (0.0, 0.5 * half));
                }
            }
        }
    }

    fn show(&self, what: &str) {
        println!(
            "## {what}: {} boxes, {} answered, {} clean, {} of them with a meeting, {} the witness's record, {} but for the pose",
            self.boxes,
            self.answered,
            self.clean,
            self.clean_met,
            self.same_record,
            self.same_but_for_pose
        );
        println!("open where answered: {:?}", self.open);
        println!("clean, records part by count of: {:?}", self.parted);
        for (n, v) in [
            ("otherwise", &self.otherwise),
            ("refused", &self.refused),
            ("refused and certified", &self.refused_and_certified),
            ("refused, no pose past the box", &self.refused_posed),
            (
                "refused, record equal but for the pose",
                &self.refused_but_for_pose,
            ),
            ("mute", &self.mute),
            ("run escapes", &self.run_out),
        ] {
            println!("  {n}: {}", v.len());
            for s in v.iter().take(3) {
                println!("     {s}");
            }
        }
    }
}

fn dy(rng: &mut fuzz::Rng, scale: f64) -> f64 {
    // A dyadic height, so that sums of them are exact.
    (rng.below(33) as f64 - 16.0) / 16.0 * scale
}

/// Families by what holds their crossing exact.
#[test]
fn probe_exact_families() {
    let seeds: usize = std::env::var("CASES").map_or(60, |c| c.parse().unwrap());
    let pick = |k: &str, d: &str| std::env::var(k).unwrap_or(d.into());
    for eps in pick("EPSS", "1e-9")
        .split(',')
        .map(|e| e.parse::<f64>().unwrap())
    {
        for family in pick("FAMS", "0,1,2,3,4,5")
            .split(',')
            .map(|e| e.parse::<usize>().unwrap())
        {
            let mut rng = fuzz::start("review loft prunes");
            let mut t = Tally::default();
            for _ in 0..seeds {
                let p = 2 + rng.below(2);
                let n = p + 1 + rng.below(3);
                let scale = [1.0, 0.125, 0.0078125, 64.0 * eps, 16.0 * eps][rng.below(5)];
                let mut h: Vec<f64> = (0..n).map(|_| dy(&mut rng, scale)).collect();
                let mut d: Vec<f64> = (0..n)
                    .map(|_| [0.0, 1.0, -1.0, 0.5][rng.below(4)])
                    .collect();
                let mut e: Vec<f64> = (0..n).map(|_| [0.0, 0.0, 1.0][rng.below(3)]).collect();
                let w = if rng.below(3) == 0 {
                    (0..n).map(|_| [1.0, 0.5, 2.0][rng.below(3)]).collect()
                } else {
                    vec![1.0; n]
                };
                match family {
                    // The start on the plane, the rest moving.
                    0 => (h[0], d[0], e[0]) = (0.0, 0.0, 0.0),
                    // Both ends on it.
                    1 => {
                        (h[0], d[0], e[0]) = (0.0, 0.0, 0.0);
                        (h[n - 1], d[n - 1], e[n - 1]) = (0.0, 0.0, 0.0);
                    }
                    // Odd about the middle: the crossing at one half.
                    2 => {
                        for i in 0..n {
                            let j = n - 1 - i;
                            if j < i {
                                (h[i], d[i], e[i]) = (-h[j], -d[j], -e[j]);
                            } else if i == j {
                                (h[i], d[i], e[i]) = (0.0, 0.0, 0.0);
                            }
                        }
                    }
                    // A start inside the band, near its edges.
                    3 => {
                        let k = [0.5, 0.99, 1.0, -0.7][rng.below(4)];
                        (h[0], d[0], e[0]) = (k * eps, 0.0, 0.0);
                    }
                    // Clear of the plane but for the middle: a graze.
                    4 => {
                        for v in &mut h {
                            *v = v.abs() + 11.0 * eps;
                        }
                        h[1] = 5.0 * eps;
                    }
                    _ => {}
                }
                let pose = Pose {
                    degree: p,
                    h,
                    d,
                    e,
                    w,
                    form: 0,
                };
                let far = [2.0 * scale, 40.0 * eps][rng.below(2)];
                t.turns(&pose, eps, (-far, far), 16);
            }
            t.show(&format!("family {family}, eps {eps:e}"));
        }
    }
}

/// A start on the plane whose slope there is a few roundings: the box
/// answers and leaves nothing open, and a member of it refuses.
#[test]
fn pinned_a_member_refuses_beside_a_box_that_leaves_nothing_open() {
    for eps in [1e-9, 1e-6, 1.37e-12] {
        let p = Pose {
            degree: 2,
            h: vec![0.0, 0.0, 0.25],
            d: vec![0.0, 1.0, 0.0],
            e: vec![0.0; 3],
            w: vec![1.0; 3],
            form: 0,
        };
        for (at, half) in [
            (1.0, 1.0 - 1e-9),
            (0.1, 0.1 - 1e-13),
            (1e-3, 1e-3 - 1e-15),
            (1e-6, 1e-6 - 1e-17),
            (0.0625, 0.0625 - 1e-16),
        ] {
            let (x, hx) = (at * 0.0625, half * 0.0625);
            let mut t = Tally::default();
            t.one(&p, eps, (x, hx), (0.0, 0.0));
            t.show(&format!("pinned eps {eps:e} x {x:e} half {hx:e}"));
        }
    }
}

/// The `f64` answers of a few thousand draws, whole, to compare two trees by.
#[test]
fn dump_f64_answers() {
    use std::io::Write;
    let Ok(path) = std::env::var("DUMP") else {
        return;
    };
    let mut out = std::fs::File::create(path).unwrap();
    let mut rng = fuzz::start("review loft prunes, f64");
    let mut met = 0;
    for k in 0..4000 {
        let eps = [1e-6, 1e-9, 1.37e-12][k % 3];
        let band = Band::new(eps, 10.0 * eps).unwrap();
        let (count, rational) = (4 + rng.below(4), rng.below(3) == 0);
        let scale = [0.2, 1e-3, 40.0 * eps][rng.below(3)];
        let net = super::fuzz_rows::carrier(&mut rng, count, rational, scale);
        let span = [(0.0, 1.0), (0.13, 0.81), (0.5, 1.0)][rng.below(3)];
        let face = surface(rng.below(5));
        let z = [0.0, 0.3, 0.1, 0.2 + eps, scale * 0.3][rng.below(5)];
        let y = [0.0, 0.3, 0.3 - 5.0 * eps][rng.below(3)];
        let net = net.map_points(|q| Point3::new(q.x, q.y + y, q.z + z));
        for net in [net.clone(), net.map_points(|q| Point3::new(q.x, q.z, q.y))] {
            let curve = Curve3::Nurbs(std::sync::Arc::new(net));
            for span in [span, (span.1, span.0)] {
                let got = cross(&Span::new(&curve, span), &face, band);
                met += usize::from(got.as_ref().is_ok_and(|g| !g.meetings.is_empty()));
                writeln!(out, "{k} {got:?}").unwrap();
            }
        }
    }
    println!("{met} of 16000 answered with a meeting");
}

/// Whether a refused piece's own readings, put back, are ever all that is
/// open: poses at `f64` and boxes that refuse, each with its count. Run
/// with and without the line and compare.
#[test]
fn probe_refusals_with_nothing_open() {
    let mut rng = fuzz::start("review wanting");
    let eps = 1e-9;
    let band = Band::new(eps, 10.0 * eps).unwrap();
    let mut n = [0; 4];
    for k in 0..4000 {
        let p = 2 + rng.below(2);
        let len = p + 1 + rng.below(2);
        let scale = [1.0, 16.0 * eps, 40.0 * eps, 1e-13][rng.below(4)];
        let h: Vec<f64> = (0..len)
            .map(|_| dy(&mut rng, scale) + [0.0, 0.0, 5.0 * eps][rng.below(3)])
            .collect();
        let d: Vec<f64> = (0..len).map(|_| [0.0, 1.0, -1.0][rng.below(3)]).collect();
        let pose = Pose {
            degree: p,
            e: vec![0.0; len],
            w: vec![1.0; len],
            h,
            d,
            form: 0,
        };
        let long = [1.0, 1.0, 1500.0][rng.below(3)];
        let far = [0.0, 900.0][rng.below(2)];
        let half = [1e-12, 1e-10, 3e-9][rng.below(3)];
        let place = |q: Point3<f64>| Point3::new(q.x * long, q.y + far, q.z);
        let f = read(
            pose.at(0.0, 0.0).map_points(place),
            (0.0, 1.0),
            &surface(0),
            band,
            |a, b| (a, b),
        );
        let net = pose.over(Interval::from_bounds(-half, half), stated(0.0));
        let net = net.map_points(|q| Point3::new(q.x * stated(long), q.y + stated(far), q.z));
        let i = read(
            net,
            (stated(0.0), stated(1.0)),
            &surface(0).fixture_at(geom_core::lift::Stated(&stated)),
            band,
            |a, b| (a.lo(), b.hi()),
        );
        for (at, g) in [(0, f), (2, i)] {
            if let Err(why) = &g.ans {
                n[at] += 1;
                if g.open.is_empty() {
                    n[at + 1] += 1;
                    println!(
                        "NIL {k} {} long {long} far {far} half {half:e} {pose:?} {why}",
                        ["f64", "", "box"][at]
                    );
                }
            }
        }
    }
    println!(
        "f64 refused {} with nothing open {}; boxes refused {} with nothing open {}",
        n[0], n[1], n[2], n[3]
    );
}

/// **No member refuses beside a box that leaves nothing open**, at a start
/// on the plane, over the slope there: the claim of `member_rows`. Red at
/// `f19115940e`: the box is asked no pose, and a member whose slope is a few
/// roundings is, and refuses. The merge base left `near_run`'s halving open.
#[test]
fn no_member_refuses_beside_a_start_on_the_plane() {
    let pose = Pose {
        degree: 2,
        h: vec![0.0, 0.0, 0.25],
        d: vec![0.0, 1.0, 0.0],
        e: vec![0.0; 3],
        w: vec![1.0; 3],
        form: 0,
    };
    let mut t = Tally::default();
    for eps in [1e-9, 1e-6, 1.37e-12] {
        t.one(&pose, eps, (6.25e-5, 6.25e-5 * (1.0 - 1e-12)), (0.0, 0.0));
    }
    t.show("a start on the plane");
    assert!(t.clean == 3 && t.refused.is_empty(), "{:#?}", t.refused);
}

/// **A box that leaves nothing open holds its witness's record**, else no
/// leaf certifies there: `CompositeRead::Posed` is asked at `f64` and not at
/// an enclosure. Red at `f19115940e` and at the merge base.
#[test]
fn a_clean_box_holds_its_witnesss_record() {
    let pose = Pose {
        degree: 2,
        h: vec![0.0, 0.25, 0.5],
        d: vec![0.0, 0.0, 1.0],
        e: vec![0.0; 3],
        w: vec![1.0; 3],
        form: 0,
    };
    let mut t = Tally::default();
    t.one(&pose, 1e-9, (0.0, 1e-6), (0.0, 0.0));
    t.show("a line rising from the plane");
    assert_eq!((t.clean, t.same_record), (1, 1), "{:?}", t.parted);
}

/// **What `clear` puts back is all a refusal on the pose leaves open**, for
/// a carrier longer than the session's box: its middle coefficient in the
/// gap. Red with `wanting.rests()` taken out.
#[test]
fn a_refusal_on_the_pose_leaves_its_prune_open() {
    let pose = Pose {
        degree: 2,
        h: vec![0.25, 5e-9, -0.5],
        d: vec![0.0; 3],
        e: vec![0.0; 3],
        w: vec![1.0; 3],
        form: 0,
    };
    let net = pose
        .at(0.0, 0.0)
        .map_points(|q| Point3::new(1500.0 * q.x, q.y, q.z));
    let got = read(
        net,
        (0.0, 1.0),
        &surface(0),
        Band::new(1e-9, 1e-8).unwrap(),
        |a, b| (a, b),
    );
    assert!(got.ans.is_err(), "{:?}", got.ans);
    assert!(
        !got.open.is_empty(),
        "the refusal claims to have met nothing undecided"
    );
}
