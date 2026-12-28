//! Rows for a spline wall's paths ([`super::SplineWall`]): the parity of
//! a path across an island's boundary against the island's membership
//! on the wall's chart.

use crate::ring_path::spline_wall::SplineWallPathRead;
use std::sync::Arc;

use geom_core::spline::KnotVector;
use geom_core::{Point3, Sign};

use super::cone_islands::band;
use super::spline_wall::{IsoPiece, SplineWall, WallPath};
use super::{Carrier, CarrierPath, CertifiedArc, LoopArc, PathRefusal};

/// The piece's ends, in its order of travel.
fn ends(piece: &IsoPiece<f64>) -> (Point3<f64>, Point3<f64>) {
    let (lo, hi) = (
        piece.curve.eval(piece.span.0),
        piece.curve.eval(piece.span.1),
    );
    if piece.forward { (lo, hi) } else { (hi, lo) }
}

/// A wall path's parity across `arcs`, as a carrier's path reads it.
fn path_parity(
    path: &WallPath<f64>,
    arcs: &[LoopArc<f64>],
    arrives_on: Option<usize>,
    band: geom_core::Band,
) -> Result<Option<bool>, PathRefusal> {
    CarrierPath::Wall(path.clone()).parity(arcs, arrives_on, band)
}

/// A bent wall: one biquadratic span over the unit chart, bulged off
/// the plane `y = 0` in its middle and sheared along `x`, so neither
/// iso family is straight.
fn clamped() -> KnotVector {
    KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap()
}

fn wall() -> geom::NurbsSurface<f64> {
    let mut control = Vec::new();
    for i in 0..3 {
        for j in 0..3 {
            let (u, v) = (f64::from(i) / 2.0, f64::from(j) / 2.0);
            let bulge = if i == 1 && j == 1 { 0.8 } else { 0.0 };
            let lift = if i == 1 { 0.3 } else { 0.0 };
            control.push(Point3::new(
                2.0 * u + 0.4 * v * v,
                bulge + 0.2 * u * v,
                1.5 * v + lift,
            ));
        }
    }
    geom::NurbsSurface::new(clamped(), clamped(), control, vec![1.0; 9]).unwrap()
}

/// The island between the chart's iso curves `u ∈ {0.3, 0.7}` and
/// `v ∈ {0.25, 0.65}`.
const ISLAND: ((f64, f64), (f64, f64)) = ((0.3, 0.7), (0.25, 0.65));

fn inside((u, v): (f64, f64)) -> bool {
    let ((u0, u1), (v0, v1)) = ISLAND;
    u0 < u && u < u1 && v0 < v && v < v1
}

/// The island's four sides, each an iso curve of `chart` over its span:
/// the two `u` sides, then the two `v` sides.
fn island(chart: &geom::NurbsSurface<f64>) -> Vec<LoopArc<f64>> {
    island_in(chart, |x| x)
}

/// [`island`] with every number of its sides entered through `lift`.
fn island_in<T: geom_core::Decide>(
    chart: &geom::NurbsSurface<f64>,
    lift: impl Fn(f64) -> T + Copy,
) -> Vec<LoopArc<T>> {
    let ((u0, u1), (v0, v1)) = ISLAND;
    let swapped = chart.transposed();
    let side = |net: &geom::NurbsSurface<f64>, at: f64, span: (f64, f64)| {
        let iso = geom_brep::interior_iso_u(net, at).unwrap().fixture_at(lift);
        LoopArc::Certified(
            CertifiedArc::on_by_construction(
                &geom::Curve3::Nurbs(Arc::new(iso)),
                (lift(span.0), lift(span.1)),
            )
            .unwrap(),
        )
    };
    vec![
        side(chart, u0, (v0, v1)),
        side(chart, u1, (v0, v1)),
        side(&swapped, v0, (u0, u1)),
        side(&swapped, v1, (u0, u1)),
    ]
}

/// **A path on a bent spline wall crosses an island's boundary by the
/// oracle's parity**: between every pair of a grid of chart points clear
/// of the island's iso curves, every decided path agrees with the two
/// ends' membership of the island on the chart, every pair is offered
/// its two paths, nearly every path decides, and both parities are read.
#[test]
fn a_spline_wall_path_crosses_an_island_by_the_oracle_parity() {
    let chart = wall();
    let arcs = island(&chart);
    let wall = SplineWall::of(&geom::Surface::Nurbs(Arc::new(chart.clone()))).unwrap();
    let mut points = Vec::new();
    for u in [0.1, 0.45, 0.6, 0.9] {
        for v in [0.12, 0.4, 0.55, 0.85] {
            points.push((u, v));
        }
    }
    let (mut decided, mut asked, mut odd) = (0usize, 0usize, 0usize);
    for (i, &a) in points.iter().enumerate() {
        for &b in &points[i + 1..] {
            let ends = (chart.eval(a.0, a.1), chart.eval(b.0, b.1));
            let paths = wall.paths(ends, band()).unwrap();
            // A pair on one iso curve has one path, along it.
            let want_paths = if a.0 == b.0 || a.1 == b.1 { 1 } else { 2 };
            assert_eq!(paths.len(), want_paths, "{a:?} → {b:?}: its paths");
            for path in paths {
                asked += 1;
                if let Some(got) = path_parity(&path, &arcs, None, band()).unwrap() {
                    assert_eq!(got, inside(a) != inside(b), "{a:?} → {b:?}");
                    decided += 1;
                    odd += usize::from(got);
                }
            }
        }
    }
    assert!(
        decided * 100 >= asked * 95 && odd * 5 > decided && odd < decided,
        "{decided} of {asked} paths decided, {odd} odd"
    );
}

