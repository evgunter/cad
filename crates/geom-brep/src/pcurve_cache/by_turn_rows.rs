//! **A net's first reading, each span in the parts its own turn needs**
//! ([`Parts::ByTurn`]), at its two readers: limb 2 of the edge
//! certificate, and check 4 of a projected row.
//!
//! A long span, or a short one by the chart's axis or a pole, reads the
//! parts a fixed count read there; a short span far from both reads one.
//! A first reading that clears is the limb's, and anything else is the
//! rounds', at [`projected::INCIDENCE_CUTS`] parts a span. Each limb-2
//! fixture's band is set between its span's reading in one part and its
//! reading in the parts its turn needs, so a schedule that reads one part
//! everywhere leaves the first reading short of the band.
//!
//! Check 4's rows hold its first reading to what it may decide: a
//! 625-span chord's one composite of 625 parts, a first reading's bound
//! over what it certifies, a first reading that does not pass handed to
//! the eight parts, and check 4's decision trail, at `Interval` (k_stats)
//! and at `Sym<f64>` (the re-valuation recorder), holding the deciding
//! reading's decisions alone.

use super::*;
use crate::pcurve_cache::EnvelopeRead;

/// The clamped cubic B-spline on `controls`, uniform knots.
fn spline(controls: &[Point3<f64>]) -> Curve3<f64> {
    let spans = controls.len() - 3;
    let inner = (1..spans).map(|i| {
        #[allow(clippy::cast_precision_loss)]
        let t = i as f64 / spans as f64;
        t
    });
    let knots: Vec<f64> = [0.0; 4].into_iter().chain(inner).chain([1.0; 4]).collect();
    let knots = KnotVector::clamped(knots, 3).unwrap();
    Curve3::Nurbs(Arc::new(
        NurbsCurve3::new(knots, controls.to_vec(), vec![1.0; controls.len()]).unwrap(),
    ))
}

fn cylinder() -> Surface<f64> {
    Surface::Cylinder {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    }
}

fn sphere() -> Surface<f64> {
    Surface::Sphere {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    }
}

/// **A long span**: one cubic span a quarter turn round the unit
/// cylinder, `2.7·10⁻⁴` outside it at most.
fn quarter() -> Curve3<f64> {
    let k = 0.552_284_749_830_793_4;
    spline(&[
        Point3::new(1.0, 0.0, 0.5),
        Point3::new(1.0, k, 0.5),
        Point3::new(k, 1.0, 0.5),
        Point3::new(0.0, 1.0, 0.5),
    ])
}

/// **A short span** `0.04` long, `off` from the unit sphere's axis
/// near its pole, its controls on the sphere.
fn by_pole(off: f64) -> Curve3<f64> {
    let s = 0.02;
    let at = |x: f64| Point3::new(x, off, (1.0 - x * x - off * off).sqrt());
    spline(&[at(-s), at(-s / 3.0), at(s / 3.0), at(s)])
}

/// **A chord of short spans far from the axis**: `spans` cubic spans a
/// quarter turn round the unit cylinder, its controls on it.
fn chord(spans: usize) -> Curve3<f64> {
    let controls: Vec<Point3<f64>> = (0..spans + 3)
        .map(|i| {
            #[allow(clippy::cast_precision_loss)]
            let a = core::f64::consts::FRAC_PI_2 * i as f64 / (spans + 2) as f64;
            Point3::new(a.cos(), a.sin(), 0.5 * a)
        })
        .collect();
    spline(&controls)
}

/// The cone of half-angle 30° about `z`, its apex at the origin.
fn cone() -> Surface<f64> {
    Surface::Cone(geom::Cone::at_apex(
        geom::Frame::new(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        geom::ConeSlope::fixture_half_angle(core::f64::consts::FRAC_PI_6),
    ))
}

/// **A short span on the cone**, `0.005` long round its axis at height
/// `h`, its controls on the cone.
fn on_cone(h: f64) -> Curve3<f64> {
    let rho = h * core::f64::consts::FRAC_PI_6.tan();
    let sweep = 0.005 / rho;
    let at = |k: f64| {
        let a = sweep * k / 3.0;
        Point3::new(rho * a.cos(), rho * a.sin(), h)
    };
    spline(&[at(0.0), at(1.0), at(2.0), at(3.0)])
}

/// The ring torus `R = 2`, `r = 0.5` about `z`.
fn torus() -> Surface<f64> {
    Surface::Torus {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        ring: geom::RingTorus::fixture(2.0, 0.5, geom_core::Tol::witness()),
    }
}

/// **A span along the torus's outer equator** through `sweep` radians,
/// its controls on it.
fn on_torus(sweep: f64) -> Curve3<f64> {
    let at = |k: f64| {
        let a = sweep * k / 3.0;
        Point3::new(2.5 * a.cos(), 2.5 * a.sin(), 0.0)
    };
    spline(&[at(0.0), at(1.0), at(2.0), at(3.0)])
}

/// The twin net limb 2 reads `carrier` through on `surface`, and the
/// twin's canonical form.
fn twin_net(
    carrier: &Curve3<f64>,
    surface: &Surface<f64>,
) -> (
    NurbsCurve3<geom_core::Interval>,
    Surface<f64>,
    CanonicalSurface,
) {
    let (o, e) = projected::chart_frame(surface).unwrap();
    let Curve3::Nurbs(n) = carrier else {
        panic!("the rows' carriers are nets")
    };
    let net = crate::carrier_net::framed_carrier_net(
        carrier,
        n.domain(),
        &[],
        &crate::carrier_net::Frame::of(o, e),
    )
    .unwrap();
    let at = geom_core::Interval::from_f64;
    let form = match *surface {
        Surface::Cylinder { radius, .. } => CanonicalSurface::Cylinder {
            radius: at(radius.get()),
        },
        Surface::Sphere { radius, .. } => CanonicalSurface::Sphere {
            radius: at(radius.get()),
        },
        Surface::Plane { .. } => CanonicalSurface::Plane,
        Surface::Cone(cone) => {
            let slope = cone.slope();
            CanonicalSurface::Cone {
                radius: at(cone.radius()),
                sin: at(slope.sin()),
                cos: at(slope.cos()),
            }
        }
        Surface::Torus { ring, .. } => {
            let major_radius = ring.major_radius();
            let minor_radius = ring.minor_radius();
            CanonicalSurface::Torus {
                major: at(major_radius),
                minor: at(minor_radius),
            }
        }
        _ => panic!("the rows' charts are analytic"),
    };
    (net.curve().unwrap(), surface.clone(), form)
}

/// Per knot span of `carrier`'s twin on `surface`, the parts
/// [`Parts::ByTurn`] reads it in.
fn by_turn(carrier: &Curve3<f64>, surface: &Surface<f64>) -> Vec<usize> {
    let (net, _, form) = twin_net(carrier, surface);
    let net = net.fixture_at(geom_core::Interval::from_certified::<geom_core::Interval>);
    let Curve3::Nurbs(n) = carrier else {
        panic!("the rows' carriers are nets")
    };
    let runs: Vec<f64> = n.knot_values().runs().map(|(k, _)| k).collect();
    runs.windows(2)
        .map(|w| {
            Parts::ByTurn.of(&net, &form, (w[0], w[1]), || {
                projected::piece_controls(
                    &net,
                    geom_core::spline::ParamRange::new(w[0], w[1]).unwrap(),
                )
            })
        })
        .collect()
}

/// The widest part's metres, `carrier`'s twin on `surface` read in
/// `parts`.
fn widest(carrier: &Curve3<f64>, surface: &Surface<f64>, parts: Parts) -> f64 {
    let (net, chart, _) = twin_net(carrier, surface);
    let locus = if matches!(surface, Surface::Cone(_)) {
        projected::Locus::Nappe(crate::offset::Nappe::Opening)
    } else {
        projected::Locus::Carrier
    };
    twin_span_hulls(&net, &chart, locus, parts, &[])
        .unwrap()
        .iter()
        .map(|s| s.meters)
        .fold(0.0, crate::carrier_net::widest)
}

/// Limb 2 on the whole of `carrier` against `surface`, read with its
/// memo emptied first: the reading, and how many rounds it composed
/// (the first reading is one).
fn limb2(
    carrier: &Curve3<f64>,
    surface: &Surface<f64>,
    band: Band,
) -> (projected::OffsetRead, u64) {
    limb2_memo::clear();
    let (_, before) = limb2_memo::counts();
    let read = limb2_offset_sup(
        carrier,
        (0.0, 1.0),
        surface,
        crate::pcurve_cache::Limb2Locus::Face,
        band,
    )
    .unwrap();
    (read, limb2_memo::counts().1 - before)
}

/// **A span reads the parts its own turn needs.** A quarter turn round
/// a cylinder in one span, and a short span `0.005` from a sphere's
/// axis by its pole, each read in [`projected::INCIDENCE_CUTS`] parts;
/// the same short span `0.3` from the axis, a short span far from a
/// cylinder's axis, and any span on a plane, which has none, in one.
/// Red under a schedule that reads every span alike, in one part or in
/// eight.
#[test]
fn a_span_reads_the_parts_its_own_turn_needs() {
    let most = projected::INCIDENCE_CUTS;
    let plane = Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, 0.5),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
    };
    for (what, got, want) in [
        ("a long span", by_turn(&quarter(), &cylinder()), vec![most]),
        (
            "a span by the pole",
            by_turn(&by_pole(0.005), &sphere()),
            vec![most],
        ),
        (
            "a short span far from the pole",
            by_turn(&by_pole(0.3), &sphere()),
            vec![1],
        ),
        (
            "a long span on the plane",
            by_turn(&quarter(), &plane),
            vec![1],
        ),
        (
            "a chord's short spans",
            by_turn(&chord(40), &cylinder()),
            vec![1; 40],
        ),
        (
            "a short span far from the cone's apex",
            by_turn(&on_cone(1.0), &cone()),
            vec![1],
        ),
        (
            "a short span far along the torus",
            by_turn(&on_torus(0.01), &torus()),
            vec![1],
        ),
        (
            "a long span round the torus",
            by_turn(&on_torus(core::f64::consts::FRAC_PI_2), &torus()),
            vec![most],
        ),
    ] {
        assert_eq!(got, want, "{what}");
    }
    let by_apex = by_turn(&on_cone(0.01), &cone());
    assert!(
        by_apex[0] > 1,
        "the same length by the cone's apex reads more parts: {by_apex:?}"
    );
}

