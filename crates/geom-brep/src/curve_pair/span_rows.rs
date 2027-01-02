//! [`Span::contact`], and [`Span::place`] under it, on each of their
//! answers and refusals, on a line, a circle and an ellipse: an enumeration of poses, each placed a
//! stated number of zero bands from the place it tests.

#![allow(clippy::unwrap_used, clippy::panic)]

use core::f64::consts::{PI, TAU};

use geom::Curve3;
use geom_core::{Band, Point3, Vec3};

use crate::curve_face::carrier_distance::{Run, RunReading};

use super::{Hit, Place, Span, SpanEnd, SpanRead};

const ZERO: f64 = 1e-9;

fn band() -> Band {
    Band::new(ZERO, 10.0 * ZERO).unwrap()
}

fn line() -> Curve3<f64> {
    Curve3::line(
        Point3::new(1.0, 2.0, 3.0),
        geom::stated_direction(Vec3::new(0.6, 0.0, 0.8)),
    )
}

fn circle() -> Curve3<f64> {
    Curve3::circle(
        Point3::new(0.0, 0.0, 1.0),
        Vec3::unit_z(),
        geom_core::Size::fixture(2.0),
        Vec3::unit_x(),
    )
}

/// [`super::place_nearest`] on a carrier that is a circle.
fn nearest<T: geom_core::Decide>(
    c: &Curve3<T>,
    params: (T, T),
    q: Point3<T>,
) -> Result<Place, geom_core::Indeterminate> {
    let Curve3::Circle(circle) = c else {
        panic!("a circle: {c:?}")
    };
    super::place_nearest(*circle, params, q, band())
}

fn ellipse() -> Curve3<f64> {
    Curve3::Ellipse(geom::Ellipse::new(
        geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
        geom_core::Size::fixture(3.0),
        geom_core::Size::fixture(0.5),
    ))
}

/// What a contact reads as, for the table: its variant's name.
fn name(got: Result<Option<Hit<f64>>, super::SpanRefusal>) -> &'static str {
    match got {
        Ok(None) => "none",
        Ok(Some(Hit::On { .. })) => "on",
        Ok(Some(Hit::End(_))) => "end",
        Err(_) => "escalated",
    }
}

/// What a place reads as: its variant's name.
fn place(got: Result<Place, geom::CarrierRefusal>) -> &'static str {
    match got {
        Ok(Place::Inside) => "inside",
        Ok(Place::End(_)) => "end",
        Ok(Place::Past) => "past",
        Err(_) => "escalated",
    }
}