/// **A path arriving on a side of the island counts the crossings
/// before its arrival alone**, and leans as it arrives: to the middle of
/// the side `u = 0.7`, the path that arrives along the `v` iso through
/// it reads its start's side against the side it arrives from, and its
/// arrival is the wall's `u` direction there, signed by its travel.
#[test]
fn a_spline_wall_path_arriving_on_a_side_reads_its_starts_side() {
    let chart = wall();
    let arcs = island(&chart);
    let wall = SplineWall::of(&geom::Surface::Nurbs(Arc::new(chart.clone()))).unwrap();
    let ((_, u1), (v0, v1)) = ISLAND;
    let q = (u1, 0.5 * (v0 + v1));
    let to = chart.eval(q.0, q.1);
    let mut decided = 0;
    for a in [
        (0.1, 0.12),
        (0.45, 0.4),
        (0.9, 0.55),
        (0.6, 0.85),
        (0.9, 0.12),
    ] {
        let paths = wall.paths((chart.eval(a.0, a.1), to), band()).unwrap();
        assert_eq!(paths.len(), 2, "{a:?}: its paths");
        // The first path arrives along the `v` iso, across the side; the
        // second along the side's own iso curve, which says nothing.
        let du = chart.ders(q.0, q.1).du;
        let travel = if a.0 < q.0 { 1.0 } else { -1.0 };
        assert!(
            (paths[0].arrival - du.normalize() * travel).norm() < 1e-12,
            "{a:?}: the first path arrives along the wall's u direction"
        );
        let got = path_parity(&paths[0], &arcs, Some(1), band()).unwrap();
        assert_eq!(
            got,
            Some(inside(a) != (a.0 < q.0)),
            "{a:?}: the crossings before the arrival"
        );
        decided += 1;
        assert_eq!(
            path_parity(&paths[1], &arcs, Some(1), band()).unwrap(),
            None,
            "{a:?}: a path along the side it arrives on says nothing"
        );
    }
    assert_eq!(decided, 5);
}

/// **A wall whose weights vary along both parameters is not read**; and
/// a point off the wall has no path: its foot is not the point.
#[test]
fn a_wall_whose_weights_vary_along_both_parameters_and_a_point_off_the_wall_are_not_read() {
    let chart = wall();
    let mut weights = vec![1.0; 9];
    weights[4] = 0.5;
    let rational =
        geom::NurbsSurface::new(clamped(), clamped(), chart.control().to_vec(), weights).unwrap();
    assert!(SplineWall::of(&geom::Surface::Nurbs(Arc::new(rational))).is_none());
    let surface = geom::Surface::Nurbs(Arc::new(chart.clone()));
    let wall = SplineWall::of(&surface).unwrap();
    let (a, b) = (chart.eval(0.2, 0.2), chart.eval(0.8, 0.7));
    let off = b + surface.normal(0.8, 0.7) * 1e-3;
    assert_eq!(wall.paths((a, b), band()).unwrap().len(), 2);
    assert!(wall.paths((a, off), band()).unwrap().is_empty());
    assert!(wall.paths((off, b), band()).unwrap().is_empty());
    assert_eq!(
        crate::validate::decide(
            SplineWallPathRead::Foot,
            geom_core::Margin::of((off - b).norm()),
            band()
        ),
        Ok(Sign::Positive),
        "the point stands off the wall past the band"
    );
}

fn kv(knots: Vec<f64>, degree: usize) -> KnotVector {
    KnotVector::clamped(knots, degree).unwrap()
}

/// The spline arc of `curve` over its domain, on its wall by
/// construction.
fn spline(curve: geom::NurbsCurve3<f64>) -> LoopArc<f64> {
    let span = curve.knot_values().domain();
    LoopArc::Certified(
        CertifiedArc::on_by_construction(&geom::Curve3::Nurbs(Arc::new(curve)), span).unwrap(),
    )
}

/// **An arc read on its value channel keeps its carrier's own view**: at
/// `f64` the carrier's own net, at a dual one image however many paths
/// read the arc, so what the net remembers of its rates serves them all.
/// Red where a read copies the net, whose memos start empty.
#[test]
fn an_arcs_value_channel_reads_its_carriers_own_net() {
    fn net<T: geom_core::Decide>(arc: &CertifiedArc<T>) -> &Arc<geom::NurbsCurve3<T>> {
        match &arc.carrier {
            geom::Curve3::Nurbs(net) => net,
            _ => unreachable!("a clamped spline's arc is on its net"),
        }
    }
    let LoopArc::Certified(arc) = segment(Point3::origin(), Point3::new(1.0, 2.0, 3.0)) else {
        unreachable!("the fixture is a spline arc")
    };
    assert!(Arc::ptr_eq(net(&arc), net(&arc.values())), "at f64");
    let dual = CertifiedArc::on_by_construction(
        &arc.carrier.fixture_at(geom_core::lift::Embed),
        (
            geom_core::Dual64::constant(0.0),
            geom_core::Dual64::constant(1.0),
        ),
    )
    .unwrap();
    let (first, second) = (dual.values(), dual.values());
    assert!(Arc::ptr_eq(net(&first), net(&second)), "at a dual");
}

