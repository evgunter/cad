//! **Which curves get clear of the line they leave** ([`stands_clear`]): on a
//! plane, off the line `v = 0`, its edge running up `u` from the origin; and on a
//! flat spline chart, along each end of its knot domain and up to each.

use core::f64::consts::FRAC_PI_2;

use super::*;

/// The curve `h` read off the line over a square of half-side `size` about the
/// vertex, from its parameter `from` over `run`.
fn off(h: Harmonic, (from, run): (f64, f64), size: f64) -> Result<(), Unpresented> {
    let plane = floor();
    let reach = Presented::corner_rect(&plane, Map::Chart, ((-size, size), (-size, size)));
    leaves_line(
        vertex(1),
        &reach,
        false,
        &ChartCurve::harmonic_for_tests(h),
        (from, from + run),
        End::Start,
        (Axis::V, 1.0),
        Some(Sign::Positive),
        [iv0(0.0); 2],
        band(),
    )
}

/// `p0 + pa·cos t + pb·sin t + pl·t`, moved so that `from` is at the origin.
fn curve(from: f64, [pa, pb, pl]: [[f64; 2]; 3]) -> Harmonic {
    let (sin, cos) = from.sin_cos();
    let p0 = [0, 1].map(|i| -(pa[i] * cos + pb[i] * sin + pl[i] * from));
    let of = |p: [f64; 2]| p.map(iv0);
    Harmonic {
        p0: of(p0),
        pa: of(pa),
        pb: of(pb),
        pl: of(pl),
    }
}

fn refused() -> Result<(), Unpresented> {
    Err(Unpresented::Structural(Stuck::at(vertex(1))))
}

/// **A straight edge's own gap is its far end's**: rising by a tenth of the band
/// over its whole length it is on no side of the line, and by a hundred times the
/// band it is, in a cell of any size. Leaving **the other way** along the line it is
/// read however little it rises: the corner is a hair short of straight, and its
/// edges run apart. Red if the height alone is asked.
#[test]
fn a_curve_along_the_line_is_read_where_it_ends_past_the_band() {
    for size in [1.0, 1e-3, 1e-9] {
        for (rise, reads) in [
            (0.1 * band().zero(), false),
            (10.0 * band().escalate(), true),
        ] {
            let along = |way: f64| curve(0.0, [[0.0; 2], [0.0; 2], [way, rise]]);
            let want = if reads { Ok(()) } else { refused() };
            let what = format!("rising {rise:e} over a metre, a cell {size}");
            assert_eq!(off(along(1.0), (0.0, 1.0), size), want, "{what}");
            assert_eq!(off(along(-1.0), (0.0, 1.0), size), Ok(()), "back, {what}");
        }
    }
}

/// **Only the stretch before the first turn counts**: `v = sin t + t/10` from a
/// millionth of a radian before its first crest is under the band there at ε `1e-9`,
/// though it comes back up to `0.6` off the line further on. From a tenth of a
/// radian before the crest it is past the band at once. Red if the curve's greatest
/// height is asked, or its far end's.
#[test]
fn a_curve_that_turns_twice_is_read_by_its_first_stretch() {
    // The crest of `sin t + t/10`.
    let crest = FRAC_PI_2 + 0.1_f64.asin();
    for (before, reads) in [(0.1, true), (band().zero().sqrt() * 0.1, false)] {
        let from = crest - before;
        let h = curve(from, [[0.0; 2], [0.0, 1.0], [1.0, 0.1]]);
        let want = if reads { Ok(()) } else { refused() };
        assert_eq!(off(h, (from, 6.5), 0.1 * before), want, "{before:e} before");
    }
}

/// **A curve square to the line is read with its turn along the line beside the
/// vertex**: a circle's top or foot, which runs up or down the line's axis and
/// turns in `u` on the vertex and up to a rounding either side. Red if the turn is
/// looked for along the line.
#[test]
fn a_curve_square_to_the_line_is_read_whatever_it_does_along_it() {
    for by in [0.0, 1e-15, -1e-15, 1e-12, -1e-12, 1e-6, -1e-6] {
        for bulge in [1.0, -1.0] {
            let h = curve(by, [[bulge, 0.0], [0.0, 1.0], [0.0; 2]]);
            for size in [0.1, 1e-6] {
                assert_eq!(off(h, (by, 1.0), size), Ok(()), "{by:e}, {bulge}");
            }
        }
    }
}