/// `q` read on `span` at its foot, seeded at `t`.
fn read(span: &Span<'_, f64>, q: Point3<f64>, t: f64) -> &'static str {
    name(span.contact(q, t, band()))
}

/// **Each answer, on each kind**, with the place under it. A point is
/// read at its foot seeded at its own parameter, moved along the carrier
/// (`along`, metres, past the span's end at `t1` when positive) and off
/// it (`off`, metres, along a direction square to the carrier there).
/// Past the span is no contact whether or not the carrier reads the point
/// on it: thirty zeros past and in the band's gap off it is none, the
/// carrier in band and the place past (the 5154 case).
#[test]
fn a_point_reads_on_at_an_end_or_none() {
    let b = band();
    let curves = [
        ("line", line()),
        ("circle", circle()),
        ("ellipse", ellipse()),
    ];
    for (kind, carrier) in &curves {
        let (t0, t1) = (0.2, 1.4);
        let span = Span::new(carrier, (t0, t1));
        // `t1 + s` for an arc length `s` past the end, read to first
        // order at the end's own speed.
        let speed = geom::carrier_speed::speed_at(carrier, t1).unwrap();
        let at = |along: f64, off: f64| {
            let t = t1 + along / speed;
            let (p, d) = carrier.ders1(t);
            let normal = d.cross(Vec3::new(0.3, -0.5, 0.8)).normalize();
            (p + normal * off, t)
        };
        for (label, along, off, want, placed) in [
            ("inside, on the carrier", -0.3, 0.0, "on", "inside"),
            ("inside, half a zero off", -0.3, 0.5 * ZERO, "on", "inside"),
            ("inside, off the carrier", -0.3, 30.0 * ZERO, "none", "past"),
            (
                "inside, in the gap off it",
                -0.3,
                3.0 * ZERO,
                "escalated",
                "inside",
            ),
            ("at the end", 0.0, 0.0, "end", "end"),
            ("half a zero inside the end", -0.5 * ZERO, 0.0, "end", "end"),
            ("half a zero past the end", 0.5 * ZERO, 0.0, "end", "end"),
            (
                "in the gap past the end",
                3.0 * ZERO,
                0.0,
                "escalated",
                "escalated",
            ),
            (
                "in the gap inside the end",
                -3.0 * ZERO,
                0.0,
                "escalated",
                "escalated",
            ),
            (
                "thirty zeros inside the end",
                -30.0 * ZERO,
                0.0,
                "on",
                "inside",
            ),
            (
                "thirty zeros past the end",
                30.0 * ZERO,
                0.0,
                "none",
                "past",
            ),
            ("well past the end", 0.2, 0.0, "none", "past"),
            (
                "well past the end, off it",
                0.2,
                30.0 * ZERO,
                "none",
                "past",
            ),
            (
                "well past the end, in the gap off it",
                0.2,
                3.0 * ZERO,
                "none",
                "past",
            ),
            (
                "thirty zeros past, in the gap off it",
                30.0 * ZERO,
                3.0 * ZERO,
                "none",
                "past",
            ),
            (
                "in the gap past the end and off it",
                3.0 * ZERO,
                3.0 * ZERO,
                "escalated",
                "escalated",
            ),
        ] {
            let (q, t) = at(along, off);
            assert_eq!(name(span.contact(q, t, b)), want, "{kind}, {label}");
            assert_eq!(place(span.place(q, t, b)), placed, "{kind}, {label}: place");
        }
    }
}

/// **A closed carrier is read on the span's own turn**: a foot seeded
/// whole turns away reads where the point lies, and the
/// parameter an `On` reports is the span's.
#[test]
fn a_closed_carrier_reads_the_parameter_on_the_spans_turn() {
    let b = band();
    for carrier in [circle(), ellipse()] {
        let span = Span::new(&carrier, (-0.4, 0.6));
        let q = carrier.eval(0.1);
        for turns in [-2.0, -1.0, 1.0, 3.0] {
            let got = span.contact(q, 0.1 + turns * TAU, b).unwrap();
            let Some(Hit::On { t, .. }) = got else {
                panic!("{turns} turns away: {got:?}");
            };
            assert!((t - 0.1).abs() < 1e-12, "{turns} turns away: read at {t}");
        }
        // The antipode of the middle is past the span, on whichever turn.
        let far = carrier.eval(0.1 + PI);
        assert_eq!(read(&span, far, 0.1 + PI), "none");
        assert_eq!(read(&span, far, 0.1 - PI), "none");
    }
}

/// **A parameter in the gap a closed span leaves is past the stop in every
/// lane** ([`Span::place_param_read`]), at the middle's antipode, where
/// its copies either side of the span are as near as each other, and
/// anywhere between it and the start. The margin is the distance to the
/// nearer end. Red where the parameter is named about the middle: rounding
/// then says which end it is past, and an enclosure always takes the upper
/// copy.
#[test]
fn a_parameter_in_a_closed_spans_gap_is_past_one_end_in_every_lane() {
    use geom_core::{ErrorTextReading, Interval, Real, Sym, SymBudget, sym};
    // `top`: the carrier's greatest speed, which a side is metered at.
    fn read<T: geom::StoresFoot>(
        c: &Curve3<T>,
        top: f64,
        [t0, t1, t]: [f64; 3],
    ) -> (bool, Vec<String>) {
        let k = T::from_f64;
        let span = Span::new(c, (k(t0), k(t1)));
        let (got, log) = lane_log(|| span.place_param_read(k(t), band()));
        let Ok((Place::Past, Some(side))) = got else {
            panic!("{t} of ({t0}, {t1}): {got:?}");
        };
        let near = (t0 + TAU - t).min(t - t1);
        let (lo, hi) = match side.margin.diagnostic_f64_for_error_text() {
            ErrorTextReading::Value(m) => (m, m),
            ErrorTextReading::Enclosure { lo, hi } => (lo, hi),
            ErrorTextReading::Invalid => panic!("{t} of ({t0}, {t1}): no margin"),
        };
        let nearer = [lo, hi].iter().all(|m| (m + top * near).abs() < 1e-9);
        (nearer, log)
    }
    // The two conics at any scalar: no read carries a frame into `Sym`.
    fn conic<T: Real>(round: bool) -> Curve3<T> {
        let k = T::from_f64;
        let v = |x, y, z| Vec3::new(k(x), k(y), k(z));
        let size = |x| geom_core::Size::fixture(k(x));
        let at = Point3::new(k(0.0), k(0.0), k(1.0));
        if round {
            return Curve3::circle(at, v(0.0, 0.0, 1.0), size(2.0), v(1.0, 0.0, 0.0));
        }
        let frame = geom::Frame::new(at, v(0.0, 0.0, 1.0), v(1.0, 0.0, 0.0));
        Curve3::Ellipse(geom::Ellipse::new(frame, size(3.0), size(0.5)))
    }
    let budget = SymBudget {
        max_terms: 512,
        max_degree: 16,
    };
    for (carrier, round) in [
        (conic(true), Some(true)),
        (conic(false), Some(false)),
        (spiric(), None),
    ] {
        let boxed: Curve3<Interval> = carrier.fixture_at(geom_core::lift::Embed);
        for i in 0..60 {
            let t0 = -1.0 + 0.037 * f64::from(i);
            let t1 = t0 + 0.3 + 0.083 * f64::from(i);
            for part in [0.02, 0.4, 0.5, 0.6, 0.98] {
                let top = Span::new(&carrier, (t0, t1)).speed_sup().get();
                let at = [t0, t1, t1 + part * (t0 + TAU - t1)];
                let (nearer, log) = read(&carrier, top, at);
                assert!(nearer, "{at:?}: not metered to the nearer end");
                let past = format!("{}:Negative", super::SpanRead::EndSide.key());
                assert_eq!(
                    log.iter().filter(|l| **l == past).count(),
                    1,
                    "{at:?}: {log:?}"
                );
                assert_eq!(
                    read(&boxed, top, at),
                    (true, log.clone()),
                    "{at:?} at Interval"
                );
                let wide = 0.01 * (t0 + TAU - t1);
                let over = Interval::from_bounds(at[2] - wide, at[2] + wide);
                let k = Interval::from_f64;
                let span = Span::new(&boxed, (k(t0), k(t1)));
                let (got, boxed_log) = lane_log(|| span.place_param(over, band()));
                assert_eq!(
                    (got, boxed_log),
                    (Ok(Place::Past), log.clone()),
                    "{at:?} over a box"
                );
                if let Some(round) = round {
                    let (symbolic, _) =
                        sym::with_session(budget, || read(&conic::<Sym<Interval>>(round), top, at));
                    assert_eq!(symbolic, (true, log), "{at:?} at Sym");
                }
            }
        }
    }
}

/// **An endless span has no end to be near**: a closed edge's point at
/// its start reads on it, where the same span with ends reads `End`.
#[test]
fn an_endless_span_reads_its_end_point_on_it() {
    let carrier = circle();
    let span = Span::new(&carrier, (0.0, TAU));
    let q = carrier.eval(0.0);
    assert_eq!(read(&span, q, 0.0), "end");
    assert_eq!(read(&span.endless(), q, 0.0), "on");
    let off = q + Vec3::unit_z() * (30.0 * ZERO);
    assert_eq!(read(&span.endless(), off, 0.0), "none");
}

/// **An end is the end's point, on its raw chord, whatever the seed**:
/// each end's point reads that end by name, its foot seeded at the
/// span's other end or half a turn away.
#[test]
fn an_end_reads_by_name_at_any_foot() {
    let b = band();
    for carrier in [line(), circle(), ellipse()] {
        let span = Span::new(&carrier, (0.2, 1.4));
        for (end, other, which) in [(0.2, 1.4, SpanEnd::Start), (1.4, 0.2, SpanEnd::Stop)] {
            let q = carrier.eval(end);
            for seed in [other, end + PI] {
                assert_eq!(
                    span.contact(q, seed, b),
                    Ok(Some(Hit::End(which))),
                    "{:?}",
                    carrier.kind()
                );
            }
        }
    }
}

/// **An end is the end's point**, on a slow arc too: where the
/// ellipse runs at its minor semi-axis, half a zero of arc past the end
/// reads at it and thirty zeros past it reads clear of it; one in the
/// band's gap off the carrier and five zeros past is not read past.
#[test]
fn an_end_is_read_by_its_chord_on_a_slow_arc() {
    let carrier = ellipse();
    // At `t = 0` the ellipse runs at its minor semi-axis, 0.5 m/rad.
    let span = Span::new(&carrier, (-PI / 2.0, 0.0));
    let t = 0.5 * ZERO / 0.5;
    assert_eq!(read(&span, carrier.eval(t), t), "end");
    let t = 30.0 * ZERO / 0.5;
    assert_eq!(read(&span, carrier.eval(t), t), "none");
    // Five zeros of arc past the end and three off the carrier: the
    // greatest speed meters the parameter thirty zeros past, but the
    // chord is in the band's gap, so whether it is past is not read. Red
    // where the place reads the side alone.
    let t = 5.0 * ZERO / 0.5;
    let q = carrier.eval(t) + Vec3::unit_z() * (3.0 * ZERO);
    assert_eq!(read(&span, q, t), "escalated");
}

/// A hairpin spline: out along `y = 0` over its first knot span, back
/// along `y = 1e-6` over forty more, the two branches a thousand zero
/// bands apart.
fn hairpin() -> Curve3<f64> {
    hairpin_apart(1e-6)
}

/// A polyline out along `x` and back `apart` metres above it, the way
/// back in forty pieces.
fn hairpin_apart(apart: f64) -> Curve3<f64> {
    let mut points = vec![Point3::new(0.0, 0.0, 0.0), Point3::new(1.0, 0.0, 0.0)];
    for i in 0..=40 {
        points.push(Point3::new(1.0 - f64::from(i) / 40.0, apart, 0.0));
    }
    let n = points.len();
    let last = f64::from(u32::try_from(n - 1).unwrap());
    let mut knots = vec![0.0, 0.0];
    knots.extend((1..n - 1).map(|i| f64::from(u32::try_from(i).unwrap()) / last));
    knots.extend([1.0, 1.0]);
    Curve3::Nurbs(std::sync::Arc::new(
        geom::NurbsCurve3::new(
            geom_core::spline::KnotVector::clamped(knots, 1).unwrap(),
            points,
            vec![1.0; n],
        )
        .unwrap(),
    ))
}

/// **Past stands only on a nearest foot or a certificate.** On a hairpin
/// spline the span over the outgoing branch, seeded at its middle, finds
/// some interior points' feet on the return branch, past the span. That
/// foot is no nearest point, so `Past` is not taken from it: the span's
/// own walk keeps a piece at the point, and every interior point reads
/// on the span or escalates, never off it. Red where `Past` is read from
/// any foot.
#[test]
fn a_foot_on_a_hairpin_spline_far_branch_is_no_past() {
    let c = hairpin();
    let out = 1.0 / 42.0;
    let span = Span::new(&c, (0.0, out));
    let mid = 0.5 * out;
    for i in 1..100 {
        let q = c.eval(out * f64::from(i) / 100.0);
        assert!(
            !matches!(span.contact(q, mid, band()), Ok(None)),
            "{q:?}: an interior point read off the span"
        );
    }
}

/// **A foot held at an end reads past by its chord and the span's walk**
/// (module docs, "The held end"): on the ellipse's span `(0, 1)`, a point
/// of the carrier at `t = 2.5`, seeded at the span's middle. Its foot over
/// the span stops exactly at an end, where no side reads; the chord to
/// that end is past the band and the walk over the span clears the
/// point, so it is past the span and off it. Red where the held foot's
/// side is read: at the end `m` is zero, and the side straddles.
#[test]
fn a_foot_held_at_an_end_reads_past_by_its_chord_and_walk() {
    let c = ellipse();
    let span = Span::new(&c, (0.0, 1.0));
    let q = c.eval(2.5);
    let foot = span.foot(q, 0.5, band()).seed();
    assert!(
        foot == 0.0 || foot == 1.0,
        "the foot is held at an end: {foot}"
    );
    assert_eq!(place(span.place(q, 0.5, band())), "past");
    assert_eq!(read(&span, q, 0.5), "none");
}

/// **A foot held at an enclosing end is held there** (module docs, "The
/// held end"): at `Interval`, over an ellipse's span whose ends are
/// enclosures (`0.1 · 3` and `0.7 · 1.3`, a few ulps wide), the carrier's
/// point at `2.5` is held at an end, whose order against the foot's
/// parameter straddles zero, and reads past the span by its chord and
/// walk. Red where only an order decided zero names the end held: the
/// side is read at `m` within a few ulps of zero, and straddles
/// (`SpanRead::EndStraddle`; `sweep`'s cylinder tee refused its
/// union on that).
#[test]
fn a_foot_held_at_an_enclosing_end_reads_past_by_its_chord_and_walk() {
    use geom_core::{Interval, Real};
    let c: Curve3<Interval> = ellipse().fixture_at(geom_core::lift::Embed);
    let t0 = Interval::from_f64(0.1) * Interval::from_f64(3.0);
    let t1 = Interval::from_f64(0.7) * Interval::from_f64(1.3);
    let span = Span::new(&c, (t0, t1));
    let q = c.eval(Interval::from_f64(2.5));
    let got = span.place(q, Interval::from_f64(0.6), band());
    assert_eq!(got, Ok(Place::Past), "held at an enclosing end: {got:?}");
}

/// **A foot inside the span far from its point reads past by the walk**
/// ([`Span::place`]): on a steep ellipse (semi-axes 10 and 1), over the
/// span about its minor vertex at `π/2`, the carrier's point at the other
/// minor vertex, 2 m across, has its foot over the span at a stationary
/// point inside it, 2 m away. The walk clears the point of the span, so it
/// is past it. Red where a foot inside the span reads `Inside` whatever
/// its gap: a window through that point is not pruned past the span
/// (`sweep`'s steep-ellipse pocket ring missed its volumes on that).
#[test]
fn a_foot_far_inside_the_span_reads_past_by_the_walk() {
    let c = steep_ellipse();
    let (t0, t1) = (PI / 2.0 - 0.5, PI / 2.0 + 0.6);
    let span = Span::new(&c, (t0, t1));
    let q = c.eval(-PI / 2.0);
    let foot = span.foot(q, -PI / 2.0, band());
    assert!(
        foot.seed() > t0 && foot.seed() < t1 && foot.gap() > 1.0,
        "the foot is inside the span, far from the point: {} at {}",
        foot.seed(),
        foot.gap()
    );
    assert_eq!(place(span.place(q, -PI / 2.0, band())), "past");
}

fn spiric() -> Curve3<f64> {
    Curve3::Spiric {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
        ring: geom::RingTorus::fixture(3.0, 1.0, geom_core::Tol::witness()),
        offset: 0.5,
    }
}

fn steep_ellipse() -> Curve3<f64> {
    Curve3::Ellipse(geom::Ellipse::new(
        geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
        geom_core::Size::fixture(10.0),
        geom_core::Size::fixture(1.0),
    ))
}

/// **A point on the span reads inside whichever foot was found first**
/// ([`Span::place`]): on a polyline U whose branches lie 0.5 m apart, over
/// its whole span, the point at the top branch's middle, seeded at the
/// bottom branch's middle, has its foot there, a stationary point inside
/// the span 0.5 m away, both ends farther. The walk keeps a piece by the
/// point, and the foot searched from it is on it: `Inside`. Red where a
/// far foot reads past on its gap alone, or where the kept piece's own
/// foot is not searched.
#[test]
fn a_far_foot_keeps_its_place_where_the_walk_does_not_clear_the_point() {
    let points = vec![
        Point3::new(0.0, 0.0, 0.0),
        Point3::new(2.0, 0.0, 0.0),
        Point3::new(2.0, 0.5, 0.0),
        Point3::new(0.0, 0.5, 0.0),
    ];
    let c = Curve3::Nurbs(std::sync::Arc::new(
        geom::NurbsCurve3::new(
            geom_core::spline::KnotVector::clamped(
                vec![0.0, 0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0, 1.0],
                1,
            )
            .unwrap(),
            points,
            vec![1.0; 4],
        )
        .unwrap(),
    ));
    let span = Span::new(&c, (0.0, 1.0));
    let q = Point3::new(1.0, 0.5, 0.0);
    let foot = span.foot(q, 1.0 / 6.0, band());
    assert!(
        (foot.seed() - 1.0 / 6.0).abs() < 1e-9 && foot.gap() > 0.4,
        "the foot is on the bottom branch: {} at {}",
        foot.seed(),
        foot.gap()
    );
    assert_eq!(place(span.place(q, 1.0 / 6.0, band())), "inside");
}

/// **A far foot's point reads past whatever the whole carrier reads**
/// ([`Span::place`]): the carrier's point at the bottom vertex, moved
/// three zeros off the carrier, into the band's gap, read over the span
/// about the top vertex. The whole carrier is undecided, and the walk
/// clears the point of the span, 2 m off: past. Red where the foot's place
/// stands for the point's, or where the whole carrier is asked.
#[test]
fn a_far_foots_point_reads_past_where_the_carrier_is_undecided() {
    let c = steep_ellipse();
    let (t0, t1) = (PI / 2.0 - 0.5, PI / 2.0 + 0.6);
    let span = Span::new(&c, (t0, t1));
    let q = c.eval(-PI / 2.0) - Vec3::unit_y() * (3.0 * ZERO);
    let foot = span.foot(q, -PI / 2.0, band());
    assert!(
        foot.seed() > t0 && foot.seed() < t1 && foot.gap() > 1.0,
        "the foot is inside the span, far from the point: {} at {}",
        foot.seed(),
        foot.gap()
    );
    assert!(
        c.on_carrier(q, -PI / 2.0, band()).is_err(),
        "the whole carrier escalates"
    );
    assert_eq!(place(span.place(q, -PI / 2.0, band())), "past");
}

/// **A point the carrier cannot read reads off where the walk over the
/// span clears it** (module docs, "The composition"; `Span::read`'s
/// early clearance): on an ellipse bending near the band's own scale
/// at its major vertex (semi-axes 1 and `7·10⁻⁶`), over the span
/// `(−10⁻⁵, 10⁻⁵)` about that vertex, the point `15z` out along the major
/// axis is read by the carrier as neither on nor off (its closed-form
/// lower bound in the band, its gap at the vertex past it), and its foot
/// is the vertex, inside the span. The walk over the span clears it, so
/// it is off the span. Red where the walk is not read after an undecided
/// carrier: the read refuses on the carrier.
#[test]
fn a_point_the_carrier_cannot_read_reads_off_where_the_walk_over_the_span_clears_it() {
    let z = band().zero();
    let c = Curve3::Ellipse(geom::Ellipse::new(
        geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
        geom_core::Size::fixture(1.0),
        geom_core::Size::fixture(7e-6),
    ));
    let q = Point3::new(1.0 + 15.0 * z, 0.0, 0.0);
    assert!(
        c.on_carrier(q, 0.0, band()).is_err(),
        "the carrier neither reads the point on nor off"
    );
    let span = Span::new(&c, (-1e-5, 1e-5));
    assert_eq!(span.read(q, 0.0, band()), Ok(super::Reading::Off));
}

/// **A circle's foot is its nearest point, so its `Past` stands**: a
/// point on the unit circle read on the span `(0, 1)` with its seed a
/// half turn away is still read where it lies, never at another point's
/// foot. Red where a foot found for another point can be read.
#[test]
fn a_point_is_read_at_its_own_foot_whatever_the_seed() {
    let c = circle();
    let span = Span::new(&c, (0.0, 1.0));
    let q = c.eval(0.5);
    assert!(matches!(
        span.contact(q, 3.0, band()),
        Ok(Some(Hit::On { .. }))
    ));
    let far = c.eval(3.0);
    assert_eq!(read(&span, far, 0.5), "none");
}

/// **A place the band cannot read is off where the carrier reads the
/// point off.** A point thirty zeros off a circle beside its span's end,
/// its foot three zeros of arc inside the end: the chord to the end is
/// past the band, the side of the end is in the band's gap, and the
/// carrier reads the point off, so it is off the span. Red where an
/// undecided place escalates whatever the carrier says.
#[test]
fn an_undecided_place_beside_an_off_carrier_is_off() {
    let c = circle();
    let span = Span::new(&c, (0.2, 1.4));
    let speed = geom::carrier_speed::speed_at(&c, 1.4).unwrap();
    let t = 1.4 - 3.0 * ZERO / speed;
    let q = c.eval(t) + Vec3::unit_z() * (30.0 * ZERO);
    assert!(nearest(&c, (0.2, 1.4), q).is_err(), "the side is in band");
    assert_eq!(read(&span, q, t), "none");
}

/// **A point on a circle's axis is off its span with no side read.**
/// Every parameter of the carrier is its foot, and the one
/// [`geom::Curve3::foot`] reads is chosen, the seed itself: the point's
/// direction in the circle's plane is exactly zero, and
/// [`geom::Azimuth::near`] reads a zero direction as its reference. The
/// foot claims no nearest parameter. So a seed past the span puts
/// the foot past it, where a side read would decide a cut from an exact
/// zero, and a move off the axis would flip it (boss_union's span
/// branch, where a disc's three-arc rim puts the centroid of three of
/// its vertices on the axis). The carrier reads the point off, and that
/// is the answer at every seed, the middle included, with the carrier's
/// reading recorded and no row of the span's decided but the point's
/// chords to its ends, which no foot enters. Red where a side is read
/// first, and where the carrier's reading is dropped.
#[cfg(feature = "probe")]
#[test]
fn a_point_on_a_circles_axis_is_off_with_no_side_read() {
    use geom_core::Real;
    use geom_core::k_stats::{self, Probe};
    let p = Probe::from_f64;
    let c = Curve3::circle(
        Point3::new(p(0.0), p(0.0), p(1.0)),
        Vec3::new(p(0.0), p(0.0), p(1.0)),
        geom_core::Size::fixture(p(2.0)),
        Vec3::new(p(1.0), p(0.0), p(0.0)),
    );
    let centre = Point3::new(p(0.0), p(0.0), p(1.0));
    let foot = c.foot(centre, p(4.0 * PI / 3.0), band());
    assert!(
        foot.nearest().is_none(),
        "an axis point's foot claims no nearest parameter"
    );
    assert_eq!(
        foot.seed().0,
        4.0 * PI / 3.0,
        "an axis point's foot is its seed"
    );
    for (t0, t1) in [(2.0 * PI / 3.0, 4.0 * PI / 3.0), (PI, 5.0 * PI / 3.0)] {
        let span = Span::new(&c, (p(t0), p(t1)));
        let mid = 0.5 * (t0 + t1);
        for seed in [0.0, PI / 3.0, PI, 5.0 * PI / 3.0, TAU, mid] {
            k_stats::start_recording();
            let got = span.contact(centre, p(seed), band());
            let names: Vec<geom_core::Predicate> = k_stats::take_samples()
                .iter()
                .map(|s| s.predicate)
                .collect();
            let placed: Vec<geom_core::Predicate> = names
                .iter()
                .copied()
                .filter(|&n| {
                    <super::SpanRead as geom_core::decision::Decision>::of(n)
                        .is_some_and(|read| read != super::SpanRead::EndChord)
                })
                .collect();
            let label = format!("span ({t0}, {t1}), seed {seed}");
            assert!(matches!(got, Ok(None)), "{label}: {got:?}");
            assert!(placed.is_empty(), "{label}: a side was read: {placed:?}");
            assert!(
                names.contains(&geom::CarrierRead::Gap.erased()),
                "{label}: the carrier's reading is not recorded: {names:?}"
            );
        }
    }
}

/// **A point off a circle is off an arc of it with no side read**, one
/// opposite the arc's middle included: there [`Span::foot`]'s copy ties
/// ([`geom_core::period::Period::near`]), and no reading after it names
/// the copy. Red where a side is read before the carrier.
#[cfg(feature = "probe")]
#[test]
fn a_point_off_a_circle_is_off_an_arc_with_no_side_read() {
    use geom_core::Real;
    use geom_core::decision::Decision;
    use geom_core::k_stats::{self, Probe};
    use geom_core::period::PeriodRow;
    let p = Probe::from_f64;
    let c = Curve3::circle(
        Point3::new(p(0.0), p(0.0), p(0.0)),
        Vec3::new(p(0.0), p(0.0), p(1.0)),
        geom_core::Size::fixture(p(2.0)),
        Vec3::new(p(1.0), p(0.0), p(0.0)),
    );
    // The middle is 0, and `atan2` gives its antipode as π to the bit.
    let span = Span::new(&c, (p(-1.0), p(1.0)));
    for (at, ties) in [
        ((-2.0, 0.0), true),
        ((0.0, 2.0), false),
        ((2.0, 0.0), false),
    ] {
        let q = Point3::new(p(at.0), p(at.1), p(0.5));
        k_stats::start_recording();
        let got = span.read(q, p(0.0), band());
        let samples = k_stats::take_samples();
        assert!(matches!(got, Ok(super::Reading::Off)), "{at:?}: {got:?}");
        let on_a_mark = samples
            .iter()
            .any(|s| PeriodRow::of(s.predicate) == Some(PeriodRow::NearMark) && s.margin == 0.0);
        assert_eq!(on_a_mark, ties, "{at:?}: the copy ties at the antipode");
        let sides: Vec<_> = samples
            .iter()
            .filter_map(|s| super::SpanRead::of(s.predicate))
            .filter(|&read| read != super::SpanRead::EndChord)
            .collect();
        assert!(sides.is_empty(), "{at:?}: a side was read: {sides:?}");
    }
}

/// **On an arc, a refused member's window is its stretch of the arc**:
/// half of the circle and of the ellipse, each against a point standing
/// half an escalation off the carrier, out from its centre, beside a
/// parameter `at` of the span. `at`, whose point lies within the
/// escalation of the member, lies in the window (red where the piece it
/// is on is cleared), and the window is a few escalations of arc about it
/// (red where the walk keeps a piece it could clear, or falls back to the
/// whole span). Each is read again with a second point ten metres off,
/// so the member's ball is five metres across about a centre far from the
/// arc: `at` still lies in the window (red where the ball's radius is
/// left out of the reach, which clears every piece near `at`).
#[test]
fn a_refused_members_window_on_an_arc_is_its_stretch() {
    let esc = band().escalate();
    for (kind, carrier, centre) in [
        ("circle", circle(), Point3::new(0.0, 0.0, 1.0)),
        ("ellipse", ellipse(), Point3::origin()),
    ] {
        let span = Span::new(&carrier, (0.0, PI));
        let slowest = span.speed_inf().get();
        for at in [0.4, 1.3, 2.9] {
            let p = carrier.eval(at);
            let q = p + (p - centre).normalize() * (0.5 * esc);
            let point = geom::cover::Cover::points(vec![q]).unwrap();
            let (w0, w1) = span.window_near(Some(&point), band());
            let widest = 8.0 * esc / slowest;
            assert!(
                w1 - w0 <= widest,
                "{kind} at {at}: the window ({w0}, {w1}) is wider than {widest}"
            );
            assert!(
                w0 <= at && at <= w1,
                "{kind} at {at}: the point half an escalation from the member lies outside \
                 ({w0}, {w1})"
            );
            let far = q + Vec3::new(0.0, 0.0, 10.0);
            let pair = geom::cover::Cover::points(vec![q, far]).unwrap();
            let (w0, w1) = span.window_near(Some(&pair), band());
            assert!(
                w0 <= at && at <= w1,
                "{kind} at {at}: with a far second point, the point half an escalation from \
                 the member lies outside ({w0}, {w1})"
            );
        }
    }
}

/// **A refusal says which reading refused** ([`super::SpanRefusal`]):
/// on the circle's span, a point half the band off the carrier at the
/// span's middle refuses on the carrier, the place reading it inside;
/// a point on the carrier half the band past the span's start, its chord
/// to the start in band, refuses on the place; and a point half the band
/// off the carrier there refuses on both, ranked by the carrier's
/// ([`super::SpanRefusal::refused`]). Red where the readings are swapped,
/// which reads a wedge in band as a graze at the solid door's curved
/// edges, or the reverse, or where both rank by the place's.
#[test]
fn a_refusal_names_the_reading_it_rests_on() {
    use super::SpanRefusal;
    let half = 0.5 * (band().zero() + band().escalate());
    let carrier = circle();
    let span = Span::new(&carrier, (0.5, 2.5));
    let centre = Point3::new(0.0, 0.0, 1.0);
    let mid = carrier.eval(1.5);
    let off = mid + (mid - centre).normalize() * half;
    assert!(
        matches!(span.read(off, 1.5, band()), Err(SpanRefusal::Carrier(_))),
        "off the carrier in band, inside the span"
    );
    let past = carrier.eval(0.5 - half / 2.0);
    assert!(
        matches!(span.read(past, 0.5, band()), Err(SpanRefusal::Place(_))),
        "on the carrier, in band of the start: {:?}",
        span.read(past, 0.5, band())
    );
    let both = past + (past - centre).normalize() * (half / 2.0);
    let read = span.read(both, 0.5, band());
    assert!(
        matches!(read, Err(SpanRefusal::Both(refused))
            if refused.escalation().is_ok_and(|d| d.predicate == geom::CarrierRead::Gap.erased())),
        "off the carrier in band, in band of the start: {read:?}"
    );
}

/// **A window piece whose reach ties the ball's is kept, off the verdict
/// log** (ledger row F37): an exact tie at `f64`, and an `Interval` reach
/// astride the ball's, each keep the piece; a reach past it halves, and
/// one short of it keeps. Red where a tie halves, or the choice reaches
/// the log.
#[test]
fn a_window_piece_at_the_balls_reach_or_astride_it_is_kept() {
    use geom_core::Interval;
    let bracket = geom_core::k_stats::Bracket::open();
    assert!(!super::span::halves(0.5, 0.5), "an exact tie keeps");
    assert!(
        super::span::halves(0.75, 0.5),
        "a reach past the ball's halves"
    );
    assert!(
        !super::span::halves(0.25, 0.5),
        "a reach short of the ball's keeps"
    );
    assert!(
        !super::span::halves(
            Interval::from_bounds(0.4, 0.6),
            Interval::from_bounds(0.5, 0.5)
        ),
        "a reach astride the ball's keeps"
    );
    let recorded = bracket.finish();
    assert!(
        recorded.verdicts.is_empty() && recorded.escalations.is_empty(),
        "the halving choice reached the verdict log"
    );
}

/// **A standing's ending is its row's** ([`geom_core::ladder::Refusal::recourse`]):
/// a margin sizes the tolerance it offers before moving the geometry, a
/// reading in band with no margin moves the geometry, one a band or a
/// budget may settle takes the kernel limit's lever, and a limit has no
/// way through yet. Red where an ending is swapped between standings, or
/// a margin's is flattened to a fixed one.
#[test]
fn a_standings_ending_is_its_rows() {
    use geom_core::ladder::{Ending, Refusal};
    let diag = geom_core::k_stats::decide(
        geom::CarrierRead::Gap,
        geom_core::Margin::of(0.5 * (band().zero() + band().escalate())),
        band(),
    )
    .unwrap_err()
    .erased();
    for (standing, ending, words) in [
        (
            Refusal::Margin(diag),
            Ending::Sized(diag),
            diag.ending(geom_core::COINCIDENCE_RECOURSE),
        ),
        (
            Refusal::InBand,
            Ending::Move,
            geom_core::MOVE_RECOURSE.to_owned(),
        ),
        (
            Refusal::Unsettled,
            Ending::KernelLimit,
            geom_core::KERNEL_LIMIT_RECOURSE.to_owned(),
        ),
        (
            Refusal::Limit,
            Ending::NotYet,
            geom_core::NOT_YET_ENDING.to_owned(),
        ),
    ] {
        assert_eq!(standing.recourse(), ending, "{standing:?}");
        assert_eq!(ending.render(), words, "{standing:?}: its words");
    }
}

/// **A meeting's kernel fault names what faulted** ([`super::MeetKind`]):
/// a carrier the table misread, or the readings that contradict, which
/// every consumer of the group reports as given (`sweep`'s stacking door
/// returns it, `ring_path` panics with it). Red where either text is
/// rewritten or the two are swapped.
#[test]
fn a_meeting_fault_names_what_faulted() {
    use super::{MeetFault, MeetKind};
    for (fault, what) in [
        (MeetFault::Desync, "a carrier the meeting table misread"),
        (
            MeetFault::Contradiction {
                readings: "two readings",
            },
            "two readings",
        ),
    ] {
        assert!(
            matches!(fault.kind(), MeetKind::Fault { what: got } if got == what),
            "{fault:?}: {:?}",
            fault.kind()
        );
    }
}

/// **A point-on-span refusal stands as its carrier refusal does**, through
/// the meeting's fault: an escalation (any kind) ranked by its margin,
/// a walk past its budget unsettled, and a spline with no speed bound a
/// limit. Each groups as unread or escalated ([`super::MeetFault::kind`]),
/// and a boundary pass reads the same standing. Red where a walk refusal
/// is ranked as anything else at any of the three.
#[test]
fn a_point_on_span_refusal_stands_as_its_carrier_refusal() {
    use super::{MeetFault, MeetKind};
    use crate::curve_face::BoundaryRefusal;
    use geom::{CarrierEscalation, CarrierRefusal, PieceWalkRefusal};
    use geom_core::ladder::Refusal;
    let diag = geom_core::k_stats::decide(
        geom::CarrierRead::Gap,
        geom_core::Margin::of(0.5 * (band().zero() + band().escalate())),
        band(),
    )
    .unwrap_err()
    .erased();
    for (refused, standing) in [
        (
            CarrierRefusal::Escalated(CarrierEscalation::Gap(diag)),
            Refusal::Margin(diag),
        ),
        (
            CarrierRefusal::Escalated(CarrierEscalation::InBand(diag)),
            Refusal::Margin(diag),
        ),
        (
            CarrierRefusal::Escalated(CarrierEscalation::Straddle(diag)),
            Refusal::Margin(diag),
        ),
        (
            CarrierRefusal::Unwalked(PieceWalkRefusal::Exhausted),
            Refusal::Unsettled,
        ),
        (
            CarrierRefusal::Unwalked(PieceWalkRefusal::Unbounded),
            Refusal::Limit,
        ),
    ] {
        let fault = MeetFault::from(refused);
        assert_eq!(
            fault.refusal(),
            Ok(standing),
            "{refused:?}: the meeting's standing"
        );
        assert_eq!(
            BoundaryRefusal::of(fault).refusal(),
            Ok(standing),
            "{refused:?}: the boundary pass's standing"
        );
        let grouped = matches!(
            (refused, fault.kind()),
            (CarrierRefusal::Escalated(_), MeetKind::Escalated(_))
                | (CarrierRefusal::Unwalked(_), MeetKind::Unread(_))
        );
        assert!(grouped, "{refused:?}: grouped as {:?}", fault.kind());
    }
}

/// **A refused member's window is the whole span where the walk cannot
/// place it**, never an empty one: the boundary pass reads a member only
/// inside its window, so an empty window drops its meetings.
/// - On a rational spline whose middle weight is a million times its
///   ends', against a point a metre off it: its speed bound, set by the
///   fast ends, is so far above its speed through the slow middle that
///   the pieces there clear only at a width the budget does not reach,
///   and the walk runs past its budget.
/// - On a spline whose control points coincide: its greatest speed is
///   zero, so its pieces have no reach and the walk does not run.
///
/// Red where either fallback gives anything but the whole span.
#[test]
fn a_window_the_walk_cannot_place_is_the_whole_span() {
    let spline = |pts: [Point3<f64>; 3], weights: [f64; 3]| {
        Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(
                geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2)
                    .unwrap(),
                pts.to_vec(),
                weights.to_vec(),
            )
            .unwrap(),
        ))
    };
    let greatest = |c: &Curve3<f64>| geom::carrier_speed::speed_sup(c).get();
    let loose = spline(
        [
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(1.0, 1.0, 0.0),
            Point3::new(2.0, 0.0, 0.0),
        ],
        [1.0, 1e6, 1.0],
    );
    assert!(
        greatest(&loose) > 1e6,
        "the loose spline's speed bound: {}",
        greatest(&loose)
    );
    let span = Span::new(&loose, (0.0, 1.0));
    let member = geom::cover::Cover::points(vec![Point3::new(1.0, 1.0, 1.0)]).unwrap();
    assert_eq!(
        span.window_near(Some(&member), band()),
        (0.0, 1.0),
        "a walk past its budget"
    );
    let at = Point3::new(1.0, 2.0, 3.0);
    let still = spline([at; 3], [1.0; 3]);
    assert!(
        greatest(&still) == 0.0,
        "the still spline's speed bound: {}",
        greatest(&still)
    );
    let span = Span::new(&still, (0.0, 1.0));
    let member = geom::cover::Cover::points(vec![at]).unwrap();
    assert_eq!(
        span.window_near(Some(&member), band()),
        (0.0, 1.0),
        "a spline with no speed bound"
    );
}