/// The straight spline arc from `a` to `b`.
fn segment(a: Point3<f64>, b: Point3<f64>) -> LoopArc<f64> {
    spline(
        geom::NurbsCurve3::new(kv(vec![0.0, 0.0, 1.0, 1.0], 1), vec![a, b], vec![1.0, 1.0])
            .unwrap(),
    )
}

/// The arc of the unit circle about `z` at height `z`, from azimuth `a0`
/// to `a1` less than half a turn on, as a rational quadratic.
fn unit_arc(z: f64, (a0, a1): (f64, f64)) -> LoopArc<f64> {
    let (half, mid) = (0.5 * (a1 - a0), 0.5 * (a0 + a1));
    let at = |t: f64, r: f64| Point3::new(r * t.cos(), r * t.sin(), z);
    spline(
        geom::NurbsCurve3::new(
            kv(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2),
            vec![at(a0, 1.0), at(mid, 1.0 / half.cos()), at(a1, 1.0)],
            vec![1.0, half.cos(), 1.0],
        )
        .unwrap(),
    )
}

/// Whether `(x, y)` lies in the polygon `poly`, by the even-odd rule.
fn in_polygon(poly: &[(f64, f64)], (x, y): (f64, f64)) -> bool {
    let mut inside = false;
    for (i, &a) in poly.iter().enumerate() {
        let b = poly[(i + 1) % poly.len()];
        if (a.1 > y) != (b.1 > y) && x < a.0 + (y - a.1) * (b.0 - a.0) / (b.1 - a.1) {
            inside = !inside;
        }
    }
    inside
}

/// Every pair of `points` (each with its side of the island `arcs`)
/// read by every path the wall offers: the paths asked, the paths that
/// decided, the pairs offered none, and each decided reading that
/// disagrees with the two ends' sides.
fn read_pairs(
    wall: &SplineWall<f64>,
    arcs: &[LoopArc<f64>],
    points: &[(Point3<f64>, bool)],
) -> (usize, usize, usize, Vec<String>) {
    let (mut asked, mut decided, mut unpathed) = (0, 0, 0);
    let mut wrong = Vec::new();
    for (i, a) in points.iter().enumerate() {
        for b in &points[i + 1..] {
            let Ok(paths) = wall.paths((a.0, b.0), band()) else {
                continue;
            };
            unpathed += usize::from(paths.is_empty());
            for path in paths {
                asked += 1;
                if let Ok(Some(odd)) = path_parity(&path, arcs, None, band()) {
                    decided += 1;
                    if odd != (a.1 != b.1) {
                        wrong.push(format!("{:?} → {:?}: odd {odd}", a.0, b.0));
                    }
                }
            }
        }
    }
    (asked, decided, unpathed, wrong)
}

/// **A path on a distorted wall crosses a slanted island by the
/// even-odd oracle**: a flat wall whose chart is rational along `u`,
/// two spans each way and unevenly spaced, so its iso curves are
/// straight but its parameters are far from the plane's; and an island
/// that is a non-convex pentagon none of whose sides is an iso curve.
/// Between every pair of a grid of points that includes the wall's rim
/// and both sides of each knot line, no decided path disagrees with the
/// polygon's membership, and most decide.
#[test]
fn a_path_on_a_distorted_wall_crosses_a_slanted_island_by_the_even_odd_oracle() {
    let (xs, ys) = ([0.0, 0.05, 0.6, 1.0], [0.0, 0.5, 0.55, 1.0]);
    let wu = [1.0, 0.7, 1.3, 1.0];
    let control: Vec<_> = xs
        .iter()
        .flat_map(|&x| ys.iter().map(move |&y| Point3::new(x, y, 0.0)))
        .collect();
    let chart = geom::NurbsSurface::new(
        kv(vec![0.0, 0.0, 0.0, 0.3, 1.0, 1.0, 1.0], 2),
        kv(vec![0.0, 0.0, 0.0, 0.6, 1.0, 1.0, 1.0], 2),
        control,
        (0..16).map(|k| wu[k / 4]).collect(),
    )
    .unwrap();
    let (knot_x, knot_y) = (chart.eval(0.3, 0.5).x, chart.eval(0.5, 0.6).y);
    let wall = SplineWall::of(&geom::Surface::Nurbs(Arc::new(chart))).unwrap();
    let poly = [
        (0.2, 0.25),
        (0.8, 0.2),
        (0.6, 0.5),
        (0.75, 0.8),
        (0.25, 0.7),
    ];
    let arcs: Vec<_> = (0..poly.len())
        .map(|i| {
            let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
            segment(Point3::new(a.0, a.1, 0.0), Point3::new(b.0, b.1, 0.0))
        })
        .collect();
    let mut points = Vec::new();
    for x in [0.0, knot_x - 1e-6, knot_x + 1e-6, 0.68, 1.0] {
        for y in [0.0, 0.4, knot_y - 1e-6, knot_y + 1e-6, 0.97] {
            points.push((Point3::new(x, y, 0.0), in_polygon(&poly, (x, y))));
        }
    }
    let (asked, decided, unpathed, wrong) = read_pairs(&wall, &arcs, &points);
    assert!(wrong.is_empty(), "{wrong:#?}");
    assert!(
        unpathed == 0 && decided * 10 >= asked * 9,
        "{decided} of {asked} paths decided, {unpathed} pairs offered none"
    );
}