/// **A long span, and a short one by the pole, are decided at limb 2's
/// first reading, as on a fixed eight parts a span.** Each one's band
/// lies between its widest part read in the parts its turn needs and
/// read in one part: the first reading clears, so it alone is composed
/// (no round follows), and its bound is the eight parts' reading. Red
/// under a schedule of one part a span, whose first reading does not
/// clear and hands the rounds the limb.
#[test]
fn a_long_span_and_one_by_the_pole_decide_at_the_first_reading() {
    for (what, carrier, surface) in [
        ("a long span", quarter(), cylinder()),
        ("a span by the pole", by_pole(0.005), sphere()),
    ] {
        let (one, eight) = (
            widest(&carrier, &surface, Parts::Each(1)),
            widest(&carrier, &surface, Parts::Each(projected::INCIDENCE_CUTS)),
        );
        assert!(
            eight < 0.9 * one,
            "{what}: one part ({one:e}) reads wider than eight ({eight:e})"
        );
        let zero = (one * eight).sqrt();
        let band = Band::new(zero, 10.0 * zero).unwrap();
        let (read, composed) = limb2(&carrier, &surface, band);
        assert_eq!(composed, 1, "{what}: decided at the first reading");
        let projected::Offset::Bound(bound, _) = read.offset else {
            panic!("{what}: clears")
        };
        assert!(
            bound <= zero && read.upper() == bound,
            "{what}: the bound {bound:e} clears {zero:e}"
        );
        assert!(
            (bound - eight).abs() <= 1e-9 * eight,
            "{what}: the bound {bound:e} is the eight parts' reading {eight:e}"
        );
    }
}

/// **A short span far from the axis on a cone and on a torus is decided
/// at limb 2's first reading**, in one part, its metre conversion the
/// cone's lever and the torus's.
#[test]
fn a_short_span_on_a_cone_or_a_torus_decides_at_the_first_reading() {
    for (what, c, s) in [
        ("cone", on_cone(1.0), cone()),
        ("torus", on_torus(0.01), torus()),
    ] {
        let one = widest(&c, &s, Parts::ByTurn);
        assert!(one.is_finite() && one > 0.0, "{what}: reads {one:e}");
        let band = Band::new(4.0 * one, 40.0 * one).unwrap();
        let (read, composed) = limb2(&c, &s, band);
        assert_eq!(composed, 1, "{what}: decided at the first reading");
        assert!(
            matches!(read.offset, projected::Offset::Bound(b, _) if b <= 4.0 * one),
            "{what}: clears"
        );
    }
}

/// **A chord of short spans far from the axis reads one part a span**,
/// and is decided at limb 2's first reading: forty spans, forty parts.
/// Red under a fixed count of parts a span.
#[test]
fn a_chord_of_short_spans_reads_one_part_a_span() {
    let (c, s) = (chord(40), cylinder());
    let (net, chart, _) = twin_net(&c, &s);
    let parts =
        twin_span_hulls(&net, &chart, projected::Locus::Carrier, Parts::ByTurn, &[]).unwrap();
    assert_eq!(parts.len(), 40, "one part a span");
    let one = widest(&c, &s, Parts::ByTurn);
    let band = Band::new(4.0 * one, 40.0 * one).unwrap();
    let (read, composed) = limb2(&c, &s, band);
    assert_eq!(composed, 1, "decided at the first reading");
    assert!(
        matches!(read.offset, projected::Offset::Bound(b, _) if b <= 4.0 * one),
        "clears"
    );
}

/// **A net is read in the parts that each of its spans needs, and not
/// that another does**: six spans round the cylinder, each longer than the
/// last, and the same six the other way, read by `spans_of` in the parts
/// that [`Parts::of`] gives each on its own controls. Red under a reading
/// that schedules every span off one span's controls.
#[test]
fn a_net_is_read_in_the_parts_each_span_needs() {
    let mut controls: Vec<_> = (0..9)
        .map(|i| {
            let a = 0.04 * f64::from(i).powi(2);
            Point3::new(a.cos(), a.sin(), 0.0)
        })
        .collect();
    let mut counts = Vec::new();
    for _ in 0..2 {
        let (carrier, surface) = (spline(&controls), cylinder());
        let want = by_turn(&carrier, &surface);
        let (net, twin, _) = twin_net(&carrier, &surface);
        let hulls =
            twin_span_hulls(&net, &twin, projected::Locus::Carrier, Parts::ByTurn, &[]).unwrap();
        // The knots are uniform on [0, 1], so a part's middle names its span.
        let mut got = vec![0; want.len()];
        for hull in &hulls {
            let middle = geom_core::mid_param(hull.range.0, hull.range.1);
            #[allow(
                clippy::cast_precision_loss,
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss
            )]
            let span = (middle * want.len() as f64) as usize;
            got[span] += 1;
        }
        assert_eq!(got, want, "the parts of each span");
        counts.push((want[0], want[want.len() - 1]));
        controls.reverse();
    }
    let (short, long) = (1, projected::INCIDENCE_CUTS);
    assert_eq!(counts, [(short, long), (long, short)], "the net's two ends");
}

/// **Each part is restricted once, for its schedule, its composite and
/// its floors.** Forty spans read in one part each cut forty windows of
/// the four homogeneous channels; a span read in eight parts, whose
/// schedule tried one, two and four, cuts its one whole window, the six
/// parts of the two finer counts it tried, at most, and its eight. Red
/// under a schedule, or floors, that restrict the part again.
#[test]
fn a_part_is_restricted_once_for_all_that_reads_it() {
    use geom_core::spline::restrictions;
    let cut = |c: &Curve3<f64>| {
        let (net, twin, _) = twin_net(c, &cylinder());
        span_memo::clear();
        let (channels, hulls) = restrictions::taken_by(|| {
            twin_span_hulls(&net, &twin, projected::Locus::Carrier, Parts::ByTurn, &[]).unwrap()
        });
        (channels, hulls.len())
    };
    assert_eq!(cut(&chord(40)), (4 * 40, 40), "forty spans in one part");
    let (channels, parts) = cut(&quarter());
    assert_eq!(parts, projected::INCIDENCE_CUTS, "a long span");
    assert!(
        channels <= 4 * (1 + 2 + 4 + 8),
        "a long span cuts {channels} channel windows"
    );
}