/// The cubic hairpin of `geom`'s on-carrier rows, its branches `h`
/// apart, and an `Interval` box of `±r` about its point at `t = 0.08`.
fn cubic_hairpin(h: f64) -> Curve3<f64> {
    Curve3::Nurbs(std::sync::Arc::new(
        geom::NurbsCurve3::new(
            geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3)
                .unwrap(),
            vec![
                Point3::new(0.0, 0.0, 0.0),
                Point3::new(1.4, 0.0, 0.0),
                Point3::new(1.4, h, 0.0),
                Point3::new(0.0, h, 0.0),
            ],
            vec![1.0; 4],
        )
        .unwrap(),
    ))
}

fn boxed(p: Point3<f64>, r: f64) -> Point3<geom_core::Interval> {
    let w = |x: f64| geom_core::Interval::from_bounds(x - r, x + r);
    Point3::new(w(p.x), w(p.y), w(p.z))
}

/// **A span over a hairpin closer than the band reads `On` at the
/// seed's branch at `Interval`**. The whole span of a hairpin whose
/// branches lie 1e-10 apart, inside the 1e-9 zero, read the way an edge's
/// span is read: at a ±1e-10 box about a point of the near branch
/// (`t = 0.08`) seeded on the far branch, it reads `On` at `t ≈ 0.92`,
/// where the tangent is reversed, with nothing logged (the two branches'
/// gaps tie on the box, and the polish keeps the seed's); seeded at the
/// span's middle (the census's seed) it reads `On` at the near branch;
/// at `f64` it reads the near branch from the middle and the far branch
/// from the far seed, the foot polishing from its seed alone over the
/// span (`geom::Curve3::foot_within`), whose gap there is in the zero.
///
/// The carrier is not one an edge can hold: its tip speed is `1.5·h`, so
/// `EdgeCurve::certify` refuses it `SpanMeterCollapsed`. The row pins the
/// reader on a bare carrier: what a reader of the branch rests on is
/// the at-rest gate's embedding certificate (`DESIGN.md`
/// `[topology.tiers]`), and a reader that certifies the branch itself
/// turns it red.
#[test]
fn a_span_over_a_hairpin_closer_than_the_band_reads_on_at_the_seeds_branch() {
    use super::Reading;
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Interval, Real};
    let c = cubic_hairpin(1e-10);
    let p = c.eval(0.08);
    for (seed, at) in [(0.5, 0.08), (0.92, 0.92)] {
        let read = Span::new(&c, (0.0, 1.0)).read(p, seed, band());
        assert!(
            matches!(read, Ok(Reading::On { t, .. }) if (t - at).abs() < 1e-6),
            "f64, seed {seed}: on at {at}, the seed's branch: {read:?}"
        );
    }
    let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
    let span = Span::new(&ci, (Interval::from_f64(0.0), Interval::from_f64(1.0)));
    let far = span.read(boxed(p, 1e-10), Interval::from_f64(0.92), band());
    assert!(
        matches!(&far, Ok(Reading::On { t, .. }) if t.lo() > 0.5 && ci.deriv(*t).x.hi() < 0.0),
        "Interval, far seed: on at the far branch, its tangent reversed: {far:?}"
    );
    let mid = span.read(boxed(p, 1e-10), Interval::from_f64(0.5), band());
    assert!(
        matches!(&mid, Ok(Reading::On { t, .. }) if t.hi() < 0.5),
        "Interval, the span's middle: on at the near branch: {mid:?}"
    );
}

