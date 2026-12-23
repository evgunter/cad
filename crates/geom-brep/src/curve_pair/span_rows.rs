//! [`Span::contact`], and [`Span::place`] under it, on each of their
//! answers and refusals, on a line, a circle and an ellipse: an enumeration of poses, each placed a
//! stated number of zero bands from the place it tests.

#![allow(clippy::unwrap_used, clippy::panic)]

use core::f64::consts::{PI, TAU};

use geom::Curve3;
use geom_core::{Band, Point3, Vec3};

use crate::curve_face::carrier_distance::Run;

use super::{Hit, Place, Span, SpanEnd};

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

/// **A closed carrier is read on the branch about the span's middle**: a
/// foot seeded a whole turn away reads where the point lies, and the
/// parameter an `On` reports is the span's.
#[test]
fn a_closed_carrier_reads_the_parameter_on_the_spans_branch() {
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
        // The antipode of the middle is past the span, whichever branch.
        let far = carrier.eval(0.1 + PI);
        assert_eq!(read(&span, far, 0.1 + PI), "none");
        assert_eq!(read(&span, far, 0.1 - PI), "none");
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
/// (`curve_pair_span_end_straddle`; `sweep`'s cylinder tee refused its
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
            let names: Vec<&str> = k_stats::take_samples()
                .iter()
                .map(|s| s.predicate)
                .collect();
            let placed: Vec<&&str> = names
                .iter()
                .filter(|n| n.starts_with("curve_pair_span_") && **n != "curve_pair_span_end_chord")
                .collect();
            let label = format!("span ({t0}, {t1}), seed {seed}");
            assert!(matches!(got, Ok(None)), "{label}: {got:?}");
            assert!(placed.is_empty(), "{label}: a side was read: {placed:?}");
            assert!(
                names.contains(&geom::CarrierRead::Gap.key()),
                "{label}: the carrier's reading is not recorded: {names:?}"
            );
        }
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
        let slowest = span.speeds().0.get();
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
            if refused.escalation().is_ok_and(|d| d.predicate == Some(geom::CarrierRead::Gap.key()))),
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
/// the meeting's fault: an escalation (either kind) ranked by its margin,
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
    let greatest = |c: &Curve3<f64>| geom::carrier_speed::speed_range(c).1.get();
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
    use geom_core::{Bounds, Interval, Real};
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
/// and its foot's parameter about the middle is renamed whole onto the
/// copy past the stop end (`Period::near`'s tie takes the upper copy).
/// That copy reads past the stop end, but the box's points beyond the
/// gap have feet inside the span past its start: a turn back, the copy
/// reads inside. So the place is not `Past`: it refuses, its side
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
    use geom_core::{Bounds, Interval, Real};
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

/// The end rule's reading of a root, for the table: its place's name.
fn root(got: Result<super::RootPlace<f64>, geom_core::Indeterminate>) -> String {
    match got {
        Ok(super::RootPlace::Joined(joins)) => {
            let ends: Vec<String> = joins.ends().map(|(end, _)| format!("{end:?}")).collect();
            format!("Joined({})", ends.join(", "))
        }
        Ok(place) => format!("{place:?}"),
        Err(diag) => format!("refused: {}", diag.predicate.unwrap_or("unnamed")),
    }
}

