//! A reviewer's rows: the reading against the true distance from the
//! other EDGE (its nearest point over the whole span, found by search and
//! not tracked), on edges placed anywhere, stored either way, and past a
//! half turn.

use geom::Curve3;
use geom_core::{Band, NonzeroSign, Point3, Real as _, Size, Vec3};
use test_utils::fuzz;

use super::super::{EdgeRun, EdgeSide, EdgeSideRefusal, edge_side};
use super::{Edge, arc, band, line, net, read};
use crate::curve_pair::SpanEnd;

/// A point, the direction an edge leaves it in, and the direction it
/// bends away from; the face normal is `u × v`.
#[derive(Clone, Copy, Debug)]
struct Corner {
    p: Point3<f64>,
    u: Vec3<f64>,
    v: Vec3<f64>,
}

impl Corner {
    fn n(&self) -> Vec3<f64> {
        self.u.cross(self.v)
    }

    /// The corner turned by `tilt` about its normal, bending down or up.
    fn turned(&self, tilt: f64, up: bool) -> Self {
        let (s, c) = tilt.sin_cos();
        let (u, v) = (self.u * c + self.v * s, self.v * c - self.u * s);
        Self {
            p: self.p,
            u,
            v: if up { -v } else { v },
        }
    }

    /// The axis a conic that bends toward `−v` turns about, leaving along
    /// `u` as its parameter grows.
    fn axis(&self) -> Vec3<f64> {
        -self.u.cross(self.v)
    }
}

fn stored(carrier: Curve3<f64>, span: f64, backwards: bool) -> Edge {
    if backwards {
        EdgeRun {
            carrier,
            params: (-span, 0.0),
            from: SpanEnd::Stop,
        }
    } else {
        EdgeRun {
            carrier,
            params: (0.0, span),
            from: SpanEnd::Start,
        }
    }
}

fn arc_at(at: Corner, k: f64, length: f64, backwards: bool) -> Edge {
    let r = 1.0 / k;
    let axis = if backwards { -at.axis() } else { at.axis() };
    let carrier = Curve3::circle(at.p - at.v * r, axis, Size::fixture(r), at.v);
    stored(carrier, length * k, backwards)
}

fn ellipse_at(at: Corner, (along, down): (f64, f64), turn: f64, backwards: bool) -> Edge {
    let axis = if backwards { -at.axis() } else { at.axis() };
    let frame = geom::Frame::new(at.p - at.v * down, axis, at.v);
    let conic = geom::Ellipse::new(frame, Size::fixture(down), Size::fixture(along));
    stored(Curve3::Ellipse(conic), turn, backwards)
}

fn line_at(at: Corner, length: f64, backwards: bool) -> Edge {
    let dir = if backwards { -at.u } else { at.u };
    let carrier = Curve3::line(at.p, geom_core::UnitVec3::squared(dir));
    stored(carrier, length, backwards)
}

fn spline_at(at: Corner, control: &[(f64, f64)], backwards: bool) -> Edge {
    let mut points: Vec<_> = control
        .iter()
        .map(|&(x, y)| at.p + at.u * x + at.v * y)
        .collect();
    if backwards {
        points.reverse();
    }
    let ends = |x: f64| std::iter::repeat_n(x, control.len());
    let mut edge = net(ends(0.0).chain(ends(1.0)).collect(), points);
    if backwards {
        edge.from = SpanEnd::Stop;
    }
    edge
}

/// The edge's points from the common point out, `count` shares apart,
/// each with its parameter.
fn points(e: &Edge, count: u32) -> Vec<(f64, Point3<f64>)> {
    let (near, far) = e.outward();
    (0..=count)
        .map(|k| {
            let t = near + (far - near) * f64::from(k) / f64::from(count);
            (t, e.carrier.eval(t))
        })
        .collect()
}

