//! **The section certificate's spline × spline rows**: the classifier
//! through the march door (C3's whole reading of two walls, the rows and
//! corners they share handed in) and the per-pair rule over what it
//! lists.
//!
//! Every row names the mutant that turns it red.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::search_kit::band;
use super::section_cert_rows::{IN, OUT, at, p};
use super::*;
use geom::Surface;
use geom_brep::KnownPair;
use geom_brep::ssi::{ChartCorner, ChartEnd, PairCorner};
use geom_core::Band;
use geom_core::spline::KnotVector;

/// The pair's section through the march door, `known` handed in.
fn read(f: &Surface<f64>, g: &Surface<f64>, known: KnownPair<f64>) -> Section<f64> {
    spline_pair(f, g, known, Some(geom_brep::SsiLane::marched()), band())
}

/// A biquadratic over `[0, 1]²` standing over the rectangle `xs × ys`,
/// `x` along `u` and `y` along `v`, whose height is `z(i, j)` at control
/// point `(i, j)`.
fn sheet(xs: (f64, f64), ys: (f64, f64), z: &dyn Fn(usize, usize) -> f64) -> Surface<f64> {
    let k = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let at = |(lo, hi): (f64, f64), i: usize| {
        #[allow(clippy::cast_precision_loss)]
        let t = 0.5 * i as f64;
        lo + (hi - lo) * t
    };
    let control = (0..9)
        .map(|n| {
            let (i, j) = (n / 3, n % 3);
            p(at(xs, i), at(ys, j), z(i, j))
        })
        .collect();
    Surface::Nurbs(std::sync::Arc::new(
        geom::NurbsSurface::new(k.clone(), k, control, vec![1.0; 9]).unwrap(),
    ))
}

/// The unit square.
const UNIT: (f64, f64) = (0.0, 1.0);

/// The dome `z = −(x − ½)² − (y − ½)²` over the unit square.
fn dome() -> Surface<f64> {
    let g = [-0.25, 0.25, -0.25];
    sheet(UNIT, UNIT, &|i, j| g[i] + g[j])
}

/// `(t − ½)²` over `[a, b]` as a quadratic's Bernstein coefficients.
fn square_about_half((a, b): (f64, f64)) -> [f64; 3] {
    let f = |t: f64| (t - 0.5).powi(2);
    [f(a), f(a) + (b - a) * (a - 0.5), f(b)]
}

/// The bowl `z = (x − ½)² + (y − ½)² − 0.1` over its own rectangle, so
/// its chart is not the dome's: it meets the dome in the circle of
/// radius `√0.05` about `(½, ½, −0.05)`, inside both rectangles.
fn bowl() -> Surface<f64> {
    let (xs, ys) = ((-0.2, 1.1), (-0.1, 1.3));
    let (gx, gy) = (square_about_half(xs), square_about_half(ys));
    sheet(xs, ys, &|i, j| gx[i] + gy[j] - 0.1)
}

/// The one component of a section of one.
fn lone(s: &Section<f64>) -> Component<f64> {
    match s {
        Section::Components { parts, .. } if parts.len() == 1 => parts[0],
        other => panic!("not one component: {other:?}"),
    }
}