/// **A box straddling a near-full arc's gap is read past the span by no
/// copy of its parameter alone.** The arc is a gap of `1e-3` short of a
/// turn, the box sits off the circle astride the gap's start-side edge,
/// and its foot's parameter is named whole on one copy, which reads part
/// of the box past an end. The box's points beyond the gap have feet
/// inside the span. So the place is not `Past`: it refuses, its side
/// straddling.
#[test]
fn a_box_astride_a_near_full_arcs_gap_is_not_read_past() {
    use geom_core::Interval;
    let iv = |x: f64| Interval::from_bounds(x, x);
    let circle: Curve3<Interval> = Curve3::circle(
        Point3::new(iv(0.0), iv(0.0), iv(0.0)),
        Vec3::new(iv(0.0), iv(0.0), iv(1.0)),
        geom_core::Size::fixture(iv(1.0)),
        Vec3::new(iv(1.0), iv(0.0), iv(0.0)),
    );
    // Raw azimuths about `[-9e-4, 3e-4]` at radius 2: the gap, and past
    // the start into the span.
    let (lo, hi) = (-9e-4f64, 3e-4f64);
    let q = Point3::new(
        Interval::from_bounds(2.0 * lo.cos().min(hi.cos()), 2.0),
        Interval::from_bounds(2.0 * lo.sin(), 2.0 * hi.sin()),
        iv(0.0),
    );
    let got = nearest(&circle, (iv(0.0), iv(TAU - 1e-3)), q);
    assert!(
        !matches!(got, Ok(Place::Past)),
        "a box with feet inside the span reads past it: {got:?}"
    );
    // The same box wholly in the gap reads past.
    let (lo, hi) = (-9e-4f64, -2e-4f64);
    let q = Point3::new(
        Interval::from_bounds(2.0 * lo.cos().min(hi.cos()), 2.0 * hi.cos()),
        Interval::from_bounds(2.0 * lo.sin(), 2.0 * hi.sin()),
        iv(0.0),
    );
    let got = nearest(&circle, (iv(0.0), iv(TAU - 1e-3)), q);
    assert!(matches!(got, Ok(Place::Past)), "a box in the gap: {got:?}");
}

/// **A gap from a span's end is metered over the gap**
/// ([`Span::end_gap`], [`Span::end_gap_widened`]): on a thin ellipse,
/// where the speed moves most between a parameter and an end, the `Clear`
/// reading never exceeds the arc over the gap and the `Within` reading
/// never falls short of it, against a Simpson quadrature of `|C′|` (the
/// oracle). Each row reads both ends, the bare end and one widened by a
/// hundredth of a radian, at `f64` and at `Interval`, where the whole
/// `Clear` enclosure is at most the arc and the whole `Within` one at
/// least. The speed at the parameter alone, the meter the door replaces,
/// over-reads the arc on one side of a vertex and under-reads it on the
/// other: the row counts both, so it is red against that meter.
#[test]
fn a_gap_from_a_spans_end_is_metered_over_the_gap() {
    use super::GapMeter;
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Interval, Real};
    let thin = Curve3::Ellipse(geom::Ellipse::new(
        geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
        geom_core::Size::fixture(3.0),
        geom_core::Size::fixture(0.05),
    ));
    let thin_iv: Curve3<Interval> = thin.fixture_at(geom_core::lift::Embed);
    let speed = |t: f64| thin.ders1(t).1.norm();
    let arc = |a: f64, b: f64| {
        let n = 4000;
        let h = (b - a) / f64::from(n);
        let mut sum = speed(a) + speed(b);
        for i in 1..n {
            sum += speed(a + h * f64::from(i)) * if i % 2 == 1 { 4.0 } else { 2.0 };
        }
        sum * h / 3.0
    };
    let iv = Interval::from_f64;
    let (mut over, mut under, mut rows) = (0, 0, 0);
    for k in 0..40 {
        let (t0, t1) = (0.1 + 0.03 * f64::from(k), 0.2 + 0.07 * f64::from(k));
        let span = Span::new(&thin, (t0, t1));
        let span_iv = Span::new(&thin_iv, (iv(t0), iv(t1)));
        for end in [SpanEnd::Start, SpanEnd::Stop] {
            for by in [0.0, 1e-2] {
                for g in [1e-3, 1e-2, 0.1, -1e-2] {
                    // `g` inside the (widened) end, negative past it.
                    let (at, t) = match end {
                        SpanEnd::Start => (t0 - by, t0 - by + g),
                        SpanEnd::Stop => (t1 + by, t1 + by - g),
                    };
                    let true_arc = arc(t.min(at), t.max(at)).copysign(g);
                    let tol = 1e-12 * (1.0 + true_arc.abs());
                    let at_f64 = |meter| span.end_gap_widened(t, end, by, meter).value();
                    let at_iv = |meter| span_iv.end_gap_widened(iv(t), end, iv(by), meter).value();
                    let (clear, within) = (at_f64(GapMeter::Clear), at_f64(GapMeter::Within));
                    let (clear_iv, within_iv) = (at_iv(GapMeter::Clear), at_iv(GapMeter::Within));
                    let row = format!("{end:?} by {by} at t0 {t0}, t1 {t1}, gap {g}");
                    assert!(
                        clear.abs() <= true_arc.abs() + tol,
                        "clear over-reads: {row}"
                    );
                    assert!(
                        within.abs() + tol >= true_arc.abs(),
                        "within under-reads: {row}"
                    );
                    assert!(
                        clear_iv.lo().abs().max(clear_iv.hi().abs()) <= true_arc.abs() + tol,
                        "Interval clear over-reads: {row}"
                    );
                    assert!(
                        within_iv.lo().abs().min(within_iv.hi().abs()) + tol >= true_arc.abs()
                            && within_iv.lo().signum() == within_iv.hi().signum(),
                        "Interval within under-reads: {row}"
                    );
                    assert_eq!(clear.signum(), g.signum(), "{row}");
                    let pointwise = g * speed(t);
                    if pointwise.abs() > true_arc.abs() + tol {
                        over += 1;
                    }
                    if pointwise.abs() + tol < true_arc.abs() {
                        under += 1;
                    }
                    rows += 1;
                }
            }
        }
    }
    assert_eq!(rows, 40 * 2 * 2 * 4);
    assert!(
        over > 0 && under > 0,
        "the pointwise meter errs both ways: {over} over, {under} under"
    );
}

/// **A ball about a point is clear of the span only where its walk
/// decides it, in metres** (`Span::clear_by`). On the unit circle's arc
/// `(0, π/2)`, a point `1 + R + δ` from the centre on the arc's middle
/// ray lies `R + δ` from the arc: the ball of radius `R = 10⁻³` about it
/// is clear for `δ = 10 e` and not for `δ = 0` (within the band) or `−10 e`,
/// `e` the band's escalation; and an endless span is never clear.
#[test]
fn a_ball_is_clear_of_a_span_only_by_its_walk() {
    let circle = Curve3::circle(
        Point3::origin(),
        Vec3::unit_z(),
        geom_core::Size::fixture(1.0),
        Vec3::unit_x(),
    );
    let span = Span::new(&circle, (0.0, PI / 2.0));
    let (radius, e) = (1e-3, band().escalate());
    let ray = Vec3::new(1.0, 1.0, 0.0).normalize();
    let at = |delta: f64| Point3::origin() + ray * (1.0 + radius + delta);
    for (delta, clear) in [(10.0 * e, true), (0.0, false), (-10.0 * e, false)] {
        assert_eq!(span.clear_by(at(delta), radius, band()), clear, "δ {delta}");
    }
    let endless = Span::new(&circle, (0.0, TAU)).endless();
    assert!(!endless.clear_by(at(1.0), radius, band()));
}

/// The session band, for the end rule's rows: each reads at every ε row.
fn witness() -> Band {
    Band::linear(geom_core::Tol::witness()).unwrap()
}

/// A two-valued run reading, as the end rule reads it.
fn on_off(on: bool) -> RunReading {
    if on { RunReading::On } else { RunReading::Off }
}

/// The end rule's reading of a root, for the table: its place's name.
fn root(got: Result<super::RootPlace<f64>, super::RootUnplaced<f64>>) -> String {
    match got {
        Ok(super::RootPlace::Joined(joins)) => {
            let ends: Vec<String> = joins.ends().map(|(end, _)| format!("{end:?}")).collect();
            format!("Joined({})", ends.join(", "))
        }
        Ok(place) => format!("{place:?}"),
        Err(super::RootUnplaced::Band(gap)) => {
            format!("refused: {}", gap.diag().predicate)
        }
        Err(super::RootUnplaced::Run(..)) => "refused: a run".into(),
    }
}

/// A bare parameter's reading, in the same names.
fn bare(got: Result<Place, geom_core::Indeterminate>) -> String {
    match got {
        Ok(Place::Inside) => "Inside".into(),
        Ok(Place::Past) => "Past".into(),
        Ok(Place::End(end)) => format!("End({end:?})"),
        Err(diag) => format!("refused: {}", diag.predicate),
    }
}

/// **The end rule** (module docs): a root of the `x` axis, the span from
/// the origin to `1`, against a plane, the reader's object its
/// certificate reads (`curve_face::carrier_distance::run_on_plane`). The
/// plane through the root at a slope puts an end a stated number of zero
/// bands `ε` off it, `K` the band's escalation in zero bands:
///
/// - the start `(K + ½)ε` off, the root `(K − ½)ε` along (a root's point
///   lies within the band of its object, not on it): refuses on the
///   chord;
/// - the start `0.5ε` off, the root `K/2·ε` or `5K·ε` along, and the stop
///   `0.5ε` off with the root `K/2·ε` short of it or past it: the end's,
///   by the run;
/// - the root `0.3K·ε` along, the start that far or half that far off:
///   refuses on the chord;
/// - the root `0.9ε` along: the start's by its chord, no run read;
/// - a root `5K·ε` along with no run to either end: inside;
/// - a root a run joins to both ends (the plane holds the axis): joined
///   to neither, inside by its chords.
///
/// With no object ([`Span::place_param`]) the same roots read by their
/// chords alone. Red where an end owns its chord's ball whatever the
/// object reads there (the first row is the start's), and where the chord
/// alone reads an end (the second rows refuse or read inside).
#[test]
fn a_root_is_an_ends_by_its_chord_or_its_run_and_a_gap_chord_otherwise_refuses() {
    use crate::curve_face::carrier_distance::run_on_plane;
    let band = witness();
    let (z, k) = (band.zero(), band.k());
    let c = Curve3::line(Point3::origin(), geom_core::UnitVec3::along(Vec3::unit_x()));
    let span = Span::new(&c, (0.0, 1.0));
    const CHORD: &str = "refused: geom_brep::SpanRead::EndChord";
    // The plane through the `x` axis's point at `at`, its unit normal
    // tilted `sin` out of the axis's direction.
    let read = |t: f64, at: f64, sin: f64| {
        let normal = Vec3::new(sin, 0.0, (1.0 - sin * sin).sqrt());
        let plane = (Point3::new(at, 0.0, 0.0), normal);
        let on = |_, run| on_off(run_on_plane(plane, &c, run, band));
        root(span.place_root(t, on, band))
    };
    let (near, far) = (0.5 * k * z, 5.0 * k * z);
    for (label, t, at, sin, want, alone) in [
        (
            "the start (K + ½)ε off, the root (K − ½)ε along",
            (k - 0.5) * z,
            (k + 0.5) * z,
            1.0,
            CHORD,
            CHORD,
        ),
        (
            "the start 0.5ε off, the root K/2·ε along",
            near,
            near,
            0.5 * z / near,
            "Joined(Start)",
            CHORD,
        ),
        (
            "the start 0.5ε off, the root 5K·ε along",
            far,
            far,
            0.5 * z / far,
            "Joined(Start)",
            "Inside",
        ),
        (
            "the stop 0.5ε off, the root K/2·ε short of it",
            1.0 - near,
            1.0 - near,
            0.5 * z / near,
            "Joined(Stop)",
            CHORD,
        ),
        (
            "the stop 0.5ε off, the root K/2·ε past it",
            1.0 + near,
            1.0 + near,
            0.5 * z / near,
            "Joined(Stop)",
            CHORD,
        ),
        (
            "the start 0.3K·ε off, the root 0.3K·ε along",
            0.3 * k * z,
            0.3 * k * z,
            1.0,
            CHORD,
            CHORD,
        ),
        (
            "the start 0.15K·ε off, the root 0.3K·ε along",
            0.3 * k * z,
            0.3 * k * z,
            0.5,
            CHORD,
            CHORD,
        ),
        (
            "the root 0.9ε along",
            0.9 * z,
            0.9 * z,
            1.0,
            "End(Start)",
            "End(Start)",
        ),
        (
            "the start 5K·ε off, the root 5K·ε along",
            far,
            far,
            1.0,
            "Inside",
            "Inside",
        ),
        (
            "the plane holds the axis, the root 5K·ε along",
            far,
            far,
            0.0,
            "Inside",
            "Inside",
        ),
    ] {
        assert_eq!(read(t, at, sin), want, "{label}");
        assert_eq!(
            bare(span.place_param(t, band)),
            alone,
            "{label}, with no object"
        );
    }
}