/// **A curve along an end of a spline chart's knot domain is read as one inside
/// it is**: on a square metre of a flat net, along each of the four sides and
/// along the middle, leaving square to a line that comes up to the side. It is
/// clear where it runs four tenths of a metre and not where it runs a tenth of
/// the band, with the side known to a point or to a bracket about it, inside
/// the domain, across its end, or a rounding past it.
///
/// *Breaks if* the curve's box is given its extent to the far side of the
/// domain, where the net's jet bounds nothing.
#[test]
fn a_curve_along_a_spline_charts_end_is_read_by_the_net_it_ends() {
    let net = sheet();
    let reach = Presented::corner_rect(&net, Map::Chart, ((0.0, 1.0), (0.0, 1.0)));
    let ulp = f64::EPSILON;
    let sides = [0.0, 0.5, 1.0].into_iter().flat_map(|side| {
        [
            (side, side),
            (side - ulp, side + ulp),
            (side + ulp, side + ulp),
            (side - ulp, side - ulp),
        ]
    });
    for side in sides {
        for held in [0, 1] {
            for (run, reads) in [(0.4, true), (0.1 * band().zero(), false)] {
                let on = |at_side, along| {
                    if held == 0 {
                        [at_side, along]
                    } else {
                        [along, at_side]
                    }
                };
                let h = ChartCurve::harmonic_for_tests(Harmonic {
                    p0: on(iv(side), iv0(0.5)),
                    pa: [iv0(0.0); 2],
                    pb: [iv0(0.0); 2],
                    pl: on(iv0(0.0), iv0(run)),
                });
                let line = on(iv0(if side.0 < 0.5 { 1.0 } else { -1.0 }), iv0(0.0));
                let got = stands_clear(&reach, line, &h, (0.0, 1.0), End::Start, band());
                assert_eq!(got, reads, "axis {held} at {side:?}, running {run:e}");
            }
        }
    }
}

/// **A corner of [`sheet`]'s unit square**: a shared coordinate line, holding
/// `axis` at `held`, comes up to the domain's end on the other axis, the upper
/// one or the lower, and the quadratic row of control points `row` leaves it
/// there. A row's points are how far they lie to the face's side of the line,
/// which is up the axis or `down` it, and how far inside the domain's end. Read
/// in the cell `reach` to either side of the line, where the domain runs on past
/// it, and `reach` along it, with the line `shared` (edge `1`) or the rim (`0`).
fn at_an_end(
    shared: usize,
    (axis, held, down): (Axis, f64, bool),
    upper: bool,
    row: [(f64, f64); 3],
    reach: f64,
) -> Result<(), Unpresented> {
    let net = sheet();
    let place = |(aside, inside): (f64, f64)| {
        let across = if down { held - aside } else { held + aside };
        let along = if upper { 1.0 - inside } else { inside };
        match axis {
            Axis::U => (across, along),
            Axis::V => (along, across),
        }
    };
    let on = |p| {
        let (u, v) = place(p);
        net.point_eval(u, v)
    };
    // The face is on the left of the line run up to the corner in one of the
    // chart's two senses, and the loop is run the other way in the other.
    let plus = (down == upper) == (axis == Axis::U);
    let (from, to) = (place((0.0, 0.4)), place((0.0, 0.0)));
    let way = on((0.0, 0.0)) - on((0.0, 0.4));
    let line = Rim {
        key: edge(31),
        arc: Some(RunEdge::new(
            Curve3::line(on((0.0, 0.4)), geom_core::UnitVec3::along(way)),
            (iv0(0.0), iv0(0.4)),
        )),
        ends: [vertex(3), vertex(1)],
        uses: vec![Use {
            plus,
            image: Some([p2(from), p2(to)]),
            iso: Some(Iso {
                held: axis,
                at: iv0(held),
                full: false,
            }),
            curve: None,
        }],
        ..Rim::bare()
    };
    let image = geom::NurbsCurve2::new(
        geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
        row.map(|p| {
            let (u, v) = place(p);
            geom_core::Point2::new(u, v)
        })
        .to_vec(),
        vec![1.0; 3],
    )
    .unwrap();
    let image = geom_brep::Pcurve::General(std::sync::Arc::new(image.fixture_at(at)));
    let curve = Rim {
        key: edge(30),
        arc: Some(RunEdge::new(
            Curve3::line(
                on(row[0]),
                geom_core::UnitVec3::along(on(row[2]) - on(row[0])),
            ),
            (iv0(0.0), iv0(1.0)),
        )),
        ends: [vertex(1), vertex(2)],
        uses: vec![Use {
            plus,
            image: None,
            iso: None,
            curve: Some(ChartCurve::of(image, (0.0, 1.0), false).unwrap()),
        }],
        ..Rim::bare()
    };
    let b = Boundary {
        sense: geom_brep::FaceSense::ALONG,
        edges: vec![curve, line],
        vertices: BTreeMap::from([
            (vertex(1), on((0.0, 0.0))),
            (vertex(2), on(row[2])),
            (vertex(3), on((0.0, 0.4))),
        ]),
        extent: Some([(0.0, 1.0), (0.0, 1.0)]),
        ..Boundary::default()
    }
    .with_tier_3_read();
    let local = Local {
        edges: vec![0, 1],
        vertices: vec![vertex(1)],
    };
    let across = ((held - reach).max(0.0), (held + reach).min(1.0));
    let along = if upper {
        (1.0 - reach, 1.0)
    } else {
        (0.0, reach)
    };
    let (u, v) = match axis {
        Axis::U => (across, along),
        Axis::V => (along, across),
    };
    let piece = Piece {
        toward: None,
        face: FaceKey::default(),
        surface: &net,
        whole: false,
        boundary: &b,
        u,
        v,
        local: &local,
        ball: Ball::holding(origin(), origin()),
    };
    match present_chart(&piece, &[shared], &[vertex(1)], band()) {
        Ok(Presentation::Of(_)) => Ok(()),
        Ok(_) => panic!("in one piece"),
        Err(e) => Err(e),
    }
}