/// **A loop inside two spline walls is never cleared, and its witness is
/// placed on the band widened by its pad.** The dome and the bowl meet
/// in a circle inside both rectangles: one closed component, reaching no
/// chart boundary, its witness within its pad of the circle and that pad
/// a few bands. With no event its witness decides it: `In` both faces is
/// R-loop, and it clears only `Out` of a face (W3); with an event it is
/// the lone evented component (W4). Against a face whose edge stands
/// one and a half pads past the band, the placement, padded by twice the
/// pad, reads the witness on the edge, so it does not clear.
///
/// Red against the boundary clause read true for a closed loop (every
/// verdict clears as `Reaches`), against the witness's pad dropped at
/// its placement (the component's or the rule's hand-off), and against a
/// pad that drops the root enclosure's reach. The witness also lies
/// within twice its pad of each wall, a check off the closed form.
#[test]
fn a_loop_inside_two_spline_walls_is_never_cleared() {
    let s = read(&dome(), &bowl(), KnownPair::default());
    let c = lone(&s);
    assert!(c.reaches.is_none(), "a loop reaches no side: {c:?}");
    let w = c.witness.expect("a loop carries a witness");
    let r = ((w.x - 0.5).powi(2) + (w.y - 0.5).powi(2)).sqrt();
    let off = ((r - 0.05_f64.sqrt()).powi(2) + (w.z + 0.05).powi(2)).sqrt();
    assert!(
        off <= c.pad && c.pad > 0.0 && c.pad <= 1e3 * band().zero(),
        "the witness stands {off:e} off the circle, within its pad {:e}, a few bands of {:e}",
        c.pad,
        band().zero()
    );
    let (dx, dy) = (w.x - 0.5, w.y - 0.5);
    let r2 = dx * dx + dy * dy;
    let (on_dome, on_bowl) = ((w.z + r2).abs(), (w.z - r2 + 0.1).abs());
    assert!(
        on_dome <= 2.0 * c.pad && on_bowl <= 2.0 * c.pad,
        "the witness stands {on_dome:e} and {on_bowl:e} off the walls, past twice its pad"
    );
    let rule = |evented, place| certify_section_pair(&s, evented, band(), |_| Sheet::Not, place);
    assert_eq!(rule(false, at(IN, IN)), Err(Refusal::Loop), "in both");
    assert_eq!(
        rule(false, at(None, None)),
        Err(Refusal::Undecided),
        "placed nowhere"
    );
    assert_eq!(
        rule(false, at(OUT, IN)),
        Ok(vec![Cleared::Out(Side::F)]),
        "out of F"
    );
    assert_eq!(
        rule(true, at(IN, IN)),
        Ok(vec![Cleared::LoneEvented]),
        "evented"
    );
    let d = band().zero() + 1.5 * c.pad;
    let edge = |_, wide: Band| [if d > wide.zero() { OUT } else { None }, IN];
    assert_eq!(
        certify_section_pair(&s, false, band(), |_| Sheet::Not, edge),
        Err(Refusal::Undecided),
        "a witness inside its pad of an edge does not clear"
    );
}

/// **An open branch between two walls clears by W1′.** The ramps
/// `z = ±0.4·(x − ½)`, the second standing past the first's `v` sides,
/// meet in the line `x = ½` across the first wall's rectangle: one
/// component, an open branch between two crossings of the first chart's
/// `v` sides, which bound a face there, so it clears whatever its
/// witness places. Red against an open branch read as a loop (its
/// witness, placed nowhere, is R-undec).
#[test]
fn an_open_branch_between_two_walls_clears_by_w1_prime() {
    let up = sheet(UNIT, UNIT, &|i, _| 0.4 * (0.5 * i as f64 - 0.5));
    let down = sheet(UNIT, (-0.25, 1.25), &|i, _| -0.4 * (0.5 * i as f64 - 0.5));
    let s = read(&up, &down, KnownPair::default());
    let c = lone(&s);
    assert_eq!(
        c.reaches,
        Some(Side::F),
        "the branch reaches F's sides: {c:?}"
    );
    assert_eq!(
        certify_section_pair(&s, false, band(), |_| Sheet::Not, at(None, None)),
        Ok(vec![Cleared::Reaches(Side::F)]),
        "{s:?}"
    );
}

/// The ramp `z = h·y` over the unit square, bent in `x` off its `v = 0`
/// row, which is the segment `x ∈ [0, 1]` of the `x` axis.
fn ramp(h: f64) -> Surface<f64> {
    let bend = [0.0, 0.1, 0.0];
    sheet(UNIT, UNIT, &|i, j| {
        #[allow(clippy::cast_precision_loss)]
        let y = 0.5 * j as f64;
        (h + bend[i]) * y
    })
}

/// `f`'s and `g`'s shared row, the `v = 0` side of each, over the segment
/// `x ∈ [0, 1]` of the `x` axis, certified on both.
fn shared_rim(f: &Surface<f64>, g: &Surface<f64>) -> KnownPair<f64> {
    let axis = geom::Curve3::Line(geom::Line {
        origin: Point3::new(0.0, 0.0, 0.0),
        dir: geom_core::UnitVec3::exact_x(),
    });
    let images = [f, g].map(|wall| {
        let image = geom_brep::Pcurve::iso_row(0.0, (0.0, 1.0), (0.0, 1.0));
        geom_brep::PcurveCache::certify(image, 0.0, 1.0, &axis, wall, band()).expect("on the wall")
    });
    KnownPair {
        rows: vec![geom_brep::KnownRow { images }],
        ..KnownPair::default()
    }
}