/// The unit cylinder about `z` over heights `0..1` as one rational spline
/// wall, closed along `u` with its seam at azimuth 0.
fn round_wall() -> geom::NurbsSurface<f64> {
    let s = std::f64::consts::FRAC_1_SQRT_2;
    let ring = [
        (1.0, 0.0),
        (1.0, 1.0),
        (0.0, 1.0),
        (-1.0, 1.0),
        (-1.0, 0.0),
        (-1.0, -1.0),
        (0.0, -1.0),
        (1.0, -1.0),
        (1.0, 0.0),
    ];
    let (mut control, mut weights) = (Vec::new(), Vec::new());
    for (i, &(x, y)) in ring.iter().enumerate() {
        for z in [0.0, 1.0] {
            control.push(Point3::new(x, y, z));
            weights.push(if i % 2 == 0 { 1.0 } else { s });
        }
    }
    geom::NurbsSurface::new(
        kv(
            vec![
                0.0, 0.0, 0.0, 0.25, 0.25, 0.5, 0.5, 0.75, 0.75, 1.0, 1.0, 1.0,
            ],
            2,
        ),
        kv(vec![0.0, 0.0, 1.0, 1.0], 1),
        control,
        weights,
    )
    .unwrap()
}

/// **An island across a closed wall's seam is read from every side of
/// it.** A whole cylinder as one rational spline wall, closed along `u`
/// with its seam at azimuth 0, and an island over azimuths `±0.5` across
/// it. Between points on either side of the island, and 0.01 off the seam
/// on each side of it, every path decides, and as the island's membership
/// says. *Breaks if* a point just below the seam has its foot on it: it is
/// then offered no path.
#[test]
fn an_island_across_a_closed_walls_seam_is_read_from_either_side_of_the_seam() {
    let chart = round_wall();
    let wall = SplineWall::of(&geom::Surface::Nurbs(Arc::new(chart))).unwrap();
    let (t0, t1, z0, z1) = (-0.5, 0.5, 0.3, 0.7);
    let at = |t: f64, z: f64| Point3::new(t.cos(), t.sin(), z);
    let arcs = vec![
        unit_arc(z0, (t0, t1)),
        segment(at(t1, z0), at(t1, z1)),
        unit_arc(z1, (t0, t1)),
        segment(at(t0, z1), at(t0, z0)),
    ];
    let side = |t: f64, z: f64| (at(t, z), t0 < t && t < t1 && z0 < z && z < z1);
    let mut points = Vec::new();
    for t in [0.01, -0.01, 0.2, 0.6, 3.0, -2.0, -0.3] {
        for z in [0.1, 0.5] {
            points.push(side(t, z));
        }
    }
    let (asked, decided, unpathed, wrong) = read_pairs(&wall, &arcs, &points);
    assert!(wrong.is_empty(), "{wrong:#?}");
    assert!(
        unpathed == 0 && decided == asked,
        "{decided} of {asked} paths decided, {unpathed} pairs offered none"
    );
}

/// The circle about `z` at height `z` of radius `r`, from azimuth `a0` to
/// `a1`, on a circle carrier.
fn round_arc<T: geom_core::Decide>(z: T, r: T, (a0, a1): (f64, f64)) -> LoopArc<T> {
    let frame = geom::Frame::new(
        Point3::new(T::zero(), T::zero(), z),
        geom_core::Vec3::unit_z(),
        geom_core::Vec3::unit_x(),
    );
    let circle = geom::Curve3::Circle(geom::Circle::new(frame, geom_core::Size::fixture(r)));
    let span = (T::from_f64(a0), T::from_f64(a1));
    LoopArc::Certified(CertifiedArc::on_by_construction(&circle, span).unwrap())
}

/// The straight run from `a` to `b`, on a line carrier.
fn line_arc<T: geom_core::Decide>(a: Point3<T>, b: Point3<T>) -> LoopArc<T> {
    let (line, length) = geom::Line::chord(a, b);
    let span = (T::zero(), length);
    LoopArc::Certified(CertifiedArc::on_by_construction(&geom::Curve3::Line(line), span).unwrap())
}

/// The patch of [`round_wall`] over azimuths `-0.5..0.9` from the wall's own
/// bottom rim to height `top`, its two arcs on circles whose radius is `off`
/// from the wall's and its two sides on rulings that stand as far off it.
fn rim_patch<T: geom_core::Decide>(off: T) -> Vec<LoopArc<T>> {
    let (r, top) = (T::one() + off, T::from_f64(RIM_PATCH.1));
    let (a0, a1) = RIM_PATCH.0;
    let at = |a: f64, z: T| Point3::new(r * T::from_f64(a.cos()), r * T::from_f64(a.sin()), z);
    vec![
        round_arc(T::zero(), r, (a0, a1)),
        line_arc(at(a1, T::zero()), at(a1, top)),
        round_arc(top, r, (a0, a1)),
        line_arc(at(a0, top), at(a0, T::zero())),
    ]
}