/// A bare parameter's reading, in the same names.
fn bare(got: Result<Place, geom_core::Indeterminate>) -> String {
    match got {
        Ok(Place::Inside) => "Inside".into(),
        Ok(Place::Past) => "Past".into(),
        Ok(Place::End(end)) => format!("End({end:?})"),
        Err(diag) => format!("refused: {}", diag.predicate.unwrap_or("unnamed")),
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
    let c = Curve3::line(
        Point3::origin(),
        geom_core::UnitVec3::squared(Vec3::unit_x()),
    );
    let span = Span::new(&c, (0.0, 1.0));
    const CHORD: &str = "refused: curve_pair_span_end_chord";
    // The plane through the `x` axis's point at `at`, its unit normal
    // tilted `sin` out of the axis's direction.
    let read = |t: f64, at: f64, sin: f64| {
        let normal = Vec3::new(sin, 0.0, (1.0 - sin * sin).sqrt());
        let plane = (Point3::new(at, 0.0, 0.0), normal);
        let on = |_, run| run_on_plane(plane, &c, run, band);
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
        (0.3 * k, "refused: curve_pair_span_end_chord"),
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
    got: Result<super::RootPlace<T>, geom_core::Indeterminate>,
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
        Err(diag) => format!("refused: {}", diag.predicate.unwrap_or("unnamed")),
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
    use geom_core::{Bounds, Interval, Real};
    let c = circle();
    let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
    let (t0, t1) = (0.0, 1.5 * PI);
    let want = "Joined(Start (-0.785398, 0.000000), Stop (4.712389, 5.497787))";
    for t in [1.75 * PI, -0.25 * PI] {
        let f = Span::new(&c, (t0, t1)).place_root(t, |_, _| true, band());
        assert_eq!(root_read(f, |x| x), want, "f64, the root named {t}");
        let i = Span::new(&ci, (Interval::from_f64(t0), Interval::from_f64(t1))).place_root(
            Interval::from_bounds(t - 1e-12, t + 1e-12),
            |_, _| true,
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
        let got = span.place_root(t, |_, _| true, band());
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
        |_, Run { root: a, end: b }: Run<f64>| (a - b).abs() < 1e-3,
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
    let held = |_, Run { root: a, end: b }: Run<f64>| a.min(b) > -1e-6 && a.max(b) < t1 + 1e-6;
    let got = span.place_root(t1 + 2.5 * z, held, band());
    assert_eq!(
        root_read(got, |x| x),
        "refused: curve_pair_span_end_side",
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
        |_, Run { root: a, end: b }: Run<f64>| (a - b).abs() < 1e-3,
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
    use geom_core::{Bounds, Interval, Real};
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
                        |_, Run { root: a, end: b }| on(a, b),
                        band(),
                    ),
                    |x| x,
                )
            });
            let i = lane_log(|| {
                root_read(
                    Span::new(&ci, (Interval::from_f64(0.0), Interval::from_f64(t1))).place_root(
                        Interval::from_f64(t),
                        |_, Run { root: a, end: b }| on(m(a), m(b)),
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

/// **A witness is taken from a foot held to its span**: past either end it
/// is that end, inside it is itself, and a poisoned foot stays poison and is
/// no end. Red where a foot is taken as it lies, or held by an order that a
/// poison passes.
#[test]
fn a_witness_is_taken_from_a_foot_held_to_its_span() {
    use geom_core::{Bounds, Interval, Real};
    let l = line();
    let span = Span::new(&l, (1.0, 3.0));
    let at = |f: f64| span.witness_params([f]);
    for (foot, held) in [(9.0, 3.0), (-9.0, 1.0), (1.5, 1.5)] {
        let halves = vec![2.0, 0.5 * (1.0 + held), 0.5 * (held + 3.0)];
        assert_eq!(at(foot), halves, "the foot {foot}");
    }
    let poisoned = at(f64::NAN);
    assert_eq!(poisoned[0], 2.0, "the middle rests on no foot");
    assert!(poisoned[1..].iter().all(|t| t.is_nan()), "{poisoned:?}");
    let li: Curve3<Interval> = l.fixture_at(geom_core::lift::Embed);
    let ends = (Interval::from_f64(1.0), Interval::from_f64(3.0));
    let nai = Interval::from_f64(f64::NAN);
    let poisoned = Span::new(&li, ends).witness_params([nai]);
    assert!(
        poisoned[1..].iter().all(|t| t.lo().is_nan()),
        "{poisoned:?}"
    );
}

/// **The witnesses of a foot at or an ulp from an end read alike in both
/// lanes** (`Span::witness_params`, named about the middle): on the circle
/// over `(0.3, 0.3 + 3π/2)`, a foot at each end and an ulp either side of
/// it gives the witnesses `mid(t0, f)` and `mid(f, t1)` at `f64`, at an
/// `Interval` point, and at a box `8e-15` wide. Red where the foot is
/// named on windows cut at the ends (the end rule's naming): a foot an
/// ulp past the stop is named a turn back at `f64` and kept by the box,
/// and a shared vertex's two-arc meets part (PR 9336's review: 113).
#[test]
fn a_foot_at_an_end_gives_the_same_witnesses_in_both_lanes() {
    use geom_core::{Bounds, Interval, Real};
    let c = circle();
    let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
    let (t0, t1) = (0.3, 0.3 + 1.5 * PI);
    let span = Span::new(&c, (t0, t1));
    let ispan = Span::new(&ci, (Interval::from_f64(t0), Interval::from_f64(t1)));
    let m = |x: Interval| 0.5 * (x.lo() + x.hi());
    let ulp = |x: f64| f64::from_bits(x.to_bits() + 1) - x;
    let show = |w: Vec<f64>| w.iter().map(|x| format!("{x:.6}")).collect::<Vec<_>>();
    for f in [
        t1 - ulp(t1),
        t1,
        t1 + ulp(t1),
        t0 - ulp(t0),
        t0,
        t0 + ulp(t0),
    ] {
        let at = show(span.witness_params([f]));
        let point = show(
            ispan
                .witness_params([Interval::from_f64(f)])
                .into_iter()
                .map(m)
                .collect(),
        );
        let boxed = show(
            ispan
                .witness_params([Interval::from_bounds(f - 4e-15, f + 4e-15)])
                .into_iter()
                .map(m)
                .collect(),
        );
        assert_eq!(at, point, "the foot {f:e}: f64 against an Interval point");
        assert_eq!(at, boxed, "the foot {f:e}: f64 against an Interval box");
        assert_eq!(
            at,
            show(vec![0.5 * (t0 + t1), 0.5 * (t0 + f), 0.5 * (f + t1)]),
            "the foot {f:e}: named about the middle"
        );
    }
}

/// **A whole turn the turn rule cannot settle escalates on it, with the
/// root's undecided side on the log** (`Span::place_root`; module docs,
/// "The root's run"): on the circle of radius 2 over `(0, 2π − 2.5ζ)`, its
/// gap `5ζ` in arc, between the band's zero and its escalation, a root
/// `5ε` in arc (`2.5ζ` in parameter) along from the start with its side
/// undecided asks whether the span leaves a gap, and the rule escalates
/// (`curve_pair_span_whole_turn`). The place escalates on it, and the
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
            |_, Run { root: a, end: b }: Run<f64>| (a - b).abs() < 1e-3,
            band(),
        )
    });
    assert_eq!(
        root_read(got, |x| x),
        "refused: curve_pair_span_whole_turn",
        "the whole turn undecided: {log:?}"
    );
    assert!(
        log.iter().any(|l| l == "ESC curve_pair_span_end_side")
            || log.iter().any(|l| l == "ESC curve_pair_span_end_straddle"),
        "the undecided side's record is on the log: {log:?}"
    );
}

/// **On a whole-turn span the middle's antipode is the seam, so a foot at
/// an end can read other witnesses by lane** (`Span::witness_params`, as on
/// main): the demonstrating pose of
/// `work/onecopy/witness-params-names-a-foot-at-the-antipode-a-turn-apart-by-lane.md`.
/// It asserts the parity that row owes, so it is red until the row closes.
/// Run with `cargo nextest run -p geom-brep --lib --run-ignored only -E
/// 'test(a_whole_turns_end_feet_give_the_same_witnesses_in_both_lanes)'`.
#[test]
#[ignore = "red on main and here: work/onecopy/witness-params-names-a-foot-at-the-antipode-a-turn-apart-by-lane.md"]
fn a_whole_turns_end_feet_give_the_same_witnesses_in_both_lanes() {
    use geom_core::{Bounds, Interval, Real};
    let c = circle();
    let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
    let m = |x: Interval| 0.5 * (x.lo() + x.hi());
    let ulp = |x: f64| f64::from_bits(x.to_bits() + 1) - x;
    let show = |w: Vec<f64>| w.iter().map(|x| format!("{x:.4}")).collect::<Vec<_>>();
    let mut parted = Vec::new();
    for (t0, t1) in [(0.0, TAU), (0.3, 0.3 + TAU)] {
        let span = Span::new(&c, (t0, t1));
        let ispan = Span::new(&ci, (Interval::from_f64(t0), Interval::from_f64(t1)));
        let u = ulp(t1);
        for f in [t0 - u, t0, t0 + u, t1 - u, t1, t1 + u] {
            let at = show(span.witness_params([f]));
            let point = show(
                ispan
                    .witness_params([Interval::from_f64(f)])
                    .into_iter()
                    .map(m)
                    .collect(),
            );
            let boxed = show(
                ispan
                    .witness_params([Interval::from_bounds(f - 4e-15, f + 4e-15)])
                    .into_iter()
                    .map(m)
                    .collect(),
            );
            if at != point || at != boxed {
                parted.push(format!(
                    "({t0}, {t1}) foot {f:e}: f64 {at:?}, point {point:?}, box {boxed:?}"
                ));
            }
        }
    }
    assert!(
        parted.is_empty(),
        "end feet part by lane on a whole turn: {parted:#?}"
    );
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
        (Some(false), vec!["curve_pair_span_on:Positive".to_owned()])
    );
    let (on, log) = over(0.5, 0.1);
    assert_eq!(on, Some(true));
    assert_eq!(
        log,
        ["curve_pair_span_on:Zero", "curve_pair_span_at:Zero"],
        "the same question, turned"
    );
    let (on, log) = over(1.0, 20.0);
    assert_eq!(on, None, "a box over the end is not answered");
    assert_eq!(log, ["ESC curve_pair_span_on"]);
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
    let verdicts: Vec<_> = log.iter().filter(|l| !l.starts_with("ESC")).collect();
    assert_eq!(
        verdicts,
        [
            "curve_pair_span_on:Zero",
            "curve_pair_span_at:Zero",
            "curve_pair_span_restarted:Positive"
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
    let within = |s: &str| format!("curve_pair_span_within:{s}");
    let on = |s: &str| format!("curve_pair_span_on:{s}");
    let at = |s: &str| format!("curve_pair_span_at:{s}");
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
            "ESC curve_pair_span_end_chord".to_owned()
        ]
    );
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
        log.contains(&"curve_pair_span_restarted:Positive".to_owned()),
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
    assert_eq!(log, ["curve_pair_span_unwalked:Zero"]);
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

// Review row of PR 9931 at 35cc1a0fe, never merged from this branch.

/// **A crossing just before a span's end is met though the carriers cross
/// again just past it** (`curve_pair::meet`): a circle crosses an ellipse by its tip
/// at under a hundredth of a milliradian, tilted a millionth, and crosses
/// it again within a tenth of a millimetre, the two under a zero apart
/// between; the ellipse's span ends between the crossings. One meeting.
/// RED at 35cc1a0fe on 978 of these 1200 (`curve_pair_pose_basin`), whose
/// pieces past the end straddle the zero of the carrier and no longer read
/// off the span; all met at 54144e56.
#[test]
fn a_crossing_before_an_end_is_met_though_the_carriers_cross_again() {
    let b = ellipse_of(3.0, 0.5);
    let mut lost = Vec::new();
    let mut read = 0;
    for i in 0..200 {
        let t = 0.05 + 0.001 * f64::from(i);
        for peak in [0.3, 0.8] {
            for frac in [0.0, 0.02, 0.2] {
                let k: f64 = 0.3;
                let d1 = b.deriv(t);
                let speed = d1.norm();
                let bend = d1.cross(b.deriv2(t)).norm() / speed.powi(3);
                let ra = 1.0 / (bend + k);
                let turn = (2.0 * k * peak * ZERO).sqrt();
                let (tan, tilt) = (d1 / speed, 1e-6_f64);
                let inward = Vec3::unit_z().cross(tan);
                let dir = tan * turn.cos() - inward * turn.sin();
                let to = Vec3::unit_z().cross(dir) * tilt.cos() + Vec3::unit_z() * tilt.sin();
                let a = Curve3::circle(
                    b.eval(t) + to * ra,
                    dir.cross(to),
                    geom_core::Size::fixture(ra),
                    Vec3::zero() - to,
                );
                let on = (12.0 * ZERO + frac * 2.0 * turn / k) / speed;
                let sb = Span::new(&b, (t - 1.0, t + on));
                let sa = Span::new(&a, (-0.01, 0.8));
                read += 1;
                match crate::curve_pair::meet(&sa, &sb, band()) {
                    Ok(met) if met.points.len() == 1 => {}
                    got => lost.push(format!(
                        "t {t} peak {peak} on {frac}: {:?}",
                        got.map(|m| m.points.len()).map_err(|e| e.fault)
                    )),
                }
            }
        }
    }
    assert!(
        lost.is_empty(),
        "{} of {read}: {:#?}",
        lost.len(),
        &lost[..lost.len().min(4)]
    );
}

fn ellipse_of(a: f64, b: f64) -> Curve3<f64> {
    Curve3::Ellipse(geom::Ellipse::new(
        geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
        geom_core::Size::fixture(a),
        geom_core::Size::fixture(b),
    ))
}

// Generators, never merged from this branch.

/// Points about a circle's axis: a box whose direction has no angle.
#[test]
#[ignore = "a generator of the review of PR 9931, run by hand"]
fn probe_axis() {
    use geom_core::Interval;
    let c = circle();
    let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
    let i0 = |x: f64| Interval::from_bounds(x, x);
    let (t0, t1) = (0.0, 1.0);
    let (span, si) = (Span::new(&c, (t0, t1)), Span::new(&ci, (i0(t0), i0(t1))));
    for (x, y) in [(0.0, 0.0), (5.0, 3.0), (-5.0, 3.0), (-5.0, -3.0)] {
        for w in [6.0, 20.0] {
            let q = Point3::new(x * ZERO, y * ZERO, 1.0);
            let b = |v: f64| Interval::from_bounds(v - w * ZERO, v + w * ZERO);
            for question in ["place", "read"] {
                let ask = |m: Point3<f64>| {
                    if question == "place" {
                        let (r, l) = lane_log(|| span.place(m, 0.5, band()));
                        (place(r).to_owned(), l)
                    } else {
                        let (r, l) = lane_log(|| span.contact(m, 0.5, band()));
                        (name(r).to_owned(), l)
                    }
                };
                let over = Point3::new(b(q.x), b(q.y), i0(q.z));
                let (r, l) = if question == "place" {
                    let (r, l) = lane_log(|| si.place(over, i0(0.5), band()));
                    (format!("{r:?}").chars().take(30).collect::<String>(), l)
                } else {
                    let (r, l) = lane_log(|| si.contact(over, i0(0.5), band()));
                    (format!("{r:?}").chars().take(30).collect(), l)
                };
                let members: Vec<_> = (0..9)
                    .map(|k| {
                        ask(Point3::new(
                            q.x + f64::from(k % 3 - 1) * w * ZERO,
                            q.y + f64::from(k / 3 - 1) * w * ZERO,
                            q.z,
                        ))
                        .0
                    })
                    .collect();
                let wit = ask(q);
                println!(
                    "PROBE axis {question} ({x}, {y}) w {w}: box {r} {l:?} witness {} equal {} members {members:?}",
                    wit.0,
                    wit.1 == l
                );
            }
        }
    }
}

/// Pairs of conics near a touch, by their clearance: what the meeting
/// answers, and how long it takes.
#[test]
#[ignore = "a generator of the review of PR 9931, run by hand"]
fn probe_meet_near() {
    let mut s: u64 = 99;
    let mut rnd = move || {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        (s >> 11) as f64 / (1u64 << 53) as f64
    };
    let part: usize = std::env::var("PART").map_or(0, |s| s.parse().unwrap());
    // `PAST=1`: the near point lies past an end of `b`'s span, by `gap`
    // radians of its parameter, the carriers touching or close there.
    let past_end = std::env::var("PAST").is_ok();
    let clears: &[f64] = if past_end {
        &[0.0, 0.5, 5.0, 12.0, 30.0, 100.0, 1e4]
    } else {
        &[5.0, 12.0, 30.0, 100.0, 1e3, 1e4, 1e5, 1e6]
    };
    let z: f64 = std::env::var("EPS").map_or(1e-9, |e| e.parse().unwrap());
    let band = Band::new(z, 10.0 * z).unwrap();
    let mut n = 0;
    for &clear in clears {
        for i in 0..90 {
            let (bx, by) = [(3.0, 0.5), (3.0, 1.0), (1.0, 0.8), (2.0, 2.0)][i % 4];
            let t = rnd() * TAU;
            let tilt: f64 = [0.0, 0.0, 0.3, 1.2][(rnd() * 4.0) as usize];
            let (ra, rb) = (0.2 + rnd(), 0.2 + rnd());
            let inner = rnd() < 0.3;
            let turn = rnd() * TAU;
            let half = [0.3, 1.0, 2.5][(rnd() * 3.0) as usize];
            let shift = (rnd() - 0.5) * 2.2;
            let b_half = [0.2, 0.8, 2.0][(rnd() * 3.0) as usize];

            let gap = [1e-6, 1e-4, 1e-2, 0.3][(i / 4) % 4];
            let shift = if past_end {
                shift.signum() * (b_half + gap)
            } else {
                shift
            };
            n += 1;
            if n % 4 != part {
                continue;
            }
            let b = Curve3::Ellipse(geom::Ellipse::new(
                geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
                geom_core::Size::fixture(bx),
                geom_core::Size::fixture(by),
            ));
            let at = b.eval(t);
            let tan = b.deriv(t).normalize();
            let out = tan.cross(Vec3::unit_z());
            // `a`: an ellipse whose point at parameter `turn` stands `clear` off
            // `b` there, its tangent along `b`'s, its plane tilted about it.
            let side = out * tilt.cos() + Vec3::unit_z() * tilt.sin();
            let axis = tan.cross(side);
            let local = |x: f64, y: f64| (x, y);
            let (px, py) = local(ra * turn.cos(), rb * turn.sin());
            let (dx, dy) = (-ra * turn.sin(), rb * turn.cos());
            let dl = (dx * dx + dy * dy).sqrt();
            let (ux, uy) = (dx / dl, dy / dl);
            // local tangent -> tan, local outward normal (uy, -ux) -> -side (or side when inner)
            let sgn = if inner { 1.0 } else { -1.0 };
            let (e_t, e_n) = (tan, side * sgn);
            let u = e_t * ux + e_n * uy;
            let v = e_t * uy - e_n * ux;
            let point = at + side * (clear * z * if inner { -1.0 } else { 1.0 });
            let centre = point - (u * px + v * py);
            let a = Curve3::Ellipse(geom::Ellipse::new(
                geom::Frame::new(centre, u.cross(v), u),
                geom_core::Size::fixture(ra),
                geom_core::Size::fixture(rb),
            ));
            let _ = axis;
            let sa = Span::new(&a, (turn - half, turn + half));
            let sb = Span::new(&b, (t + shift - b_half, t + shift + b_half));
            for (way, x, y) in [("ab", &sa, &sb), ("ba", &sb, &sa)] {
                let start = std::time::Instant::now();
                let got = crate::curve_pair::meet(x, y, band);
                let took = start.elapsed().as_secs_f64();
                let says = match &got {
                    Ok(m) => format!(
                        "met {} beside {} shared {}",
                        m.points.len(),
                        m.beside.len(),
                        m.shared.is_some()
                    ),
                    Err(e) => format!(
                        "REFUSED {}",
                        format!("{:?}", e.fault)
                            .chars()
                            .take(400)
                            .collect::<String>()
                            .split("predicate")
                            .last()
                            .unwrap()
                            .chars()
                            .take(50)
                            .collect::<String>()
                    ),
                };
                println!(
                    "MEET {n} {way} clear {clear} tilt {tilt} inner {inner} bhalf {b_half} gap {gap:e} shift {shift:.2}: {says} | {took:.4}"
                );
            }
        }
    }
}

/// What a foot over an interval logs of its search, over a box and at its
/// witness.
#[test]
#[ignore = "a generator of the review of PR 9931, run by hand"]
fn probe_foot_log() {
    use geom_core::Interval;
    let mut s: u64 = 5;
    let mut rnd = move || {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        (s >> 11) as f64 / (1u64 << 53) as f64
    };
    let i0 = |x: f64| Interval::from_bounds(x, x);
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    for (what, c, r) in [
        ("ellipse", ellipse(), None),
        (
            "spiric",
            Curve3::Spiric {
                frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
                ring: geom::RingTorus::fixture(3.0, 1.0, geom_core::Tol::witness()),
                offset: 0.5,
            },
            None,
        ),
        ("whole ellipse", ellipse(), Some(TAU)),
    ] {
        let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
        for i in 0..3000 {
            let t0 = rnd() * 6.0;
            let t1 = t0 + r.unwrap_or(0.1 + rnd() * 5.0);
            let near = [t0, t1, 0.5 * (t0 + t1)][i % 3];
            let at = [
                t0 + rnd() * (t1 - t0),
                t0 + (rnd() - 0.5) * 40.0 * ZERO,
                t1 + (rnd() - 0.5) * 40.0 * ZERO,
            ][(rnd() * 3.0) as usize];
            let q = c.eval(at)
                + Vec3::unit_z() * ([0.0, 0.0, 0.5, 20.0][(rnd() * 4.0) as usize] * ZERO);
            let w = [0.0, 0.0, 0.05, 0.5][(rnd() * 4.0) as usize] * ZERO;
            let b = |x: f64| Interval::from_bounds(x - w, x + w);
            let (_, l) = lane_log(|| c.foot_within(q, (t0, t1), near, band()));
            let (_, x) = lane_log(|| {
                ci.foot_within(
                    Point3::new(b(q.x), b(q.y), b(q.z)),
                    (i0(t0), i0(t1)),
                    i0(near),
                    band(),
                )
            });
            let esc = x.iter().any(|l| l.starts_with("ESC"));
            *tally
                .entry(format!(
                    "{what} {} {}",
                    if w == 0.0 { "a point box" } else { "a box" },
                    if l == x {
                        "alike"
                    } else if esc {
                        "escalates"
                    } else {
                        "PARTS"
                    }
                ))
                .or_default() += 1;
        }
    }
    for (k, v) in tally {
        println!("PROBE foot {v:5} {k}");
    }
}

/// Boxes and members of the two span questions.
#[test]
#[ignore = "a generator of the review of PR 9931, run by hand"]
fn probe_span_lanes() {
    use geom_core::Interval;
    let z: f64 = std::env::var("EPS").map_or(1e-9, |e| e.parse().unwrap());
    let band = Band::new(z, 10.0 * z).unwrap();
    let mut s: u64 = std::env::var("SEED").map_or(4242, |s| s.parse().unwrap());
    let mut rnd = move || {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        (s >> 11) as f64 / (1u64 << 53) as f64
    };
    let start = std::time::Instant::now();
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    let mut bad = std::collections::BTreeMap::<String, (usize, String)>::new();
    let p = |x: f64, y: f64| Point3::new(x, y, 0.0);
    let bez = |pts: Vec<Point3<f64>>| {
        Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(
                geom_core::spline::KnotVector::clamped(
                    vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
                    3,
                )
                .unwrap(),
                pts,
                vec![1.0; 4],
            )
            .unwrap(),
        ))
    };
    let e = |a: f64, b: f64| {
        Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
            geom_core::Size::fixture(a),
            geom_core::Size::fixture(b),
        ))
    };
    while start.elapsed().as_secs() < 45 {
        let h = [0.5, 3.0, 9.8, 10.2, 11.0, 12.0, 30.0, 1e5][(rnd() * 8.0) as usize] * z;
        let (what, c, spl) = match (rnd() * 9.0) as usize {
            0 => ("line", line(), false),
            1 => ("circle", circle(), false),
            2 => ("e31", e(3.0, 1.0), false),
            3 => ("e35", e(3.0, 0.5), false),
            4 => ("thin", e(1.0, 7e3 * z), false),
            5 => (
                "spiric",
                Curve3::Spiric {
                    frame: geom::Frame::new(
                        Point3::new(0.0, 0.0, 0.0),
                        Vec3::unit_z(),
                        Vec3::unit_x(),
                    ),
                    ring: geom::RingTorus::fixture(3.0, 1.0, geom_core::Tol::witness()),
                    offset: 0.5,
                },
                false,
            ),
            6 | 7 => (
                "hair",
                bez(vec![p(0.0, 0.0), p(1.4, 0.0), p(1.4, h), p(0.0, h)]),
                true,
            ),
            _ => (
                "closed",
                bez(vec![p(0.0, 0.0), p(1.0, 1.0), p(-1.0, 1.0), p(0.0, 0.0)]),
                true,
            ),
        };
        let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
        let i0 = |x: f64| Interval::from_bounds(x, x);
        for _ in 0..12 {
            let (t0, t1) = if spl {
                let a = rnd() * 0.9;
                (a, a + 0.05 + rnd() * (0.95 - a))
            } else {
                let a = rnd() * 6.0 - 3.0;
                (
                    a,
                    a + [0.2 + rnd() * 6.0, TAU, TAU - 30.0 * z, 40.0 * z][(rnd() * 4.0) as usize],
                )
            };
            let speed = |t: f64| c.deriv(t).norm().max(1e-6);
            let ends =
                [0.0, 0.5, 5.0, 10.0, 11.0, 30.0, -0.5, -5.0, -11.0][(rnd() * 9.0) as usize] * z;
            let t = match (rnd() * 5.0) as usize {
                0 => t0 - ends / speed(t0),
                1 => t1 + ends / speed(t1),
                2 => t0 + rnd() * (t1 - t0),
                3 => core::f64::consts::PI + 0.5 * (t0 + t1),
                _ => rnd() * if spl { 1.0 } else { TAU },
            };
            let t = if spl { t.clamp(0.0, 1.0) } else { t };
            let d = c.deriv(t);
            let n = if rnd() < 0.5 {
                Vec3::unit_z()
            } else {
                Vec3::unit_z().cross(d)
            };
            let n = if n.norm() > 1e-9 {
                n.normalize()
            } else {
                Vec3::unit_z()
            };
            let q = c.eval(t)
                + n * ([0.0, 0.0, 0.5, 5.0, 10.0, 11.0, 12.0][(rnd() * 7.0) as usize] * z);
            let near = [t0, t1, geom::mid_param(t0, t1)][(rnd() * 3.0) as usize];
            let w = [0.02, 0.3, 0.7, 2.0, 7.0, 12.0][(rnd() * 6.0) as usize] * z;
            let axes = [rnd() < 0.5, rnd() < 0.5, rnd() < 0.5];
            let wide = |x: f64, on: bool| {
                if on {
                    Interval::from_bounds(x - w, x + w)
                } else {
                    i0(x)
                }
            };
            let over = Point3::new(wide(q.x, axes[0]), wide(q.y, axes[1]), wide(q.z, axes[2]));
            let span = Span::new(&c, (t0, t1));
            let si = Span::new(&ci, (i0(t0), i0(t1)));
            let names = |r: Result<super::Reading<f64>, super::SpanRefusal>| match r {
                Ok(super::Reading::On { .. }) => "on".to_owned(),
                Ok(super::Reading::End(e)) => format!("{e:?}"),
                Ok(super::Reading::Off) => "off".into(),
                Err(_) => "refused".into(),
            };
            for question in ["read", "place"] {
                let (xn, xlog) = if std::env::var("LANE").is_ok_and(|l| l == "sym") {
                    sym_ask(&c, question, (t0, t1), near, q, w, axes, band)
                } else if question == "read" {
                    let (r, l) = lane_log(|| si.read(over, i0(near), band));
                    (
                        match r {
                            Ok(super::Reading::On { .. }) => "on".to_owned(),
                            Ok(super::Reading::End(e)) => format!("{e:?}"),
                            Ok(super::Reading::Off) => "off".into(),
                            Err(_) => "refused".into(),
                        },
                        l,
                    )
                } else {
                    let (r, l) = lane_log(|| si.place(over, i0(near), band));
                    (r.map_or("refused".into(), |p| format!("{p:?}")), l)
                };
                let clean = !xlog.iter().any(|l| l.starts_with("ESC"));
                if xn == "refused" {
                    if xlog.is_empty() {
                        bad.entry(format!("{question} {what} NOTHING"))
                            .or_insert((0, String::new()))
                            .0 += 1;
                    }
                    *tally.entry(format!("{question} box refused")).or_default() += 1;
                    continue;
                }
                for k in 0..6 {
                    let j = |x: f64, on: bool, r: f64| {
                        if on && k > 0 {
                            x + if k < 3 {
                                if r < 0.5 { -w } else { w }
                            } else {
                                (2.0 * r - 1.0) * w
                            }
                        } else {
                            x
                        }
                    };
                    let m = Point3::new(
                        j(q.x, axes[0], rnd()),
                        j(q.y, axes[1], rnd()),
                        j(q.z, axes[2], rnd()),
                    );
                    let (gn, glog) = if question == "read" {
                        let (r, l) = lane_log(|| span.read(m, near, band));
                        (names(r), l)
                    } else {
                        let (r, l) = lane_log(|| span.place(m, near, band));
                        (r.map_or("refused".into(), |p| format!("{p:?}")), l)
                    };
                    let strip = |l: &Vec<String>| {
                        l.iter()
                            .filter(|x| !x.starts_with("ESC"))
                            .cloned()
                            .collect::<Vec<_>>()
                    };
                    let equal = strip(&glog) == strip(&xlog);
                    *tally
                        .entry(format!(
                            "{question} box {xn}{}: member {}",
                            if clean { "" } else { " +esc" },
                            if equal { "alike" } else { "NOT ALIKE" }
                        ))
                        .or_default() += 1;
                    if !equal {
                        let k = format!(
                            "{question} {what} {} box {xn} member {gn}",
                            if clean { "CERTIFIED" } else { "esc" }
                        );
                        bad.entry(k).or_insert((0, format!("span ({t0}, {t1}) t {t} q {q:?} near {near} w {w:e} axes {axes:?} m {m:?} h {h:e}"))).0 += 1;
                    }
                }
            }
        }
    }
    for (k, v) in tally {
        println!("PROBE {v:6} {k}");
    }
    for (k, (n, s)) in bad {
        println!("PROBE BAD {n} {k}: {s}");
    }
}