/// **A shared rim handed in clears as a `Side` region; one not handed in
/// refuses as the boundary pass's.** Two ramps rising either way from
/// their shared `v = 0` row meet along it alone. Handed in, the row's
/// cover reads the section there as the row: one `Side` region on both
/// charts' `v = 0` sides, cleared by W1′. Not handed in, the pass meets
/// the section running along a side of both rectangles and refuses it,
/// named (R-tan). Red against a `Side` region read as a loop (no
/// witness: R-undec), and against the cover's width dropped (the
/// accounting meets cells beside the row that no cover holds).
#[test]
fn a_shared_rim_handed_in_clears_and_one_not_refuses() {
    let (f, g) = (ramp(0.5), ramp(-0.5));
    let s = read(&f, &g, shared_rim(&f, &g));
    let c = lone(&s);
    assert_eq!(c.reaches, Some(Side::F), "the rim reaches both: {c:?}");
    assert_eq!(
        certify_section_pair(&s, false, band(), |_| Sheet::Not, at(None, None)),
        Ok(vec![Cleared::Reaches(Side::F)]),
        "handed in: {s:?}"
    );
    let bare = read(&f, &g, KnownPair::default());
    assert_eq!(
        certify_section_pair(&bare, false, band(), |_| Sheet::Not, at(IN, IN)),
        Err(Refusal::Tangent(geom_brep::PairTangency::Boundary.erased())),
        "not handed in: {bare:?}"
    );
}

/// **Rows handed in stay in the section, listed where they lie and not in
/// the order they were handed in.** Two arches, one up and one down, stand
/// on the two segments `y = 0` and `y = 1` and meet along those alone. A
/// reader finds a component on each, that ends on a side of both walls and
/// carries nothing, so the walls never read as apart there; and the two
/// orders of handing in list one section. Red against a region left out of
/// the listing, and against rows read in the caller's order.
#[test]
fn rows_handed_in_are_listed_where_they_lie_in_either_order() {
    let arch = |h: f64| {
        let along = [0.0, h, 0.0];
        sheet(UNIT, UNIT, &|_, j| along[j])
    };
    let (f, g) = (arch(0.5), arch(-0.5));
    let row = |y: f64| {
        let line = geom::Curve3::Line(geom::Line {
            origin: Point3::new(0.0, y, 0.0),
            dir: geom_core::UnitVec3::exact_x(),
        });
        let images = [&f, &g].map(|wall| {
            let image = geom_brep::Pcurve::iso_row(y, (0.0, 1.0), (0.0, 1.0));
            geom_brep::PcurveCache::certify(image, 0.0, 1.0, &line, wall, band())
                .expect("on the wall")
        });
        geom_brep::KnownRow { images }
    };
    let listed = [[0.0, 1.0], [1.0, 0.0]].map(|order| {
        let known = KnownPair {
            rows: order.map(row).to_vec(),
            ..KnownPair::default()
        };
        let lane = Some(geom_brep::SsiLane::marched());
        let section = geom_brep::spline_pair_section(&f, &g, known, lane, band())
            .expect("the arches meet along the rows alone");
        let geom_brep::Components::Counted(parts) = section.components() else {
            panic!("read whole")
        };
        assert_eq!(parts.len(), 2, "{parts:?}");
        for part in parts {
            assert!(
                matches!(
                    part.carrier,
                    geom_brep::ClassCarrier::Unminted(geom_brep::NoCarrier::RowRegion)
                ),
                "{part:?}"
            );
            let geom_brep::ComponentShape::Open { ends } = part.shape else {
                panic!("a row ends on its side: {part:?}")
            };
            assert!(
                ends.rims.iter().all(|r| r.any()),
                "a side of each: {part:?}"
            );
        }
        format!("{parts:?}")
    });
    assert_eq!(listed[0], listed[1], "one section, in one order");
}

