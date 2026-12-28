//! **A cell near a curve and the cell across a line beside it leave none of the
//! face between them.** Where a cut falls a few ulps short of a line of the face,
//! the strip between the two is the cell's across the line, whatever the cell on
//! the cut's other side is read by. [`super::presented_face_rows`] asks as much of
//! faces with lines alone; here a curve is in reach, and that cell is presented
//! over its own columns, or by one line at its corner with the curve.
//!
//! Every face is of the unit cylinder, `(u, v)` its chart.

use super::*;

/// How far short of a line a cut falls.
const SHORT: f64 = 1.5e-15;

/// The section `v = c + cos u` over `t`.
fn section(n: u64, ends: [u64; 2], c: f64, t: (f64, f64)) -> Rim {
    harmonic_rim(n, ends, harmonic([0.0, c], 1.0, (1.0, 0.0, 0.0)), t)
}

/// `c` of the section of [`beside`] and [`meeting`].
fn low() -> f64 {
    0.645 - 0.95_f64.cos()
}

/// **A face above a section, and left of a ruling whose foot stands clear of
/// it**: `u < 1` above `v = 0.64`, and on past `u = 1` below that. The section
/// passes `0.036` under the foot, and no vertex is on both. Rim 0 is the ruling,
/// 1 the section, 2 the parallel from the foot.
fn beside() -> Boundary {
    let (c, foot) = (low(), 0.64);
    let on = |u: f64| c + u.cos();
    let curve = || section(20, [5, 6], c, (0.3, 1.3));
    Boundary {
        edges: vec![
            rim(10, [1, 2], Axis::U, 1.0, (1.0, foot), (1.0, 1.0)),
            curve(),
            rim(30, [7, 1], Axis::V, foot, (1.3, foot), (1.0, foot)),
        ],
        extent: Some([(0.3, 1.3), (on(1.3), 1.0)]),
        vertices: BTreeMap::from([
            (vertex(1), on_cyl(1.0, foot)),
            (vertex(2), on_cyl(1.0, 1.0)),
            (vertex(5), on_cyl(0.3, on(0.3))),
            (vertex(6), on_cyl(1.3, on(1.3))),
            (vertex(7), on_cyl(1.3, foot)),
        ]),
        ..ruling_corner(curve(), Vec::new(), (0.1, 0.0))
    }
}

/// [`beside`]'s face with the ruling brought down to the section: they share the
/// vertex `(1, c + cos 1)`.
fn meeting() -> Boundary {
    let (c, b) = (low(), beside());
    let foot = c + 1.0_f64.cos();
    let mut b = Boundary {
        edges: vec![
            rim(10, [1, 2], Axis::U, 1.0, (1.0, foot), (1.0, 1.0)),
            section(20, [5, 1], c, (0.3, 1.0)),
        ],
        extent: Some([(0.3, 1.0), (foot, 1.0)]),
        ..b
    };
    b.vertices.insert(vertex(1), on_cyl(1.0, foot));
    b
}

/// Whether the strip `u ∈ (lo, hi)` between a cut and a line is in the rectangle
/// of one of the two cells about the cut.
fn holds((lo, hi): (f64, f64), cells: &[Read; 2]) -> bool {
    cells
        .iter()
        .any(|r| matches!(r, Read::Of((a, z), _) if *a <= lo && hi <= *z))
}

/// **The strip short of a ruling is in one of the two cells about its cut**,
/// where the section is in reach of the cell beside it: the ruling clear of the
/// section, and ending on it at a vertex out of the cell's reach, whichever of
/// the two edges the pair shares, or neither.
///
/// *Breaks if* a cell that a line stands a few ulps inside of is read empty by
/// that line: the cell beside it is presented by the section, over its own
/// columns, and stops at the cut.
#[test]
fn a_strip_short_of_a_ruling_beside_a_section_is_in_one_of_the_cells_about_its_cut() {
    let (s, cut) = (cylinder(), 1.0 - SHORT);
    for (what, b) in [("clear", beside()), ("meeting", meeting())] {
        for v in [(0.7, 0.72), (0.65, 0.72), (0.69, 0.75)] {
            for near in [&[][..], &[0], &[1]] {
                let cells = [
                    chart_near(&s, &b, &[0], &[], ((cut, 1.05), v)),
                    chart_near(&s, &b, &[0, 1], near, ((0.9, cut), v)),
                ];
                assert!(
                    holds((cut, 1.0), &cells),
                    "{what}, over {v:?}, {near:?} shared: {cells:?}"
                );
            }
        }
    }
}

/// **The same where the cell beside the cut is read by one ruling at its corner
/// with a section** ([`present_line_corner`]), and the strip lies along another:
/// the face between the rulings `u = 9/10` and `u = 1`, above a section that
/// falls steeply from the second's foot. The cell holds that foot, and starts a
/// few ulps inside the first ruling.
///
/// *Breaks if* the cell past the first ruling is read empty: the corner's reading
/// moves no side to a line that is not its own.
#[test]
fn a_strip_beside_a_second_ruling_is_in_one_of_the_cells_about_its_cut() {
    let (s, foot, a) = (cylinder(), 0.5, -3.6);
    let c = foot - a * 1.0_f64.cos();
    let low = c + a * 0.9_f64.cos();
    let steep = harmonic_rim(
        20,
        [3, 1],
        harmonic([0.0, c], 1.0, (a, 0.0, 0.0)),
        (0.9, 1.0),
    );
    let first = rim(30, [4, 3], Axis::U, 0.9, (0.9, 1.0), (0.9, low));
    let mut b = Boundary {
        extent: Some([(0.9, 1.0), (low, 1.0)]),
        ..ruling_corner(steep, vec![first], (0.95, 0.8))
    };
    b.vertices.insert(vertex(3), on_cyl(0.9, low));
    b.vertices.insert(vertex(4), on_cyl(0.9, 1.0));
    let cut = 0.9 + SHORT;
    for v in [(0.48, 0.52), (0.49, 0.55)] {
        let local = Local {
            edges: vec![0, 1, 2],
            vertices: vec![vertex(1)],
        };
        let piece = Piece {
            toward: None,
            folded: false,
            face: FaceKey::default(),
            surface: &s,
            whole: false,
            boundary: &b,
            u: (cut, 1.02),
            v,
            local: &local,
            ball: Ball::holding(origin(), origin()),
        };
        let got = present_chart(&piece, &[0], &[], band());
        let by_the_corner = matches!(&got, Ok(Presentation::Of(q)) if q.corner);
        let cells = [chart_near(&s, &b, &[2], &[], ((0.8, cut), v)), read(got)];
        assert!(by_the_corner, "over {v:?}: {cells:?}");
        assert!(holds((0.9, cut), &cells), "over {v:?}: {cells:?}");
    }
}