/// **A corner on any end of a spline chart's knot domain is presented**: a
/// shared line comes up to the end, and the face's rim leaves it along the end,
/// as the top of a spline wall leaves a generator the wall is cut along. At both
/// ends of both axes, the line inside the domain or on a side of it too, and
/// whichever of the two is the shared one.
///
/// *Breaks if* the rim is read as never clear of the line where its box has no
/// height and the domain runs no further.
#[test]
fn a_rim_along_any_end_of_a_spline_charts_domain_makes_a_corner_that_is_read() {
    let row = [(0.0, 0.0), (0.2, 0.0), (0.4, 0.0)];
    for axis in [Axis::U, Axis::V] {
        for upper in [false, true] {
            for down in [false, true] {
                for (held, shared) in [0.5, if down { 1.0 } else { 0.0 }]
                    .into_iter()
                    .flat_map(|held| [(held, 1), (held, 0)])
                {
                    assert_eq!(
                        at_an_end(shared, (axis, held, down), upper, row, 0.02),
                        Ok(()),
                        "{axis:?} held at {held}, the upper end {upper}, the face down it \
                         {down}, edge {shared} shared"
                    );
                }
            }
        }
    }
}

/// **One that turns back before it has left the band is refused at every end**:
/// the rim gets a tenth of the band off the line and crosses it, past the cell.
/// So whichever of the two is shared.
///
/// *Breaks if* a rim on the domain's end is read as clear unasked.
#[test]
fn a_rim_back_over_the_line_within_the_band_is_refused_at_any_end() {
    // `2·t·(1 − t)·s − 0.4·t²` off the line is at most `2.5·s²`.
    let s = (0.04 * band().zero()).sqrt();
    let row = [(0.0, 0.0), (s, 0.2), (-0.4, 0.4)];
    for axis in [Axis::U, Axis::V] {
        for upper in [false, true] {
            for down in [false, true] {
                for shared in [1, 0] {
                    assert_eq!(
                        at_an_end(shared, (axis, 0.5, down), upper, row, 0.1 * s),
                        refused(),
                        "{axis:?}, the upper end {upper}, the face down it {down}, edge \
                         {shared} shared"
                    );
                }
            }
        }
    }
}

/// **A curve past a spline chart's domain by more than a rounding is not read as
/// on its end**: along a line eight ulps outside either end of either axis it is
/// clear, and nine outside it is not, however far it runs.
///
/// *Breaks if* every place past the domain is read at its end: a curve that
/// leaves the domain would be measured by a metric it is not on.
#[test]
fn a_curve_past_a_spline_charts_domain_is_read_within_a_few_ulps_of_it_alone() {
    let net = sheet();
    let reach = Presented::corner_rect(&net, Map::Chart, ((0.0, 1.0), (0.0, 1.0)));
    for (end, out) in [(0.0, -1.0), (1.0, 1.0)] {
        for (ulps, reads) in [(8.0, true), (9.0, false), (1e6, false)] {
            for held in [0, 1] {
                let on = |aside, along| {
                    if held == 0 {
                        [aside, along]
                    } else {
                        [along, aside]
                    }
                };
                let h = ChartCurve::harmonic_for_tests(Harmonic {
                    p0: on(iv0(end + out * ulps * f64::EPSILON), iv0(0.5)),
                    pa: [iv0(0.0); 2],
                    pb: [iv0(0.0); 2],
                    pl: on(iv0(0.0), iv0(0.4)),
                });
                let line = on(iv0(-out), iv0(0.0));
                let got = stands_clear(&reach, line, &h, (0.0, 1.0), End::Start, band());
                assert_eq!(got, reads, "axis {held}, {ulps} ulps past {end}");
            }
        }
    }
}