/// **Corners handed in on a side are listed where they stand and not in the
/// order they were handed in**: an arch over `[0.3, 0.7]` whose two feet
/// stand on the side `y = 0` of a sheet that bends the other way. Red
/// against stands read in the caller's order.
#[test]
fn corners_on_a_side_are_listed_where_they_stand_in_either_order() {
    use geom_brep::ssi::{BoundaryChart, ChartAxis, ChartSide, PairStand};
    let f = sheet(UNIT, (0.0, -1.0), &|_, j| [0.0, 0.0, 0.1][j]);
    let g = sheet((0.3, 0.7), UNIT, &|i, j| {
        [0.0, 0.2, 0.0][i] + [0.0, 0.15, 0.3][j]
    });
    let foot = |(u, at)| PairStand {
        of: BoundaryChart::Second,
        corner: ChartCorner {
            u,
            v: ChartEnd::Low,
        },
        side: ChartSide {
            fixed: ChartAxis::V,
            end: ChartEnd::Low,
        },
        at,
    };
    let feet = [(ChartEnd::Low, 0.3), (ChartEnd::High, 0.7)];
    let listed = [feet, [feet[1], feet[0]]].map(|order| {
        let known = KnownPair {
            stands: order.map(foot).to_vec(),
            ..KnownPair::default()
        };
        let lane = Some(geom_brep::SsiLane::marched());
        let section = geom_brep::spline_pair_section(&f, &g, known, lane, band())
            .expect("the walls meet at the feet alone");
        let geom_brep::Components::Counted(parts) = section.components() else {
            panic!("read whole")
        };
        assert_eq!(parts.len(), 2, "{parts:?}");
        format!("{parts:?}")
    });
    assert_eq!(listed[0], listed[1], "one section, in one order");
}

/// **Crossings of two sides are listed where they lie and not in the order
/// they were handed in**: an arch over `x ∈ [0.3, 0.7]` that rises with `y`,
/// each of whose two sides crosses the side `y = 0` of a flat sheet over
/// `y ≥ 0`, and that touches it there alone. Red against crossings read in
/// the caller's order.
#[test]
fn crossings_of_two_sides_are_listed_where_they_lie_in_either_order() {
    use geom_brep::ssi::{ChartAxis, ChartSide, PairMeet};
    let f = sheet(UNIT, UNIT, &|_, _| 0.0);
    let g = sheet((0.3, 0.7), (-0.5, 0.5), &|i, j| {
        [0.0, 0.2, 0.0][i] + [-0.15, 0.0, 0.15][j]
    });
    let foot = |(end, at)| PairMeet {
        sides: [
            ChartSide {
                fixed: ChartAxis::V,
                end: ChartEnd::Low,
            },
            ChartSide {
                fixed: ChartAxis::U,
                end,
            },
        ],
        at: [at, 0.5],
    };
    let feet = [(ChartEnd::Low, 0.3), (ChartEnd::High, 0.7)];
    let listed = [feet, [feet[1], feet[0]]].map(|order| {
        let known = KnownPair {
            meets: order.map(foot).to_vec(),
            ..KnownPair::default()
        };
        let lane = Some(geom_brep::SsiLane::marched());
        let section = geom_brep::spline_pair_section(&f, &g, known, lane, band())
            .expect("the walls meet at the feet alone");
        let geom_brep::Components::Counted(parts) = section.components() else {
            panic!("read whole")
        };
        assert_eq!(parts.len(), 2, "{parts:?}");
        format!("{parts:?}")
    });
    assert_eq!(listed[0], listed[1], "one section, in one order");
}

/// The sheet `z = 0.2·x·y` over the unit square: its corner `(0, 0)` at
/// the origin.
fn flat() -> Surface<f64> {
    sheet(UNIT, UNIT, &|i, j| {
        #[allow(clippy::cast_precision_loss)]
        let (x, y) = (0.5 * i as f64, 0.5 * j as f64);
        0.2 * x * y
    })
}

