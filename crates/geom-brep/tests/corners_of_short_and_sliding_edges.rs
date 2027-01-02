//! **Two shapes of corner the searches from any seat seldom draw**: an
//! edge a few bands long at a wide angle to one of ordinary size, and a
//! corner whose point, lengths or bends are a parameter's, read at
//! `Interval` over the whole of it.

#![allow(clippy::unwrap_used, clippy::panic)]

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use geom::{Curve3, Surface};
use geom_brep::claim::corner::{Holds, corner_holds};
use geom_brep::claim::edge::{EdgeRun, EdgeSide, EdgeSideRefusal, FaceAt, Unread, edge_side};
use geom_brep::curve_pair::SpanEnd;
use geom_core::{Band, Decide, Interval, NonzeroSign, Point3, Real, Size, UnitVec3, Vec3};
use test_utils::fuzz;

const BANDS: [f64; 3] = [1e-6, 1e-9, 1.37e-12];

fn band(zero: f64) -> Band {
    Band::new(zero, 10.0 * zero).unwrap()
}

/// An edge out of `at` in the plane `z = 0`: along `tilt`, `length` long,
/// bending left by `bend`, which is zero for a line.
#[derive(Clone, Copy, Debug)]
struct Out<T> {
    at: [T; 2],
    tilt: T,
    bend: T,
    length: T,
}

impl<T: Decide> Out<T> {
    /// The edge, its bend's sign and whether it has one told at `f64`, and
    /// stored from its stop where `back`.
    fn edge(self, turns: Option<NonzeroSign>, back: bool) -> EdgeRun<T> {
        let zero = T::zero();
        let (sin, cos) = (self.tilt.sin(), self.tilt.cos());
        let ahead = Vec3::new(cos, sin, zero);
        let at = Point3::new(self.at[0], self.at[1], zero);
        let Some(side) = turns else {
            return if back {
                EdgeRun {
                    carrier: Curve3::line(at, UnitVec3::squared(-ahead)),
                    params: (-self.length, zero),
                    from: SpanEnd::Stop,
                }
            } else {
                EdgeRun {
                    carrier: Curve3::line(at, UnitVec3::squared(ahead)),
                    params: (zero, self.length),
                    from: SpanEnd::Start,
                }
            };
        };
        let unit = side.unit::<T>();
        let radius = T::one() / self.bend.abs();
        let centre = Vec3::new(-sin, cos, zero) * unit;
        let axis = Vec3::new(zero, zero, if back { -unit } else { unit });
        let carrier = Curve3::circle(at + centre * radius, axis, Size::fixture(radius), -centre);
        let sweep = self.length / radius;
        if back {
            EdgeRun {
                carrier,
                params: (-sweep, zero),
                from: SpanEnd::Stop,
            }
        } else {
            EdgeRun {
                carrier,
                params: (zero, sweep),
                from: SpanEnd::Start,
            }
        }
    }
}

fn turns(bend: f64) -> Option<NonzeroSign> {
    if bend > 0.0 {
        Some(NonzeroSign::Positive)
    } else if bend < 0.0 {
        Some(NonzeroSign::Negative)
    } else {
        None
    }
}

/// The plane every edge here lies in.
fn plane<T: Decide>() -> Surface<T> {
    Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
    }
}

/// What a reading says, the same word at either scalar.
fn word<T: Real>(read: &Result<EdgeSide<T>, EdgeSideRefusal>) -> &'static str {
    match read {
        Ok(EdgeSide::Clear(clear)) if clear.side() == NonzeroSign::Positive => "left",
        Ok(EdgeSide::Clear(_)) => "right",
        Ok(EdgeSide::Together(_)) => "together",
        Ok(EdgeSide::Over(_)) => "over",
        Ok(EdgeSide::Level(_)) => "level",
        Ok(EdgeSide::Apart) => "apart",
        Err(EdgeSideRefusal::InBand(_)) => "in band",
        Err(EdgeSideRefusal::Unread(_)) => "unread",
    }
}

/// An edge of ordinary size: a line, or an arc up to a whole circle.
fn ordinary(run: &mut fuzz::Rng, tilt: f64) -> Out<f64> {
    let bend = [0.0, 1.0, -1.0][run.below(3)] * run.log_uniform(0.1, 10.0);
    let length = if bend == 0.0 {
        run.log_uniform(0.05, 5.0)
    } else {
        run.range(0.1, TAU) / bend.abs()
    };
    Out {
        at: [0.0; 2],
        tilt,
        bend,
        length,
    }
}