/// A box whose foot is held at an end, beside members whose feet are not.
#[test]
#[ignore = "a generator of the review of PR 9931, run by hand"]
fn probe_held_end() {
    use geom_core::Interval;
    let i0 = |x: f64| Interval::from_bounds(x, x);
    let mut tally = std::collections::BTreeMap::<String, (usize, String)>::new();
    let e = |a: f64, b: f64| {
        Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
            geom_core::Size::fixture(a),
            geom_core::Size::fixture(b),
        ))
    };
    let sp = Curve3::Spiric {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
        ring: geom::RingTorus::fixture(3.0, 1.0, geom_core::Tol::witness()),
        offset: 0.5,
    };
    for (what, c, (t0, t1)) in [
        ("e35", e(3.0, 0.5), (-0.4, 5.8)),
        ("e31", e(3.0, 1.0), (0.5, 5.0)),
        ("spiric", sp, (0.5, 4.0)),
    ] {
        let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
        let (span, si) = (Span::new(&c, (t0, t1)), Span::new(&ci, (i0(t0), i0(t1))));
        for (end, sign, at) in [("start", 1.0, t0), ("stop", -1.0, t1)] {
            for inside in [-40.0, -11.0, -5.0, -1.0, 0.0, 1.0, 5.0, 11.0, 30.0] {
                for off in [0.0, 11.0, 20.0, 40.0, 1e3, 3e8] {
                    for w in [0.5, 5.0, 12.0, 40.0] {
                        let d = c.deriv(at);
                        let q = c.eval(at)
                            + d * (sign * inside * ZERO / d.norm())
                            + Vec3::unit_z().cross(d).normalize() * (-0.3 * off * ZERO)
                            + if what == "spiric" {
                                Vec3::unit_x()
                            } else {
                                Vec3::unit_z()
                            } * (0.9 * off * ZERO);
                        let w = w * ZERO;
                        let u = d / d.norm();
                        for question in ["place", "read"] {
                            let ask = |m: Point3<f64>| {
                                if question == "place" {
                                    let (r, l) = lane_log(|| span.place(m, at, band()));
                                    (r.map_or("refused".to_owned(), |p| format!("{p:?}")), l)
                                } else {
                                    let (r, l) = lane_log(|| span.contact(m, at, band()));
                                    (name(r).to_owned(), l)
                                }
                            };
                            let b = |x: f64, k: f64| {
                                Interval::from_bounds(x - k.abs() * w, x + k.abs() * w)
                            };
                            let over = Point3::new(b(q.x, u.x), b(q.y, u.y), b(q.z, u.z));
                            let (r, log) = if question == "place" {
                                let (r, l) = lane_log(|| si.place(over, i0(at), band()));
                                (r.map_or("refused".to_owned(), |p| format!("{p:?}")), l)
                            } else {
                                let (r, l) = lane_log(|| si.contact(over, i0(at), band()));
                                (
                                    match r {
                                        Ok(None) => "none",
                                        Ok(Some(Hit::On { .. })) => "on",
                                        Ok(Some(Hit::End(_))) => "end",
                                        Err(_) => "refused",
                                    }
                                    .to_owned(),
                                    l,
                                )
                            };
                            if r == "refused" || log.iter().any(|l| l.starts_with("ESC")) {
                                continue;
                            }
                            let witness = ask(q);
                            if witness.1 != log {
                                tally
                                    .entry(format!(
                                        "{question} {what} box {r} witness {} (parts)",
                                        witness.0
                                    ))
                                    .or_insert((0, String::new()))
                                    .0 += 1;
                                continue;
                            }
                            for k in 0..=8 {
                                let m = q + u * ((f64::from(k) - 4.0) / 4.0 * w);
                                let got = ask(m);
                                let foot = |t: String| t;
                                let bf =
                                    foot(format!("{:?}", si.foot(over, i0(at), band()).seed()));
                                let key = format!(
                                    "{question} {what} box {r} member {}{}",
                                    got.0,
                                    if got.1 == log { "" } else { " CERTIFIED WRONG" }
                                );
                                tally.entry(key).or_insert((0, format!("{end} inside {inside} off {off} w {:.1} member at {:.1}; box foot {bf} end {at}, member foot {}", w / ZERO, (f64::from(k) - 4.0) / 4.0 * w / ZERO, span.foot(m, at, band()).seed()))).0 += 1;
                            }
                        }
                    }
                }
            }
        }
    }
    for (k, (n, s)) in tally {
        println!(
            "PROBE {n:6} {k}{}",
            if k.contains("WRONG") {
                format!(": {s}")
            } else {
                String::new()
            }
        );
    }
}