/// [`rim_patch`]'s azimuths and height.
const RIM_PATCH: ((f64, f64), f64) = ((-0.5, 0.9), 0.6);

/// **A wall's own rim is read to within the band of the wall, and never
/// wrong.** A patch of the closed round wall down to its bottom rim, its
/// sides on circles and lines as a loft's cap rims and straight runs are.
/// Such an edge is certified to within the band of the wall and not on it,
/// so its carriers stand up to nine tenths of ε off, to either side. Between
/// points in the patch and out of it, on the rim among them, no path that
/// decides disagrees with the patch, and wherever both ends stand off the
/// rim one does decide. An edge farther off, at the band's edge or between its
/// two thresholds, leaves a path that meets it open: none reads as if the edge
/// were not there.
///
/// Over a box of every offset at once a path says what it says at each of
/// them, or is open.
#[test]
fn a_patch_down_to_a_walls_own_rim_is_read_within_the_band_of_the_wall() {
    use geom_core::{Interval, Real as _};
    let chart = round_wall();
    let surface = geom::Surface::Nurbs(Arc::new(chart.clone()));
    let boxed = geom::Surface::Nurbs(Arc::new(chart.fixture_at(Interval::from_f64)));
    let (wall, wall_boxed) = (Carrier::of(&surface).unwrap(), Carrier::of(&boxed).unwrap());
    let band = band();
    let eps = band.zero();
    let ((a0, a1), top) = RIM_PATCH;
    // In the patch, on its rim among them, past each of its sides and over it.
    let points = [
        (-0.3, 0.0),
        (0.4, 0.17),
        (0.01, 0.41),
        (1.3, 0.0),
        (-2.0, 0.41),
        (0.4, 0.83),
    ]
    .map(|(a, z)| {
        let inside = a0 < a && a < a1 && z < top;
        (Point3::new(f64::cos(a), f64::sin(a), z), inside)
    });
    let shares = [-0.9, -0.3, 0.0, 0.3, 0.9];
    let patches = shares.map(|share| rim_patch(share * eps));
    let patch_boxed = rim_patch(Interval::from_bounds(-0.9 * eps, 0.9 * eps));
    // Edges no certificate puts on the wall: at the band's edge, and between
    // its two thresholds.
    let off = [1.0, 0.5 * (1.0 + band.escalate() / eps), 3.0]
        .into_iter()
        .flat_map(|share| [share, -share]);
    let patches_off: Vec<_> = off.map(|share| rim_patch(share * eps)).collect();
    let (mut said, mut said_boxed) = (0, 0);
    for (i, a) in points.iter().enumerate() {
        for b in &points[i + 1..] {
            let clear = a.0.z > 0.0 && b.0.z > 0.0;
            let paths = wall.paths((a.0, b.0), band).unwrap();
            let lifted = |p: Point3<f64>| p.map(Interval::from_f64);
            let paths_boxed = wall_boxed
                .paths((lifted(a.0), lifted(b.0)), band)
                .unwrap_or_default();
            let mut decided = [false; 5];
            for (k, path) in paths.iter().enumerate() {
                let odds = patches
                    .each_ref()
                    .map(|arcs| path.parity(arcs, None, band).ok().flatten());
                for (decided, odd) in decided.iter_mut().zip(odds) {
                    if let Some(odd) = odd {
                        assert_eq!(odd, a.1 != b.1, "{:?} → {:?}", a.0, b.0);
                        *decided = true;
                        said += 1;
                    }
                }
                for arcs in &patches_off {
                    if let Ok(Some(odd)) = path.parity(arcs, None, band) {
                        assert_eq!(odd, a.1 != b.1, "{:?} → {:?}, off the wall", a.0, b.0);
                    }
                }
                let Some(path) = paths_boxed
                    .get(k)
                    .filter(|_| paths_boxed.len() == paths.len())
                else {
                    continue;
                };
                if let Ok(Some(odd)) = path.parity(&patch_boxed, None, band) {
                    assert_eq!(odds, [Some(odd); 5], "{:?} → {:?}, boxed", a.0, b.0);
                    said_boxed += 1;
                }
            }
            assert!(
                !clear || decided == [true; 5],
                "{:?} → {:?}: {decided:?}",
                a.0,
                b.0
            );
        }
    }
    assert!(
        said > 50 && said_boxed > 0,
        "{said} decided, {said_boxed} over the box"
    );
}

/// A wall arched along `u`: a parabola of radius of curvature 1/3 at
/// its crest, `u = 0.5`, carried straight along `v`.
fn arched() -> geom::NurbsSurface<f64> {
    let control = [(0.0, 0.0), (1.0, 3.0), (2.0, 0.0)]
        .into_iter()
        .flat_map(|(x, z)| [0.0, 0.5, 1.0].map(|y| Point3::new(x, y, z)))
        .collect();
    geom::NurbsSurface::new(clamped(), clamped(), control, vec![1.0; 9]).unwrap()
}

