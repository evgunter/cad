//! The reading against the true distance from the other EDGE (its nearest
//! point over the whole span, found by search and not tracked), on edges
//! placed anywhere, stored either way, and past a half turn.

use geom::{Curve3, Surface};
use geom_core::tolerance::ROUNDING_BUDGET_UNITS;
use geom_core::{Band, NonzeroSign, Point3, Size, UNIT_ROUNDOFF, Vec3};
use test_utils::fuzz;

use super::super::{EdgeRun, EdgeSide, EdgeSideRefusal, FaceAt, edge_side};
use super::{Edge, ZERO, arc, edge, line, net, plane, read, read_lifted, read_on, unit_cylinder};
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

/// The longest length that a reading of the pair takes: a radius, or how
/// far an end of either edge stands from the origin.
fn longest(edges: [&Edge; 2]) -> f64 {
    let of = |e: &Edge| {
        let radius = match &e.carrier {
            Curve3::Circle(c) => c.radius(),
            Curve3::Ellipse(c) => c.semi_axes().0.max(c.semi_axes().1),
            _ => 0.0,
        };
        let (near, far) = e.outward();
        [near, far]
            .map(|t| (e.carrier.eval(t) - Point3::origin()).norm())
            .into_iter()
            .fold(radius, f64::max)
    };
    of(edges[0]).max(of(edges[1]))
}