/// One question over `Sym<Interval>`, a symbol an axis.
#[allow(clippy::too_many_arguments)]
fn sym_ask(
    c: &Curve3<f64>,
    question: &str,
    (t0, t1): (f64, f64),
    near: f64,
    q: Point3<f64>,
    w: f64,
    axes: [bool; 3],
    band: Band,
) -> (String, Vec<String>) {
    use geom_core::{Interval, Real, Sym, SymBudget, sym};
    type T = Sym<Interval>;
    let f = T::from_f64;
    sym::with_session(
        SymBudget {
            max_terms: 512,
            max_degree: 16,
        },
        || {
            let p = |p: Point3<f64>| Point3::new(f(p.x), f(p.y), f(p.z));
            let v = |v: Vec3<f64>| Vec3::new(f(v.x), f(v.y), f(v.z));
            let cs: Curve3<T> = match c {
                Curve3::Line(l) => Curve3::Line(geom::Line {
                    origin: p(l.origin),
                    dir: geom_core::UnitVec3::chord(v(l.dir.get())).0,
                }),
                Curve3::Circle(k) => Curve3::Circle(geom::Circle::new(
                    geom::Frame::new(
                        p(c.eval(0.0) - k.frame().u_ref() * k.radius()),
                        v(k.axis()),
                        v(k.frame().u_ref()),
                    ),
                    geom_core::Size::fixture(f(k.radius())),
                )),
                Curve3::Ellipse(k) => {
                    let (a, b) = k.semi_axes();
                    Curve3::Ellipse(geom::Ellipse::new(
                        geom::Frame::new(
                            p(Point3::new(0.0, 0.0, 0.0)),
                            v(Vec3::unit_z()),
                            v(Vec3::unit_x()),
                        ),
                        geom_core::Size::fixture(f(a)),
                        geom_core::Size::fixture(f(b)),
                    ))
                }
                Curve3::Spiric { .. } => Curve3::Spiric {
                    frame: geom::Frame::new(
                        p(Point3::new(0.0, 0.0, 0.0)),
                        v(Vec3::unit_z()),
                        v(Vec3::unit_x()),
                    ),
                    ring: geom::RingTorus::fixture(f(3.0), f(1.0), geom_core::Tol::witness()),
                    offset: f(0.5),
                },
                _ => c.fixture_at(geom_core::lift::Embed),
            };
            let x = |v: f64, k: usize| {
                if axes[k] {
                    Sym::param_over(
                        sym::ParamSymbol::new(k as u64 + 1),
                        Interval::from_bounds(v - w, v + w),
                        v - w,
                        v + w,
                    )
                } else {
                    f(v)
                }
            };
            let over = Point3::new(x(q.x, 0), x(q.y, 1), x(q.z, 2));
            let s = Span::new(&cs, (f(t0), f(t1)));
            if question == "read" {
                let (r, l) = lane_log(|| s.read(over, f(near), band));
                (
                    match r {
                        Ok(super::Reading::On { .. }) => "on".to_owned(),
                        Ok(super::Reading::End(e)) => format!("{e:?}"),
                        Ok(super::Reading::Off) => "off".into(),
                        Err(_) => "refused".into(),
                    },
                    l,
                )
            } else {
                let (r, l) = lane_log(|| s.place(over, f(near), band));
                (r.map_or("refused".into(), |p| format!("{p:?}")), l)
            }
        },
    )
    .0
}