/// **A wall path's lean is levered no further than its arriving piece
/// reaches or turns.** The arm a path states is the lesser of the chord
/// of the piece it arrives along and that iso curve's radius of
/// curvature where it stops: the chord on the gently bent wall, the
/// radius where a path climbs the arched wall to its crest. And a
/// product net `wu ⊗ wv`, both factors varying, is no wall the paths
/// read.
#[test]
fn a_wall_paths_lean_is_levered_within_its_arriving_pieces_chord_and_turn() {
    let (mut tighter, mut shorter) = (0, 0);
    for (chart, a, b) in [
        (wall(), (0.1, 0.12), (0.9, 0.85)),
        (wall(), (0.45, 0.4), (0.5, 0.45)),
        (arched(), (0.05, 0.2), (0.5, 0.6)),
    ] {
        let wall = SplineWall::of(&geom::Surface::Nurbs(Arc::new(chart.clone()))).unwrap();
        let ends = (chart.eval(a.0, a.1), chart.eval(b.0, b.1));
        let paths = wall.paths(ends, band()).unwrap();
        assert_eq!(paths.len(), 2, "{a:?} → {b:?}: its paths");
        // The first path arrives along `u` from the corner `(a.u, b.v)`,
        // the second along `v` from `(b.u, a.v)`.
        for (path, corner, along_u) in [
            (&paths[0], (a.0, b.1), true),
            (&paths[1], (b.0, a.1), false),
        ] {
            let reach = path.reach.length();
            let chord = (ends.1 - chart.eval(corner.0, corner.1)).norm();
            let jet = chart.ders(b.0, b.1);
            let (d1, d2) = if along_u {
                (jet.du, jet.duu)
            } else {
                (jet.dv, jet.dvv)
            };
            let radius = d1.norm().powi(3) / d1.cross(d2).norm();
            assert!(
                reach <= chord * (1.0 + 1e-12) && reach <= radius * (1.0 + 1e-12),
                "{a:?} → {b:?}: the arm {reach} against the chord {chord} and the radius {radius}"
            );
            assert!(
                reach >= 0.999 * chord.min(radius),
                "{a:?} → {b:?}: the arm {reach} is the lesser of {chord} and {radius}"
            );
            tighter += usize::from(radius < chord);
            shorter += usize::from(chord < radius);
        }
    }
    assert!(
        tighter > 0 && shorter > 0,
        "{tighter} pieces turn tighter than their chords and {shorter} do not"
    );
    let (wu, wv) = ([1.0, 0.7, 1.0], [1.0, 1.5, 1.0]);
    let product = geom::NurbsSurface::new(
        clamped(),
        clamped(),
        wall().control().to_vec(),
        (0..9).map(|k| wu[k / 3] * wv[k % 3]).collect(),
    )
    .unwrap();
    assert!(
        SplineWall::of(&geom::Surface::Nurbs(Arc::new(product))).is_none(),
        "a product net with both factors varying"
    );
}

/// **An iso piece's arm is its extent from below, not its chord.** The
/// unit circle as a rational quadratic, over `[0.02, 0.98]` of its
/// domain: the piece runs nearly the whole turn, so its ends stand about
/// a quarter apart while its points stand 2 apart. The arm reads the
/// diameter, and no more than it. Over the whole domain its ends meet,
/// and the arm still reads the diameter: the piece has a length, so a
/// path arriving along it is asked (`SplineWallPathRead::Arrival`).
#[test]
fn an_iso_pieces_arm_reaches_across_the_turn_its_chord_does_not() {
    let s = std::f64::consts::FRAC_1_SQRT_2;
    let ring = [
        (1.0, 0.0),
        (1.0, 1.0),
        (0.0, 1.0),
        (-1.0, 1.0),
        (-1.0, 0.0),
        (-1.0, -1.0),
        (0.0, -1.0),
        (1.0, -1.0),
        (1.0, 0.0),
    ];
    let circle = geom::NurbsCurve3::new(
        kv(
            vec![
                0.0, 0.0, 0.0, 0.25, 0.25, 0.5, 0.5, 0.75, 0.75, 1.0, 1.0, 1.0,
            ],
            2,
        ),
        ring.iter().map(|&(x, y)| Point3::new(x, y, 0.0)).collect(),
        (0..ring.len())
            .map(|i| if i % 2 == 0 { 1.0 } else { s })
            .collect(),
    )
    .unwrap();
    for (span, forward) in [
        ((0.02, 0.98), true),
        ((0.02, 0.98), false),
        ((0.0, 1.0), true),
    ] {
        let piece = super::spline_wall::IsoPiece {
            curve: Arc::new(circle.clone()),
            span,
            forward,
        };
        let (start, stop) = ends(&piece);
        let arm = piece.travel().0.length();
        assert!(
            start.distance(stop) < 0.5,
            "the piece's ends stand {} apart",
            start.distance(stop)
        );
        assert!(
            (1.9..=2.0 + 1e-12).contains(&arm),
            "{span:?}, forward {forward}: the arm reads the turn's diameter from below, got {arm}"
        );
    }
}