/// An edge `length` long, straight or bending by up to a radian on it.
fn short(run: &mut fuzz::Rng, tilt: f64, length: f64) -> Out<f64> {
    Out {
        at: [0.0; 2],
        tilt,
        bend: [0.0, 1.0, -1.0][run.below(3)] * run.log_uniform(1e-3, 1.0) / length,
        length,
    }
}

/// **A short edge at a wide angle is apart where its end stands past the
/// band, and is never given a side**: its end stands its own length off an
/// edge past square to it, and that times the sine off a sharper one, less
/// what the two bend. In band or under it the pair is refused. Red where a
/// wide pair is ordered whatever it spans, and where a short one is refused
/// for the other's length.
#[test]
fn a_short_edge_at_a_wide_angle_is_apart_by_what_it_spans() {
    let mut run = fuzz::start("a_short_edge_at_a_wide_angle_is_apart_by_what_it_spans");
    for case in 0..fuzz::scaled(600) {
        let zero = BANDS[run.below(3)];
        let tilt = run.range(0.0, TAU);
        let apart = run.range(PI / 3.0 + 1e-6, PI) * [1.0, -1.0][run.below(2)];
        let span = zero * run.log_uniform(0.1, 1e4);
        let (a, b) = (
            short(&mut run, tilt, span),
            ordinary(&mut run, tilt + apart),
        );
        let back = [run.below(2) == 0, run.below(2) == 0];
        let (ea, eb) = (
            a.edge(turns(a.bend), back[0]),
            b.edge(turns(b.bend), back[1]),
        );
        let surface = plane::<f64>();
        let face = FaceAt {
            surface: &surface,
            normal: Vec3::unit_z(),
        };
        let reads = [(&ea, &eb), (&eb, &ea)].map(|(x, y)| edge_side(x, y, face, band(zero)));
        // What its end stands off at most, and what it does at the least.
        let bent = (a.bend * span).abs();
        let sine = if apart.abs() < FRAC_PI_2 {
            apart.abs().sin()
        } else {
            1.0
        };
        let least = span
            * (1.0 - bent * bent / 24.0).powi(2)
            * if apart.abs() < FRAC_PI_2 {
                (apart.abs() - 0.5 * bent - span * b.bend.abs()).sin()
            } else {
                (apart.abs() - 0.5 * bent - span * b.bend.abs())
                    .min(FRAC_PI_2)
                    .sin()
            };
        let most = span * (sine + 0.5 * bent).min(1.0);
        for read in &reads {
            let said = word(read);
            let what = format!("case {case} at {zero:e}: {a:?}, {b:?}: {read:?}");
            assert!(["apart", "in band", "unread"].contains(&said), "{what}");
            if said == "apart" {
                assert!(most > 10.0 * zero * (1.0 - 1e-3), "{most:e}: {what}");
            }
            if least > 10.0 * zero * (1.0 + 1e-3) {
                assert_eq!(said, "apart", "{least:e}: {what}");
            }
            if most < zero * (1.0 - 1e-3) {
                assert!(
                    matches!(read, Err(EdgeSideRefusal::Unread(Unread::NoRun))),
                    "{most:e}: {what}"
                );
            }
        }
    }
}

/// **A corner with one very short edge is ordered as its edges leave**,
/// whichever of the three the short one is: every two leave 10° apart or
/// more and stand past the band. Edges that bend are ordered at the short
/// one's length, where the others have all but not bent.
#[test]
fn a_corner_with_a_short_edge_is_ordered_as_its_edges_leave() {
    let mut run = fuzz::start("a_corner_with_a_short_edge_is_ordered_as_its_edges_leave");
    let (mut asked, mut answered) = (0, 0);
    for case in 0..fuzz::scaled(600) {
        let zero = BANDS[run.below(3)];
        // Gaps round the turn, each ten degrees or more.
        let gaps = [0; 3].map(|_| run.range(0.05, 1.0));
        let whole: f64 = gaps.iter().sum();
        let gaps = gaps.map(|g| PI / 18.0 + g / whole * (TAU - PI / 6.0));
        let first = run.range(0.0, TAU);
        let (second, edge) = (first + gaps[0], first + gaps[0] + gaps[1]);
        // Past the band at the least sine of ten degrees.
        let span = zero * run.log_uniform(80.0, 1e4);
        let which = run.below(3);
        let outs = [first, second, edge].map(|tilt| ordinary(&mut run, tilt));
        let mut outs = outs;
        outs[which] = short(&mut run, outs[which].tilt, span);
        // A tenth of a radian, which ten degrees outlasts.
        outs[which].bend *= 0.1;
        let edges = outs.map(|o| o.edge(turns(o.bend), run.below(2) == 0));
        let surface = plane::<f64>();
        for up in [1.0, -1.0] {
            let face = FaceAt {
                surface: &surface,
                normal: Vec3::unit_z() * up,
            };
            // The third edge lies past the second, outside the corner that
            // is swept counterclockwise from the first.
            for (bounds, inside) in [([0, 1], up < 0.0), ([1, 0], up > 0.0)] {
                let bounds = bounds.map(|k| &edges[k]);
                let read = corner_holds(&edges[2], bounds, face, band(zero));
                let what = format!("case {case} at {zero:e}, up {up}: {outs:?}: {read:?}");
                let want = if inside { Holds::In } else { Holds::Out };
                asked += 1;
                match read {
                    Ok(read) => {
                        answered += 1;
                        assert_eq!(read, want, "{what}");
                    }
                    Err(_) => assert!(outs.iter().any(|o| o.bend != 0.0), "{what}"),
                }
            }
        }
    }
    // A refusal needs an edge that bends, and few do refuse.
    assert!(answered * 10 >= asked * 9, "{answered} of {asked}");
}