/// Tiny arcs and arcs a hair short of a turn: a circle's place against the
/// arc length, exact on the circle.
#[test]
#[ignore = "a generator of the review of PR 9931, run by hand"]
fn probe_circle_place_exact() {
    use geom_core::Interval;
    let mut tally = std::collections::BTreeMap::<String, (usize, String)>::new();
    let mut s: u64 = 31;
    let mut rnd = move || {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        (s >> 11) as f64 / (1u64 << 53) as f64
    };
    let c = circle(); // radius 2
    let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
    let i0 = |x: f64| Interval::from_bounds(x, x);
    for kind in ["short", "nearly whole"] {
        for len in [25.0, 40.0, 100.0, 1e3, 1e4, 1e5, 1e6] {
            for _ in 0..200 {
                let t0 = rnd() * 6.0;
                let arc = len * ZERO / 2.0;
                let (t1, gap) = if kind == "short" {
                    (t0 + arc, TAU - arc)
                } else {
                    (t0 + TAU - arc, arc)
                };
                let inside = t1 - t0;
                // metres of arc from the nearer end, inside (+) or past (-)
                let d = [11.0, 15.0, 30.0, 0.5 * len, 0.3 * len][(rnd() * 5.0) as usize] * ZERO;
                let past = rnd() < 0.5;
                let room = if past { gap } else { inside } * 2.0;
                if d > 0.5 * room {
                    continue;
                }
                let t = match (past, rnd() < 0.5) {
                    (false, true) => t0 + d / 2.0,
                    (false, false) => t1 - d / 2.0,
                    (true, true) => t0 - d / 2.0,
                    (true, false) => t1 + d / 2.0,
                };
                let q = c.eval(t);
                let want = if d < 10.5 * ZERO {
                    continue;
                } else if past {
                    "past"
                } else {
                    "inside"
                };
                let span = Span::new(&c, (t0, t1));
                for (what, got) in [
                    (
                        "place",
                        place(span.place(q, 0.5 * (t0 + t1), band())).to_owned(),
                    ),
                    (
                        "contact",
                        name(span.contact(q, 0.5 * (t0 + t1), band())).to_owned(),
                    ),
                    ("box place", {
                        let si = Span::new(&ci, (i0(t0), i0(t1)));
                        let w = 0.01 * ZERO;
                        let b = |x: f64| Interval::from_bounds(x - w, x + w);
                        match si.place(
                            Point3::new(b(q.x), b(q.y), i0(q.z)),
                            i0(0.5 * (t0 + t1)),
                            band(),
                        ) {
                            Ok(Place::Inside) => "inside",
                            Ok(Place::Past) => "past",
                            Ok(Place::End(_)) => "end",
                            Err(_) => "escalated",
                        }
                        .to_owned()
                    }),
                ] {
                    let ok = got == want
                        || (what == "contact"
                            && ((want == "inside" && got == "on")
                                || (want == "past" && got == "none")));
                    let e = tally
                        .entry(format!(
                            "{what:10} {kind:12} {len:8} want {want:6} got {got}{}",
                            if ok {
                                ""
                            } else if got == "escalated" {
                                " (refused)"
                            } else {
                                " WRONG"
                            }
                        ))
                        .or_insert((
                            0,
                            format!(
                                "t0 {t0} t1 {t1} q at {t}, {:.1} zeros from the end",
                                d / ZERO
                            ),
                        ));
                    e.0 += 1;
                }
            }
        }
    }
    for (k, (n, s)) in tally {
        println!(
            "PROBE {n:4} {k}{}",
            if k.contains("WRONG") {
                format!(": {s}")
            } else {
                String::new()
            }
        );
    }
}