/// **An iso piece's lean is levered at its reach from where it stops**,
/// not at its extent or its chord. Three quarters of the unit circle as
/// a rational quadratic, from `(0, −1)` through `(1, 0)` and `(0, 1)` to
/// `(−1, 0)`, then straight on to `(0.3, 0, 0)`, where it stops: every
/// point of the turn stands at most `1.3` from the stop, while the turn's
/// diameter is 2, its reach from its start 2, and its chord `√1.09`. The
/// stop is on the straight run, whose bend leaves the reach the arm.
///
/// This pins the arm, on a piece built by hand, not the lean it levers.
/// No row reaches `CarrierPath::lean`'s `RingPathRead::Lean` with this arm
/// deciding: the lean is the cosine of the arriving piece against the
/// arrived-on curve's left normal, and a door body reads it between its
/// arm's thresholds only where an island's boundary arrives at the wall
/// path within about `ε / arm` of tangent, which no suite builds; the
/// slow set's six spline-wall booleans read it definite. No suite builds
/// a spline-wall ring at `Interval`, so that lane is unreached.
#[test]
fn an_iso_pieces_lean_is_levered_at_its_reach_from_its_stop() {
    let s = std::f64::consts::FRAC_1_SQRT_2;
    let net = [
        (0.0, -1.0),
        (1.0, -1.0),
        (1.0, 0.0),
        (1.0, 1.0),
        (0.0, 1.0),
        (-1.0, 1.0),
        (-1.0, 0.0),
        (-0.35, 0.0),
        (0.3, 0.0),
    ];
    let hook = geom::NurbsCurve3::new(
        kv(
            vec![0.0, 0.0, 0.0, 0.2, 0.2, 0.4, 0.4, 0.6, 0.6, 1.0, 1.0, 1.0],
            2,
        ),
        net.iter().map(|&(x, y)| Point3::new(x, y, 0.0)).collect(),
        vec![1.0, s, 1.0, s, 1.0, s, 1.0, 1.0, 1.0],
    )
    .unwrap();
    let piece = super::spline_wall::IsoPiece {
        curve: Arc::new(hook),
        span: (0.0, 1.0),
        forward: true,
    };
    let (start, stop) = ends(&piece);
    assert!(
        stop.distance(Point3::new(0.3, 0.0, 0.0)) < 1e-15 && start.distance(stop) < 1.05,
        "the piece runs {start:?} → {stop:?}"
    );
    let arm = piece.reach().length();
    assert!(
        (1.25..=1.3 + 1e-12).contains(&arm),
        "the lean's arm is the reach from the stop, at most 1.3 and sampled near it: got {arm}"
    );
}

/// **The wall's step to a place is this file's own**: `at_place` is
/// declared once in `spline_wall.rs`, with no visibility and under the
/// bound no dual meets, it is called there five times (a foot's two
/// parameters for the normal; a piece's held parameter and its span's two
/// ends), and no other file of the crate names it. Red on a `pub` of any
/// kind, on a looser bound, on a sixth call, and on a caller elsewhere.
#[test]
fn the_walls_step_to_a_place_is_this_files_own() {
    let own = test_utils::source::code_only(include_str!("spline_wall.rs"));
    let declared: Vec<&str> = own.lines().filter(|l| l.contains("fn at_place")).collect();
    assert_eq!(
        declared,
        ["fn at_place<V: Real<Value = V>>(x: f64) -> V {"],
        "at_place is declared once, at column zero, with no visibility"
    );
    assert_eq!(
        own.matches("at_place(").count(),
        5,
        "the wall steps a place at its normal and its pieces alone"
    );
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let sources = test_utils::source::rust_sources(&src);
    assert!(
        sources.iter().any(|path| path.ends_with("spline_wall.rs")),
        "the crate's sources are read"
    );
    let elsewhere: Vec<std::path::PathBuf> = sources
        .into_iter()
        .filter(|path| {
            !path.ends_with("spline_wall.rs")
                && test_utils::source::code_only(&std::fs::read_to_string(path).unwrap())
                    .split(|c: char| !(c.is_alphanumeric() || c == '_'))
                    .any(|word| word == "at_place")
        })
        .collect();
    assert!(
        elsewhere.is_empty(),
        "at_place named outside spline_wall.rs: {elsewhere:?}"
    );
}