/// **A part's floors are read off the controls `piece_controls` gives
/// it**: the composite's rows over their weight are the net restricted to
/// the part, the same enclosures, on a rational net and an integral one,
/// whole spans and cut ones. Red under floors read off another part's
/// rows, or off the numerators alone.
#[test]
fn a_parts_controls_are_the_nets_restricted_to_it() {
    use geom_core::Interval;
    use geom_core::spline::ParamRange;
    use geom_core::spline::compose::ComposedCurve;
    let (net, _, _) = twin_net(&chord(6), &cylinder());
    let inner: Vec<f64> = (1..6).map(|i| f64::from(i) / 6.0).collect();
    let knots = [0.0; 4]
        .into_iter()
        .chain(inner.clone())
        .chain([1.0; 4])
        .collect();
    let knots = KnotVector::clamped(knots, 3).unwrap();
    let count = net.control().len();
    let varied = (0..count).map(|i| [1.0, 1.3, 1.6][i % 3]).collect();
    for weights in [vec![1.0; count], varied] {
        let held = weights.iter().copied().map(Interval::from_f64).collect();
        let net =
            NurbsCurve3::<Interval>::new(net.knot_values().clone(), net.control().to_vec(), held)
                .unwrap();
        let coords = net.certified_coords();
        let cuts = [0.05, 0.3, 0.4, 0.9];
        let rows = ComposedCurve::new(&knots, &weights, &coords, &CanonicalSurface::Plane)
            .unwrap()
            .cut(&cuts);
        let mut breaks: Vec<f64> = inner
            .iter()
            .copied()
            .chain(cuts)
            .chain([0.0, 1.0])
            .collect();
        breaks.sort_by(f64::total_cmp);
        assert_eq!(breaks.len(), 11, "six spans, four cuts");
        for (j, w) in breaks.windows(2).enumerate() {
            let want = projected::piece_controls(&net, ParamRange::new(w[0], w[1]).unwrap());
            let got = rows.controls(j);
            assert_eq!(got.len(), want.len(), "part {j}");
            for ((g, gw), (c, cw)) in got.iter().zip(&want) {
                let ends = |x: Interval| {
                    use geom_core::test_support::RawEnds;
                    (x.lo().to_bits(), x.hi().to_bits(), x.is_certified())
                };
                let of = |c: &geom_core::Vec3<Interval>, w: Interval| [c.x, c.y, c.z, w].map(ends);
                assert_eq!(of(g, *gw), of(c, *cw), "part {j}");
            }
        }
    }
}

/// **A first reading that does not clear hands the limb to the rounds.**
/// The long span against a band under its own eight parts' reading: the
/// first reading is composed and the rounds after it (more than one
/// read in all), and the limb does not clear. Red under a first reading
/// taken as the limb's wherever it decides.
#[test]
fn a_first_reading_that_does_not_clear_is_the_rounds() {
    let (c, s) = (quarter(), cylinder());
    let eight = widest(&c, &s, Parts::Each(projected::INCIDENCE_CUTS));
    let band = Band::new(0.25 * eight, 2.5 * eight).unwrap();
    let (read, composed) = limb2(&c, &s, band);
    assert!(composed > 1, "the rounds read after the first reading");
    let cleared = matches!(read.offset, projected::Offset::Bound(b, _) if b <= band.zero());
    assert!(
        !cleared,
        "a span off the chart by more than the band does not clear"
    );
}

/// **The rounds after a first reading that does not clear start at
/// eight parts a span**, whatever the first reading's count: a chord of
/// short spans far from the axis (one part each at the first reading)
/// against a band under its own eight parts' reading. The rounds' first
/// composite, kept in limb 2's memo under the rounds' key, holds eight
/// parts a span. Red under rounds that start at the first reading's
/// schedule.
#[test]
fn the_rounds_start_at_eight_parts_a_span() {
    let (c, s) = (chord(40), cylinder());
    let eight = widest(&c, &s, Parts::Each(projected::INCIDENCE_CUTS));
    let band = Band::new(0.25 * eight, 2.5 * eight).unwrap();
    let (_, composed) = limb2(&c, &s, band);
    assert!(composed > 1, "the rounds read after the first reading");
    let face = crate::pcurve_cache::Limb2Locus::Face;
    let net = Limb2Net::of(&c, (0.0, 1.0), &s, face, band).unwrap();
    let mut operands = limb2_memo::operands(&c, &s, net.locus);
    limb2_memo::derived(&mut operands, &net.twin, &net.frame);
    let key = limb2_memo::Key::of(&operands, (0.0, 1.0), band).on(&net.grid);
    let computed = core::cell::Cell::new(false);
    let round = limb2_memo::read(&key, Parts::Each(projected::INCIDENCE_CUTS), &[], || {
        computed.set(true);
        Err(PcurveCertifyError::UnsupportedChart { chart: s.kind() })
    });
    assert!(
        !computed.get(),
        "the rounds' first composite is in the memo"
    );
    let (hull, _) = round.unwrap();
    assert_eq!(
        hull.spans.len(),
        40 * projected::INCIDENCE_CUTS,
        "eight parts a span"
    );
}

/// **A short span that bulges off the unit cylinder by about `delta`
/// near its first third**: the cubic arc on a tenth of a turn (within
/// `10⁻⁶` of the cylinder, its inner controls on the tangents at
/// `4/3·tan(θ/4)`) with its first inner control pushed `delta` further
/// out, so its distance from the chart peaks inside a part, at no
/// dyadic break of the span.
fn bulge(delta: f64) -> Curve3<f64> {
    let arc = core::f64::consts::TAU / 10.0;
    let k = 4.0 / 3.0 * (arc / 4.0).tan();
    let on = |a: f64| Point3::new(a.cos(), a.sin(), 0.0);
    let handle = |a: f64, sense: f64, push: f64| {
        let r = (1.0 + k * k).sqrt() + push;
        let turn = a + sense * k.atan();
        Point3::new(r * turn.cos(), r * turn.sin(), 0.0)
    };
    spline(&[
        on(0.0),
        handle(0.0, 1.0, delta),
        handle(arc, -1.0, 0.0),
        on(arc),
    ])
}

/// The densely sampled distance of `carrier` from the unit cylinder
/// about `z`.
fn off_cylinder(carrier: &Curve3<f64>) -> f64 {
    (0..=1000)
        .map(|i| {
            let p = carrier.eval(f64::from(i) / 1000.0);
            (p.x.hypot(p.y) - 1.0).abs()
        })
        .fold(0.0, f64::max)
}

/// **Check 4 alone** on `carrier`'s projected row on `surface`, over
/// the carrier's whole domain at `Interval` (whose check 3 takes no
/// samples), read with the span memo emptied first: the certificate's
/// envelope (its upper end), the image, and how many composites check 4
/// computed.
fn check_4(
    carrier: &Curve3<f64>,
    surface: &Surface<f64>,
    band: Band,
) -> (
    Result<f64, PcurveCertifyError>,
    ProjectedImage<geom_core::Interval>,
    u64,
) {
    let at = geom_core::Interval::from_f64;
    let (c, s) = (
        carrier.fixture_at(geom_core::lift::Stated(at)),
        surface.fixture_at(geom_core::lift::Stated(&at)),
    );
    let image = projected::project(&c, None, &s, band).unwrap();
    span_memo::clear();
    let (_, before) = span_memo::counts();
    let read = projected::run_projected_checks(
        &Pcurve::Projected(Box::new(image.clone())),
        at(0.0),
        at(1.0),
        &c,
        &s,
        band,
        Some(crate::FittedLane::certified()),
    )
    .map(|found| found.envelope.envelope.hi());
    (read, image, span_memo::counts().1 - before)
}

