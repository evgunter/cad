//! What covers the end of a cell's side ([`covered`]): an edge that certainly
//! reaches it, or one whose end is the joint the side ends at.

use super::*;
use core::f64::consts::FRAC_PI_2;

/// The L-shaped face of [`l_shape`], its reflex corner at `(u, 1/2)`.
fn l_shape_at(u: f64) -> Boundary {
    let d = u - 1.0;
    let mut b = l_shape();
    b.edges = vec![
        rim(1, [1, 2], Axis::V, 0.0, (d, 0.0), (1.0 + u, 0.0)),
        rim(2, [2, 3], Axis::U, 1.0 + u, (1.0 + u, 0.0), (1.0 + u, 0.5)),
        rim(3, [3, 4], Axis::V, 0.5, (1.0 + u, 0.5), (u, 0.5)),
        rim(4, [4, 5], Axis::U, u, (u, 0.5), (u, 1.0)),
        rim(5, [5, 6], Axis::V, 1.0, (u, 1.0), (d, 1.0)),
        rim(6, [6, 1], Axis::U, d, (d, 1.0), (d, 0.0)),
    ];
    b.extent = Some([(d, 1.0 + u), (0.0, 1.0)]);
    b
}

/// The cylinder of radius `radius` about `axis`, `x_ref` its seam.
fn cylinder_about(axis: Vec3<Interval>, x_ref: Vec3<Interval>, radius: f64) -> Surface<Interval> {
    Surface::Cylinder {
        frame: geom::Frame::new(origin(), axis, x_ref),
        radius: geom::Radius::fixture(iv0(radius), geom_core::Tol::witness()),
    }
}

/// **A crossing just past a shared edge's end is certified by no cell.** The
/// L-shaped wall of a cylinder and the plane of its shared edge `v = 1/2`, which
/// ends at the reflex corner: past it the plane cuts through the wall. The cell
/// below the line that starts at the corner is certified, and one that starts a
/// float or more short of it is not, whatever the strip it holds past the edge
/// is in metres: at the corner's azimuth 1 and 6.2, on a unit cylinder and on one
/// where eight roundings of that azimuth are past what a joint concedes, `4ε`; as
/// stored, a turn on and a turn back, on a
/// cylinder about another axis and on one tilted off the axes. Nor
/// is the cell on the other side of the cut, which holds what of the crossing
/// goes on.
///
/// *Breaks if* a range that stops any distance short of a side covers it.
#[test]
fn a_crossing_past_a_shared_edges_end_is_certified_by_no_cell() {
    let (sin, cos) = (iv0(0.3).sin(), iv0(0.3).cos());
    let (ex, ey, ez) = (
        Vec3::new(iv0(1.0), iv0(0.0), iv0(0.0)),
        Vec3::new(iv0(0.0), iv0(1.0), iv0(0.0)),
        Vec3::new(iv0(0.0), iv0(0.0), iv0(1.0)),
    );
    // A tilt's own rounding is past the tolerance at the large radius, so it is
    // asked at the unit one; a quarter turn has none.
    let square = [(ez, ex), (ex, ey)];
    let tilted = (ez * cos + ey * sin, ex);
    let corner = Local {
        edges: vec![2, 3],
        vertices: vec![vertex(4)],
    };
    let partner = Local {
        edges: vec![0],
        vertices: vec![vertex(4)],
    };
    let near = Near {
        edges: vec![(2, 0)],
        vertices: vec![vertex(4)],
    };
    for u in [1.0, 6.2] {
        let eight = 8.0 * f64::EPSILON * u;
        let large = 4.5 * band().zero() / eight;
        for (radius, (axis, x_ref)) in [1.0, large]
            .into_iter()
            .flat_map(|r| square.map(|f| (r, f)))
            .chain([(1.0, tilted)])
        {
            let wall = (
                cylinder_about(axis, x_ref, radius),
                l_shape_at(u).with_tier_3_read(),
            );
            let plane = Surface::Plane {
                frame: geom::Frame::new(origin() + axis * iv0(0.5), axis, x_ref),
            };
            let shared = Boundary {
                edges: vec![wall.1.edges[2].clone()],
                ..Boundary::default()
            };
            let plane = (plane, shared.with_tier_3_read());
            for turn in [0.0, 1.0, -1.0] {
                // The corner's line where the cell reads it: from its high bound
                // on the edge is certain.
                let line = certified_hi(wrap_by(iv0(u), turn));
                let read = |span: (f64, f64)| {
                    let x = cell_keyed(1, &wall, &corner, span, (0.3, 0.5));
                    let y = cell_keyed(2, &plane, &partner, (0.0, 1.0), (0.0, 1.0));
                    matches!(
                        certify_pair(&x, &y, &near, band()),
                        Outcome::Certified { .. }
                    )
                };
                let what = format!("the corner at {u}, turn {turn}, radius {radius:e}, {axis:?}");
                assert!(read((line, line + 0.5)), "{what}: from the corner on");
                for floats in [1, 2, 4, 8, 9, 64] {
                    // Under the line's low bound by that many.
                    let low = certified_lo(wrap_by(iv0(u), turn));
                    let start = super::super::floats(low, -floats);
                    assert!(
                        !read((start, line + 0.5)),
                        "{what}: {floats} floats short of it"
                    );
                    assert!(
                        !read((line - 0.5, start)),
                        "{what}: beside, to {floats} floats short of it"
                    );
                }
            }
        }
    }
}

