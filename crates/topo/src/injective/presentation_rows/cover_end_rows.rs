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

/// [`covered`] along the azimuth of the cylinder of radius `radius`.
fn covered_on(radius: f64, want: (f64, f64), ranges: &[Cover]) -> bool {
    covered(
        want,
        ranges,
        Axis::U,
        Lines::of(&cylinder_of(radius), band()),
    )
}

/// **A range covers a side to a float.** The side `[0.2, 0.8]`, and the same a turn
/// on: a range that reaches both its ends covers it, and one a float short of either
/// does not. A turn's rounding is granted at an end that runs to its joint's far
/// bound, on a cylinder where the joint so moved is still one, and at no other: not
/// at an end that is no joint's, and not where the turn's rounding alone is wider than
/// a joint.
///
/// *Breaks if* an end is taken inward by any count of floats, or a turned range is
/// read outward at a side's own end where no joint is measured.
#[test]
fn a_range_a_float_short_of_a_side_does_not_cover_it() {
    let r = Cover::stated;
    let side = (0.2_f64, 0.8_f64);
    let plain = |over, range| covered_on(1.0, over, &[range]);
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
    assert!(
        outward.0 < within.0 && within.1 < outward.1,
        "a turn rounds"
    );
    // The range as an edge's, each end its vertex's joint, on a wall of `radius`.
    let edge = |radius: f64| {
        let s = cylinder_of(radius);
        let end = |n: u64, x: f64| {
            let joint = JointEnd::of(&s, vertex(n), ((x, x), (0.5, 0.5)), band());
            assert!(joint.is_some(), "a point is a joint");
            (vertex(n), iv0(x), joint)
        };
        Cover::edge(Axis::U, end(1, 0.2), end(2, 0.8), (0.5, 0.5), [true, false])
    };
    let wide = 1e3 * band().zero() / f64::EPSILON;
    for over in [(outward.0, within.1), (within.0, outward.1)] {
        assert!(!plain(over, r(0.2, 0.8)), "a turn on, {over:?}");
        assert!(covered_on(1.0, over, &[edge(1.0)]), "{over:?}, at joints");
        assert!(
            !covered_on(wide, over, &[edge(wide)]),
            "{over:?}, where the turn rounds past a joint"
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
        covered_on(1.0, side, &[a, b])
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
        let side = (5.5 + by * TURN, 6.9 + by * TURN);
        let read = |a, b| covered_on(1.0, side, &[a, b]);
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

/// A cylinder's face `[0, 1] × [0, 1]`, its extent on `v` begun a rounding under its
/// lower rim, as a row's end at another corner puts it.
fn square_over_its_extent() -> (Surface<Interval>, Boundary) {
    let b = Boundary {
        closes: true,
        edges: vec![
            rim(1, [1, 2], Axis::V, 0.0, (0.0, 0.0), (1.0, 0.0)),
            rim(2, [2, 3], Axis::U, 1.0, (1.0, 0.0), (1.0, 1.0)),
            rim(3, [3, 4], Axis::V, 1.0, (1.0, 1.0), (0.0, 1.0)),
            rim(4, [4, 1], Axis::U, 0.0, (0.0, 1.0), (0.0, 0.0)),
        ],
        extent: Some([(0.0, 1.0), (-1.2e-16, 1.0)]),
        sense: geom_brep::FaceSense::ALONG,
        ..Boundary::default()
    };
    (cylinder_of(1.0), b.with_tier_3_read())
}

/// **At a convex corner the two edges bound a cell together, where one of them
/// reaches it only inside the corner's joint** ([`bounds_at`]): a face's ruling
/// `u = 0`, shared, and the rim `v = 0`, in the cell two turns on that is no wider
/// than the turns' rounding of the corner, from under the extent to well up the
/// ruling. The rim covers no width of it for certain, and the cell is presented to
/// the rim all the same, its side on the ruling; to the far bound of a rim read a
/// tenth of the tolerance wide.
///
/// It is not presented where the corner is not the two edges' alone: a third edge
/// there, the face passed twice, a seam that ends there; nor where the rim ends at
/// another vertex; nor where it leaves the corner the other way, a reflex one; nor
/// where another line of the face, facing the rim, stands in what it would cut off.
///
/// *Breaks if* the rim is not read there, is read at its near bound, or is read in any
/// of those.
#[test]
fn a_convex_corners_edges_bound_a_cell_inside_its_joint_together() {
    let (s, b) = square_over_its_extent();
    let ruling = wrap_by(iv0(0.0), 2.0);
    let across = span_of(ruling);
    assert!(across.0 < across.1, "two turns round");
    let local = Local {
        edges: vec![0, 3],
        vertices: vec![vertex(1)],
    };
    let read_in = |b: &Boundary, local: &Local, v: (f64, f64)| {
        let x = (s.clone(), b.clone());
        let piece = cell_keyed(1, &x, local, across, v);
        match present_chart(&piece, &[3], &[vertex(1)], band()) {
            Ok(Presentation::Of(p)) => match &p.zero {
                Zero::Side(Side::XLo, a) => Some((p.y.0, a.on_edges)),
                _ => None,
            },
            _ => None,
        }
    };
    let read = |b: &Boundary| read_in(b, &local, (-4e-16, 1e-8));
    assert_eq!(read(&b), Some((0.0, true)), "to the rim, on the ruling");

    let half = 0.05 * band().zero();
    let wide = Interval::from_bounds(-half, half);
    let mut thick = b.clone();
    thick.extent = Some([(0.0, 1.0), (-2.0 * half, 1.0)]);
    thick.edges[0].uses[0].iso.as_mut().expect("a line").at = wide;
    for (ei, k) in [(0, 0), (3, 1)] {
        thick.edges[ei].uses[0].image.as_mut().expect("read")[k].y = wide;
    }
    assert_eq!(
        read_in(&thick, &local, (-2.0 * half, 0.01)),
        Some((-half, true)),
        "to the wide rim's far bound"
    );

    let with = |more: Vec<Rim>| {
        let mut b = b.clone();
        b.edges.extend(more);
        b
    };
    let down = |n: u64, far: u64| rim(n, [1, far], Axis::U, 0.0, (0.0, 0.0), (0.0, -1.0));
    let back = rim(6, [6, 1], Axis::V, 0.0, (-1.0, 0.0), (0.0, 0.0));
    let mut seam_there = down(7, 7);
    seam_there.uses.push(Use {
        plus: false,
        ..seam_there.uses[0].clone()
    });
    for (what, b) in [
        ("a third edge at the corner", with(vec![down(5, 5)])),
        ("the face passed twice there", with(vec![down(5, 5), back])),
        ("a seam that ends there", with(vec![seam_there])),
    ] {
        assert_eq!(read(&b), None, "{what}");
    }
    let mut gone = b.clone();
    gone.edges[0].ends[0] = vertex(9);
    assert_eq!(read(&gone), None, "the rim from another vertex");
    let mut reflex = b.clone();
    reflex.edges[0] = rim(1, [1, 2], Axis::V, 0.0, (0.0, 0.0), (-1.0, 0.0));
    assert_eq!(read(&reflex), None, "the rim leaving the other way");

    // A strip of the face under the rim, its upper line in the cell.
    let strip = rim(8, [8, 9], Axis::V, -1e-9, (1.0, -1e-9), (-1.0, -1e-9));
    let mut under = with(vec![strip]);
    under.extent = Some([(-1.0, 1.0), (-1.0, 1.0)]);
    let near = Local {
        edges: vec![0, 3, 4],
        ..local.clone()
    };
    assert_eq!(
        read_in(&under, &near, (-1e-8, 1e-8)),
        None,
        "a strip under it"
    );
}

/// **A reflex corner's other edge is no clip of a cell inside its joint**
/// ([`bounds_at`]): a face right of the ruling `u = 0`, which runs up from the corner,
/// and below the rim `v = 0`, which runs left from it, the corner's azimuth read a
/// tenth of the tolerance wide. The cell beside the ruling, no wider than that and
/// from under the corner to over it, is the face's whole: the ruling is its open side.
///
/// *Breaks if* the rim clips it, a corner's edge taken to bound the cell by its vertex
/// and not by the way it leaves.
#[test]
fn a_reflex_corners_edge_does_not_bound_a_cell_inside_its_joint() {
    let half = 0.05 * band().zero();
    let at = Interval::from_bounds(-half, half);
    let mut rows = vec![
        rim(1, [2, 1], Axis::V, 0.0, (-1.0, 0.0), (0.0, 0.0)),
        rim(4, [1, 4], Axis::U, 0.0, (0.0, 0.0), (0.0, 1.0)),
    ];
    for (e, k, plus) in [(0, 1, false), (1, 0, false)] {
        let u = &mut rows[e].uses[0];
        u.image.as_mut().expect("read")[k].x = at;
        u.plus = plus;
    }
    let b = Boundary {
        closes: true,
        edges: rows,
        extent: Some([(-1.0, 1.0), (-1.0, 1.0)]),
        sense: geom_brep::FaceSense::ALONG,
        ..Boundary::default()
    };
    let x = (cylinder_of(1.0), b.with_tier_3_read());
    let local = Local {
        edges: vec![0, 1],
        vertices: vec![vertex(1)],
    };
    let (u, v) = ((0.0, half), (-1e-2, 1e-2));
    let piece = cell_keyed(1, &x, &local, u, v);
    let got = present_chart(&piece, &[1], &[vertex(1)], band());
    assert!(
        matches!(&got, Ok(Presentation::Of(p)) if (p.x, p.y) == (u, v)),
        "the whole cell"
    );
}

/// **An edge covers to every reading of the vertex it ends at** ([`readings_at`]): on
/// a torus, a meridian's edge up to `v = 3.785…`, and the parallel from the same
/// vertex stored a turn back, whose reading a turn on is up to three floats higher.
/// The side that ends at that reading is covered, as one that ends at the edge's own.
///
/// The readings are one joint, measured once and whole: `2ε` apart they are covered to,
/// and `6ε` apart they are not, though each is a point. The parallel from another
/// vertex gives nothing. Nor does the joint reach over a gap beside it: with the edge's
/// line taken up again from another vertex as far past the joint as the joint is wide,
/// the side across the gap is not covered.
///
/// *Breaks if* a vertex is read by its edge's own lift alone, a reading is taken for
/// it without its key, or the hull goes unmeasured.
#[test]
fn an_edge_covers_to_its_vertexs_reading_on_another_lift() {
    let s = ring(2.0);
    let (own, back) = (3.785_093_762_383_077_4_f64, -2.498_091_544_796_509_3_f64);
    let on = |back: f64| certified_hi(wrap_by(iv0(back), 1.0));
    assert!(on(back) > own, "the other reading is past this one");
    let face = |from: u64, back: f64| Boundary {
        edges: vec![
            rim(1, [1, 2], Axis::U, 1.5, (1.5, 0.5), (1.5, own)),
            rim(2, [from, 3], Axis::V, back, (1.5, back), (2.5, back)),
        ],
        ..Boundary::default()
    };
    let lines = Lines::of(&s, band());
    let covers = |b: &Boundary, edges: &[usize], hi: f64| {
        let ranges = line_ranges(b, lines, edges, Axis::U, (1.5, 1.5)).expect("read");
        covered((1.0, hi), &ranges, Axis::V, lines)
    };
    let shared = face(2, back);
    assert!(covers(&shared, &[0], own), "to its own reading");
    assert!(covers(&shared, &[0], on(back)), "to the other lift's");
    let past = on(back).next_up();
    assert!(!covers(&shared, &[0], past), "a float past both");
    assert!(!covers(&face(4, back), &[0], on(back)), "another vertex");
    // The tube is half a metre round its middle: a radian there is half a metre.
    for (apart, one) in [(2.0, true), (6.0, false)] {
        let far = back + 2.0 * apart * band().zero();
        assert_eq!(
            covers(&face(2, far), &[0], on(far)),
            one,
            "two readings {apart} ε apart"
        );
    }
    let far = back + 4.0 * band().zero();
    let (end, wide) = (on(far), on(far) - own);
    let mut gap = face(2, far);
    let again = end + wide;
    gap.edges
        .push(rim(3, [8, 9], Axis::U, 1.5, (1.5, again), (1.5, 5.0)));
    assert!(covers(&gap, &[0, 2], end), "to the joint's far bound");
    assert!(!covers(&gap, &[0, 2], 4.5), "over a gap beside it");
}

/// **A joint moved by whole turns holds its vertex at both ends**
/// ([`JointEnd::moved`]): on cylinders of radius 1 and 1000 about the origin and a
/// kilometre from it, a vertex at a stored azimuth, moved by one turn and by two, either
/// way, spans the turn's whole enclosure, below the vertex and above it. It may
/// be no joint only where the roundings of a wall that large are as wide as one.
///
/// *Breaks if* the turn's rounding is dropped, or charged at one end alone.
#[test]
fn a_joint_moved_by_turns_is_charged_their_rounding_at_both_ends() {
    let z = Vec3::new(iv0(0.0), iv0(0.0), iv0(1.0));
    let x = Vec3::new(iv0(1.0), iv0(0.0), iv0(0.0));
    for (radius, out) in [(1.0, 0.0), (1.0, 1e3), (1e3, 0.0), (1e3, 1e3)] {
        let s = Surface::Cylinder {
            frame: geom::Frame::new(Point3::new(iv0(out), iv0(0.0), iv0(0.0)), z, x),
            radius: geom::Radius::fixture(iv0(radius), geom_core::Tol::witness()),
        };
        for u in [0.2, 1.0, 6.2] {
            let joint = JointEnd::of(&s, vertex(1), ((u, u), (0.5, 0.5)), band());
            let joint = joint.expect("a point is a joint");
            for turns in [1.0, -1.0, 2.0, -2.0] {
                let on = span_of(wrap_by(iv0(u), turns));
                let what = format!("{u}, {turns} turns, radius {radius}, {out} out");
                assert!(on.0 < on.1, "{what}: a turn rounds");
                match joint.moved(&s, Axis::U, turns, band()) {
                    Some(moved) => assert!(moved.spans(Axis::U, on), "{what}: both ends"),
                    None => {
                        let rounding = 16.0 * f64::EPSILON * (1.0 + on.1.abs()) * radius;
                        assert!(rounding > 2.0 * band().zero(), "{what}: a joint still");
                    }
                }
            }
        }
    }
}