/// **A shared corner vertex is a `Corner` region where the section leaves
/// there; where a branch starts there it is no region.** The plane
/// `z = x − y` over `x ∈ [−1, 0]` meets the flat sheet, which stands over
/// `x ≥ 0`, at their shared corner alone: handed in, the corner's cell
/// reads the section leaving the domain along some coordinate whichever
/// way it runs, one `Corner` region, cleared by W1′; not handed in, the
/// pass meets the section at a corner of both rectangles and refuses it.
/// The plane `z = x − y/2` over `y ∈ [0, 1.5]` shares the same corner and
/// runs into both rectangles from it: the corner is no region but a branch's
/// end, on four domain sides at once (`ssi::four`'s `end_on_sides`), and the
/// branch, which runs out through a side of each wall, clears. Red against a
/// `Corner` region read as a loop (R-undec), and against the corner's signs
/// read as leaving where a branch starts (a region, with no witness).
#[test]
fn a_shared_corner_the_section_leaves_is_a_region_and_one_it_enters_starts_a_branch() {
    let low = ChartCorner {
        u: ChartEnd::Low,
        v: ChartEnd::Low,
    };
    let leaves = sheet((-1.0, 0.0), UNIT, &|i, j| {
        #[allow(clippy::cast_precision_loss)]
        let (x, y) = (0.5 * i as f64 - 1.0, 0.5 * j as f64);
        x - y
    });
    let corner = |b: ChartCorner| KnownPair {
        corners: vec![PairCorner([low, b])],
        ..KnownPair::default()
    };
    let at_corner = ChartCorner {
        u: ChartEnd::High,
        v: ChartEnd::Low,
    };
    let s = read(&flat(), &leaves, corner(at_corner));
    assert_eq!(lone(&s).reaches, Some(Side::F), "{s:?}");
    assert_eq!(
        certify_section_pair(&s, false, band(), |_| Sheet::Not, at(None, None)),
        Ok(vec![Cleared::Reaches(Side::F)]),
        "the corner handed in: {s:?}"
    );
    let bare = read(&flat(), &leaves, KnownPair::default());
    assert_eq!(
        certify_section_pair(&bare, false, band(), |_| Sheet::Not, at(IN, IN)),
        Err(Refusal::Tangent(geom_brep::PairTangency::Boundary.erased())),
        "not handed in: {bare:?}"
    );
    let enters = sheet(UNIT, (0.0, 1.5), &|i, j| {
        #[allow(clippy::cast_precision_loss)]
        let (x, y) = (0.5 * i as f64, 0.75 * j as f64);
        x - 0.5 * y
    });
    let s = read(&flat(), &enters, corner(low));
    assert_eq!(
        certify_section_pair(&s, false, band(), |_| Sheet::Not, at(None, None)),
        Ok(vec![Cleared::Reaches(Side::F)]),
        "a branch from the corner: {s:?}"
    );
    assert!(lone(&s).witness.is_some(), "a branch, not a region: {s:?}");
}

/// **Shared corners are listed by where they lie and not in the order they
/// were handed in**: a sheet arched up along `x` over the unit square and
/// one arched down over `y ≤ 0` meet at the two corners `(0, 0)` and
/// `(1, 0)` alone. Red against corners read in the caller's order.
#[test]
fn shared_corners_are_listed_where_they_lie_in_either_order() {
    let bent = |ys, h: f64| sheet(UNIT, ys, &|i, j| [0.0, h, 0.0][i] + [0.0, 0.5 * h, h][j]);
    let (f, g) = (bent(UNIT, 0.2), bent((0.0, -1.0), -0.2));
    let at = |u| {
        let corner = ChartCorner {
            u,
            v: ChartEnd::Low,
        };
        PairCorner([corner, corner])
    };
    let ends = [ChartEnd::Low, ChartEnd::High];
    let listed = [ends, [ends[1], ends[0]]].map(|order| {
        let known = KnownPair {
            corners: order.map(at).to_vec(),
            ..KnownPair::default()
        };
        let lane = Some(geom_brep::SsiLane::marched());
        let section = geom_brep::spline_pair_section(&f, &g, known, lane, band())
            .expect("the walls meet at the corners alone");
        let geom_brep::Components::Counted(parts) = section.components() else {
            panic!("read whole")
        };
        assert_eq!(parts.len(), 2, "{parts:?}");
        format!("{parts:?}")
    });
    assert_eq!(listed[0], listed[1], "one section, in one order");
}