/// **A range covers a side to a float.** The side `[0.2, 0.8]`, and the same a turn
/// on: a range that reaches both its ends covers it, and one a float short of either
/// does not. A turn's rounding is granted at an end that is a joint, and at no
/// other.
///
/// *Breaks if* an end is taken inward by any count of floats, or a turned range is
/// read outward at a side's own end.
#[test]
fn a_range_a_float_short_of_a_side_does_not_cover_it() {
    let r = Cover::stated;
    let side = (0.2_f64, 0.8_f64);
    let plain = |over, range| covered(Want::plain(over), &[range], true);
    assert!(plain(side, r(0.2, 0.8)), "end to end");
    assert!(
        !plain(side, r(0.2_f64.next_up(), 0.8)),
        "a float short, low"
    );
    assert!(
        !plain(side, r(0.2, 0.8_f64.next_down())),
        "a float short, high"
    );
    let on = |x: f64| wrap_by(iv0(x), 1.0);
    let within = (certified_hi(on(0.2)), certified_lo(on(0.8)));
    let outward = (certified_lo(on(0.2)), certified_hi(on(0.8)));
    assert!(plain(within, r(0.2, 0.8)), "a turn on, where it is certain");
    for (over, joint) in [
        ((outward.0, within.1), [true, false]),
        ((within.0, outward.1), [false, true]),
    ] {
        assert!(!plain(over, r(0.2, 0.8)), "a turn on, {over:?}");
        assert!(
            covered(Want { over, joint }, &[r(0.2, 0.8)], true),
            "a turn on, {over:?}, that end a joint"
        );
    }
}

/// **A side along a meridian that ends at a pole lies on its edge to the cell's
/// end there**, wherever about the pole's latitude the edge's image ends and though
/// the cell runs a float past it: the chart has no place past the pole. The
/// octant's meridian `u = π/2`, shared, its image ending a float under the latitude,
/// on it and a float over. Where the meridian ends at another vertex beside the
/// pole, its line is no side of the cell across it, and no zero on its edge.
///
/// *Breaks if* an edge that ends at a pole is asked to reach the window's end, or if
/// the pole's latitude alone grants it.
#[test]
fn a_meridian_covers_its_line_to_the_pole_it_ends_at() {
    let q = FRAC_PI_2;
    let local = Local {
        edges: vec![1, 2],
        vertices: vec![vertex(3)],
    };
    let on_edge = |x: &(Surface<Interval>, Boundary)| {
        let piece = cell_keyed(1, x, &local, (q - 0.1, q + 0.1), (1.5, q.next_up()));
        match present_chart(&piece, &[1], &[vertex(3)], band()) {
            Ok(Presentation::Of(p)) => match p.zero {
                Zero::Corner((Side::XHi, a), _) | Zero::Side(Side::XHi, a) => Some(a.on_edges),
                _ => None,
            },
            _ => None,
        }
    };
    for end in [q.next_down(), q, q.next_up()] {
        let (s, b) = octant_ending_at(end);
        assert_eq!(
            on_edge(&(s.clone(), b.clone())),
            Some(true),
            "ending at {end}"
        );
        // One that ends a float over reaches the cell's end for itself.
        if end <= q {
            let mut beside = b;
            beside.edges[1].ends[1] = vertex(7);
            assert_ne!(
                on_edge(&(s, beside)),
                Some(true),
                "beside it, ending at {end}"
            );
        }
    }
}

/// **Two ranges join only at one place**, and never for being near. Over the side
/// `[0.2, 0.8]`: two that meet at a stored place cover it, as stored and a turn on,
/// where the turn's rounding stands between their certain ends; two a float apart do
/// not, but where the ends are one vertex and its two readings, a turn apart, meet.
///
/// *Breaks if* two ranges a few floats apart are bridged, or if one vertex read on two
/// turns is a gap.
#[test]
fn two_ranges_near_each_other_are_not_joined() {
    let joined = |by: f64, a: Cover, b: Cover| {
        let side = (0.3 + by * TURN, 0.7 + by * TURN);
        covered(Want::plain(side), &[a, b], true)
    };
    let (a, b) = (Cover::stated(0.2, 0.5), Cover::stated(0.5, 0.8));
    let apart = Cover::stated(0.5_f64.next_up(), 0.8);
    let v = |n: u64| Some(vertex(n));
    for by in [0.0, 1.0, -2.0] {
        assert!(joined(by, a, b), "at one stored place, {by} turns on");
        assert!(!joined(by, a, apart), "a float apart, {by} turns on");
        assert!(
            !joined(by, a.between([v(1), v(2)]), apart.between([v(3), v(4)])),
            "a float apart at two vertices, {by} turns on"
        );
    }
    // One vertex, read at `2π` by the edge that ends there and at zero by the one
    // that begins there.
    let (a, b) = (Cover::stated(5.0, TURN), Cover::stated(0.0, 1.0));
    for by in [0.0, 1.0, -2.0] {
        let side = Want::plain((5.5 + by * TURN, 6.9 + by * TURN));
        let read = |a, b| covered(side, &[a, b], true);
        assert!(
            read(a.between([v(1), v(2)]), b.between([v(2), v(3)])),
            "one vertex across the seam, {by} turns on"
        );
        assert!(
            !read(a.between([v(1), v(2)]), b.between([v(4), v(3)])),
            "two vertices, {by} turns on"
        );
    }
}