/// **Check 4 reads a 625-span chord in one part a span.** A chord of
/// short spans far from the cylinder's axis, against a band its first
/// reading clears: check 4 composes once, and that composite is the one
/// each span in the parts its turn needs reads, 625 parts where eight a
/// span read 5,000. Red under a check 4 that reads its spans in a fixed
/// eight parts.
#[test]
fn check_4_reads_a_625_span_chord_in_one_part_a_span() {
    use geom_core::Interval;
    let (c, s) = (chord(625), cylinder());
    let band = Band::new(1e-4, 1e-3).unwrap();
    let (read, image, composed) = check_4(&c, &s, band);
    let envelope = read.unwrap_or_else(|e| panic!("the chord certifies: {e:?}"));
    assert!(envelope <= 1e-4, "the envelope {envelope:e} clears");
    assert_eq!(composed, 1, "check 4 composes once");
    let at = Interval::from_f64;
    let twin = s.fixture_at(geom_core::lift::Stated(&at));
    let (o, e) = projected::chart_frame(&twin).unwrap();
    let Curve3::Nurbs(n) = c.fixture_at(geom_core::lift::Stated(at)) else {
        panic!("the chord is a net")
    };
    let twin_net = projected::framed_net(&n, o, &e);
    let (_, misses) = span_memo::counts();
    let hull = projected_hull_lane(
        (&image, (0, image.pieces() - 1)),
        &twin_net,
        &twin,
        Parts::ByTurn,
        &[],
    )
    .unwrap();
    assert_eq!(
        span_memo::counts().1,
        misses,
        "check 4's one composite is the one read in the parts each span's turn needs"
    );
    assert_eq!(hull.spans.len(), 625, "one part a span");
}

/// Check 4's envelope of `carrier`'s projected row on `surface`, over
/// its whole domain at `Interval`, its spans read in `parts`
/// ([`projected::check_4_terms`]): its upper end.
fn envelope_in(carrier: &Curve3<f64>, surface: &Surface<f64>, band: Band, parts: Parts) -> f64 {
    let at = geom_core::Interval::from_f64;
    let (c, s) = (
        carrier.fixture_at(geom_core::lift::Stated(at)),
        surface.fixture_at(geom_core::lift::Stated(&at)),
    );
    let image = projected::project(&c, None, &s, band).unwrap();
    let (t0, t1) = (at(0.0), at(1.0));
    let boxed = image.chart_box(t0, t1);
    let pcurve = Pcurve::Projected(Box::new(image));
    projected::check_4_terms(
        &pcurve,
        (t0, t1),
        &boxed,
        &c,
        &s,
        band,
        Some(crate::FittedLane::certified()),
        parts,
    )
    .unwrap()
    .total()
    .hi()
}

/// **Check 4's first reading bounds the distance it certifies.** A
/// short span bulging off the cylinder inside its part, against a band
/// above its sampled distance: check 4 certifies at its first reading,
/// with an envelope over that distance. Red under a first reading that
/// under-reads a part (mutant `by-turn-sampled`, which reads a part off
/// its ends alone).
#[test]
fn check_4s_first_reading_bounds_what_it_certifies() {
    let (c, s) = (bulge(1e-4), cylinder());
    let off = off_cylinder(&c);
    assert!(
        (3e-5..1e-4).contains(&off),
        "the span bulges off the chart by about 0.44·10⁻⁴: {off:e}"
    );
    let (read, _, composed) = check_4(&c, &s, Band::new(1e-3, 1e-2).unwrap());
    let envelope = read.unwrap_or_else(|e| panic!("certifies: {e:?}"));
    assert_eq!(composed, 1, "decided at the first reading");
    assert!(
        envelope >= off,
        "the envelope {envelope:e} bounds the sampled distance {off:e}"
    );
}

/// **A first reading that does not pass is read again at eight parts a
/// span, and that reading decides.** The bulging span against a band
/// whose zero lies between its envelope read in the parts its turn
/// needs and read in eight parts a span: the first reading does not
/// pass, and check 4 certifies on a second composite, with the eight
/// parts' envelope. Red under a check 4 that takes its first reading's
/// refusal or escalation as its own.
#[test]
fn a_first_reading_that_does_not_pass_is_read_again_at_eight_parts() {
    let (c, s) = (bulge(1e-4), cylinder());
    let wide = Band::new(1e-3, 1e-2).unwrap();
    let (first, eight) = (
        envelope_in(&c, &s, wide, Parts::ByTurn),
        envelope_in(&c, &s, wide, Parts::Each(projected::INCIDENCE_CUTS)),
    );
    assert!(
        first > 1.05 * eight,
        "the first reading ({first:e}) reads wider than eight parts ({eight:e})"
    );
    let zero = (first * eight).sqrt();
    let (read, _, composed) = check_4(&c, &s, Band::new(zero, 10.0 * zero).unwrap());
    let envelope = read.unwrap_or_else(|e| panic!("certifies at eight parts a span: {e:?}"));
    assert_eq!(composed, 2, "read again after the first reading");
    assert!(
        envelope <= zero && (envelope - eight).abs() <= 1e-9 * eight,
        "the envelope {envelope:e} is the eight parts' {eight:e}, under {zero:e}"
    );
}

/// Check 4's whole k_stats trail at `Interval` on `carrier`'s projected
/// row: whether it certified, its verdicts `(predicate, sign)` and its
/// escalations' predicates.
#[allow(clippy::type_complexity)]
fn trail(
    carrier: &Curve3<f64>,
    surface: &Surface<f64>,
    band: Band,
) -> (
    bool,
    Vec<(geom_core::Predicate, geom_core::predicate::Sign)>,
    Vec<geom_core::Predicate>,
) {
    let at = geom_core::Interval::from_f64;
    let (c, s) = (
        carrier.fixture_at(geom_core::lift::Stated(at)),
        surface.fixture_at(geom_core::lift::Stated(&at)),
    );
    let image = projected::project(&c, None, &s, band).unwrap();
    let (read, recorded) = geom_core::k_stats::detached(|| {
        projected::run_projected_checks(
            &Pcurve::Projected(Box::new(image)),
            at(0.0),
            at(1.0),
            &c,
            &s,
            band,
            Some(crate::FittedLane::certified()),
        )
    });
    let r = recorded.recorded();
    (
        read.is_ok(),
        r.verdicts.iter().map(|v| (v.predicate, v.sign)).collect(),
        r.escalations.iter().map(|e| e.predicate()).collect(),
    )
}

/// **Check 4's trail is the deciding reading's alone.** The bulging
/// span certifies at its first reading against a wide band, and at
/// eight parts a span against a band whose zero lies between the two
/// readings, where the first reading escalates in band: both trails are
/// one passing reading's, verdict for verdict, with no escalation. Red
/// where a dropped first reading's recording is spliced (mutant
/// `first-reading-spliced`: its escalation reaches the trail) or a
/// passing one's is dropped (`first-reading-dropped`: the trail loses
/// the check's verdicts).
#[test]
fn check_4s_trail_holds_the_deciding_readings_verdicts_alone() {
    let (c, s) = (bulge(1e-4), cylinder());
    let wide = Band::new(1e-3, 1e-2).unwrap();
    let (first, eight) = (
        envelope_in(&c, &s, wide, Parts::ByTurn),
        envelope_in(&c, &s, wide, Parts::Each(projected::INCIDENCE_CUTS)),
    );
    assert!(
        first > 1.05 * eight,
        "the first reading ({first:e}) reads wider than eight parts ({eight:e})"
    );
    let passed = trail(&c, &s, wide);
    assert!(passed.0, "passes at the first reading");
    assert!(passed.2.is_empty(), "no escalation: {:?}", passed.2);
    assert_eq!(
        passed
            .1
            .iter()
            .filter(|v| v.0 == EnvelopeRead::Envelope.erased())
            .count(),
        1,
        "the passing first reading's verdict is on the trail: {:?}",
        passed.1
    );
    let zero = (first * eight).sqrt();
    let again = trail(&c, &s, Band::new(zero, 10.0 * zero).unwrap());
    assert!(again.0, "passes at eight parts a span");
    assert!(
        again.2.is_empty(),
        "the dropped first reading's escalation: {:?}",
        again.2
    );
    assert_eq!(again.1, passed.1, "one passing reading's trail");
}