/// What of a corner its parameter moves.
#[derive(Clone, Copy, Debug)]
enum Slides {
    /// Its point, along a direction.
    Point,
    /// The lengths of its edges.
    Lengths,
    /// The bends of its arcs.
    Bends,
}

/// The three edges of a corner whose parameter is `p`, `0` to `1`.
fn slid<T: Decide>(outs: &[Out<f64>; 3], slides: Slides, far: f64, p: T) -> [Out<T>; 3] {
    let f = T::from_f64;
    let one = T::one();
    outs.map(|o| {
        let mut out = Out {
            at: o.at.map(f),
            tilt: f(o.tilt),
            bend: f(o.bend),
            length: f(o.length),
        };
        match slides {
            Slides::Point => out.at = [p * f(far), p * f(0.5 * far)],
            Slides::Lengths => out.length = out.length * (one + p * f(far)),
            Slides::Bends => out.bend = out.bend * (one + p * f(far)),
        }
        out
    })
}

/// **A corner that slides with a parameter answers over the whole of it as
/// it does at each value**, or refuses. One of straight edges that answers at
/// every value is answered over them all: they stand to each other as their
/// directions do, wherever the point is and however long they get. Of those
/// with an arc, nine in ten are. Red where a gap is read as the difference of
/// two places, and where an arc is walked from a point that moves.
#[test]
fn a_corner_that_slides_answers_as_at_every_value() {
    let mut run = fuzz::start("a_corner_that_slides_answers_as_at_every_value");
    let (mut asked, mut answered, mut straights) = ([0; 3], [0; 3], 0);
    // Corners with an arc that answer at every value, and over them all.
    let mut bent = [[0; 2]; 3];
    for case in 0..fuzz::scaled(300) {
        let zero = BANDS[run.below(3)];
        let first = run.range(0.0, TAU);
        // One bound or both within sixty degrees of the edge, or neither.
        let gaps = [0; 2].map(|_| run.log_uniform(0.02, 3.0));
        let outs = [first, first + gaps[0], first - gaps[1]].map(|tilt| {
            let mut out = ordinary(&mut run, tilt);
            out.length = out.length.min(2.0);
            out
        });
        let slides = [Slides::Point, Slides::Lengths, Slides::Bends][run.below(3)];
        let least = outs.iter().map(|o| o.length).fold(f64::INFINITY, f64::min);
        let straight = outs.iter().all(|o| o.bend == 0.0);
        let far = run.log_uniform(1e-9, 0.1)
            * if matches!(slides, Slides::Point) {
                least
            } else {
                1.0
            };
        let sides = outs.map(|o| turns(o.bend));
        let back = [0; 3].map(|_| run.below(2) == 0);
        let edges = |p: f64| {
            let at = slid(&outs, slides, far, p);
            [0, 1, 2].map(|k| at[k].edge(sides[k], back[k]))
        };
        let boxed = slid(&outs, slides, far, Interval::from_bounds(0.0, 1.0));
        let boxed = [0, 1, 2].map(|k| boxed[k].edge(sides[k], back[k]));
        let (flat, over) = (plane::<f64>(), plane::<Interval>());
        let member = FaceAt {
            surface: &flat,
            normal: Vec3::unit_z(),
        };
        let whole = FaceAt {
            surface: &over,
            normal: Vec3::unit_z(),
        };
        let values = [0.0, 0.25, 0.5, 0.75, 1.0].map(edges);
        let what = format!("case {case} at {zero:e}, {slides:?} by {far:e}: {outs:?}");
        for (i, j) in [(0, 1), (1, 2), (2, 0)] {
            let said = word(&edge_side(&boxed[i], &boxed[j], whole, band(zero)));
            for at in &values {
                let there = word(&edge_side(&at[i], &at[j], member, band(zero)));
                let decided = |w| !["in band", "unread"].contains(&w);
                // Two edges some sixty degrees apart are so at a value and not
                // over the box, which then tells the side they leave on.
                let leaves = match (outs[i].tilt - outs[j].tilt).sin() > 0.0 {
                    true => "left",
                    false => "right",
                };
                let wide = there == "apart" && said == leaves;
                assert!(
                    !decided(said) || !decided(there) || said == there || wide,
                    "{what}: edges {i}, {j} {said} and {there}"
                );
            }
        }
        let read = corner_holds(&boxed[2], [&boxed[0], &boxed[1]], whole, band(zero));
        let k = slides as usize;
        asked[k] += 1;
        answered[k] += usize::from(read.is_ok());
        let there = values
            .each_ref()
            .map(|at| corner_holds(&at[2], [&at[0], &at[1]], member, band(zero)));
        for there in there.iter().flatten() {
            assert!(
                read.is_err() || read == Ok(*there),
                "{what}: {read:?}, {there:?}"
            );
        }
        // Straight edges part by no less than at the parameter's two ends.
        let owed = straight && there.iter().all(Result::is_ok);
        assert!(!owed || read.is_ok(), "{what}: {read:?} and {there:?}");
        straights += usize::from(owed);
        if !straight && there.iter().all(Result::is_ok) {
            bent[k][0] += 1;
            bent[k][1] += usize::from(read.is_ok());
        }
    }
    println!("{answered:?} of {asked:?} answered, {straights} straight, bent {bent:?}");
    // What refuses an arc is a dip near the zero, which few corners have.
    let [all, read] = [0, 1].map(|k| bent.iter().map(|b| b[k]).sum::<usize>());
    assert!(read * 10 >= all * 9, "{read} of {all} with an arc");
}