/// Feet over an interval kept at different places by a box and its
/// witness, by whether their logs are equal.
#[test]
#[ignore = "a generator of the review of PR 9931, run by hand"]
fn probe_foot_place() {
    use geom_core::{Bounds, Interval};
    let mut s: u64 = 5;
    let mut rnd = move || {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        (s >> 11) as f64 / (1u64 << 53) as f64
    };
    let i0 = |x: f64| Interval::from_bounds(x, x);
    let mut tally = std::collections::BTreeMap::<String, (usize, String)>::new();
    let p = |x: f64, y: f64| Point3::new(x, y, 0.0);
    let bez = |v: Vec<Point3<f64>>| {
        Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(
                geom_core::spline::KnotVector::clamped(
                    vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
                    3,
                )
                .unwrap(),
                v,
                vec![1.0; 4],
            )
            .unwrap(),
        ))
    };
    for (what, c, whole) in [
        ("ellipse", ellipse(), false),
        ("whole ellipse", ellipse(), true),
        (
            "closed spline",
            bez(vec![p(0.0, 0.0), p(1.0, 1.0), p(-1.0, 1.0), p(0.0, 0.0)]),
            true,
        ),
        (
            "hairpin 5",
            bez(vec![
                p(0.0, 0.0),
                p(1.4, 0.0),
                p(1.4, 5.0 * ZERO),
                p(0.0, 5.0 * ZERO),
            ]),
            true,
        ),
        (
            "hairpin 0.5",
            bez(vec![
                p(0.0, 0.0),
                p(1.4, 0.0),
                p(1.4, 0.5 * ZERO),
                p(0.0, 0.5 * ZERO),
            ]),
            true,
        ),
    ] {
        let spl = what.contains("spline") || what.contains("hair");
        let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
        for i in 0..2500 {
            let (t0, t1) = if spl {
                (0.0, 1.0)
            } else {
                let t0 = rnd() * 6.0;
                (t0, t0 + if whole { TAU } else { 0.1 + rnd() * 5.0 })
            };
            let near = [t0, t1, 0.5 * (t0 + t1)][i % 3];
            let e = |at: f64| ZERO / c.deriv(at).norm().max(1e-3);
            let at = [
                t0 + rnd() * (t1 - t0),
                t0 + (rnd() - 0.5) * 40.0 * e(t0),
                t1 + (rnd() - 0.5) * 40.0 * e(t1),
            ][(rnd() * 3.0) as usize];
            let at = if spl { at.clamp(0.0, 1.0) } else { at };
            let q = c.eval(at)
                + Vec3::unit_z() * ([0.0, 0.0, 0.5, 20.0][(rnd() * 4.0) as usize] * ZERO);
            let w = [0.02, 0.1, 0.5][(rnd() * 3.0) as usize] * ZERO;
            let b = |x: f64| Interval::from_bounds(x - w, x + w);
            let (f, l) = lane_log(|| c.foot_within(q, (t0, t1), near, band()));
            let (g, x) = lane_log(|| {
                ci.foot_within(
                    Point3::new(b(q.x), b(q.y), b(q.z)),
                    (i0(t0), i0(t1)),
                    i0(near),
                    band(),
                )
            });
            let d = (f.seed() - g.seed().lo()).abs();
            let esc = x.iter().any(|l| l.starts_with("ESC"));
            let k = format!(
                "{what:14} {} {}",
                if l == x {
                    "equal"
                } else if esc {
                    "escalates"
                } else {
                    "PARTS"
                },
                if d > 1e-4 {
                    "ANOTHER PLACE"
                } else {
                    "one place"
                }
            );
            let e = tally.entry(k).or_insert((0, String::new()));
            e.0 += 1;
            if d > 1e-4 {
                e.1 = format!(
                    "({t0}, {t1}) near {near} at {at}: {} against {:?}, gaps {:e} {:?}, box {:.2}",
                    f.seed(),
                    g.seed(),
                    f.gap(),
                    g.gap(),
                    w / ZERO
                );
            }
        }
    }
    for (k, (n, s)) in tally {
        println!("PROBE place of foot {n:5} {k} {s}");
    }
}