/// Check 4 on `carrier`'s projected row at `Sym<f64>`, under the
/// re-valuation recorder: whether it certified, and the sign of every
/// margin compared under `EnvelopeRead::Envelope`, in order.
fn sym_decisions(
    carrier: &Curve3<f64>,
    surface: &Surface<f64>,
    band: Band,
) -> (bool, Vec<Option<geom_core::Sign>>) {
    use geom_core::sym::revalue::record;
    use geom_core::sym::with_session;
    use geom_core::{Sym, SymBudget};
    let budget = SymBudget {
        max_terms: 64,
        max_degree: 8,
    };
    let ((read, decisions), _) = with_session(budget, || {
        let at = Sym::<f64>::from_f64;
        let (c, s) = (
            carrier.fixture_at(geom_core::lift::Stated(at)),
            surface.fixture_at(geom_core::lift::Stated(&at)),
        );
        let image = projected::project(&c, None, &s, band).unwrap();
        record(|| {
            projected::run_projected_checks(
                &Pcurve::Projected(Box::new(image)),
                at(0.0),
                at(1.0),
                &c,
                &s,
                band,
                Some(crate::FittedLane::certified()),
            )
            .is_ok()
        })
    });
    let envelopes = decisions
        .iter()
        .filter(|d| d.predicate == EnvelopeRead::Envelope.erased());
    (read, envelopes.map(|d| d.sign).collect())
}

/// **At `Sym<f64>` a dropped first reading leaves no decision on the
/// re-valuation recorder.** The bulging span against a band whose zero
/// lies over its sampled distance (so check 3 passes) and under its
/// envelope at eight parts a span (so neither of check 4's readings
/// passes): the record holds the eight parts' `EnvelopeRead::Envelope`
/// decision alone, as the two margins it compared
/// ([`geom_core::k_stats::decide_measured`]): the envelope, which is a bound
/// past the zero and has no sign, and then the sampled distance, which
/// reads zero and so shows no miss. Red where the first reading's `Sym`
/// decisions are kept (`sym::aside` not discarded): its own two stand
/// before these.
#[test]
fn a_dropped_first_reading_leaves_no_decision_at_sym() {
    let (c, s) = (bulge(1e-4), cylinder());
    let off = off_cylinder(&c);
    let eight = envelope_in(
        &c,
        &s,
        Band::new(1e-3, 1e-2).unwrap(),
        Parts::Each(projected::INCIDENCE_CUTS),
    );
    assert!(eight > 1.001 * off, "{eight:e} over {off:e}");
    let zero = (off * eight).sqrt();
    let (certified, decisions) = sym_decisions(&c, &s, Band::new(zero, 10.0 * zero).unwrap());
    assert!(!certified, "check 4 does not pass under its envelope");
    assert_eq!(
        decisions,
        [None, Some(geom_core::Sign::Zero)],
        "the eight parts' envelope and then their sampled distance, and nothing before them"
    );
}

/// **At `Sym<f64>` a first reading that passes keeps its decisions on
/// the re-valuation recorder.** The bulging span against a band whose
/// zero lies over both readings' envelopes: check 4 passes at its first
/// reading, on its envelope alone, and the record holds that one margin. Red
/// where a passing first reading's `Sym` decisions are discarded (mutant
/// `first-reading-sym-discarded-on-pass`).
#[test]
fn a_passing_first_reading_keeps_its_decisions_at_sym() {
    let (c, s) = (bulge(1e-4), cylinder());
    let (certified, decisions) = sym_decisions(&c, &s, Band::new(1e-3, 1e-2).unwrap());
    assert!(certified, "passes at the first reading");
    assert_eq!(
        decisions,
        [Some(geom_core::Sign::Zero)],
        "the passing first reading's envelope, and no distance measured beside it"
    );
}

/// **Limb 2 takes a torus part's lever where certification proves it
/// positive, however small.** A ring torus whose hole is four of the
/// band's zeros wide and a meridian circle `δ`, a hundredth of one,
/// outside its tube, over the stretch by the hole: each part's lever
/// `ρ + R − r` is about four zeros, inside the escalation band, and
/// nothing is decided on it. The limb's band is a thousand of the run's,
/// so the run reads the fixture's ring positive. The lever divides the form's
/// bound, so a small one can only make the limb's bound large, which the
/// bound's own decision refuses. The bound is over the true distance,
/// `δ` along the whole circle, at a dense sample of it.
///
/// Red against: limb 2 deciding the lever, which is in the band; and a
/// bound under the sample.
#[test]
fn a_torus_parts_lever_in_the_band_is_limb_twos_to_divide_by() {
    let run = Band::linear(geom_core::Tol::witness()).unwrap();
    let band = Band::new(1e3 * run.zero(), 1e3 * run.escalate()).unwrap();
    let zero = band.zero();
    let (major, minor, delta) = (1.0 + 2.0 * zero, 1.0, 1e-2 * zero);
    let torus = Surface::Torus {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        ring: geom::RingTorus::fixture(major, minor, geom_core::Tol::witness()),
    };
    let centre = Point3::new(major, 0.0, 0.0);
    // Its angle runs from the hole's side of the tube.
    let circle = Curve3::circle(
        centre,
        Vec3::unit_y(),
        geom_core::Size::fixture(minor + delta),
        Vec3::unit_x() * -1.0,
    );
    // The hole's edge bends by half a zero over it.
    let window = (-zero.sqrt(), zero.sqrt());
    let locus = crate::pcurve_cache::Limb2Locus::Face;
    let net = Limb2Net::of(&circle, window, &torus, locus, band).unwrap();
    let (hull, _) = net.round(&net.grid, &[], net.per_span).unwrap();
    let levers: Vec<f64> = hull
        .spans
        .iter()
        .map(|s| s.rho_lo + major - minor)
        .collect();
    assert!(
        levers
            .iter()
            .all(|l| (band.zero()..band.escalate()).contains(l)),
        "the levers are in the band: {levers:?}"
    );
    let read = limb2_offset_sup(&circle, window, &torus, locus, band).unwrap();
    let samples = 2000;
    let far = (0..=samples)
        .map(|k| {
            let t = window.0 + (window.1 - window.0) * f64::from(k) / f64::from(samples);
            let p = circle.eval(t);
            let rho = p.x.hypot(p.y);
            ((rho - major).hypot(p.z) - minor).abs()
        })
        .fold(0.0, f64::max);
    assert!((far - delta).abs() < 1e-14, "the sample reads δ: {far:e}");
    assert!(
        far <= read.upper() && read.upper() <= band.zero(),
        "the bound {:e} holds the distance {far:e} and passes",
        read.upper()
    );
}

/// Check 4's terms at `Interval` of `carrier` on `surface`, its image that
/// of `stored` on `on`, with the `|v|` that the image's box reaches.
fn terms_of(
    (stored, on): (&Curve3<f64>, &Surface<f64>),
    (carrier, surface): (&Curve3<f64>, &Surface<f64>),
    band: Band,
) -> (crate::pcurve_cache::EnvelopeTerms<geom_core::Interval>, f64) {
    use geom_core::Bounds as _;
    let at = geom_core::Interval::from_f64;
    let c = |c: &Curve3<f64>| c.fixture_at(geom_core::lift::Stated(at));
    let s = |s: &Surface<f64>| s.fixture_at(geom_core::lift::Stated(&at));
    let image = projected::project(&c(stored), None, &s(on), band).unwrap();
    let (t0, t1) = (at(0.0), at(1.0));
    let boxed = image.chart_box(t0, t1);
    let (terms, _) = projected::projected_envelope(
        &image,
        t0,
        t1,
        &boxed,
        &c(carrier),
        &s(surface),
        band,
        Some(crate::FittedLane::certified()),
        Parts::ByTurn,
    )
    .unwrap();
    (terms, boxed.v_reach().ends().unwrap().hi())
}