/// **A foot held at an end reads the end rule's chords, as a parameter
/// does** (module docs, "The held end"): on the ellipse's span `(0, 1)`,
/// the carrier's point `0.3K·ε` and `0.5ε` past the stop along the arc.
/// Its foot over the span is held at the stop; the first's chord to it is
/// in the band's gap and refuses on that chord, the second's decides zero
/// and is the stop. The parameter itself reads the same of each.
#[test]
fn a_foot_held_at_an_end_reads_the_end_rules_chords() {
    let band = witness();
    let (z, k) = (band.zero(), band.k());
    let c = ellipse();
    let span = Span::new(&c, (0.0, 1.0));
    let speed = c.deriv(1.0).norm();
    for (arc, want) in [
        (0.3 * k, "refused: geom_brep::SpanRead::EndChord"),
        (0.5, "End(Stop)"),
    ] {
        let t = 1.0 + arc * z / speed;
        let q = c.eval(t);
        assert_eq!(
            span.foot(q, 0.5, band).seed(),
            1.0,
            "the foot is held at the stop"
        );
        let held = match span.place(q, 0.5, band) {
            Ok(place) => bare(Ok(place)),
            Err(refusal) => bare(Err(refusal.escalation().unwrap())),
        };
        assert_eq!(held, want, "{arc}ε past the stop, by its foot");
        assert_eq!(
            bare(span.place_param(t, band)),
            want,
            "{arc}ε past the stop, by its parameter"
        );
    }
}

/// What a root's place reads as, at any scalar: its place, the ends it is
/// joined to with their runs at `f64`, or the predicate it escalates on.
fn root_read<T: geom_core::Decide>(
    got: Result<super::RootPlace<T>, super::RootUnplaced<T>>,
    mid: impl Fn(T) -> f64,
) -> String {
    match got {
        Ok(super::RootPlace::Joined(joins)) => {
            let ends: Vec<String> = joins
                .ends()
                .map(|(end, r)| format!("{end:?} ({:.6}, {:.6})", mid(r.run.0), mid(r.run.1)))
                .collect();
            format!("Joined({})", ends.join(", "))
        }
        Ok(super::RootPlace::Inside) => "Inside".into(),
        Ok(super::RootPlace::Past) => "Past".into(),
        Ok(super::RootPlace::End(end)) => format!("End({end:?})"),
        Err(super::RootUnplaced::Band(gap)) => {
            format!("refused: {}", gap.diag().predicate)
        }
        Err(super::RootUnplaced::Run(..)) => "refused: a run".into(),
    }
}

/// **A root in a closed span's gap joined to both ends is the meeting of
/// each, in both lanes and on both copies** (module docs, "The root's
/// run"; C5): on the circle over the span `(0, 3π/2)`, the root at `7π/4`
/// in the gap, named `7π/4` or `−π/4`, at `f64` and as an enclosure, with
/// an object holding every run. Its runs are the gap's two halves,
/// `(−π/4, 0)` to the start and `(3π/2, 7π/4)` to the stop, whichever
/// copy names it. Red where a gap root joined both ways is neither end's
/// (it reads `Past`), and where its runs are read from its copy about the
/// middle (one run passes the other end, and the copies part).
#[test]
fn a_gap_root_joined_to_both_ends_is_each_ends_meeting() {
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Interval, Real};
    let c = circle();
    let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
    let (t0, t1) = (0.0, 1.5 * PI);
    let want = "Joined(Start (-0.785398, 0.000000), Stop (4.712389, 5.497787))";
    for t in [1.75 * PI, -0.25 * PI] {
        let f = Span::new(&c, (t0, t1)).place_root(t, |_, _| RunReading::On, band());
        assert_eq!(root_read(f, |x| x), want, "f64, the root named {t}");
        let i = Span::new(&ci, (Interval::from_f64(t0), Interval::from_f64(t1))).place_root(
            Interval::from_bounds(t - 1e-12, t + 1e-12),
            |_, _| RunReading::On,
            band(),
        );
        assert_eq!(
            root_read(i, |x| 0.5 * (x.lo() + x.hi())),
            want,
            "Interval, the root named {t}"
        );
    }
}

/// **A root past an end has one run, to that end, on any carrier**
/// (module docs, "The root's run"; C5): on the line over `(0, 1)`, an
/// object holding every run, the root at `1.5` past the stop is the
/// stop's meeting by the run `(1, 1.5)`, and the root at `−0.5` the
/// start's. Red where a past root is also asked the run through the span
/// to the other end: joined to both, it reads `Past` by its chords.
#[test]
fn a_root_past_an_end_has_one_run_to_that_end() {
    let c = line();
    let span = Span::new(&c, (0.0, 1.0));
    for (t, want) in [
        (1.5, "Joined(Stop (1.000000, 1.500000))"),
        (-0.5, "Joined(Start (-0.500000, 0.000000))"),
    ] {
        let got = span.place_root(t, |_, _| RunReading::On, band());
        assert_eq!(root_read(got, |x| x), want, "the root at {t}");
    }
}

/// **A root at an end whose side is undecided is answered only where
/// both its readings agree** (module docs, "The root's run"):
/// - on the line over `(0, 1)`, a root `5ε` along from the start, its
///   chord and its side both in the band's gap, joined to the start by
///   its run and not to the stop: read inside or past the start, it is
///   the start's meeting either way, and is;
/// - on the circle of radius 2 over `(0, 3π/2)`, a root `5ε` in arc
///   (`2.5ζ` in parameter) past the stop, the object holding the span and the root's run to the stop but
///   not the gap: read inside, it is joined to both ends and reads by its
///   chords, which escalate; read in the gap, it is the stop's. The two
///   readings part, so it escalates on its side.
///
/// Red where an undecided side escalates whatever its readings say (the
/// first row refuses), and where one reading is taken (the second
/// answers `Joined(Stop)` or refuses on the chord).
#[test]
fn a_root_at_an_undecided_side_is_answered_only_where_its_readings_agree() {
    let z = band().zero();
    let c = line();
    let span = Span::new(&c, (0.0, 1.0));
    let got = span.place_root(
        5.0 * z,
        |_, Run { root: a, end: b }: Run<f64>| on_off((a - b).abs() < 1e-3),
        band(),
    );
    assert_eq!(
        root_read(got, |x| x),
        "Joined(Start (0.000000, 0.000000))",
        "agreeing readings answer"
    );
    let c = circle();
    let t1 = 1.5 * PI;
    let span = Span::new(&c, (0.0, t1));
    let held =
        |_, Run { root: a, end: b }: Run<f64>| on_off(a.min(b) > -1e-6 && a.max(b) < t1 + 1e-6);
    let got = span.place_root(t1 + 2.5 * z, held, band());
    assert_eq!(
        root_read(got, |x| x),
        "refused: geom_brep::SpanRead::EndSide",
        "parting readings escalate on the side"
    );
}

/// **A whole turn leaves no gap** (module docs, "The root's run"; C5):
/// on the circle of radius 2 over the whole turn `(0, 2π)`, a root `5ε`
/// in arc (`2.5ζ` in parameter) past the seam, its chord and its side in the band's gap, joined to the
/// start by its run and not by the run round the turn, reads inside, the
/// start's meeting, and does not escalate. Red where a whole-turn span
/// opens a gap region beside its seam: there the run to the stop is the
/// start's own arc a turn on, the root reads joined to both, the
/// readings part and it escalates on its side.
#[test]
fn a_root_at_a_whole_turns_seam_reads_inside_and_does_not_escalate() {
    let z = band().zero();
    let c = circle();
    let span = Span::new(&c, (0.0, TAU));
    let got = span.place_root(
        2.5 * z,
        |_, Run { root: a, end: b }: Run<f64>| on_off((a - b).abs() < 1e-3),
        band(),
    );
    assert_eq!(
        root_read(got, |x| x),
        "Joined(Start (0.000000, 0.000000))",
        "a whole turn's seam root is the start's, read in one region"
    );
}

/// A run's answer and its log: the verdicts it recorded, then its
/// escalations, by predicate.
fn lane_log<R>(work: impl FnOnce() -> R) -> (R, Vec<String>) {
    let bracket = geom_core::k_stats::Bracket::open();
    let got = work();
    let rec = bracket.finish();
    let mut log: Vec<String> = rec
        .verdicts
        .iter()
        .map(|v| format!("{}:{:?}", v.predicate, v.sign))
        .collect();
    log.extend(
        rec.escalations
            .iter()
            .map(|e| format!("ESC {}", e.predicate())),
    );
    (got, log)
}

/// **A whole turn is read alike in both lanes, trail included, at `τ`
/// and an ulp either side of it** (`Span::place_root`'s whole-turn read,
/// the turn rule `Period::whole_turn`): on the circle of radius 2 over
/// `(0, t1)` for `t1` the `f64` `τ`, an ulp below and above it, and
/// `360°` in radians, a root `2.3ζ` in parameter from the seam on either
/// side, its side undecided, joined by its run to the end it lies by.
/// The `f64` witness and an `Interval` replay answer the same end and
/// log the same verdicts. Red where the whole turn is read as the exact
/// identity `t1 = t0 + P` (an enclosure of `τ` decides it at neither lane
/// alike, and an ulp off it refuses at `f64`).
#[test]
fn a_whole_turn_reads_alike_in_both_lanes_at_tau_and_an_ulp_off_it() {
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Interval, Real};
    let z = band().zero();
    let c = circle();
    let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
    let m = |x: Interval| 0.5 * (x.lo() + x.hi());
    for (name, t1) in [
        ("tau", TAU),
        ("tau - 1 ulp", f64::from_bits(TAU.to_bits() - 1)),
        ("tau + 1 ulp", f64::from_bits(TAU.to_bits() + 1)),
        ("360 degrees", 360.0_f64.to_radians()),
    ] {
        for t in [2.3123 * z, t1 - 2.3123 * z] {
            let on = |a: f64, b: f64| (a - b).abs() < 1e-3;
            let f = lane_log(|| {
                root_read(
                    Span::new(&c, (0.0, t1)).place_root(
                        t,
                        |_, Run { root: a, end: b }| on_off(on(a, b)),
                        band(),
                    ),
                    |x| x,
                )
            });
            let i = lane_log(|| {
                root_read(
                    Span::new(&ci, (Interval::from_f64(0.0), Interval::from_f64(t1))).place_root(
                        Interval::from_f64(t),
                        |_, Run { root: a, end: b }| on_off(on(m(a), m(b))),
                        band(),
                    ),
                    m,
                )
            });
            assert!(f.0.starts_with("Joined("), "{name}, t {t:e}: {f:?}");
            assert_eq!(f, i, "{name}, t {t:e}: the two lanes");
        }
    }
}

/// **A witness is taken from a foot inside its span and from no other**
/// ([`Span::witness_params`]), and no verdict of the choice is on the
/// record: a foot at an end or past either gives none beside the span's
/// middle, and so does one in the band's gap of an end or poisoned, which
/// hands on its escalation. Red where a foot is held to the span, and where
/// an undecided one is passed over in silence.
#[test]
fn a_witness_is_taken_from_a_foot_inside_its_span() {
    use geom_core::{Interval, Real};
    let l = line();
    let li: Curve3<Interval> = l.fixture_at(geom_core::lift::Embed);
    let k = Interval::from_f64;
    let (span, ispan) = (Span::new(&l, (1.0, 3.0)), Span::new(&li, (k(1.0), k(3.0))));
    for (foot, want, undecided) in [
        (1.5, vec![2.0, 1.25, 2.25], 0),
        (9.0, vec![2.0], 0),
        (-9.0, vec![2.0], 0),
        (1.0, vec![2.0], 0),
        (3.0, vec![2.0], 0),
        (1.0 + 3.0 * ZERO, vec![2.0], 1),
        (f64::NAN, vec![2.0], 2),
    ] {
        let (got, log) = lane_log(|| span.witness_params([foot], band()));
        assert_eq!(got, want, "the foot {foot}");
        let (boxed, boxed_log) = lane_log(|| ispan.witness_params([k(foot)], band()));
        assert_eq!(boxed.len(), want.len(), "the foot {foot} at Interval");
        for log in [log, boxed_log] {
            let escalated = log.iter().filter(|l| l.starts_with("ESC ")).count();
            assert_eq!(
                (escalated, log.len()),
                (undecided, undecided),
                "{foot}: {log:?}"
            );
        }
    }
}

/// **A whole turn the turn rule cannot settle escalates on it, with the
/// root's undecided side on the log** (`Span::place_root`; module docs,
/// "The root's run"): on the circle of radius 2 over `(0, 2π − 2.5ζ)`, its
/// gap `5ζ` in arc, between the band's zero and its escalation, a root
/// `5ε` in arc (`2.5ζ` in parameter) along from the start with its side
/// undecided asks whether the span leaves a gap, and the rule escalates
/// (`SpanRead::WholeTurn`). The place escalates on it, and the
/// side's own undecided reading reaches the log beside it. Red where that
/// return drops the side's record.
#[test]
fn an_undecided_whole_turn_escalates_with_the_sides_record() {
    let z = band().zero();
    let c = circle();
    let span = Span::new(&c, (0.0, TAU - 2.5 * z));
    let (got, log) = lane_log(|| {
        span.place_root(
            2.5 * z,
            |_, Run { root: a, end: b }: Run<f64>| on_off((a - b).abs() < 1e-3),
            band(),
        )
    });
    assert_eq!(
        root_read(got, |x| x),
        "refused: geom_brep::SpanRead::WholeTurn",
        "the whole turn undecided: {log:?}"
    );
    assert!(
        log.iter().any(|l| l == "ESC geom_brep::SpanRead::EndSide")
            || log
                .iter()
                .any(|l| l == "ESC geom_brep::SpanRead::EndStraddle"),
        "the undecided side's record is on the log: {log:?}"
    );
}

/// **The witnesses of a foot read alike in every lane, log included**
/// ([`Span::witness_params`]): on the circle, over an arc and over a whole
/// turn, a foot at each end and an ulp either side of it, one inside, and
/// one at the antipode of the arc's middle and either side of that, each
/// named a turn on too: one inside gives the witnesses of its own copy. Red
/// where a foot is named about the middle and held: rounding takes a foot
/// at the antipode to one end, and an enclosure always to the stop.
#[test]
fn a_foot_gives_the_same_witnesses_in_every_lane() {
    use geom_core::{Interval, Real, test_support::RawEnds as _};
    let c = circle();
    let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
    let m = |x: Interval| 0.5 * (x.lo() + x.hi());
    let ulp = |x: f64| f64::from_bits(x.to_bits() + 1) - x;
    let show = |w: Vec<f64>| w.iter().map(|x| format!("{x:.6}")).collect::<Vec<_>>();
    let mut spans = vec![(0.0, TAU), (0.3, 0.3 + TAU), (0.3, 0.3 + 1.5 * PI)];
    spans.extend((0..20).map(|i| 0.22 * f64::from(i)).map(|x| (x, x + PI)));
    for (t0, t1) in spans {
        let span = Span::new(&c, (t0, t1));
        let ispan = Span::new(&ci, (Interval::from_f64(t0), Interval::from_f64(t1)));
        let far = 0.5 * (t0 + t1) + PI;
        for at in [t0, t1, far, far - TAU, t0 + 0.7] {
            for f in [at - ulp(at), at, at + ulp(at), at + TAU] {
                let (point, log) = lane_log(|| show(span.witness_params([f], band())));
                if at == t0 + 0.7 {
                    let own = [0.5 * (t0 + at), 0.5 * (at + t1)];
                    assert_eq!(point[1..], show(own.to_vec()), "({t0}, {t1}), the foot {f}");
                }
                for over in [
                    Interval::from_f64(f),
                    Interval::from_bounds(f - 4e-15, f + 4e-15),
                ] {
                    let (boxed, boxed_log) = lane_log(|| ispan.witness_params([over], band()));
                    let boxed = show(boxed.into_iter().map(m).collect());
                    let at = format!("({t0}, {t1}), the foot {f:e} over {over:?}");
                    assert_eq!((boxed, boxed_log), (point.clone(), log.clone()), "{at}");
                }
            }
        }
    }
}