/// **The true stand-off of `q` from the edge `b`**: its distance from the
/// nearest point of the whole span, found among `coarse` and refined, and
/// its side about `n` where that point is inside the span (`None` at an
/// end, which has no side).
fn stand_off(
    q: Point3<f64>,
    b: &Edge,
    coarse: &[(f64, Point3<f64>)],
    n: Vec3<f64>,
) -> (f64, Option<f64>) {
    let gap = |t: f64| (b.carrier.eval(t) - q).norm();
    let best = (0..coarse.len())
        .min_by(|&i, &j| {
            let (a, b) = ((coarse[i].1 - q).norm(), (coarse[j].1 - q).norm());
            a.partial_cmp(&b).unwrap()
        })
        .unwrap();
    let (mut lo, mut hi) = (
        coarse[best.saturating_sub(1)].0,
        coarse[(best + 1).min(coarse.len() - 1)].0,
    );
    for _ in 0..80 {
        let third = (hi - lo) / 3.0;
        if gap(lo + third) < gap(hi - third) {
            hi -= third;
        } else {
            lo += third;
        }
    }
    let foot = 0.5 * (lo + hi);
    let (near, far) = b.outward();
    let span = (far - near).abs();
    let inside = (foot - near).abs() > 1e-7 * span && (foot - far).abs() > 1e-7 * span;
    let left = n.cross(b.heading(foot)).normalize();
    let at = b.carrier.eval(foot);
    (
        (q - at).norm(),
        inside.then(|| (q - at).dot(left).signum() * (q - at).norm()),
    )
}

/// What the oracle found against an answer.
#[derive(Debug, Default)]
struct Tally {
    clear: usize,
    together: usize,
    apart: usize,
    in_band: usize,
    unread: usize,
}

/// **An answer held to the true stand-off.** A `Clear`'s known point
/// stands at least its floor from the other edge, on the part's side; no
/// sample of the part stands off the other way past the zero; a
/// `Together`'s every sample is within the zero of the other edge.
fn check(
    a: &Edge,
    b: &Edge,
    n: Vec3<f64>,
    zero: f64,
    name: &str,
    tally: &mut Tally,
) -> Result<(), String> {
    let band = Band::new(zero, 10.0 * zero).unwrap();
    let slack = 1.05 * zero + 2e-13;
    let answer = edge_side(a, b, n, band);
    let fine = [points(a, 1500), points(b, 1500)];
    let edges = [a, b];
    let nearest = |q: Point3<f64>, of: usize| stand_off(q, edges[of], &fine[of], n).0;
    match answer {
        Err(EdgeSideRefusal::InBand(_)) => tally.in_band += 1,
        Err(EdgeSideRefusal::Unread(_)) => tally.unread += 1,
        Ok(EdgeSide::Apart) => tally.apart += 1,
        Ok(EdgeSide::Clear(clear)) => {
            tally.clear += 1;
            let known = clear.known().point().point();
            let read = usize::from(nearest(known, 1) < nearest(known, 0));
            let against = edges[1 - read];
            let side = clear.part().side();
            let stated = if read == 0 {
                side
            } else if side == NonzeroSign::Positive {
                NonzeroSign::Negative
            } else {
                NonzeroSign::Positive
            };
            if clear.side() != stated {
                return Err(format!("{name}: the side told is not the part's"));
            }
            let sign = if side == NonzeroSign::Positive {
                1.0
            } else {
                -1.0
            };
            // The part ends no further out than both edges run.
            let far = |of: usize| {
                let from = fine[of][0].1;
                fine[of]
                    .iter()
                    .map(|(_, p)| (*p - from).norm())
                    .fold(0.0, f64::max)
            };
            let out = (known - fine[read][0].1).norm();
            if out > far(0).min(far(1)) * (1.0 + 1e-6) + slack {
                return Err(format!(
                    "{name}: the known point is {out} out, past where both run ({} and {})",
                    far(0),
                    far(1)
                ));
            }
            let (stands, signed) = stand_off(known, against, &fine[1 - read], n);
            let floor = clear.known().floor();
            if floor < 10.0 * zero || stands < floor * (1.0 - 1e-6) - 2e-13 {
                return Err(format!(
                    "{name}: the known point stands {stands:e} off, floor {floor:e}"
                ));
            }
            if let Some(signed) = signed
                && signed * sign < 0.0
            {
                return Err(format!("{name}: the known point is {signed:e} off"));
            }
            let upto = (0..fine[read].len())
                .min_by(|&i, &j| {
                    let d = |k: usize| (fine[read][k].1 - known).norm();
                    d(i).partial_cmp(&d(j)).unwrap()
                })
                .unwrap();
            for &(t, q) in &fine[read][..upto] {
                if let (_, Some(signed)) = stand_off(q, against, &fine[1 - read], n)
                    && signed * sign < -slack
                {
                    return Err(format!(
                        "{name}: at {t} the part stands {signed:e} off, side {side:?}"
                    ));
                }
            }
        }
        Ok(EdgeSide::Together(together)) => {
            tally.together += 1;
            let ends = together.part().known();
            let far = |e: &Edge| e.carrier.eval(e.outward().1);
            let gap = |e: &Edge| {
                ends.iter()
                    .map(|k| (k.point() - far(e)).norm())
                    .fold(f64::INFINITY, f64::min)
            };
            let read = usize::from(gap(b) < gap(a));
            for &(t, q) in &fine[read] {
                let (stands, _) = stand_off(q, edges[1 - read], &fine[1 - read], n);
                if stands > slack {
                    return Err(format!(
                        "{name}: together, and at {t} the part stands {stands:e} off the other"
                    ));
                }
            }
        }
    }
    Ok(())
}