/// **Each term that reads the carrier's distance from its chart reads
/// it**: the Lipschitz floors `r − incidence − d` of the cylinder, the
/// sphere and the torus, the torus's core that a stored major radius is
/// divided by, and the reach that a cone's drift is levered at. The
/// carrier stands a tenth of its size off its chart, so a term that left
/// the incidence out would read short by more than a hundredth of itself.
#[test]
fn a_term_reads_how_far_its_carrier_stands_off_the_chart() {
    use crate::pcurve_cache::EnvelopeTerm::{Fidelity, FidelityV, Incidence};
    let band = Band::new(1e-3, 1e-2).unwrap();
    let reads = |what: &str, got: f64, want: &dyn Fn(f64) -> f64, incidence: f64| {
        let want_at = want(incidence);
        assert!(
            (got - want_at).abs() <= 1e-9 * want_at,
            "{what} reads {got:e}, and {want_at:e} is its formula"
        );
        assert!(
            want(0.0) < 0.99 * want_at,
            "{what}: the incidence {incidence:e} shows in it"
        );
    };
    let equator = |radius: f64, by: f64| {
        let at = |k: f64| {
            let a = 0.1 * k;
            Point3::new(radius * a.cos(), radius * a.sin(), by)
        };
        spline(&[at(0.0), at(1.0), at(2.0), at(3.0)])
    };
    let d = 0.05;
    for (what, surface, radius) in [
        ("the cylinder's floor", cylinder(), 1.1),
        ("the sphere's floor", sphere(), 1.1),
        ("the torus's floors", torus(), 2.6),
    ] {
        let (carrier, stored) = (equator(radius, 0.0), equator(radius, d));
        let (terms, _) = terms_of((&stored, &surface), (&carrier, &surface), band);
        let lipschitz = |inc: f64| match surface {
            Surface::Torus { .. } => 2.5 / (1.5 - inc - d) + 0.5 / (0.5 - inc - d),
            _ => 1.0 / (1.0 - inc - d),
        };
        reads(
            what,
            terms.0[Fidelity.slot()].hi(),
            &|inc| d * lipschitz(inc),
            terms.0[Incidence.slot()].hi(),
        );
    }
    let wide = Surface::Torus {
        frame: torus().frame().unwrap(),
        ring: geom::RingTorus::fixture(2.01, 0.5, geom_core::Tol::witness()),
    };
    let carrier = equator(2.6, 0.0);
    let (terms, _) = terms_of((&carrier, &wide), (&carrier, &torus()), band);
    reads(
        "the torus's core",
        terms.0[FidelityV.slot()].hi(),
        &|inc| 0.5 * 0.01 / (0.5 - inc - 0.01),
        terms.0[Incidence.slot()].hi(),
    );
    let half = core::f64::consts::FRAC_PI_6;
    let open = Surface::Cone(geom::Cone::at_apex(
        cone().frame().unwrap(),
        geom::ConeSlope::fixture_half_angle(half + 0.05),
    ));
    let carrier = on_cone(1.0);
    let (terms, v_reach) = terms_of((&carrier, &cone()), (&carrier, &open), band);
    let drift = 2.0 * (0.025_f64).sin();
    reads(
        "the cone's drift",
        terms.0[FidelityV.slot()].hi(),
        &|inc| drift * (v_reach + inc) / (1.0 - drift),
        terms.0[Incidence.slot()].hi(),
    );
}

/// **A stored major radius is divided by the least distance from the core
/// along its move**, and not by the distance at the chart's own end: a tube
/// of radius 5 cm whose image was written for a ring 7.5 mm wider, along the
/// parallel where the wider ring's core stands straight below it. The tube
/// angle turns by `asin(0.15)`, which moves the point by more than `0.15`
/// of the tube's radius.
#[test]
fn a_moved_major_radius_is_charged_at_least_what_it_moves() {
    let band = Band::new(1e-3, 1e-2).unwrap();
    let (major, minor, share) = (2.0, 0.05, 0.15);
    let ring = |major: f64| Surface::Torus {
        frame: torus().frame().unwrap(),
        ring: geom::RingTorus::fixture(major, minor, geom_core::Tol::witness()),
    };
    let wide = major + share * minor;
    let (height, half) = (minor * (1.0 - share * share).sqrt(), 0.5_f64.sqrt());
    let corner = |x: f64, y: f64| Point3::new(wide * x, wide * y, height);
    let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let parallel = Curve3::Nurbs(Arc::new(
        NurbsCurve3::new(
            knots,
            vec![corner(1.0, 0.0), corner(1.0, 1.0), corner(0.0, 1.0)],
            vec![1.0, half, 1.0],
        )
        .unwrap(),
    ));
    let (terms, _) = terms_of((&parallel, &ring(wide)), (&parallel, &ring(major)), band);
    let off = 2.0 * minor * (0.5 * share.asin()).sin();
    let charged = terms.total().hi();
    assert!(charged >= off, "off by {off:e}, charged {charged:e}");
}

/// **A Lipschitz floor below zero refuses no image as wrong**, whatever the
/// carrier: the floor `r − incidence − d` takes away two upper bounds, a
/// hull's on a net and a closed form's on a circle and a line, so it shows
/// no miss. The stored carrier stands two radii along the axis from the
/// edge's, and the floor is `−1`. Red where a closed form's bounds enter it
/// as readings: the envelope is then `ResidualExceeded` before a point of
/// the pair is measured.
#[test]
fn a_floor_below_zero_is_open_for_every_carrier_kind() {
    // bounds: certify-half — 2026-12-03 (PR 8100), the certify half: a test row's generic caller of
    // projected_envelope with the fitted lane in hand; it reads no bracket
    fn rows<T: geom_core::Certifies + geom_core::CertifiedEnclosure>(
        at: fn(f64) -> T,
        lane: crate::FittedLane<T>,
    ) {
        let band = Band::new(1e-3, 1e-2).unwrap();
        let tilt = 0.4_f64;
        let circle = |up: f64| {
            Curve3::circle(
                Point3::new(0.0, 0.0, up),
                Vec3::new(tilt.sin(), 0.0, tilt.cos()),
                geom_core::Size::fixture(1.0),
                Vec3::new(tilt.cos(), 0.0, -tilt.sin()),
            )
        };
        let line = |up: f64| {
            Curve3::line(
                Point3::new(1.0, 0.0, up),
                geom_core::UnitVec3::along(Vec3::unit_z()),
            )
        };
        let net = |up: f64| {
            let on = |k: f64| {
                let a = 0.1 * k;
                Point3::new(a.cos(), a.sin(), up)
            };
            spline(&[on(0.0), on(1.0), on(2.0), on(3.0)])
        };
        for (what, surface, carrier, stored) in [
            ("a circle on a sphere", sphere(), circle(0.0), circle(2.0)),
            ("a line on a cylinder", cylinder(), line(0.0), line(2.0)),
            ("a net on a cylinder", cylinder(), net(0.0), net(2.0)),
        ] {
            let lift = |c: &Curve3<f64>| c.fixture_at(geom_core::lift::Stated(at));
            let s = surface.fixture_at(geom_core::lift::Stated(&at));
            let (t0, t1) = (at(0.2), at(0.9));
            let image = projected::project(&lift(&stored), Some((t0, t1)), &s, band)
                .unwrap_or_else(|e| panic!("{what} is imaged: {e:?}"));
            let boxed = image.chart_box(t0, t1);
            let read = projected::projected_envelope(
                &image,
                t0,
                t1,
                &boxed,
                &lift(&carrier),
                &s,
                band,
                Some(lane),
                Parts::ByTurn,
            )
            .map(|_| ());
            assert!(
                matches!(
                    read,
                    Err(PcurveCertifyError::Escalated { cause, .. })
                        if cause.predicate == projected::ProjectedRead::Reach.erased()
                            && !cause.terminal_sliver
                ),
                "{what}: {read:?}"
            );
        }
    }
    rows::<f64>(|x| x, crate::FittedLane::certified());
    rows(
        geom_core::Interval::from_f64,
        crate::FittedLane::certified(),
    );
}

/// How a pair is moved by a parameter over its box ([`moved_pair`]).
#[derive(Clone, Copy, Debug)]
enum Moved {
    /// The carrier and the cylinder's frame along `x`, the image stored
    /// before the move.
    Together,
    /// The carrier alone along the cylinder's axis, the image stored after
    /// the move: the chart's implicit form does not see it.
    AlongTheAxis,
    /// As [`Moved::AlongTheAxis`], by an offset that holds no expression (an
    /// iterate's value over the box): nothing shows that the net and its
    /// twin move as one, so their gap is as wide as the box, and the chart's
    /// implicit form still does not see it.
    AlongTheAxisUntold,
}