/// **At a dual a wall's paths say what the `f64` build's say**: a wall,
/// ends, a chord's travel and an island whose every number carries a
/// tangent are offered the paths the same ones are offered at `f64`,
/// arriving the same way bit for bit, leaning to the same side of the
/// chord for a face of either sense and crossing the island with the
/// same parity, or refusing the same refusal. The ends are moved off the
/// wall from on it, through the band, to well clear.
///
/// The tangents are `1e3·(0.37 − x)` on a number `x`: hundreds of times
/// the wall's size and of both signs. Red where any reading of the wall
/// takes a number with its tangent folded in, or orders two numbers by
/// their tangents: a foot, an arrival, a lean or a crossing then moves
/// by far more than a band. That a dual build's path carries no tangent
/// to be wrong is held by type (`CarrierPath<Dual64>::Wall` holds a
/// `WallPath<f64>`, which the arrival below is bound as).
#[test]
fn at_a_dual_a_walls_paths_lean_and_cross_as_the_f64_builds_do() {
    use geom_core::Dual64;
    let seed = |x: f64| Dual64::new(x, 1.0e3 * (0.37 - x));
    let chart = wall();
    let surface = geom::Surface::Nurbs(Arc::new(chart.clone()));
    let lifted = geom::Surface::Nurbs(Arc::new(chart.fixture_at(seed)));
    let plain = Carrier::of(&surface).unwrap();
    let dual = Carrier::of(&lifted).unwrap();
    let (arcs, arcs_dual) = (island(&chart), island_in(&chart, seed));
    let travel = geom_core::Vec3::new(0.3, 0.1, 1.0);
    let band = band();
    let (mut offered, mut none) = (0, 0);
    let (mut leans, mut parities) = (std::collections::BTreeSet::new(), 0);
    for lift in [
        0.0,
        0.3 * band.zero(),
        0.5 * (band.zero() + band.escalate()),
        3.0 * band.escalate(),
        1e-3,
    ] {
        for ((ua, va), (ub, vb)) in [((0.1, 0.12), (0.9, 0.85)), ((0.45, 0.55), (0.6, 0.4))] {
            let off = geom_core::Vec3::new(0.0, lift, 0.0);
            let (a, b) = (chart.eval(ua, va) + off, chart.eval(ub, vb) + off);
            let at_f64 = plain.paths((a, b), band);
            let at_dual = dual.paths((a.map(seed), b.map(seed)), band);
            let (f, d) = match (at_f64, at_dual) {
                (Ok(f), Ok(d)) => (f, d),
                (f, d) => {
                    assert_eq!(
                        format!("{:?}", f.err()),
                        format!("{:?}", d.err()),
                        "lift {lift}: both read, or both refuse the same refusal"
                    );
                    continue;
                }
            };
            assert_eq!(f.len(), d.len(), "lift {lift}: the paths offered");
            if f.is_empty() {
                none += 1;
            } else {
                offered += 1;
            }
            for (f, d) in f.iter().zip(&d) {
                let (CarrierPath::Wall(wf), CarrierPath::Wall(wd)) = (f, d) else {
                    panic!("lift {lift}: a wall's path is a wall path");
                };
                let (af, ad): (geom_core::Vec3<f64>, geom_core::Vec3<f64>) =
                    (wf.arrival, wd.arrival);
                for (x, y) in [(af.x, ad.x), (af.y, ad.y), (af.z, ad.z)] {
                    assert_eq!(x.to_bits(), y.to_bits(), "lift {lift}: arrival");
                }
                for sense in [true, false] {
                    let lean = f.lean(&surface, (sense, travel), band);
                    assert_eq!(
                        format!("{lean:?}"),
                        format!("{:?}", d.lean(&lifted, (sense, travel.map(seed)), band)),
                        "lift {lift}, sense {sense}: the lean"
                    );
                    leans.extend(lean.ok());
                }
                let parity = f.parity(&arcs, None, band);
                assert_eq!(
                    format!("{parity:?}"),
                    format!("{:?}", d.parity(&arcs_dual, None, band)),
                    "lift {lift}: the parity"
                );
                parities += usize::from(matches!(parity, Ok(Some(_))));
            }
        }
    }
    assert!(offered > 0 && none > 0, "offered {offered}, none {none}");
    assert!(
        leans.len() >= 2 && parities > 0,
        "the leans read {leans:?} and {parities} parities are decided"
    );
}

/// **An end off the wall whose foot was not read for the nearest is no
/// path's refusal but no answer**: a flat net, an end a metre over it. With
/// every corner a number the end is off the wall and there is no path; with
/// one far corner no number, nothing says the wall comes no nearer to the
/// end, and the reading escalates at the foot.
///
/// *Breaks if* a far foot is read as the end's distance from the wall
/// whether or not it was read for the nearest.
#[test]
fn an_end_whose_foot_was_not_read_for_the_nearest_escalates() {
    let band = geom_core::Band::linear(geom_core::Tol::witness()).unwrap();
    let paths = |corner: f64| {
        let line = |inner: &[f64]| {
            let all = [&[0.0; 2][..], inner, &[1.0; 2][..]].concat();
            KnotVector::clamped(all, 1).unwrap()
        };
        let at = |i: usize| Point3::new((i / 2) as f64, (i % 2) as f64, 0.0);
        let mut net: Vec<_> = (0..6).map(at).collect();
        net[5].z = corner;
        let flat = geom::NurbsSurface::new(line(&[0.5]), line(&[]), net, vec![1.0; 6]).unwrap();
        let wall = SplineWall::of(&geom::Surface::Nurbs(Arc::new(flat))).unwrap();
        let ends = (Point3::new(0.25, 0.5, 1.0), Point3::new(0.5, 0.25, 0.0));
        wall.paths(ends, band)
    };
    assert!(paths(0.0).unwrap().is_empty(), "off the wall");
    let Err(unread) = paths(f64::NAN) else {
        panic!("a far foot not read for the nearest");
    };
    assert!(unread.margin.is_invalid(), "{unread:?}");
}