/// **The two ends of one closed edge are read as two edges**: a spline loop
/// out of a point and back to it at less than 60°, lying in a plane or
/// rising off the tangent plane of a shaft, leaves to the left of its own
/// other end, named either way round.
#[test]
fn a_loops_two_ends_are_told_apart() {
    let shaft = Surface::Cylinder {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, -1.0), Vec3::unit_y(), Vec3::unit_z()),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    for zero in [1e-6, 1e-9, 1.37e-12] {
        for (surface, rise) in [(plane(), 0.0), (shaft.clone(), -0.1)] {
            for degrees in [5.0, 20.0, 40.0, 57.0_f64] {
                let half = (degrees * 0.5).to_radians();
                let out = |side: f64, far: f64, up: f64| {
                    let way = Vec3::new(half.cos(), side * half.sin(), 0.0);
                    Point3::origin() + way * far + Vec3::unit_z() * up
                };
                let net = vec![
                    Point3::origin(),
                    out(1.0, 0.2, 0.0),
                    out(1.0, 0.5, rise),
                    out(-1.0, 0.6, 0.5 * rise),
                    out(-1.0, 0.2, 0.0),
                    Point3::origin(),
                ];
                let knots = [vec![0.0; 6], vec![1.0; 6]].concat();
                let carrier = Curve3::Nurbs(std::sync::Arc::new(
                    geom::NurbsCurve3::new(
                        geom_core::spline::KnotVector::clamped(knots, 5).unwrap(),
                        net,
                        vec![1.0; 6],
                    )
                    .unwrap(),
                ));
                let [leaves, returns] = [SpanEnd::Start, SpanEnd::Stop].map(|from| EdgeRun {
                    carrier: carrier.clone(),
                    params: (0.0, 1.0),
                    from,
                });
                let face = FaceAt {
                    surface: &surface,
                    normal: Vec3::unit_z(),
                };
                let what = format!("{degrees}° at {zero:e}, rising {rise}");
                let read = edge_side(&leaves, &returns, face, band(zero));
                assert_eq!(word(&read), "left", "{what}: {read:?}");
                let read = edge_side(&returns, &leaves, face, band(zero));
                assert_eq!(word(&read), "right", "{what}: {read:?}");
            }
        }
    }
}