/// Check 4 at `Sym<Interval>` and `band` on `carrier`'s projected row on the
/// unit cylinder, its image stored at `1e-3`, moved by a parameter over
/// `[lo, hi]` as `moved` says: the check's answer (the envelope that its
/// record holds, where it passes), its envelope decisions (sign) and its
/// escalations.
#[allow(clippy::type_complexity)]
fn moved_pair(
    moved: Moved,
    carrier: &Curve3<f64>,
    (lo, hi): (f64, f64),
    band: Band,
) -> (
    Result<f64, PcurveCertifyError>,
    Vec<geom_core::Sign>,
    Vec<Indeterminate>,
) {
    use geom_core::sym::with_session;
    use geom_core::{Interval, ParamSymbol, Sym, SymBudget};
    type S = Sym<Interval>;
    let stored_at = Band::new(1e-3, 1e-2).unwrap();
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 64,
    };
    with_session(budget, || {
        let at = S::from_f64;
        let c = carrier.fixture_at(geom_core::lift::Stated(at));
        let frame = geom::Frame::new(
            Point3::new(at(0.0), at(0.0), at(0.0)),
            Vec3::new(at(0.0), at(0.0), at(1.0)),
            Vec3::new(at(1.0), at(0.0), at(0.0)),
        );
        let radius = geom::Radius::fixture(at(1.0), geom_core::Tol::witness());
        let s = Surface::Cylinder { frame, radius };
        let Curve3::Nurbs(n) = &c else {
            panic!("a spline carrier")
        };
        let over = Interval::from_bounds(lo, hi);
        let x = match moved {
            Moved::AlongTheAxisUntold => S::opaque(over),
            Moved::Together | Moved::AlongTheAxis => {
                S::param_over(ParamSymbol::new(1), over, lo, hi)
            }
        };
        let by = match moved {
            Moved::Together => Vec3::new(x, at(0.0), at(0.0)),
            Moved::AlongTheAxis | Moved::AlongTheAxisUntold => Vec3::new(at(0.0), at(0.0), x),
        };
        let carried = Curve3::Nurbs(Arc::new(n.map_points(|p| p + by)));
        let (image, s) = match moved {
            Moved::Together => (
                projected::project(&c, None, &s, stored_at).unwrap(),
                Surface::Cylinder {
                    frame: frame.translated(by),
                    radius,
                },
            ),
            Moved::AlongTheAxis | Moved::AlongTheAxisUntold => (
                projected::project(&carried, None, &s, stored_at).unwrap(),
                s,
            ),
        };
        let c = carried;
        let (read, recorded) = geom_core::k_stats::detached(|| {
            projected::run_projected_checks(
                &Pcurve::Projected(Box::new(image)),
                at(0.0),
                at(1.0),
                &c,
                &s,
                band,
                Some(crate::FittedLane::certified()),
            )
        });
        let r = recorded.recorded();
        let envelope = r
            .verdicts
            .iter()
            .filter(|v| v.predicate == EnvelopeRead::Envelope.erased());
        (
            read.map(|found| found.certificate().envelope),
            envelope.map(|v| v.sign).collect(),
            r.escalations.iter().map(|e| e.source).collect(),
        )
    })
    .0
}

/// What a pair of one shape holds over its box: its members' own envelope,
/// which bounds the sampled miss of each, whatever the width.
fn holds_every_member(what: &str, carrier: &Curve3<f64>, w: f64, band: Band) {
    let (read, signs, undecided) = moved_pair(Moved::Together, carrier, (0.0, w), band);
    let held = read.unwrap_or_else(|e| panic!("{what} over [0, {w:e}]: {e:?}"));
    assert_eq!(signs, [geom_core::Sign::Zero], "{what}, {w:e}: one verdict");
    assert!(undecided.is_empty(), "{what}, {w:e}: {undecided:?}");
    for k in 0..=8 {
        let x = w * f64::from(k) / 8.0;
        let member = moved_pair(Moved::Together, carrier, (x, x), band).0;
        let member = member.unwrap_or_else(|e| panic!("{what} at {x:e} certifies: {e:?}"));
        assert!(
            (held - member).abs() <= 1e-9 * member,
            "{what} over [0, {w:e}] holds {held:e}, and {x:e} its own {member:e}"
        );
        let miss = sampled_miss(Moved::Together, carrier, x, band);
        assert!(miss > 1e-6, "{what}: a miss to bound: {miss:e}");
        assert!(
            miss <= held,
            "{what} over [0, {w:e}] holds {held:e}, and {x:e} is off by {miss:e}"
        );
    }
}

/// **An envelope past the band is an open question, and no miss**
/// (`[tolerance.recourse]` (iv)). One shape translated over a box: every
/// member certifies, so the check passes over every box, and holds the
/// members' own envelope. Moved by an offset with no expression, the bound
/// outgrows the band over a wide box, and the check refuses undecided on an
/// escalation that a split may settle, with no sign of its envelope on the
/// record. Red where the bound past the band is decided positive, where a
/// bound in the band is called final, and where the translated pair is read
/// at its own numbers.
#[test]
fn a_pair_translated_over_a_box_is_never_refused_as_a_miss() {
    let band = Band::new(1e-3, 1e-2).unwrap();
    for (what, carrier) in [("quarter", quarter()), ("bulge", bulge(1e-4))] {
        for w in [1e-3, 1e-2, 1e-1] {
            holds_every_member(what, &carrier, w, band);
        }
        // The bound is the box's width and the pair's own envelope.
        for w in [2e-3, 1e-2, 3e-2] {
            let (read, signs, undecided) =
                moved_pair(Moved::AlongTheAxisUntold, &carrier, (0.0, w), band);
            assert!(
                matches!(read, Err(PcurveCertifyError::Escalated { .. })),
                "{what} over [0, {w:e}]: {read:?}"
            );
            assert!(signs.is_empty(), "{what}, {w:e}: no sign shown: {signs:?}");
            assert!(
                undecided.first().is_some_and(|e| {
                    e.predicate == EnvelopeRead::Envelope.erased() && !e.terminal_sliver
                }),
                "{what}, {w:e}: a split may settle it: {undecided:?}"
            );
        }
    }
}

/// **The envelope a record holds is an upper end of what its check decided**
/// (`geom-core` README, DL5.2: a kept bound is read through the read door).
/// A carrier moved along its cylinder's axis over a box, its stored net
/// with it: the gap between the net and its twin is zero by identity, and
/// its own bracket is as wide as the box. Check 4 reads the envelope at the
/// door, so it certifies at every width, and the record holds its end there,
/// which is the resting pair's. Red where the arithmetic leaves the pair
/// for a plain `Interval` (it refuses from `1e-3`), and where the record
/// reads the bracket (it holds the box's width beside a verdict that
/// passed).
#[test]
fn a_record_holds_the_end_its_check_decided_on() {
    let band = Band::new(1e-3, 1e-2).unwrap();
    for (what, carrier) in [("quarter", quarter()), ("bulge", bulge(1e-4))] {
        let (at_rest, _, _) = moved_pair(Moved::AlongTheAxis, &carrier, (0.0, 0.0), band);
        let at_rest = at_rest.unwrap_or_else(|e| panic!("{what} at rest certifies: {e:?}"));
        for w in [1e-6, 1e-5, 1e-4, 1e-3, 1e-2, 1e-1] {
            let (read, _, undecided) = moved_pair(Moved::AlongTheAxis, &carrier, (0.0, w), band);
            let held = read.unwrap_or_else(|e| panic!("{what} over [0, {w:e}]: {e:?}"));
            assert!(
                (held - at_rest).abs() <= 1e-9 * at_rest,
                "{what} over [0, {w:e}] holds {held:e}, at rest {at_rest:e}"
            );
            assert!(undecided.is_empty(), "{what}, {w:e}: {undecided:?}");
        }
    }
}

/// The member of [`moved_pair`]'s family at `x`: its carrier, its image and
/// its chart, at `f64`.
fn member(
    moved: Moved,
    carrier: &Curve3<f64>,
    x: f64,
    band: Band,
) -> (Curve3<f64>, Pcurve<f64>, Surface<f64>) {
    let Curve3::Nurbs(n) = carrier else {
        panic!("a spline carrier")
    };
    let by = match moved {
        Moved::Together => Vec3::new(x, 0.0, 0.0),
        Moved::AlongTheAxis | Moved::AlongTheAxisUntold => Vec3::new(0.0, 0.0, x),
    };
    let carried = Curve3::Nurbs(Arc::new(n.map_points(|p| p + by)));
    let Surface::Cylinder { frame, radius } = cylinder() else {
        unreachable!()
    };
    let (image, s) = match moved {
        Moved::Together => (
            projected::project(carrier, None, &cylinder(), band).unwrap(),
            Surface::Cylinder {
                frame: frame.translated(by),
                radius,
            },
        ),
        Moved::AlongTheAxis | Moved::AlongTheAxisUntold => (
            projected::project(&carried, None, &cylinder(), band).unwrap(),
            cylinder(),
        ),
    };
    (carried, Pcurve::Projected(Box::new(image)), s)
}