/// **A point at a span's end logs alike at a point and over a box.** The
/// end's own point, over a box whose chord to the end decides zero and
/// whose gap at the foot is in band: the end answers, and the carrier is
/// not asked. Red where the carrier is read first (`f64` logs
/// `CarrierRead::Gap`, the box `CarrierRead::Clear`).
#[test]
fn a_point_at_an_end_logs_alike_over_a_box() {
    use geom_core::k_stats::Bracket;
    use geom_core::{Interval, UnitVec3};
    fn read<T: geom::StoresFoot>(x: T) -> (bool, Vec<String>, usize) {
        let origin = Point3::new(x, T::zero(), T::zero());
        let (dir, _) = UnitVec3::chord(Vec3::new(T::one(), T::zero(), T::zero()));
        let c = Curve3::Line(geom::Line { origin, dir });
        let span = Span::new(&c, (T::zero(), T::one()));
        let bracket = Bracket::open();
        let got = span.contact(origin, T::from_f64(0.5), band());
        let log = bracket.finish();
        (
            matches!(got, Ok(Some(Hit::End(SpanEnd::Start)))),
            log.verdicts.iter().map(|v| format!("{v:?}")).collect(),
            log.escalations.len(),
        )
    }
    let at_f64 = read(2.0);
    assert!(at_f64.0, "at the start");
    let w = 0.4 * ZERO;
    assert_eq!(at_f64, read(Interval::from_bounds(2.0 - w, 2.0 + w)));
}

/// **A point past a span's end, on its carrier, is recorded alike in
/// every lane.** The point's gap to its carrier reads zero at `f64`. Over
/// a box a little wider than the band's zero it is undecided, and the
/// carrier's clearance is read after it: undecided too where the box lies
/// off the carrier, zero where it lies along it. The point is off the span
/// in every lane, so the record says that and nothing of which reading of
/// the carrier decided. Red where a reading of the carrier stays on the
/// record.
#[test]
fn a_point_past_a_span_on_its_carrier_is_recorded_alike() {
    use geom_core::{Interval, Real, Sym, SymBudget, UnitVec3, sym};
    fn read<T: geom::StoresFoot>(arc: bool, [along, off]: [T; 2]) -> (bool, Vec<String>) {
        let (o, x) = (T::zero(), T::one());
        let origin = Point3::new(o, o, o);
        let c = if arc {
            Curve3::Circle(geom::Circle::new(
                geom::Frame::new(origin, Vec3::new(o, o, x), Vec3::new(x, o, o)),
                geom_core::Size::fixture(x),
            ))
        } else {
            let (dir, _) = UnitVec3::chord(Vec3::new(x, o, o));
            Curve3::Line(geom::Line { origin, dir })
        };
        let span = Span::new(&c, (o, x));
        let q = c.eval(T::from_f64(2.0) + along) + Vec3::new(o, o, off);
        let (got, log) = lane_log(|| span.contact(q, T::from_f64(0.5), band()));
        (matches!(got, Ok(None)), log)
    }
    let over = 1.1 * ZERO;
    let mut parted = Vec::new();
    for arc in [false, true] {
        let point = read(arc, [0.0, 0.0]);
        assert!(point.0, "off the span at f64, arc {arc}");
        for along in [false, true] {
            let place = |x: Interval| {
                let o = Interval::zero();
                if along { [x, o] } else { [o, x] }
            };
            let wide = Interval::from_bounds(0.0, over);
            let boxed = read(arc, place(wide));
            let budget = SymBudget {
                max_terms: 512,
                max_degree: 16,
            };
            let (symbolic, _) = sym::with_session(budget, || {
                let o = Sym::<Interval>::zero();
                let x = Sym::param_over(sym::ParamSymbol::new(1), wide, 0.0, over);
                read(arc, if along { [x, o] } else { [o, x] })
            });
            for (lane, got) in [("Interval", boxed), ("Sym<Interval>", symbolic)] {
                if got != point {
                    parted.push(format!(
                        "arc {arc}, box along {along}, {lane}: {got:?}, f64 {point:?}"
                    ));
                }
            }
        }
    }
    assert!(parted.is_empty(), "the lanes part: {parted:#?}");
}

/// **A point of a line over a wide box is inside its span.** The point is
/// the line's own at every value of its parameter, so its distance is
/// decided zero as an identity while its enclosure is far wider than the
/// escalation. With the read door shut nothing proves it near first. Red
/// where such a zero is taken for impossible.
#[test]
fn a_lines_own_point_over_a_wide_box_is_inside() {
    use geom_core::{Interval, Real, Sym, SymBudget, UnitVec3, sym};
    let budget = SymBudget {
        max_terms: 512,
        max_degree: 16,
    };
    let shut = sym::SymRules {
        read_door: false,
        ..sym::SymRules::shipped()
    };
    let (got, _) = sym::with_session_rules(budget, shut, || {
        type S = Sym<Interval>;
        let (o, x) = (S::zero(), S::one());
        let (dir, _) = UnitVec3::chord(Vec3::new(x, o, o));
        let c = Curve3::Line(geom::Line {
            origin: Point3::new(o, o, o),
            dir,
        });
        let wide = Interval::from_bounds(0.3, 0.7);
        let t = S::param_over(sym::ParamSymbol::new(1), wide, 0.3, 0.7);
        let [y, z] = [2, 3].map(|n| S::param_over(sym::ParamSymbol::new(n), wide, 0.3, 0.7));
        let hop = ((y + z) - z) - y;
        let q = Point3::new(t, hop, hop);
        Span::new(&c, (o, x)).place(q, t, band())
    });
    assert!(matches!(got, Ok(Place::Inside)), "{got:?}");
}

/// **A point that crosses a span's end over a box turns its record, or
/// leaves it undecided.** On a line's span `(0, 1)`, beside the witness's
/// point past the stop: a box inside the span answers the same question
/// the other way, under the same name, which a comparison reads as a
/// turn; a box over the end answers nothing, and the record is one
/// escalation under that name. Red where being inside is recorded under
/// a name of its own, or where the end's crossing is answered.
#[test]
fn a_point_that_crosses_a_spans_end_turns_its_record() {
    use geom_core::{Interval, UnitVec3};
    fn read<T: geom::StoresFoot>(along: T) -> (Option<bool>, Vec<String>) {
        let (o, x) = (T::zero(), T::one());
        let origin = Point3::new(o, o, o);
        let (dir, _) = UnitVec3::chord(Vec3::new(x, o, o));
        let c = Curve3::Line(geom::Line { origin, dir });
        let span = Span::new(&c, (o, x));
        let (got, log) = lane_log(|| span.contact(Point3::new(along, o, o), along, band()));
        (got.ok().map(|hit| hit.is_some()), log)
    }
    let over = |at: f64, r: f64| read(Interval::from_bounds(at - r * ZERO, at + r * ZERO));
    let witness = read(1.5);
    assert_eq!(
        witness,
        (
            Some(false),
            vec![format!("{}:Positive", SpanRead::On.key())]
        )
    );
    let (on, log) = over(0.5, 0.1);
    assert_eq!(on, Some(true));
    assert_eq!(
        log,
        [
            format!("{}:Zero", SpanRead::On.key()),
            format!("{}:Zero", SpanRead::At.key())
        ],
        "the same question, turned"
    );
    let (on, log) = over(1.0, 20.0);
    assert_eq!(on, None, "a box over the end is not answered");
    assert_eq!(log, [format!("ESC {}", SpanRead::On.key())]);
}

/// **A place that turns over a box is not recorded as its witness's**
/// ([`Span::place`]). The span is one leg of a carrier that comes back
/// within about ten zeros of itself, and the point rides the other leg:
/// past the span where the span's walk clears it, and inside, by its
/// foot, where they do not. Red where an undecided gap, walk or carrier is read
/// as "not past": a box holding both kinds of member then answers
/// `Inside` with a clean record, a member's own.
#[test]
fn a_place_that_turns_over_a_box_is_not_recorded_as_its_witness() {
    use geom_core::Interval;
    fn read<T: geom::StoresFoot>(
        (c, span, near): (&Curve3<T>, (T, T), T),
        q: Point3<T>,
    ) -> (Option<Place>, Vec<String>) {
        let span = Span::new(c, span);
        let (got, log) = lane_log(|| span.place(q, near, band()));
        (got.ok(), log)
    }
    let mut poses = Vec::new();
    for k in 0..12 {
        let h = (9.6 + 0.2 * f64::from(k)) * ZERO;
        let knots = vec![0.0, 0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0, 1.0];
        let points = [(0.0, 0.0), (1e-3, 0.0), (1e-3, h), (0.0, h)];
        let legs = Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(
                geom_core::spline::KnotVector::clamped(knots, 1).unwrap(),
                points.map(|(x, y)| Point3::new(x, y, 0.0)).to_vec(),
                vec![1.0; 4],
            )
            .unwrap(),
        ));
        let thin = Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            geom_core::Size::fixture(1e-6),
            geom_core::Size::fixture(0.5 * h),
        ));
        poses.push((legs, (0.7, 0.98), 0.18));
        poses.push((thin, (0.8, 2.3), -1.57));
    }
    let mut certified = Vec::new();
    for (c, (t0, t1), at) in poses {
        let q = c.eval(at);
        let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
        let pt = |x: f64| Interval::from_bounds(x, x);
        let mid = 0.5 * (t0 + t1);
        for r in [0.3 * ZERO, 0.6 * ZERO] {
            let over = Point3::new(pt(q.x), Interval::from_bounds(q.y - r, q.y + r), pt(q.z));
            let boxed = read((&ci, (pt(t0), pt(t1)), pt(mid)), over);
            let members = [-r, 0.0, r].map(|dy| read((&c, (t0, t1), mid), q + Vec3::unit_y() * dy));
            let clean = !boxed.1.iter().any(|l| l.starts_with("ESC"));
            if clean && members.contains(&boxed) && members.iter().any(|m| m.0 != boxed.0) {
                certified.push((c.kind(), r, boxed.0, members.map(|m| m.0)));
            }
        }
    }
    assert!(
        certified.is_empty(),
        "{} boxes hold two places under one record: {certified:#?}",
        certified.len()
    );
}

/// **A point read on by a restart is placed by the restart's own
/// parameter, and its record says a restart answered** ([`Span::read`]).
/// On the hairpin, a point of the return branch read from a seed on the
/// outgoing one, whose foot there is `10⁻⁶` away. Over the whole hairpin
/// the restart's parameter is inside the span, and handed back. Over a
/// span that ends on the return branch short of the point, the foot is
/// inside the span and the restart's parameter past its end. Over a span
/// that starts past the point's place on the outgoing branch, the foot is
/// held at the start and the restart's parameter is inside. Red where the
/// foot's place stands for the restart's, or where the record does not
/// say a restart answered.
#[test]
fn a_restarts_point_is_placed_by_its_own_parameter() {
    let c = hairpin();
    let seed = 0.5 / 41.0;
    let at = 0.4;
    let q = c.eval(at);
    let (got, log) = lane_log(|| Span::new(&c, (0.0, 1.0)).read(q, seed, band()));
    let Ok(super::Reading::On { t, .. }) = got else {
        panic!("on the whole hairpin: {got:?}");
    };
    assert!((t - at).abs() < 1e-6, "at the point's own branch: {t}");
    let verdicts: Vec<_> = log
        .iter()
        .filter(|l| !l.starts_with("ESC"))
        .map(String::as_str)
        .collect();
    assert_eq!(
        verdicts,
        [
            format!("{}:Zero", SpanRead::On.key()),
            format!("{}:Zero", SpanRead::At.key()),
            format!("{}:Positive", SpanRead::Restarted.key())
        ]
    );
    let short = Span::new(&c, (0.0, 0.2));
    let foot = short.foot(q, seed, band());
    assert!(
        foot.seed() > 0.0 && foot.seed() < 1.0 / 41.0 && foot.gap() > 100.0 * ZERO,
        "the span's foot is on the outgoing branch: {} at {}",
        foot.seed(),
        foot.gap()
    );
    assert!(
        matches!(short.read(q, seed, band()), Ok(super::Reading::Off)),
        "off the short span"
    );
    // The outgoing branch cut past the point's place on it: the foot is
    // held at that end, and the point is on the span all the same.
    let start = 0.018;
    let cut = Span::new(&c, (start, 1.0));
    let held = cut.foot(q, start, band());
    assert!(
        held.seed() == start && held.gap() > 0.1,
        "the span's foot is held at the start: {} at {}",
        held.seed(),
        held.gap()
    );
    let got = cut.read(q, start, band());
    assert!(
        matches!(got, Ok(super::Reading::On { t, .. }) if (t - at).abs() < 1e-6),
        "on the cut span: {got:?}"
    );
}