/// **Two arcs of one circle out of one point, one of 350° and one of
/// 190°, run together only as far as the shorter runs.** Both are a
/// diameter from the point at their farthest, so neither is "the shorter"
/// by far distance, and the part an answer is given over may not be the
/// longer's whole run: its end stands a chord of 160° from the other edge.
#[test]
fn review_b_two_arcs_of_one_circle_past_a_half_turn_are_not_together_over_the_longer() {
    let deg = std::f64::consts::PI / 180.0;
    let mut wrong = Vec::new();
    for (long, short) in [
        (350.0, 190.0),
        (300.0, 190.0),
        (200.0, 185.0),
        (359.0, 181.0),
    ] {
        for tighter in [0.0, 1e-10] {
            let (a, b) = (
                arc(0.0, 1.0 / (1.0 - tighter), long * deg * (1.0 - tighter)),
                arc(0.0, 1.0, short * deg),
            );
            for (first, second, order) in [(&a, &b, "long first"), (&b, &a, "short first")] {
                let name = format!("{long}° and {short}°, {tighter:e} tighter, {order}");
                let mut tally = Tally::default();
                if let Err(why) = check(first, second, Vec3::unit_z(), 1e-9, &name, &mut tally) {
                    wrong.push(why);
                }
                eprintln!("{name}: {tally:?}");
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// **Two edges that leave one point in opposite directions but for a tilt
/// far under the band are `Apart` whichever way the tilt goes**, so the
/// order of their directions is no reading of theirs: it turns with the
/// tilt's last bits while no point of either edge moves by the band.
#[test]
fn review_b_apart_at_a_straight_angle_does_not_order_the_directions() {
    for tilt in [1e-12, -1e-12] {
        let back = line(std::f64::consts::PI + tilt, 1.0);
        let on = arc(0.0, 1.0, 1.0);
        let answer = read(&on, &back);
        assert!(matches!(answer, Ok(EdgeSide::Apart)), "{tilt}: {answer:?}");
    }
}

/// **Random pairs anywhere in space, stored either way, at three bands**:
/// every answer held to the true stand-off from the other edge ([`check`]).
/// Half the pairs are near copies of one edge, which is where the tilt and
/// the bends compete.
#[test]
fn review_b_an_answer_is_the_edges_own_stand_off_anywhere_in_space() {
    let mut fuzz = fuzz::start("review_b_an_answer_is_the_edges_own_stand_off_anywhere_in_space");
    let mut tally = Tally::default();
    let mut wrong = Vec::new();
    for case in 0..fuzz::scaled(40) {
        let zero = [1e-6, 1e-9, 1e-12][case % 3];
        let scale = [1.0, 1e-2, 30.0][fuzz.below(3)];
        let corner = {
            let mut axis = || {
                Vec3::new(
                    fuzz.range(-1.0, 1.0),
                    fuzz.range(-1.0, 1.0),
                    fuzz.range(-1.0, 1.0),
                )
            };
            let u = axis().normalize();
            let v = u.cross(axis()).normalize();
            let reach = if zero < 1e-10 { 0.5 } else { 20.0 };
            Corner {
                p: Point3::origin() + axis() * reach,
                u,
                v,
            }
        };
        let n = corner.n();
        let shape = |fuzz: &mut fuzz::Rng| {
            (
                fuzz.below(5),
                fuzz.log_uniform(0.05, 5.0) / scale,
                fuzz.log_uniform(1e-3, 6.0),
                fuzz.range(-1.0, 1.0),
                fuzz.range(-1.0, 1.0),
            )
        };
        let build = |fuzz: &mut fuzz::Rng,
                     (kind, k, turn, c, d): (usize, f64, f64, f64, f64),
                     tilt: f64| {
            let at = corner.turned(tilt, fuzz.below(2) == 0);
            let backwards = fuzz.below(2) == 0;
            let length = turn / k;
            match kind {
                0 => line_at(at, length, backwards),
                1 => arc_at(at, k, length, backwards),
                2 => ellipse_at(
                    at,
                    (1.0 / k, fuzz.log_uniform(0.2, 5.0) / k),
                    turn,
                    backwards,
                ),
                3 => {
                    let l = length.min(1.5 / k);
                    spline_at(
                        at,
                        &[(0.0, 0.0), (l / 2.0, 0.0), (l, -k * l * l / 2.0)],
                        backwards,
                    )
                }
                _ => {
                    let l = length.min(1.5 / k);
                    let net = [
                        (0.0, 0.0),
                        (l / 3.0, 0.0),
                        (2.0 * l / 3.0, c * l),
                        (l, d * l),
                    ];
                    spline_at(at, &net, backwards)
                }
            }
        };
        let first = shape(&mut fuzz);
        let second = if fuzz.below(2) == 0 {
            // A near copy: the bend and the length off by a little.
            let off = fuzz.log_uniform(1e-9, 1e-2);
            (
                first.0,
                first.1 * (1.0 + off),
                first.2 * fuzz.range(0.5, 1.5),
                first.3,
                first.4,
            )
        } else {
            shape(&mut fuzz)
        };
        let size = fuzz.log_uniform(zero * 0.1, 0.5);
        let tilt = if fuzz.below(2) == 0 { size } else { -size };
        let a = build(&mut fuzz, first, tilt);
        let b = build(&mut fuzz, second, 0.0);
        let name = format!(
            "{}, case {case} at {zero:e}: {a:?} against {b:?}",
            fuzz::replay()
        );
        if let Err(why) = check(&a, &b, n, zero, &name, &mut tally) {
            wrong.push(why);
        }
    }
    eprintln!("{tally:?}");
    assert!(wrong.is_empty(), "{} wrong: {wrong:#?}", wrong.len());
}

/// **A part that the other edge comes back and cuts through** before the
/// known point: the other edge runs out along the x axis, turns at two
/// creases and comes back up across the axis at `x = 0.01`, where the part
/// stands `5e-9` under the axis. The part is then on both sides of the
/// other edge, by the band, short of the point it is read clear at.
#[test]
fn review_b_an_edge_that_comes_back_across_the_part_is_not_one_sided() {
    let at = |x: f64, y: f64| Point3::new(x, y, 0.0);
    let mid = |a: Point3<f64>, b: Point3<f64>| a + (b - a) * 0.5;
    let corners = [at(0.0, 0.0), at(1.0, 0.0), at(0.01, -1.0), at(0.01, 0.5)];
    let control = vec![
        corners[0],
        mid(corners[0], corners[1]),
        corners[1],
        mid(corners[1], corners[2]),
        corners[2],
        mid(corners[2], corners[3]),
        corners[3],
    ];
    let third = 1.0 / 3.0;
    let knots = vec![
        0.0,
        0.0,
        0.0,
        third,
        third,
        2.0 * third,
        2.0 * third,
        1.0,
        1.0,
        1.0,
    ];
    let back = net(knots, control);
    // `y = −1e-4·x²/2`: 5e-9 under the axis at 0.01, past the band at 0.0142.
    let part = super::parabola(0.0, 1e-4, 0.5);
    let answer = read(&part, &back);
    eprintln!("{answer:?}");
    let Ok(EdgeSide::Clear(clear)) = answer else {
        return;
    };
    let known = clear.known().point().point();
    // The part at `x = 0.01 − 2.5e-9` stands 2.5e-9 left of the branch
    // that comes back up through `x = 0.01`, and at `0.01 + 2.5e-9` as far
    // right of it: nearer than the 5e-9 it stands under the axis.
    panic!(
        "read clear on {:?} at x = {}, past x = 0.01 where the other edge cuts across the part",
        clear.part().side(),
        known.x,
    );
}

/// **A whole circle as an edge**, which comes back to the point: a line, a
/// tighter arc and a wider arc leaving along it read their sides either
/// way round.
#[test]
fn review_b_an_edge_against_a_whole_circle_reads_its_side() {
    let whole = arc(0.0, 1.0, std::f64::consts::TAU);
    let mut wrong = Vec::new();
    let mut tally = Tally::default();
    for tilt in [0.0, 1e-7, -1e-7, 1e-3, -1e-3, 0.3, -0.3] {
        for (kind, other) in [
            ("line", line(tilt, 0.5)),
            ("tighter", arc(tilt, 2.0, 0.5)),
            ("wider", arc(tilt, 0.5, 0.5)),
            (
                "wider and whole",
                arc(tilt, 0.5, 2.0 * std::f64::consts::TAU),
            ),
        ] {
            for (a, b, order) in [(&other, &whole, "first"), (&whole, &other, "second")] {
                let name = format!("{kind} tilted {tilt:e}, {order}");
                let before = (tally.in_band, tally.unread);
                if let Err(why) = check(a, b, Vec3::unit_z(), 1e-9, &name, &mut tally) {
                    wrong.push(why);
                }
                if (tally.in_band, tally.unread) != before {
                    eprintln!("{name}: {:?}", read(a, b).err());
                }
            }
        }
    }
    eprintln!("{tally:?}");
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// What the budget costs: the pairs that spend it, timed. Not a gate.
#[test]
#[ignore = "a measurement: cargo test -p geom-brep --lib --release review_b_what_the_budget_costs -- --ignored --nocapture"]
fn review_b_what_the_budget_costs() {
    use geom_core::Interval;
    let lift = |e: &Edge| EdgeRun {
        carrier: e
            .carrier
            .fixture_at(geom_core::lift::Stated(Interval::from_f64)),
        params: (
            Interval::from_f64(e.params.0),
            Interval::from_f64(e.params.1),
        ),
        from: e.from,
    };
    let raised = |length: f64, k: f64, lift_end: f64| {
        let drop = -k * length * length / 2.0;
        let third = length / 3.0;
        super::spline(
            0.0,
            &[
                (0.0, 0.0),
                (third, 0.0),
                (2.0 * third, drop / 3.0),
                (length, drop + lift_end),
            ],
        )
    };
    let pairs: Vec<(&str, Edge, Edge)> = vec![
        (
            "a parabola and its raised cubic over 0.9",
            super::parabola(0.0, 1.0, 0.9),
            raised(0.9, 1.0, 0.0),
        ),
        (
            "a parabola and a cubic ending 5e-9 off it over 0.9",
            super::parabola(0.0, 1.0, 0.9),
            raised(0.9, 1.0, 5e-9),
        ),
        (
            "a parabola and a cubic ending 1e-7 off it over 0.9",
            super::parabola(0.0, 1.0, 0.9),
            raised(0.9, 1.0, 1e-7),
        ),
        (
            "two arcs 5e-8 apart",
            arc(5e-8, 1.0, 0.9),
            arc(0.0, 1.0, 0.9),
        ),
        (
            "an ellipse and a spline along it",
            super::ellipse(1e-9, (1.0, 1.0), 0.9),
            super::parabola(0.0, 1.0, 0.9),
        ),
        (
            "an arc and a parabola along it",
            arc(0.0, 1.0, 0.9),
            super::parabola(0.0, 1.0, 0.9),
        ),
    ];
    for (name, a, b) in &pairs {
        for zero in [1e-6, 1e-9, 1e-12] {
            let band = Band::new(zero, 10.0 * zero).unwrap();
            let began = std::time::Instant::now();
            let answer = edge_side(a, b, Vec3::unit_z(), band);
            let took = began.elapsed();
            let began = std::time::Instant::now();
            let wide = edge_side(&lift(a), &lift(b), Vec3::unit_z(), band);
            let short = |r: String| r.chars().take(60).collect::<String>();
            eprintln!(
                "{name} at {zero:e}: f64 {took:?} {}; Interval {:?} {}",
                short(format!("{:?}", answer.map(|a| std::mem::discriminant(&a)))),
                began.elapsed(),
                short(format!("{:?}", wide.map(|a| std::mem::discriminant(&a)))),
            );
        }
    }
}

/// **The `Interval` lane gives the `f64` lane's answer or refuses**, on
/// pairs stored either way and off the origin, and on the arcs past a half
/// turn.
#[test]
fn review_b_the_interval_lane_answers_as_f64_or_refuses() {
    use geom_core::Interval;
    let lift = |e: &Edge| EdgeRun {
        carrier: e
            .carrier
            .fixture_at(geom_core::lift::Stated(Interval::from_f64)),
        params: (
            Interval::from_f64(e.params.0),
            Interval::from_f64(e.params.1),
        ),
        from: e.from,
    };
    let at = Corner {
        p: Point3::new(3.0, -2.0, 1.0),
        u: Vec3::new(0.6, 0.8, 0.0),
        v: Vec3::new(0.0, 0.0, 1.0),
    };
    let n = at.n();
    let tilted = |t: f64| at.turned(t, false);
    let pairs: Vec<(&str, Edge, Edge)> = vec![
        (
            "arcs",
            arc_at(tilted(-1e-6), 0.5, 0.9, true),
            arc_at(at, 1.0, 0.9, false),
        ),
        (
            "ellipse and line",
            ellipse_at(tilted(1e-6), (1.0, 0.5), 0.8, false),
            line_at(at, 0.9, true),
        ),
        (
            "splines",
            spline_at(tilted(-1e-6), &[(0.0, 0.0), (0.45, 0.0), (0.9, -0.2)], true),
            spline_at(at, &[(0.0, 0.0), (0.45, 0.0), (0.9, -0.4)], false),
        ),
        (
            "in band",
            arc_at(tilted(-5e-5), 0.5, 2e-4, false),
            arc_at(at, 1.0, 0.9, true),
        ),
        (
            "past a half turn",
            arc_at(at, 1.0, 6.0, false),
            arc_at(at, 1.0, 3.3, false),
        ),
        (
            "wide",
            line_at(tilted(2.0), 1.0, false),
            arc_at(at, 1.0, 0.9, true),
        ),
    ];
    for (name, a, b) in &pairs {
        let summary = |r: &Result<EdgeSide<f64>, EdgeSideRefusal>| match r {
            Ok(EdgeSide::Clear(c)) => format!("clear {:?}", c.side()),
            Ok(EdgeSide::Together(_)) => "together".into(),
            Ok(EdgeSide::Apart) => "apart".into(),
            Err(_) => "refused".into(),
        };
        let plain = edge_side(a, b, n, band());
        let wide = match edge_side(&lift(a), &lift(b), n.map(Interval::from_f64), band()) {
            Ok(EdgeSide::Clear(c)) => format!("clear {:?}", c.side()),
            Ok(EdgeSide::Together(_)) => "together".into(),
            Ok(EdgeSide::Apart) => "apart".into(),
            Err(_) => "refused".into(),
        };
        eprintln!("{name}: f64 {}, Interval {wide}", summary(&plain));
        assert!(wide == summary(&plain) || wide == "refused", "{name}");
    }
}

/// **On a cylinder, the rim against an oblique cut tangent to it**, at the
/// cut's top (the cut runs under the rim) and its bottom (over it): the
/// rim stored either way, the normal out of the wall or into it, and the
/// rim far shorter than the cut or far longer. A side is the true
/// stand-off's, and its known point no further out than the shorter runs.
#[test]
fn review_b_a_rim_and_a_cut_read_their_side_however_they_are_stored() {
    let slant = 0.1f64;
    let mut wrong = Vec::new();
    let mut tally = Tally::default();
    for top in [true, false] {
        let theta = if top { 0.0 } else { std::f64::consts::PI };
        let (s, c) = theta.sin_cos();
        let out = Vec3::new(c, s, 0.0);
        let cut = |span: f64| {
            let along = Vec3::new(1.0, 0.0, slant).normalize();
            let frame = geom::Frame::new(Point3::origin(), along.cross(Vec3::unit_y()), along);
            let conic =
                geom::Ellipse::new(frame, Size::fixture(slant.hypot(1.0)), Size::fixture(1.0));
            EdgeRun {
                carrier: Curve3::Ellipse(conic),
                params: (theta, theta + span),
                from: SpanEnd::Start,
            }
        };
        let rim = |span: f64, backwards: bool| {
            let axis = if backwards {
                -Vec3::unit_z()
            } else {
                Vec3::unit_z()
            };
            let centre = Point3::new(0.0, 0.0, slant * c);
            stored(
                Curve3::circle(centre, axis, Size::fixture(1.0), out),
                span,
                backwards,
            )
        };
        for backwards in [false, true] {
            for n in [out, -out] {
                for (rim_span, cut_span) in [(1.0, 1.0), (0.05, 1.0), (1.0, 0.05)] {
                    let (rim, cut) = (rim(rim_span, backwards), cut(cut_span));
                    for (a, b, order) in [(&cut, &rim, "cut first"), (&rim, &cut, "rim first")] {
                        let name = format!(
                            "top {top}, rim backwards {backwards}, n·out {}, rim {rim_span}, cut \
                             {cut_span}, {order}",
                            n.dot(out)
                        );
                        let before = tally.clear;
                        if let Err(why) = check(a, b, n, 1e-9, &name, &mut tally) {
                            wrong.push(why);
                        }
                        if tally.clear == before {
                            wrong.push(format!("{name}: {:?}", edge_side(a, b, n, band()).err()));
                        }
                    }
                }
            }
        }
    }
    eprintln!("{tally:?}");
    assert!(wrong.is_empty(), "{} wrong: {wrong:#?}", wrong.len());
}