/// A tube about the `z` axis, `z ∈ [0, 1]`: its `u` row a quadratic
/// closed on itself at the corner `(1, −1)` where `closed`, or stopping
/// short of it, linear in `v` along the axis.
fn tube(closed: bool) -> Surface<f64> {
    let ku =
        KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0, 1.0, 1.0], 2).unwrap();
    let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let last = if closed { (1.0, -1.0) } else { (1.0, -0.5) };
    let ring = [(1.0, -1.0), (1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), last];
    let control = ring
        .iter()
        .flat_map(|&(x, y)| [p(x, y, 0.0), p(x, y, 1.0)])
        .collect();
    Surface::Nurbs(std::sync::Arc::new(
        geom::NurbsSurface::new(ku, kv, control, vec![1.0; 10]).unwrap(),
    ))
}

/// **A branch across a closed channel's seam is not cleared by reaching
/// it.** A spline sheet at `z = ½`, square to the tube's axis and
/// standing past it, meets it in one branch from one `u` side of the
/// tube's chart to the other. Where the `u` row closes on itself those
/// sides are a seam a face may lie across with no edge on it, so W1′
/// does not clear the branch and, placed nowhere, it refuses undecided;
/// where the row stops short they are the wall's boundary, and it
/// clears. Red against W1′ read of the kind (the seam's branch clears).
#[test]
fn a_branch_across_a_closed_channels_seam_is_not_cleared_by_reaching_it() {
    let level = sheet((-2.0, 2.0), (-2.0, 2.0), &|_, _| 0.5);
    for (closed, want) in [
        (true, Err(Refusal::Undecided)),
        (false, Ok(vec![Cleared::Reaches(Side::G)])),
    ] {
        let s = read(&level, &tube(closed), KnownPair::default());
        assert_eq!(
            certify_section_pair(&s, false, band(), |_| Sheet::Not, at(None, None)),
            want,
            "closed {closed}: {s:?}"
        );
    }
}

/// **A loop through a pole of a spline wall is not cleared by reaching
/// it.** A spline sheet through the revolved dome's apex, tilted 0.3 rad,
/// meets it in a closed curve through the apex, the dome's collapsed side
/// `v = 0`, where no edge need lie, so W1′'s premise fails there. The
/// pair's reading meets the section on a face of the product that maps
/// to one point and refuses it; whatever it answers, the loop is never
/// cleared by reaching a side. Red against a collapsed side read as
/// bounding a face, should the reading list the loop as reaching it.
#[test]
fn a_loop_through_a_pole_of_a_spline_wall_is_not_cleared_by_reaching_it() {
    let dome = super::section_cert_spline_rows::revolved_dome();
    let a = 0.3_f64;
    let tilted = sheet((-2.0, 2.0), (-2.0, 2.0), &|i, _| {
        #[allow(clippy::cast_precision_loss)]
        let x = -2.0 + 2.0 * i as f64;
        -x * a.tan()
    });
    let s = read(&tilted, &dome, KnownPair::default());
    let verdict = certify_section_pair(&s, false, band(), |_| Sheet::Not, at(None, None));
    assert!(
        !matches!(&verdict, Ok(c) if c.iter().any(|c| matches!(c, Cleared::Reaches(_)))),
        "the loop through the apex is cleared by reaching a side: {s:?} {verdict:?}"
    );
    assert!(
        verdict.is_err(),
        "the loop through the apex is refused: {s:?} {verdict:?}"
    );
}

// ---- a second solution beside a handed-in row (review r1's rows) ----