/// A short or nearly whole circle arc met by an ellipse passing it, and
/// a point of truth: the least distance sampled between the two spans.
#[test]
#[ignore = "a generator of the review of PR 9931, run by hand"]
fn probe_meet_short_arc() {
    let mut s: u64 = 17;
    let mut rnd = move || {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        (s >> 11) as f64 / (1u64 << 53) as f64
    };
    for n in 0..4000 {
        let len = [25.0, 30.0, 40.0, 60.0, 100.0][n % 5];
        let whole = rnd() < 0.5;
        let r = [1.0, 2.0][(rnd() * 2.0) as usize];
        let b = Curve3::circle(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::unit_z(),
            geom_core::Size::fixture(r),
            Vec3::unit_x(),
        );
        let t0 = rnd() * 6.0;
        let arc = len * ZERO / r;
        let (t1, lo, hi) = if whole {
            (t0 + TAU - arc, t0 - arc, t0)
        } else {
            (t0 + arc, t0, t0 + arc)
        };
        let t = lo + rnd() * (hi - lo);
        let at = b.eval(t);
        let tan = b.deriv(t).normalize();
        let out = tan.cross(Vec3::unit_z());
        let turn: f64 = [0.0, 0.3, 1.2][(rnd() * 3.0) as usize];
        let clear = [0.0, 0.5, 5.0, 9.0, 12.0][(rnd() * 5.0) as usize] * ZERO;
        let dir = tan * turn.cos() + Vec3::unit_z() * turn.sin();
        let a = Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(at + out * (clear + 0.5), dir.cross(out), dir),
            geom_core::Size::fixture(0.7),
            geom_core::Size::fixture(0.5),
        ));
        let (sa, sb) = (
            Span::new(
                &a,
                (
                    -core::f64::consts::FRAC_PI_2 - 0.4,
                    -core::f64::consts::FRAC_PI_2 + 0.5,
                ),
            ),
            Span::new(&b, (t0, t1)),
        );
        for (way, x, y) in [("ab", &sa, &sb), ("ba", &sb, &sa)] {
            let says = match crate::curve_pair::meet(x, y, band()) {
                Ok(m) => format!("met {}", m.points.len()),
                Err(e) => format!(
                    "REFUSED {}",
                    format!("{:?}", e.fault)
                        .chars()
                        .take(30)
                        .collect::<String>()
                ),
            };
            println!(
                "SHORT {n} {way} whole {whole} len {len} r {r} turn {turn} clear {:.1} from start {:.1}: {says}",
                clear / ZERO,
                (t - lo) * r / ZERO
            );
        }
    }
}

/// Circle arcs of every length met by an ellipse passing beyond or beside
/// an end, over boxes of the ellipse's place.
#[test]
#[ignore = "a generator of the review of PR 9931, run by hand"]
fn probe_meet_arc_boxed() {
    use geom_core::Interval;
    let mut s: u64 = 23;
    let mut rnd = move || {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        (s >> 11) as f64 / (1u64 << 53) as f64
    };
    let part: usize = std::env::var("PART").map_or(0, |s| s.parse().unwrap());
    for n in 0..4000 {
        let len = [60.0, 1e3, 1e5, 1e7, 1e9][n % 5];
        let d = [12.0, 20.0, 40.0, 200.0, 1e4][(rnd() * 5.0) as usize];
        let clear = [0.0, 0.5, 3.0, 9.0][(rnd() * 4.0) as usize] * ZERO;
        let turn: f64 = [0.0, 0.01, 0.3, 1.2][(rnd() * 4.0) as usize];
        let t0 = rnd() * 6.0;
        let w = [0.01, 0.1][(rnd() * 2.0) as usize] * ZERO;
        if n % 4 != part {
            continue;
        }
        let b = Curve3::circle(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::unit_z(),
            geom_core::Size::fixture(1.0),
            Vec3::unit_x(),
        );
        let t1 = t0 + len * ZERO;
        let t = t0 - d * ZERO;
        let at = b.eval(t);
        let tan = b.deriv(t).normalize();
        let out = tan.cross(Vec3::unit_z());
        let dir = tan * turn.cos() + Vec3::unit_z() * turn.sin();
        let centre = at + out * (clear + 0.5);
        let bi: Curve3<Interval> = b.fixture_at(geom_core::lift::Embed);
        let i0 = |x: f64| Interval::from_bounds(x, x);
        let bx = |x: f64| Interval::from_bounds(x - w, x + w);
        let v = |v: Vec3<f64>| Vec3::new(i0(v.x), i0(v.y), i0(v.z));
        let ai = Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(
                Point3::new(bx(centre.x), bx(centre.y), i0(centre.z)),
                v(dir.cross(out)),
                v(dir),
            ),
            geom_core::Size::fixture(i0(0.7)),
            geom_core::Size::fixture(i0(0.5)),
        ));
        let q = core::f64::consts::FRAC_PI_2;
        let (sa, sb) = (
            Span::new(&ai, (i0(-q - 0.4), i0(-q + 0.5))),
            Span::new(&bi, (i0(t0), i0(t1))),
        );
        for (way, x, y) in [("ab", &sa, &sb), ("ba", &sb, &sa)] {
            let says = match crate::curve_pair::meet(x, y, band()) {
                Ok(m) => format!("met {}", m.points.len()),
                Err(e) => format!(
                    "REFUSED {}",
                    format!("{:?}", e.fault)
                        .chars()
                        .take(60)
                        .collect::<String>()
                ),
            };
            println!(
                "SHORT {n} {way} len {len:e} past {d} turn {turn} clear {:.1} box {:.2}: {says}",
                clear / ZERO,
                w / ZERO
            );
        }
    }
}