/// **An answer held to the true stand-off.** A `Clear`'s known point
/// stands at least its floor from the other edge, on the part's side; no
/// sample of the part stands off the other way past the zero; a
/// `Together`'s every sample is within the zero of the other edge.
///
/// The floor is the number decided less what is left along the edge
/// between the foot found and the true one, so it is short of the band's
/// far edge by a posed reading's rounding budget at most
/// (`crates/geom-core/README.md`, Float rounding).
fn check(
    a: &Edge,
    b: &Edge,
    (surface, n): (&Surface<f64>, Vec3<f64>),
    zero: f64,
    name: &str,
    tally: &mut Tally,
) -> Result<(), String> {
    let band = Band::new(zero, 10.0 * zero).unwrap();
    let slack = 1.05 * zero + 2e-13;
    let answer = edge_side(a, b, FaceAt { surface, normal: n }, band);
    let fine = [points(a, 1500), points(b, 1500)];
    let edges = [a, b];
    let nearest = |q: Point3<f64>, of: usize| stand_off(q, edges[of], &fine[of], n).0;
    match answer {
        Err(EdgeSideRefusal::InBand(_)) => tally.in_band += 1,
        Err(EdgeSideRefusal::Unread(_)) => tally.unread += 1,
        Ok(EdgeSide::Apart) => tally.apart += 1,
        Ok(EdgeSide::Over(_)) => return Err(format!("{name}: over an edge of its own face")),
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
            // The part ends before a point of it is past the other's end.
            let end = against.outward().1;
            let from_end = known - against.carrier.eval(end);
            if from_end.dot(against.heading(end)) > slack
                && from_end.norm() <= nearest(known, 1 - read) + slack
            {
                return Err(format!("{name}: the known point is past the other's end"));
            }
            let (stands, signed) = stand_off(known, against, &fine[1 - read], n);
            let floor = clear.known().floor();
            let budget = ROUNDING_BUDGET_UNITS * UNIT_ROUNDOFF * longest(edges);
            if floor < 10.0 * zero - budget || stands < floor * (1.0 - 1e-6) - 2e-13 {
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
fn two_arcs_of_one_circle_past_a_half_turn_are_not_together_over_the_longer() {
    let deg = std::f64::consts::PI / 180.0;
    let floor = plane(Point3::origin(), Vec3::unit_z());
    let up = (&floor, Vec3::unit_z());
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
                if let Err(why) = check(first, second, up, 1e-9, &name, &mut tally) {
                    wrong.push(why);
                }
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
fn apart_at_a_straight_angle_does_not_order_the_directions() {
    for tilt in [1e-12, -1e-12] {
        let back = line(std::f64::consts::PI + tilt, 1.0);
        let on = arc(0.0, 1.0, 1.0);
        let answer = read(&on, &back);
        assert!(matches!(answer, Ok(EdgeSide::Apart)), "{tilt}: {answer:?}");
    }
}

/// **Two near arcs of 393 m, decided apart a rounding past the band's far
/// edge**: the floor handed out is under the number decided by what is left
/// along the edge at the foot, and so under the far edge, and is not above
/// the true stand-off.
#[test]
fn a_known_points_floor_is_under_the_number_decided_on_a_large_circle() {
    let corner = Corner {
        p: Point3::new(
            -0.136_013_630_218_351_44,
            0.438_995_589_383_157_75,
            -0.303_875_734_474_893,
        ),
        u: Vec3::new(
            0.316_119_016_987_935_54,
            0.609_407_981_345_773_7,
            0.727_111_187_763_364_3,
        ),
        v: Vec3::new(
            -0.306_596_477_870_109_1,
            0.790_910_638_644_823_5,
            -0.529_583_762_436_199_5,
        ),
    };
    let arc = |tilt: f64, k: f64, turn: f64| arc_at(corner.turned(tilt, true), k, turn / k, false);
    let a = arc(
        5.518_201_743_391_568e-10,
        0.002_541_936_256_348_263,
        0.001_196_393_736_894_574_7,
    );
    let b = arc(
        0.0,
        0.002_541_936_263_439_888_2,
        0.001_389_407_680_975_162_6,
    );
    let (zero, n) = (1e-12, corner.n());
    let floor = plane(corner.p, n);
    let band = Band::new(zero, 10.0 * zero).unwrap();
    let at = FaceAt {
        surface: &floor,
        normal: n,
    };
    let Ok(EdgeSide::Clear(clear)) = edge_side(&a, &b, at, band) else {
        panic!("the arcs are told apart");
    };
    let known = clear.known().floor();
    assert!(known < band.escalate(), "{known:e}");
    let mut tally = Tally::default();
    check(&a, &b, (&floor, n), zero, "arcs of 393 m", &mut tally).unwrap();
}

/// **Random pairs anywhere in space, stored either way, at three bands**:
/// every answer held to the true stand-off from the other edge ([`check`]).
/// Half the pairs are near copies of one edge, which is where the tilt and
/// the bends compete.
#[test]
fn an_answer_is_the_edges_own_stand_off_anywhere_in_space() {
    let mut fuzz = fuzz::start("an_answer_is_the_edges_own_stand_off_anywhere_in_space");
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
        if let Err(why) = check(&a, &b, (&plane(corner.p, n), n), zero, &name, &mut tally) {
            wrong.push(why);
        }
    }
    assert!(wrong.is_empty(), "{} wrong: {wrong:#?}", wrong.len());
    assert!(
        tally.clear + tally.together > tally.in_band + tally.unread,
        "{tally:?}"
    );
}

/// **A whole circle as an edge**, which comes back to the point: a line, a
/// tighter arc and a wider arc leaving along it read their sides either
/// way round.
#[test]
fn an_edge_against_a_whole_circle_reads_its_side() {
    let whole = arc(0.0, 1.0, std::f64::consts::TAU);
    let floor = plane(Point3::origin(), Vec3::unit_z());
    let up = (&floor, Vec3::unit_z());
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
                if let Err(why) = check(a, b, up, 1e-9, &name, &mut tally) {
                    wrong.push(why);
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    assert!(tally.clear > tally.in_band + tally.unread, "{tally:?}");
}

/// **The `Interval` lane gives the `f64` lane's answer or refuses**, on
/// pairs stored either way and off the origin, and on the arcs past a half
/// turn.
#[test]
fn the_interval_lane_answers_as_f64_or_refuses() {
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
            Ok(EdgeSide::Over(_)) => "over".into(),
            Err(_) => "refused".into(),
        };
        let plain = edge_side(
            a,
            b,
            FaceAt {
                surface: &plane(at.p, n),
                normal: n,
            },
            super::band(),
        );
        let wide = match read_lifted((at.p, n), a, b, super::band()) {
            Ok(EdgeSide::Clear(c)) => format!("clear {:?}", c.side()),
            Ok(EdgeSide::Together(_)) => "together".into(),
            Ok(EdgeSide::Apart) => "apart".into(),
            Ok(EdgeSide::Over(_)) => "over".into(),
            Err(_) => "refused".into(),
        };
        assert!(wide == summary(&plain) || wide == "refused", "{name}");
    }
}

/// **On a cylinder, the rim against an oblique cut tangent to it**, at the
/// cut's top (the cut runs under the rim) and its bottom (over it): the
/// rim stored either way, the normal out of the wall or into it, and the
/// rim far shorter than the cut or far longer. A side is the true
/// stand-off's, and its known point no further out than the shorter runs.
#[test]
fn a_rim_and_a_cut_read_their_side_however_they_are_stored() {
    let slant = 0.1f64;
    let wall = unit_cylinder();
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
                        if let Err(why) = check(a, b, (&wall, n), 1e-9, &name, &mut tally) {
                            wrong.push(why);
                        }
                        if tally.clear == before {
                            wrong.push(format!("{name}: not clear"));
                        }
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} wrong: {wrong:#?}", wrong.len());
}

/// **Two edges off the face's plane alike are not that far apart**: one
/// line stated from each of its ends, off the plane by a share of the
/// band's zero at the point, is one edge. Moved off itself by twice that
/// share it is not.
#[test]
fn one_line_stated_from_each_end_runs_together_off_the_faces_plane() {
    let up = Vec3::unit_z();
    let face = plane(Point3::origin(), up);
    for high in [0.0, 0.6, 0.9, -0.9] {
        let near = Point3::origin() + up * (high * ZERO);
        let far = Point3::new(1.1, 0.4, 0.0);
        let along = geom_core::UnitVec3::squared(far - near);
        let length = (far - near).norm();
        let there = edge(Curve3::line(near, along), length);
        let back = |origin| Edge {
            carrier: Curve3::line(origin, geom_core::UnitVec3::squared(near - far)),
            params: (0.0, length),
            from: SpanEnd::Stop,
        };
        for (a, b) in [(&there, &back(far)), (&back(far), &there)] {
            let got = read_on(&face, up, a, b);
            assert!(
                matches!(got, Ok(EdgeSide::Together(_))),
                "{high} of the zero off: {got:?}"
            );
        }
        let across = back(far - up * (2.0 * high * ZERO));
        let got = read_on(&face, up, &there, &across);
        let together = matches!(got, Ok(EdgeSide::Together(_)));
        assert_eq!(
            together,
            high == 0.0,
            "{high} of the zero each way: {got:?}"
        );
    }
}