/// **No box is read as its witness is over members that answer
/// otherwise, on any road** (ERROR-DESIGN E6; [`Span::place`]). Points
/// about an end and about the middle of an arc of two ellipses and a
/// spiric, off the carrier's plane by up to a few bands, each boxed along
/// one axis at a time. Where a box answers with its witness's record,
/// every sampled member answers the same. The first case is a point 10.5
/// zeros of arc inside the start and 11 off the plane, boxed by 12: a
/// member across the end has its foot held there, where the box's was a
/// seed inside. The long arc holds the other: past the start by as much
/// and 1000 off, boxed by 40, the box's seed clamped onto the end that a
/// member's foot is clear inside of. Red where a side, or which end holds
/// the foot, is read at a searched foot, or where a point clear of the
/// span keeps its foot's place.
#[test]
fn a_box_read_as_its_witness_holds_no_member_placed_otherwise() {
    use geom_core::{Interval, Real};
    let ellipse = |a: f64, b: f64| {
        Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
            geom_core::Size::fixture(a),
            geom_core::Size::fixture(b),
        ))
    };
    let (mut inside, mut past, mut turned) = (0, 0, Vec::new());
    for (kind, c, (t0, t1)) in [
        ("ellipse", ellipse(3.0, 0.5), (-0.4, 5.8)),
        ("thin ellipse", ellipse(3.0, 0.02), (0.3, 4.0)),
        ("short arc", ellipse(3.0, 1.0), (0.5, 2.6)),
        ("long arc", ellipse(3.0, 1.0), (0.5, 5.0)),
        ("spiric", spiric(), (0.4, 3.0)),
        ("circle", circle(), (0.0, 1.0)),
        ("line", line(), (0.0, 1.0)),
    ] {
        let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
        let of = |x: f64| Interval::from_bounds(x, x);
        let span = Span::new(&c, (t0, t1));
        let boxed_span = Span::new(&ci, (of(t0), of(t1)));
        let speed = |t: f64| c.deriv(t).norm();
        let mid = 0.5 * (t0 + t1);
        let across = mid + core::f64::consts::PI;
        for (from, arcs) in [
            (t0, &[-30.0, -10.5, -1.5, 1.5, 10.5, 30.0][..]),
            (t1, &[-30.0, -10.5, 1.5, 10.5][..]),
            (mid, &[0.0][..]),
            (across, &[0.0][..]),
        ] {
            for &arc in arcs {
                let t = from + arc * ZERO / speed(from);
                for off in [0.0, 5.0, 11.0, 40.0, 1000.0] {
                    let q = c.eval(t) + Vec3::unit_z() * (off * ZERO);
                    let (x, y, z) = (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z());
                    let along = c.deriv(t).normalize();
                    for (axis, half) in [
                        (x, 12.0),
                        (x, 40.0),
                        (y, 12.0),
                        (y, 40.0),
                        (z, 12.0),
                        (along, 40.0),
                        (x, 2.0),
                        (z, 2.0),
                    ] {
                        let at = |by: f64| q + axis * (by * half * ZERO);
                        let (lo, hi) = (at(-1.0), at(1.0));
                        let over = |a: f64, b: f64| Interval::from_bounds(a.min(b), a.max(b));
                        let over =
                            Point3::new(over(lo.x, hi.x), over(lo.y, hi.y), over(lo.z, hi.z));
                        let (witness, w_log) = lane_log(|| span.place(q, mid, band()));
                        let (got, log) =
                            lane_log(|| boxed_span.place(over, Interval::from_f64(mid), band()));
                        if got.is_err() || log != w_log {
                            continue;
                        }
                        match witness {
                            Ok(Place::Inside) => inside += 1,
                            Ok(Place::Past) => past += 1,
                            _ => {}
                        }
                        for i in -8..=8 {
                            let member = span.place(at(f64::from(i) / 8.0), mid, band());
                            if member.is_ok() && member != witness {
                                turned.push(format!(
                                    "{kind} {arc} from {from}, {off} off, box {half} on {axis:?}: \
                                     {witness:?}, member {i}/8 {member:?}"
                                ));
                            }
                        }
                    }
                }
            }
        }
    }
    // A circle's axis: the box has no angle, its members have, one of them
    // the arc's own.
    let c = circle();
    let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
    let of = |x: f64| Interval::from_bounds(x, x);
    let (q, w) = (Point3::new(-5.0 * ZERO, 3.0 * ZERO, 1.0), 20.0 * ZERO);
    let about = |x: f64| Interval::from_bounds(x - w, x + w);
    let over = Point3::new(about(q.x), about(q.y), of(1.0));
    let boxed = Span::new(&ci, (of(0.0), of(1.0)));
    assert_eq!(boxed.place(over, of(0.5), band()), Ok(Place::Past));
    for (x, y) in [(0.0, 0.0), (1.0, 1.0), (-1.0, 1.0), (1.0, -1.0)] {
        let member = Point3::new(q.x + x * w, q.y + y * w, 1.0);
        let got = Span::new(&c, (0.0, 1.0)).place(member, 0.5, band());
        assert_eq!(got, Ok(Place::Past), "about the axis, {x} {y}");
    }
    assert!(
        nearest(&ci, (of(0.0), of(1.0)), over).is_err(),
        "a box with no angle has no nearest point"
    );
    assert!(
        inside > 10 && past > 10,
        "boxes read as their witness: {inside} inside, {past} past"
    );
    assert!(
        turned.is_empty(),
        "{} turned: {:#?}",
        turned.len(),
        &turned[..turned.len().min(8)]
    );
}

/// **A place, and an end, are recorded whole**: inside, at each end and
/// past record apart, for both of the span's questions; and a point at
/// one end whose chord to the other is undecided leaves that escalation.
/// Red where [`Place`]'s record tells no end from inside, no past from
/// within or no end from the other, or where the other end's chord is
/// superseded.
#[test]
fn a_place_and_an_end_are_recorded_whole() {
    let c = line();
    let span = Span::new(&c, (0.0, 1.0));
    let within = |s: &str| format!("{}:{s}", SpanRead::Within.key());
    let on = |s: &str| format!("{}:{s}", SpanRead::On.key());
    let at = |s: &str| format!("{}:{s}", SpanRead::At.key());
    for (t, place, read) in [
        (
            0.0,
            vec![within("Zero"), at("Negative")],
            vec![on("Zero"), at("Negative")],
        ),
        (
            0.5,
            vec![within("Zero"), at("Zero")],
            vec![on("Zero"), at("Zero")],
        ),
        (
            1.0,
            vec![within("Zero"), at("Positive")],
            vec![on("Zero"), at("Positive")],
        ),
        (1.5, vec![within("Positive")], vec![on("Positive")]),
    ] {
        let q = c.eval(t);
        assert_eq!(
            lane_log(|| span.place(q, 0.5, band())).1,
            place,
            "place at {t}"
        );
        assert_eq!(
            lane_log(|| span.read(q, 0.5, band())).1,
            read,
            "read at {t}"
        );
    }
    let short = Span::new(&c, (0.0, 5.0 * ZERO));
    // The start's own chord decides first, so the stop is the end whose
    // reading leaves the start's chord behind it.
    let (got, log) = lane_log(|| short.read(c.eval(5.0 * ZERO), 0.0, band()));
    assert_eq!(got, Ok(super::Reading::End(SpanEnd::Stop)));
    assert_eq!(
        log,
        [
            on("Zero"),
            at("Positive"),
            format!("ESC {}", SpanRead::EndChord.key())
        ]
    );
}

/// **A box that reads the stop where its member reads the start says so.**
/// On a span `1.5ε` long, a box over `0.8ε` to `1.2ε` from the start is
/// within the zero of the stop and undecided of the start, and its member
/// at `0.8ε` is within the zero of both (`Span::end_rule`). Each reader
/// leaves the start's chord undecided on the log beside the box's answer.
/// Red where one drops it: a leaf would then certify an end its member does
/// not read.
#[test]
fn a_box_at_two_near_ends_leaves_the_starts_chord_on_the_log() {
    use geom_core::{Interval, Real};
    fn ends<T: geom_core::Decide + geom::StoresFoot>(
        [line, circle]: [&Curve3<T>; 2],
        [stop, at]: [T; 2],
    ) -> Vec<(&'static str, Option<SpanEnd>, usize)> {
        let end = |place| match place {
            Place::End(end) => Some(end),
            Place::Inside | Place::Past => None,
        };
        let half = |x: T| x * T::from_f64(0.5);
        let span = Span::new(line, (T::zero(), stop));
        let q = line.eval(at);
        let escalations = |log: Vec<String>| log.iter().filter(|l| l.starts_with("ESC")).count();
        let (read, read_log) = lane_log(|| span.read(q, at, band()));
        let (place, place_log) = lane_log(|| span.place(q, at, band()));
        let (param, param_log) = lane_log(|| span.place_param(at, band()));
        let (root, root_log) = lane_log(|| span.place_root(at, |_, _| RunReading::Off, band()));
        // The circle's radius is 2, so half the arc is its parameter.
        let (near, near_log) =
            lane_log(|| nearest(circle, (T::zero(), half(stop)), circle.eval(half(at))));
        vec![
            (
                "read",
                match read {
                    Ok(super::Reading::End(end)) => Some(end),
                    _ => None,
                },
                escalations(read_log),
            ),
            ("place", place.ok().and_then(end), escalations(place_log)),
            (
                "place_param",
                param.ok().and_then(end),
                escalations(param_log),
            ),
            (
                "place_root",
                match root {
                    Ok(super::RootPlace::End(end)) => Some(end),
                    _ => None,
                },
                escalations(root_log),
            ),
            (
                "place_nearest",
                near.ok().and_then(end),
                escalations(near_log),
            ),
        ]
    }
    let (line, circle) = (line(), circle());
    for (reader, end, undecided) in ends([&line, &circle], [1.5 * ZERO, 0.8 * ZERO]) {
        assert_eq!(
            (end, undecided),
            (Some(SpanEnd::Start), 0),
            "the member's {reader}"
        );
    }
    let (line, circle) = (
        line.fixture_at::<Interval>(geom_core::lift::Embed),
        circle.fixture_at::<Interval>(geom_core::lift::Embed),
    );
    let over = Interval::from_bounds(0.8 * ZERO, 1.2 * ZERO);
    for (reader, end, undecided) in ends([&line, &circle], [Interval::from_f64(1.5 * ZERO), over]) {
        assert_eq!(end, Some(SpanEnd::Stop), "the box's {reader}");
        assert!(undecided > 0, "the box's {reader} leaves nothing undecided");
    }
}

/// **A span's restarted parameter is said to be one.** Two branches 0.2
/// apart, read from a seed on the wrong one. Red where the record drops
/// it.
#[test]
fn a_spans_restarted_parameter_is_on_its_record() {
    let p = |x: f64, y: f64| Point3::new(x, y, 0.0);
    let c = Curve3::Nurbs(std::sync::Arc::new(
        geom::NurbsCurve3::new(
            geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3)
                .unwrap(),
            vec![p(0.0, 0.0), p(1.4, 0.0), p(1.4, 0.2), p(0.0, 0.2)],
            vec![1.0; 4],
        )
        .unwrap(),
    ));
    let span = Span::new(&c, (0.0, 1.0));
    let (got, log) = lane_log(|| span.read(c.eval(0.92), 0.08, band()));
    assert!(
        matches!(got, Ok(super::Reading::On { t, .. }) if (t - 0.92).abs() < 1e-6),
        "{got:?}"
    );
    assert!(
        log.contains(&format!("{}:Positive", SpanRead::Restarted.key())),
        "{log:?}"
    );
}

/// **A restart's point past the span is off it only where the walk clears
/// the span** ([`Span::read`]): a hairpin whose branches lie five zeros
/// apart, the span its way back alone, and a point of the way out. The
/// foot over the span is five zeros off, the restart finds the point on
/// the way out, past the span, and the span is in the band's gap of it:
/// the reading escalates. On a hairpin a micrometre wide the walk clears
/// the span, and the point is off. Red where a restart's parameter past
/// the span is read as off with no walk.
#[test]
fn a_restarts_point_past_a_span_beside_it_is_not_read_off() {
    for (apart, off) in [(5.0 * ZERO, false), (1e-6, true)] {
        let c = hairpin_apart(apart);
        let q = c.eval(0.4 / 41.0);
        let span = Span::new(&c, (0.1, 1.0));
        let foot = span.foot(q, 0.6, band());
        assert!(
            foot.gap() > 4.0 * ZERO,
            "the foot over the span is on the way back: {}",
            foot.gap()
        );
        let got = span.read(q, 0.6, band());
        if off {
            assert_eq!(got, Ok(super::Reading::Off));
        } else {
            assert!(got.is_err(), "five zeros beside the span: {got:?}");
        }
    }
}

/// **A span no walk can read says so on the record** ([`Span::read`]): a
/// spline all of whose points are one, whose greatest speed is zero,
/// refuses, and the record holds that and not nothing.
#[test]
fn a_span_no_walk_can_read_says_so_on_the_record() {
    let c = Curve3::Nurbs(std::sync::Arc::new(
        geom::NurbsCurve3::new(
            geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
            vec![Point3::new(1.0, 0.0, 0.0); 2],
            vec![1.0; 2],
        )
        .unwrap(),
    ));
    let span = Span::new(&c, (0.0, 1.0)).endless();
    let (got, log) = lane_log(|| span.read(Point3::new(2.0, 0.0, 0.0), 0.5, band()));
    assert!(got.is_err(), "{got:?}");
    assert_eq!(
        log,
        [format!(
            "{}:Zero",
            geom_core::k_stats::DoorRead::Unanswered.key()
        )]
    );
}

/// **A piece the walk only keeps puts no point inside** ([`Span::place`]):
/// points between ten and eleven zeros beside the middle of a span, just
/// past the band's escalation. The walk stops at a piece whose distance
/// less its reach is in the gap, and no foot is proved near: undecided, or
/// past where every piece clears. Red where a kept piece in the band's
/// gap reads inside.
#[test]
fn a_point_just_past_the_band_beside_a_span_is_not_inside() {
    let mut undecided = 0;
    // Each off its carrier's plane, so the distance is the offset.
    for (c, (t0, t1), up) in [
        (ellipse(), (0.0, 1.0), Vec3::unit_z()),
        (steep_ellipse(), (1.0, 2.2), Vec3::unit_z()),
        (spiric(), (0.4, 3.0), Vec3::unit_x()),
    ] {
        let span = Span::new(&c, (t0, t1));
        for i in 1..20 {
            let t = t0 + (t1 - t0) * f64::from(i) / 20.0;
            for tenth in 1..10 {
                let off = (10.0 + 0.1 * f64::from(tenth)) * ZERO;
                let q = c.eval(t) + up * off;
                match span.place(q, t, band()) {
                    Ok(Place::Past) => {}
                    Err(_) => undecided += 1,
                    got => panic!("{off:e} beside {t}: {got:?}"),
                }
            }
        }
    }
    assert!(
        undecided > 10,
        "the walk keeps a piece in the gap: {undecided}"
    );
}

/// **A point undecided against an end refuses on both readings**
/// ([`Span::read`]): three zeros past an ellipse's span along it and
/// three off it, its chord to the end and its carrier are both in the
/// band's gap. A reader sorts the two refusals apart, a graze at the end
/// from one of the carrier. Red where the chords are not read once the
/// carrier is undecided.
#[test]
fn a_point_undecided_at_an_end_and_off_the_carrier_refuses_on_both() {
    let c = ellipse();
    let span = Span::new(&c, (0.0, 1.0));
    let q = c.eval(1.0 + 3.0 * ZERO / c.deriv(1.0).norm()) + Vec3::unit_z() * (3.0 * ZERO);
    let got = span.read(q, 0.5, band());
    assert!(matches!(got, Err(super::SpanRefusal::Both(_))), "{got:?}");
}