/// The most `|S(P(t)) − C(t)|` over a dense sample of the member at `x`.
fn sampled_miss(moved: Moved, carrier: &Curve3<f64>, x: f64, band: Band) -> f64 {
    let (c, p, s) = member(moved, carrier, x, band);
    (0..=400)
        .map(|k| {
            let t = f64::from(k) / 400.0;
            let q = p.eval(t);
            c.eval(t).distance(s.eval(q.x, q.y))
        })
        .fold(0.0, f64::max)
}

/// `carrier` with every control's radial part scaled by `1 + by`.
fn puffed(carrier: &Curve3<f64>, by: f64) -> Curve3<f64> {
    let Curve3::Nurbs(n) = carrier else {
        panic!("a spline carrier")
    };
    Curve3::Nurbs(Arc::new(
        n.map_points(|p| Point3::new(p.x * (1.0 + by), p.y * (1.0 + by), p.z)),
    ))
}

/// **The end that a record holds bounds the residual at every member of
/// its box**, sampled over the box and along each member. Red where the
/// record holds a lower end.
#[test]
fn a_records_end_holds_at_every_member_of_its_box() {
    let band = Band::new(1e-3, 1e-2).unwrap();
    for (what, carrier) in [("quarter", quarter()), ("bulge", bulge(1e-4))] {
        for (moved, w) in [
            (Moved::AlongTheAxis, 1e-3),
            (Moved::AlongTheAxis, 1e-1),
            (Moved::Together, 1e-5),
            (Moved::Together, 1e-4),
            (Moved::Together, 1e-2),
            (Moved::Together, 1e-1),
        ] {
            let held = moved_pair(moved, &carrier, (0.0, w), band)
                .0
                .unwrap_or_else(|e| panic!("{what} {moved:?} over [0, {w:e}]: {e:?}"));
            for k in 0..=8 {
                let x = w * f64::from(k) / 8.0;
                let miss = sampled_miss(moved, &carrier, x, band);
                assert!(miss > 1e-6, "{what} {moved:?}: a miss to bound: {miss:e}");
                assert!(
                    miss <= held * (1.0 + 1e-9),
                    "{what} {moved:?} over [0, {w:e}] holds {held:e}, and {x:e} is off by {miss:e}"
                );
            }
        }
    }
}

/// **A pair truly off its chart by twice the band's zero never
/// certifies**, over any box that it is moved along the axis by.
#[test]
fn a_pair_off_by_twice_the_band_refuses_over_every_box() {
    let band = Band::new(1e-3, 1e-2).unwrap();
    for (what, carrier) in [("quarter", quarter()), ("bulge", bulge(1e-4))] {
        let off = puffed(&carrier, 2.0 * band.zero());
        assert!(sampled_miss(Moved::AlongTheAxis, &off, 0.0, band) >= 1.9 * band.zero());
        for w in [0.0, 1e-6, 1e-4, 1e-2, 1e-1] {
            let (read, signs, _) = moved_pair(Moved::AlongTheAxis, &off, (0.0, w), band);
            assert!(read.is_err(), "{what} over [0, {w:e}] certified: {read:?}");
            assert!(signs.is_empty(), "{what}, {w:e}: {signs:?}");
        }
    }
}

/// **A floor that the band takes in is an open question too**
/// (`[tolerance.recourse]` (iv)). The pair of
/// [`a_pair_translated_over_a_box_is_never_refused_as_a_miss`] certifies
/// over boxes from a tenth of the cylinder's radius to four of them, and
/// holds its members' own envelope. The fidelity term divides by
/// `r − incidence − d`, a lower bound on a radius that an upper bound on the
/// incidence goes into, and one that is not past the band shows no miss: an
/// offset with no expression leaves it there at a coarse band. Red where
/// that floor is decided on the side that it does not bound: the check then
/// answers `ResidualExceeded`, and the floor's definite sign is on the
/// record.
#[test]
fn a_pair_over_a_box_wider_than_its_chart_is_never_refused_as_a_miss() {
    let band = Band::new(1e-3, 1e-2).unwrap();
    for (what, carrier) in [("quarter", quarter()), ("bulge", bulge(1e-4))] {
        for w in [0.1, 0.5, 0.6, 1.0, 4.0] {
            holds_every_member(what, &carrier, w, band);
        }
    }
    let coarse = Band::new(0.6, 0.606).unwrap();
    let (read, _, undecided) =
        moved_pair(Moved::AlongTheAxisUntold, &quarter(), (0.0, 0.4), coarse);
    let fidelity = PcurveCheck::EnvelopeTerm(EnvelopeTerm::Fidelity);
    assert!(
        matches!(&read, Err(PcurveCertifyError::Escalated { check, .. }) if *check == fidelity),
        "{read:?}"
    );
    assert!(
        undecided.first().is_some_and(|e| {
            e.predicate == projected::ProjectedRead::Reach.erased() && !e.terminal_sliver
        }),
        "{undecided:?}"
    );
}

/// A verdict whose envelope is `envelope`, passed at `band` as a lane
/// passes one, and its record.
fn recorded_envelope(
    envelope: geom_core::Sym<geom_core::Interval>,
    band: Band,
) -> PcurveCertificate<geom_core::Sym<geom_core::Interval>> {
    let passed = hull_verdict(Held::read(envelope), (Real::zero(), Real::zero()), band).unwrap();
    PcurveVerdict::closed(
        0,
        Real::zero(),
        passed,
        crate::pcurve_cache::EnvelopeStatement::MapResidualProjected,
    )
    .certificate()
}

/// `|(x + 3)(x − 3) − x² + 9|`: zero by identity, with a bracket and a
/// first-order enclosure that both widen with the box.
fn nothing_moving(x: geom_core::Sym<geom_core::Interval>) -> geom_core::Sym<geom_core::Interval> {
    let three = Real::from_f64(3.0);
    ((x + three) * (x - three) - x * x + three * three).abs()
}

/// Runs `f` on a parameter over `[0, w]` at `Sym<Interval>`.
fn over_a_box<R>(w: f64, f: impl FnOnce(geom_core::Sym<geom_core::Interval>) -> R) -> R {
    use geom_core::{Interval, ParamSymbol, Sym, SymBudget};
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 64,
    };
    geom_core::sym::with_session(budget, || {
        let x = Sym::param_over(ParamSymbol::new(1), Interval::from_bounds(0.0, w), 0.0, w);
        f(x)
    })
    .0
}

/// **A record holds its envelope's upper end, and no more than its own
/// band's zero.** An envelope that moves over the box from nothing to half
/// the zero is held at its greatest; one that is zero by identity, its
/// bracket wider than the band, is held within the zero of the band it
/// passed at. Red where the record holds the lower end, and where it reads
/// past the band.
#[test]
fn a_record_holds_the_upper_end_and_no_more_than_its_bands_zero() {
    for zero in [1e-9, 1e-3] {
        let band = Band::new(zero, 10.0 * zero).unwrap();
        let moving = over_a_box(0.5 * zero, |x| recorded_envelope(x, band).envelope);
        assert!(
            moving >= 0.5 * zero && moving <= 0.5 * zero * (1.0 + 1e-9),
            "an envelope up to {:e} is held at {moving:e}",
            0.5 * zero
        );
        let none = over_a_box(0.1, |x| recorded_envelope(nothing_moving(x), band).envelope);
        assert!(
            (0.0..=zero).contains(&none),
            "zero by identity is held at {none:e}, past {zero:e}"
        );
    }
}

/// **A pair that is on its chart by identity is on it for the record's
/// reader too**: `topo`'s `one_record` adds the envelope to a gap that is
/// zero by identity (`Margin::of(gap).less(-envelope)`) and decides the sum
/// at the same band. Red where a zero by identity is stored as the whole
/// zero of the band, which leaves a reader nothing to add.
#[test]
fn an_envelope_zero_by_identity_leaves_its_reader_the_band() {
    let band = Band::linear(geom_core::Tol::witness()).unwrap();
    for w in [0.0, 1e-3, 1e-2] {
        let sum = over_a_box(w, |x| {
            let nothing = nothing_moving(x);
            let envelope = recorded_envelope(nothing, band).envelope;
            decide(
                EnvelopeRead::Term,
                Margin::of(nothing).less(-envelope),
                band,
            )
            .map_err(|e| e.erased().margin)
        });
        assert_eq!(sum, Ok(geom_core::Sign::Zero), "over [0, {w:e}]");
    }
}