/// Two carriers crossing twice close together, `b`'s span ending between
/// the crossings: one meeting, and a run along the carrier past its end.
#[test]
#[ignore = "a generator of the review of PR 9931, run by hand"]
fn probe_meet_past_ring() {
    let mut s: u64 = std::env::var("SEED").map_or(41, |s| s.parse().unwrap());
    let mut rnd = move || {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        (s >> 11) as f64 / (1u64 << 53) as f64
    };
    let part: usize = std::env::var("PART").map_or(0, |s| s.parse().unwrap());
    let z: f64 = std::env::var("EPS").map_or(1e-9, |e| e.parse().unwrap());
    let band = Band::new(z, 10.0 * z).unwrap();
    for n in 0..6000 {
        // the greatest distance between the crossings, in zeros
        let peak = [0.3, 0.8, 1.2, 2.0, 5.0, 9.0, 12.0, 40.0, 1e3, 1e5][n % 10];
        let (bx, by) = [(3.0, 0.5), (3.0, 1.0), (2.0, 2.0)][(rnd() * 3.0) as usize];
        let t = rnd() * TAU;
        let k = [0.3, 1.0, 5.0][(rnd() * 3.0) as usize]; // bend past b's
        let frac: f64 = [0.0, 0.02, 0.2, 0.5, 0.9, 1.5, 1e9][(rnd() * 7.0) as usize];
        let tilt: f64 = [0.0, 0.0, 1e-9, 1e-6, 1e-3][(rnd() * 5.0) as usize];
        let circle_b = rnd() < 0.3;
        let (la, back) = (0.3 + rnd(), rnd() < 0.5);
        if n % 4 != part {
            continue;
        }
        let b = if circle_b {
            Curve3::circle(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::unit_z(),
                geom_core::Size::fixture(1.0),
                Vec3::unit_x(),
            )
        } else {
            Curve3::Ellipse(geom::Ellipse::new(
                geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
                geom_core::Size::fixture(bx),
                geom_core::Size::fixture(by),
            ))
        };
        let d1 = b.deriv(t);
        let speed = d1.norm();
        let bend = d1.cross(b.deriv2(t)).norm() / speed.powi(3);
        let ra = 1.0 / (bend + k);
        // both bend the same way; crossing at angle `turn` they part by up to `peak`
        let turn = (2.0 * k * peak * z).sqrt();
        let apart = 2.0 * turn / k; // the second crossing, in metres of arc
        let tan = d1 / speed;
        let inward = Vec3::unit_z().cross(tan);
        let dir = tan * turn.cos() - inward * turn.sin();
        let nin = Vec3::unit_z().cross(dir);
        let nin = nin * tilt.cos() + Vec3::unit_z() * tilt.sin();
        let at = b.eval(t);
        let a = Curve3::circle(
            at + nin * ra,
            dir.cross(nin),
            geom_core::Size::fixture(ra),
            Vec3::zero() - nin,
        );
        // `b` runs back from the first crossing, and on by `frac` of the way to the second
        let on = (12.0 * z + frac.min(3.0) * apart) / speed;
        let sb = if frac > 1e8 {
            (t - 1.0, t + 1.0)
        } else {
            (t - 1.0, t + on)
        };
        let sa = if back { (-la, la) } else { (-0.01, la) };
        let (sa, sb) = (Span::new(&a, sa), Span::new(&b, sb));
        for (way, x, y) in [("ab", &sa, &sb), ("ba", &sb, &sa)] {
            let start = std::time::Instant::now();
            let says = match crate::curve_pair::meet(x, y, band) {
                Ok(m) => format!("met {}", m.points.len()),
                Err(e) => format!(
                    "REFUSED {}",
                    format!("{:?}", e.fault)
                        .split("predicate")
                        .last()
                        .unwrap()
                        .chars()
                        .take(60)
                        .collect::<String>()
                ),
            };
            println!(
                "RING {n} {way} peak {peak} frac {frac:e} tilt {tilt:e} k {k} circle {circle_b} apart {apart:.2e}: {says} | {:.4}",
                start.elapsed().as_secs_f64()
            );
        }
    }
}

/// Generator, asserts nothing: two spans of one curve about a shared end,
/// boxed in where the second starts, against members of the box. Prints
/// where the box answers and a member answers otherwise, and the tally
/// (`EPS`, `SEED`).
#[test]
#[ignore = "generator: prints box against members for spans of one curve"]
fn probe_one_curve_boxed() {
    use geom_core::Interval;
    let z: f64 = std::env::var("EPS").map_or(1e-9, |e| e.parse().unwrap());
    let band = Band::new(z, 10.0 * z).unwrap();
    let mut s: u64 = std::env::var("SEED").map_or(51, |s| s.parse().unwrap());
    let mut rnd = move || {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        (s >> 11) as f64 / (1u64 << 53) as f64
    };
    let part: usize = std::env::var("PART").map_or(0, |s| s.parse().unwrap());
    let tau = core::f64::consts::TAU;
    let frame = || geom::Frame::new(Point3::new(0.1, -0.2, 0.3), Vec3::unit_z(), Vec3::unit_x());
    let (mut tally, mut bad) = (std::collections::BTreeMap::<String, usize>::new(), 0);
    for n in 0..std::env::var("N").map_or(3000, |s| s.parse().unwrap()) {
        let c: Curve3<f64> = match n % 3 {
            0 => Curve3::circle(
                Point3::new(0.1, -0.2, 0.3),
                Vec3::unit_z(),
                geom_core::Size::fixture(2.0),
                Vec3::unit_x(),
            ),
            1 => Curve3::Ellipse(geom::Ellipse::new(
                frame(),
                geom_core::Size::fixture(3.0),
                geom_core::Size::fixture(0.5),
            )),
            _ => Curve3::Ellipse(geom::Ellipse::new(
                frame(),
                geom_core::Size::fixture(2.0),
                geom_core::Size::fixture(1.5),
            )),
        };
        let t0 = [0.0, 0.05, 1.3, 3.0][(rnd() * 4.0) as usize];
        // A short arc, a plain one, or a whole turn from `t0`.
        let (kind, long) = match (rnd() * 4.0) as usize {
            0 => ("short", (5.0 + 40.0 * rnd()) * z),
            1 => ("turn", tau),
            2 => ("rest", 5.0),
            _ => ("arc", 1.0),
        };
        let speed = |t: f64| c.deriv(t).norm();
        let long = if kind == "short" {
            long / speed(t0)
        } else {
            long
        };
        let t1 = t0 + long;
        // `b` starts `off` zeros past `a`'s end, and runs on or back to it.
        let off = (rnd() * 2.0 - 1.0) * [3.0, 15.0, 45.0][(rnd() * 3.0) as usize];
        let run = match (rnd() * 3.0) as usize {
            0 => 0.7,
            1 => (5.0 + 40.0 * rnd()) * z / speed(t1),
            _ => (tau - long).max(0.3),
        };
        let w = [0.0, 0.01, 0.5, 3.0, 12.0][(rnd() * 5.0) as usize];
        let start = |o: f64| t1 + o * z / speed(t1);
        let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
        let i0 = |x: f64| Interval::from_bounds(x, x);
        let bi = Interval::from_bounds(start(off - w), start(off + w));
        let swap = rnd() < 0.5;
        let far = start(off) + run;
        if n % 4 != part {
            continue;
        }
        let says = |r: Result<usize, ()>| r.map_or("REFUSED".into(), |k| format!("met {k}"));
        let log = geom_core::k_stats::Bracket::open();
        let boxed = {
            let (a, b) = (
                Span::new(&ci, (i0(t0), i0(t1))),
                Span::new(&ci, (bi, i0(far))),
            );
            let (x, y) = if swap { (&b, &a) } else { (&a, &b) };
            says(
                crate::curve_pair::meet(x, y, band)
                    .map(|m| m.points.len())
                    .map_err(drop),
            )
        };
        let clean = log.finish().escalations.is_empty();
        let of = |o: f64| {
            let (a, b) = (Span::new(&c, (t0, t1)), Span::new(&c, (start(o), far)));
            let (x, y) = if swap { (&b, &a) } else { (&a, &b) };
            says(
                crate::curve_pair::meet(x, y, band)
                    .map(|m| m.points.len())
                    .map_err(drop),
            )
        };
        *tally
            .entry(format!("w {w} {boxed} clean {clean}"))
            .or_default() += 1;
        if boxed == "REFUSED" {
            continue;
        }
        for k in 0..9 {
            let o = off + w * (f64::from(k) / 4.0 - 1.0);
            let got = of(o);
            if got != boxed {
                bad += 1;
                *tally
                    .entry(format!("PART {boxed} against {got} ({kind}) clean {clean}"))
                    .or_default() += 1;
                if bad < 12 || clean {
                    println!(
                        "ONE {n} {kind} t0 {t0} off {off:.3} w {w} run {run:.3e} swap {swap}: box {boxed} clean {clean}, member {o:.3} {got}"
                    );
                }
                break;
            }
        }
    }
    println!("{bad} parted: {tally:#?}");
}