/// **A point of a circle is placed on an arc by its own distance along,
/// however short the arc, or the gap it leaves** ([`Span::place`]): points
/// of a circle of radius 2, twelve to twenty zeros of arc from the nearer
/// end, inside and past it, on arcs of 40 zeros and arcs 40 zeros short of
/// a turn. Red both ways where `Curve3::distance_within` compares two
/// cosines, whose difference is under their rounding there.
#[test]
fn a_circles_point_is_placed_on_a_very_short_arc() {
    let c = circle();
    let mut wrong = Vec::new();
    for i in 0..40 {
        let t0 = 0.15 * f64::from(i);
        let by = |zeros: f64| zeros * ZERO / 2.0;
        for (what, t1) in [
            ("short", t0 + by(40.0)),
            ("nearly a turn", t0 + TAU - by(40.0)),
        ] {
            for along in [12.0, 16.0, 20.0] {
                for (t, want) in [
                    (t0 + by(along), Place::Inside),
                    (t0 - by(along), Place::Past),
                ] {
                    let got = Span::new(&c, (t0, t1)).place(c.eval(t), t0, band());
                    if got != Ok(want) {
                        wrong.push(format!(
                            "{what} from {t0}, {along} along: {want:?}, read {got:?}"
                        ));
                    }
                }
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{}: {:#?}",
        wrong.len(),
        &wrong[..wrong.len().min(6)]
    );
}

/// **A small box about a point of a circle is placed as the point is**
/// ([`Span::place`]): a hundredth of a zero either way, thirty zeros
/// inside and past the start of a millimetre's arc. Red where the box
/// straddles that comparison, and hulls the arc's distance with its end's.
#[test]
fn a_small_box_on_a_circle_is_placed_as_its_point_is() {
    use geom_core::Interval;
    let c = circle();
    let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
    let of = |x: f64| Interval::from_bounds(x, x);
    let about = |x: f64| Interval::from_bounds(x - 0.01 * ZERO, x + 0.01 * ZERO);
    let (t0, t1) = (0.7, 0.7 + 1e6 * ZERO / 2.0);
    for (along, want) in [(30.0, Place::Inside), (-30.0, Place::Past)] {
        let q = c.eval(t0 + along * ZERO / 2.0);
        let over = Point3::new(about(q.x), about(q.y), of(q.z));
        let got = Span::new(&ci, (of(t0), of(t1))).place(over, of(t0), band());
        assert_eq!(got, Ok(want), "{along} zeros along");
    }
}

/// **A root whose place turns on two runs quotes the reading that binds
/// first** (`MarginDiag::binds_before`), whichever was read first: a root
/// at the middle of the `x` axis from `0` to `1`, its run to the start
/// read first in the band's gap at `9ε`, its run to the stop at `2ε`. Read
/// joined to both it is neither end's, to one it is that end's, so its
/// place turns on both and it refuses, quoting the stop's `2ε`: the
/// tolerance that decides it decides the start's too. Red where the first
/// uncertain run's reading is quoted.
#[test]
fn a_root_unplaced_by_two_runs_quotes_the_one_that_binds() {
    use super::RootUnplaced;
    let band = band();
    let gap = |m: f64| {
        let read = geom_core::k_stats::decide(
            geom_core::test_support::StandIn::Reading,
            geom_core::Margin::of(m),
            band,
        )
        .map_err(geom_core::Escalation::erased);
        let Err(diag) = read else {
            panic!("{m}: a reading in the band's gap, got {read:?}");
        };
        diag
    };
    let (start, stop) = (gap(9.0 * band.zero()), gap(2.0 * band.zero()));
    let c = line();
    let span = Span::new(&c, (0.0, 1.0));
    let got = span.place_root(
        0.5,
        |end, _| {
            RunReading::Uncertified(Some(match end {
                SpanEnd::Start => start,
                SpanEnd::Stop => stop,
            }))
        },
        band,
    );
    assert!(
        matches!(got, Err(RootUnplaced::Run(Some(crate::curve_pair::RootGap::Root(diag)), _)) if diag == stop),
        "the stop's 2ε quoted: {got:?}"
    );
}

/// **A parameter at a closed span's end reads alike at `f64` and over a
/// box, log included** ([`Span::place_param_read`]): on either end, an ulp
/// or a third of the zero either side of it and whole turns away it is that
/// end's, by its chord alone; clear of the band on the gap's side it is
/// past, and on the other inside, on one log. A box astride the start and
/// wider than the band refuses; one wholly before it is past. The window
/// `Span::on_turn` names a parameter in is cut here, so this is the one
/// place a rounding picks the copy
/// (`a_parameter_in_a_closed_spans_gap_is_past_one_end_in_every_lane`
/// reads the gap and not its ends).
#[test]
fn a_parameter_at_a_closed_spans_end_reads_alike_in_both_lanes() {
    use geom_core::{Interval, Real};
    let b = band();
    let k = Interval::from_f64;
    for c in [circle(), ellipse(), spiric()] {
        let boxed: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
        for (t0, t1) in [
            (0.2, 1.4),
            (-1.0, 4.0),
            (3.0, 3.0 + PI),
            (0.2, 0.2 + TAU - 1e-3),
            (100.0, 101.5),
        ] {
            let span = Span::new(&c, (t0, t1));
            let ispan = Span::new(&boxed, (k(t0), k(t1)));
            let z = ZERO / span.speed_sup().get();
            let at_ends = [(t0, 1.0, SpanEnd::Start), (t1, -1.0, SpanEnd::Stop)];
            for (end, inward, which) in at_ends {
                let rows = [
                    (0.0, Place::End(which)),
                    (1e-15, Place::End(which)),
                    (-1e-15, Place::End(which)),
                    (0.3 * z, Place::End(which)),
                    (-0.3 * z, Place::End(which)),
                    (-2e-4, Place::Past),
                    (2e-4, Place::Inside),
                ];
                for (turns, (d, want)) in [-3.0, 0.0, 1.0, 2.0]
                    .into_iter()
                    .flat_map(|n| rows.map(|row| (n, row)))
                {
                    let t = end + inward * d + turns * TAU;
                    let (point, log) = lane_log(|| span.place_param_read(t, b));
                    let (over, boxed_log) = lane_log(|| ispan.place_param_read(k(t), b));
                    let at = format!("({t0}, {t1}) at {which:?} {d:+e}, {turns} turns on");
                    assert_eq!(point.map(|(place, _)| place), Ok(want), "{at}: f64");
                    assert_eq!(over.map(|(place, _)| place), Ok(want), "{at}: Interval");
                    assert_eq!(log, boxed_log, "{at}: the two lanes' logs");
                }
            }
            let astride = Interval::from_bounds(t0 - 2e-4, t0 + 2e-4);
            let got = ispan.place_param(astride, b);
            assert!(
                got.is_err(),
                "({t0}, {t1}): a box astride the start: {got:?}"
            );
            let before = Interval::from_bounds(t0 - 3e-4, t0 - 1e-4);
            assert_eq!(
                ispan.place_param(before, b),
                Ok(Place::Past),
                "({t0}, {t1}): a box before the start"
            );
        }
    }
}

/// **The chord a refusal quotes is the chord of the end its side was read
/// against** ([`super::place_nearest`], `SpanRead::EndStraddle`).
/// A point a millimetre outside the circle at the arc's start, its nearest
/// point a hair either side of the start, refuses on the start's side
/// beside a chord past the band: the chord is the millimetre to the start.
/// A hair before it the parameter is named a turn on, so the side that
/// reads zero is the stop's, read against the start on the copy a turn back
/// (`Period::span_margins`), and the straddle door takes two bounds on one
/// quantity. Red where the stop's side quotes the stop's chord, 3.94 m.
#[test]
fn a_foot_a_hair_before_the_start_refuses_on_the_starts_chord() {
    use geom_core::ErrorTextReading;
    let c = circle();
    let (t0, t1) = (0.2, 3.0);
    let off = |t: f64| Point3::new(2.001 * t.cos(), 2.001 * t.sin(), 1.0);
    for d in [1e-11, -1e-11] {
        let why = nearest(&c, (t0, t1), off(t0 + d)).unwrap_err();
        assert_eq!(why.predicate, super::SpanRead::EndStraddle.erased());
        let ErrorTextReading::Enclosure { hi, .. } = why.margin.diagnostic_f64_for_error_text()
        else {
            panic!("a straddle's margin is an enclosure: {why:?}");
        };
        assert!(
            hi < 2e-3,
            "the foot {d:+e} from the start, the point 1e-3 from it: quoted beside a chord of {hi}"
        );
    }
}

/// **A point's place on a span that changes turns a verdict.**
#[test]
fn a_place_that_changes_is_a_turn() {
    use super::{Place, SpanEnd};
    let all = [
        Place::Past,
        Place::Inside,
        Place::End(SpanEnd::Start),
        Place::End(SpanEnd::Stop),
    ];
    assert_eq!(geom_core::test_support::first_parting(&all), None);
}

/// **A span's question is final only where every reading it left undecided
/// is**: refused on a sliver beside a reading that straddles, a split may
/// still settle it.
#[test]
fn a_spans_question_beside_a_straddle_is_not_final() {
    use geom_core::{Interval, Margin};
    let b = band();
    let sliver = (b.zero() * 2.0, b.zero() * 3.0);
    let read = |ends: (f64, f64)| {
        let margin = Margin::of(Interval::from_bounds(ends.0, ends.1));
        geom_core::k_stats::decide(SpanRead::Near, margin, b).map_err(geom_core::Escalation::erased)
    };
    let last = |beside: Option<(f64, f64)>| {
        let bracket = geom_core::k_stats::Bracket::open();
        let got = Span::<Interval>::asked::<bool, (), _>(
            SpanRead::On,
            || {
                let _ = beside.map(read);
                read(sliver).map(|_| geom_core::k_stats::Answered::bare(true))
            },
            |diag| (*diag).into(),
        );
        assert!(got.is_err());
        let left = bracket.finish().escalations;
        left.iter()
            .map(|e| e.source.terminal_sliver)
            .collect::<Vec<_>>()
    };
    assert_eq!(last(None), [true]);
    assert_eq!(last(Some((-1.0, 1.0))), [false]);
}

/// **A walk that spends its budget over a box on readings it did not decide
/// leaves an undecided reading**, and not the record of a witness whose
/// walk spent it on decided ones. The loose spline of
/// `a_window_the_walk_cannot_place_is_the_whole_span`: a point a metre off
/// runs the walk past its budget, one far off is placed past the span, and
/// a box holds both.
#[test]
fn a_box_whose_walk_ran_out_on_undecided_pieces_does_not_record_as_its_witness() {
    use geom_core::Interval;
    use geom_core::k_stats::detached;
    let c = Curve3::Nurbs(std::sync::Arc::new(
        geom::NurbsCurve3::new(
            geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
            vec![
                Point3::new(0.0, 0.0, 0.0),
                Point3::new(1.0, 1.0, 0.0),
                Point3::new(2.0, 0.0, 0.0),
            ],
            vec![1.0, 1e6, 1.0],
        )
        .unwrap(),
    ));
    let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
    let far = 1e6;
    let at = |z: f64| Point3::new(1.0, 1.0, z);
    let point = |z: f64| detached(|| Span::new(&c, (0.0, 1.0)).place(at(z), 0.5, band()));
    let (witness, w) = point(1.0);
    let (member, _) = point(far);
    let on = |x: f64| Interval::from_bounds(x, x);
    let (over, b) = detached(|| {
        let q = Point3::new(on(1.0), on(1.0), Interval::from_bounds(1.0, far));
        Span::new(&ci, (on(0.0), on(1.0))).place(q, on(0.5), band())
    });
    assert!(witness.is_err() && over.is_err(), "{witness:?}, {over:?}");
    assert_eq!(member, Ok(Place::Past));
    assert_ne!(
        w.recorded(),
        b.recorded(),
        "the box records as its witness, and holds a member that answers otherwise"
    );
}

/// **A point placed past a span at every member is not left on the record
/// as a walk that cannot run**: over an ellipse's arc whose ends are known
/// to a width, a point a few of those widths off the arc runs the walk past
/// its budget. A narrower box places it, so the record holds an undecided
/// reading, the driver's cue to bisect, and not a verdict that no member's
/// record holds, which parts the leaf for good.
#[test]
fn a_place_over_a_span_known_to_a_width_is_refused_on_a_reading() {
    use geom_core::Interval;
    use geom_core::k_stats::detached;
    let c = Curve3::Ellipse(geom::Ellipse::new(
        geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
        geom_core::Size::fixture(2.0),
        geom_core::Size::fixture(1.0),
    ));
    let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
    let on = |x: f64| Interval::from_bounds(x, x);
    let (t0, t1) = (0.5, 2.0);
    let mut hidden = Vec::new();
    for w in [1e-8, 1e-6, 1e-4] {
        for off in [0.5, 1.0, 3.0, 10.0] {
            let q = c.eval(1.2) + Vec3::unit_z() * (off * w + 12.0 * ZERO);
            let own = Span::new(&c, (t0, t1)).place(q, 1.0, band());
            assert_eq!(own, Ok(Place::Past), "±{w:e}, {off}w off");
            let wide = |x: f64| Interval::from_bounds(x - w, x + w);
            let (over, rec) =
                detached(|| Span::new(&ci, (wide(t0), wide(t1))).place(q.map(on), on(1.0), band()));
            let r = rec.recorded();
            if over.is_err() && r.escalations.is_empty() {
                hidden.push((w, off));
            }
        }
    }
    assert!(
        hidden.is_empty(),
        "refused with nothing undecided on the record: {hidden:?}"
    );
}

/// **What is said of an end goes with that end**: to the other side of a span run back,
/// and to the part that keeps it. Of an end that a part is cut at nothing is said, since
/// no point has been read there.
#[test]
fn what_is_said_of_an_end_stays_with_it() {
    use super::span::OwnEnd::{AsRead, Within};
    use SpanEnd::{Start, Stop};
    let said = |span: &Span<'_, f64>| [Start, Stop].map(|end| span.own_within(end));
    let (ahead, back) = (
        line(),
        Curve3::line(
            Point3::new(1.0, 2.0, 3.0),
            geom::stated_direction(Vec3::new(-0.6, 0.0, -0.8)),
        ),
    );
    let span = Span::new(&ahead, (0.0, 2.0));
    assert_eq!(said(&span), [AsRead, AsRead]);
    let span = span.joined(Start, ahead.eval(0.0), band());
    assert_eq!(said(&span), [Within(1), AsRead]);
    let span = span.ending_at_cut(Stop);
    assert_eq!(said(&span), [Within(1), Within(0)]);
    assert_eq!(said(&span.run_back(&back)), [Within(0), Within(1)]);
    assert_eq!(said(&span.cut(Start, 1.0)), [Within(1), AsRead]);
    assert_eq!(said(&span.cut(Stop, 1.0)), [AsRead, Within(0)]);
}