/// A bicubic over `[0, 1]²` standing over the unit square, `x = u`,
/// `y = v`, interpolating `z` at the 4×4 grid (exact for `z` of degree
/// at most 3 in each variable).
#[allow(
    clippy::needless_range_loop,
    clippy::cast_precision_loss,
    clippy::cast_possible_wrap,
    clippy::cast_possible_truncation
)]
fn bicubic(z: &dyn Fn(f64, f64) -> f64) -> Surface<f64> {
    let k = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
    let b = |j: usize, t: f64| {
        let c = [1.0, 3.0, 3.0, 1.0][j];
        c * t.powi(j as i32) * (1.0 - t).powi(3 - j as i32)
    };
    // M[i][j] = B_j(i/3); invert by Gauss-Jordan.
    let mut m = [[0.0f64; 8]; 4];
    for i in 0..4 {
        for j in 0..4 {
            m[i][j] = b(j, i as f64 / 3.0);
        }
        m[i][4 + i] = 1.0;
    }
    for c in 0..4 {
        let piv = m[c][c];
        for x in m[c].iter_mut() {
            *x /= piv;
        }
        for r in 0..4 {
            if r != c {
                let f = m[r][c];
                for x in 0..8 {
                    m[r][x] -= f * m[c][x];
                }
            }
        }
    }
    let inv = |i: usize, j: usize| m[i][4 + j];
    let zs = |i: usize, j: usize| z(i as f64 / 3.0, j as f64 / 3.0);
    let control = (0..16)
        .map(|n| {
            let (i, j) = (n / 4, n % 4);
            let mut h = 0.0;
            for a in 0..4 {
                for c in 0..4 {
                    h += inv(i, a) * zs(a, c) * inv(j, c);
                }
            }
            p(i as f64 / 3.0, j as f64 / 3.0, h)
        })
        .collect();
    Surface::Nurbs(std::sync::Arc::new(
        geom::NurbsSurface::new(k.clone(), k, control, vec![1.0; 16]).unwrap(),
    ))
}

/// Two walls sharing the `v = 0` row, which also meet in the circle of
/// radius `rho` about `(½, y0)` beside it: a closed loop interior to both
/// walls, `y0 − rho` off the shared row. Handed the row, the reading must
/// never clear the pair.
fn loop_beside_row(y0: f64, rho: f64) -> (Surface<f64>, Surface<f64>) {
    let f = |x: f64, y: f64| 0.5 * y + 0.2 * x * (1.0 - x) * y;
    let g = move |x: f64, y: f64| {
        f(x, y) - 10.0 * y * ((x - 0.5).powi(2) + (y - y0).powi(2) - rho * rho)
    };
    (bicubic(&f), bicubic(&g))
}

/// **A loop beside a handed-in row is never cleared.** The walls share
/// their `v = 0` row and meet again in a circle beside it, at gaps of
/// `10⁻⁴` and `10⁻⁶` from the row (at `10⁻²` the accounting refuses too,
/// R-reach, after some eight minutes in a debug build, so that gap is not
/// run here). Handed the row, the reading
/// never clears the pair: a cover that held the loop would read no sign
/// there, and one that does not hold it leaves the loop to the trace and
/// the accounting, which refuse where they cannot read it. Red against a
/// piece with no sign read as signed (a cover over the loop clears it).
#[test]
fn r1_a_loop_beside_a_shared_row_is_never_cleared() {
    for (y0, rho) in [(0.0501, 0.05), (0.05 + 1e-6, 0.05)] {
        let (f, g) = loop_beside_row(y0, rho);
        let s = read(&f, &g, shared_rim(&f, &g));
        for place in [at(IN, IN), at(None, None)] {
            let v = certify_section_pair(&s, false, band(), |_| Sheet::Not, place);
            assert!(
                v.is_err(),
                "a loop beside the row cleared: y0 {y0}: {v:?} {s:?}"
            );
        }
    }
}

/// **A branch beside a handed-in row is never cleared.** The walls share
/// their `v = 0` row and cross again along `y = d`, at `d` of `0.05`,
/// `10⁻³` and `10⁻⁵`. Both charts are the unit square's, so the line
/// meets the two charts' `u` sides at once, which the boundary pass
/// refuses (R-tan); the pair is never cleared.
#[test]
fn r1_a_branch_beside_a_shared_row_is_never_cleared() {
    for d in [0.05, 1e-3, 1e-5] {
        let f = |x: f64, y: f64| 0.5 * y + 0.2 * x * (1.0 - x) * y;
        let g = move |x: f64, y: f64| f(x, y) - 10.0 * y * (y - d);
        let (f, g) = (bicubic(&f), bicubic(&g));
        let s = read(&f, &g, shared_rim(&f, &g));
        let v = certify_section_pair(&s, false, band(), |_| Sheet::Not, at(None, None));
        assert!(
            v.is_err(),
            "a branch beside the row cleared: d {d}: {v:?} {s:?}"
        );
    }
}
