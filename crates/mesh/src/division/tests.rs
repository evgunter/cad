//! Rows of the one division of the turn (`crate::division`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Tol};

/// The torus of ring 1 and tube `r` about `y` (its two halves meeting on
/// the circles `y = ±r`, the rims), less the box `x ∈ (c, 2)`,
/// `y ∈ (ylo, 2)`, `z ∈ (−2, 2)`.
pub(crate) fn torus_less(r: f64, c: f64, ylo: f64) -> topo::AtRestBody<f64> {
    let tol = Tol::witness();
    let torus = sweep::test_support::revolved_about_y(
        vec![(Point2::new(1.0, -r), 1.0), (Point2::new(1.0, r), 1.0)],
        sweep::Revolution::Full,
        tol,
    );
    let torus = sweep::test_support::finished("the torus", torus, tol);
    let x = sweep::test_support::finished(
        "the box",
        sweep::test_support::brick::<f64>((c, 2.0), (ylo, 2.0), (-2.0, 2.0), tol),
        tol,
    );
    let out = topo::boolean::subtract(&torus, &x, tol).unwrap();
    out.body().expect("a body is left").body.clone()
}

/// What a mesh says of itself in one line.
pub(crate) fn outcome(body: &topo::AtRestBody<f64>, delta: f64) -> String {
    match crate::tessellate(body, delta, Tol::witness()) {
        Ok(m) => {
            let tris: usize = m.patches.iter().map(|p| p.triangles.len()).sum();
            format!(
                "meshes {tris} check_mesh {:?}",
                crate::validate::check_mesh(&m)
            )
        }
        Err(e) => format!("{e:?}"),
    }
}

/// Scratch: `CELLS="r,c,ylo;..." DELTAS="1e9,..."`.
#[test]
#[ignore = "scratch: run by hand"]
fn scratch_cells() {
    let cells: Vec<(f64, f64, f64)> = std::env::var("CELLS")
        .unwrap()
        .split(';')
        .map(|p| {
            let v: Vec<f64> = p.split(',').map(|x| x.parse().unwrap()).collect();
            (v[0], v[1], v[2])
        })
        .collect();
    let deltas: Vec<f64> = std::env::var("DELTAS")
        .map(|d| d.split(',').map(|x| x.parse().unwrap()).collect())
        .unwrap_or_else(|_| vec![1e9]);
    for (r, c, ylo) in cells {
        let body = torus_less(r, c, ylo);
        for &d in &deltas {
            println!("CELL r {r} c {c} ylo {ylo} δ {d:e}: {}", outcome(&body, d));
        }
    }
}

/// Twelve edge keys and six face keys of one body: names for lines'
/// owners and sources in the unit rows.
fn keys() -> (Vec<topo::EdgeKey>, Vec<topo::FaceKey>) {
    let brick: topo::Body<f64> =
        sweep::test_support::brick((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), Tol::witness());
    (
        brick.edges().map(|(k, _)| k).collect(),
        brick.faces().map(|(k, _)| k).collect(),
    )
}

/// A fixed line at `theta`, owned by edge `e` and read on face `f`.
fn fixed(theta: f64, e: topo::EdgeKey, f: topo::FaceKey) -> super::Fixed {
    super::Fixed {
        theta,
        source: (f, theta),
        owner: e,
    }
}

/// The angles of `lines`' fixed lines and of its division points, each
/// ascending.
fn read(lines: &super::Lines) -> (Vec<f64>, Vec<usize>) {
    (
        lines
            .lines
            .iter()
            .filter(|l| l.point.is_none())
            .map(|l| l.theta)
            .collect(),
        lines
            .lines
            .iter()
            .filter_map(|l| l.point.map(|p| p.k))
            .collect(),
    )
}

/// **`LINE_MERGE`, both sides.** At eight points a turn and no rounding
/// to speak of: two rims' ends within `LINE_MERGE` of a step are one
/// line, at the lesser; a hair past it they are two. A division point
/// within it of an end is not laid; a hair past it, it is.
#[test]
fn two_lines_within_line_merge_of_a_step_are_one_and_past_it_two() {
    let (e, f) = keys();
    let step = super::TAU / 8.0;
    let at = super::LINE_MERGE * step;
    let past = at * (1.0 + 1.0 / 64.0);
    let end = 1.0;
    let none = super::Declined::new();
    let one = super::lines_at(
        8,
        0.0,
        &[fixed(end, e[0], f[0]), fixed(end + at, e[1], f[1])],
        f[0],
        &none,
    );
    assert_eq!(
        read(&one).0,
        [end],
        "within LINE_MERGE of a step: one line, at the lesser"
    );
    let two = super::lines_at(
        8,
        0.0,
        &[fixed(end, e[0], f[0]), fixed(end + past, e[1], f[1])],
        f[0],
        &none,
    );
    assert_eq!(read(&two).0, [end, end + past], "past it: two lines");
    let k1 = step;
    let dropped = super::lines_at(8, 0.0, &[fixed(k1 - at, e[0], f[0])], f[0], &none);
    assert_eq!(
        read(&dropped).1,
        [0, 2, 3, 4, 5, 6, 7],
        "a division point within it of an end is not laid"
    );
    let laid = super::lines_at(8, 0.0, &[fixed(k1 - past, e[0], f[0])], f[0], &none);
    assert_eq!(
        read(&laid).1,
        [0, 1, 2, 3, 4, 5, 6, 7],
        "past it, it is laid"
    );
}

/// **`LINE_RESOLUTION`, both sides.** On a rim of radius 10⁻³ a
/// million metres out, `LINE_RESOLUTION` rounding allowances are far
/// more than `LINE_MERGE` of a step: two ends that far apart in space
/// are one line, and a hair farther two.
#[test]
fn two_lines_within_line_resolution_allowances_in_space_are_one_and_past_it_two() {
    let (e, f) = keys();
    let resolution = super::resolution(1e6, 1e-3);
    let step = super::TAU / 8.0;
    assert!(
        resolution > 1e3 * super::LINE_MERGE * step,
        "the row reads the resolution, not the fraction: {resolution:e}"
    );
    assert_eq!(
        resolution,
        super::LINE_RESOLUTION * crate::cert::rounding_allowance(1e6) / 1e-3,
        "in angle on the least rim radius"
    );
    let none = super::Declined::new();
    let end = 1.0;
    let one = super::lines_at(
        8,
        resolution,
        &[fixed(end, e[0], f[0]), fixed(end + resolution, e[1], f[1])],
        f[0],
        &none,
    );
    assert_eq!(
        read(&one).0,
        [end],
        "within LINE_RESOLUTION allowances: one line"
    );
    let past = resolution * (1.0 + 1.0 / 64.0);
    let two = super::lines_at(
        8,
        resolution,
        &[fixed(end, e[0], f[0]), fixed(end + past, e[1], f[1])],
        f[0],
        &none,
    );
    assert_eq!(read(&two).0, [end, end + past], "past them: two lines");
}

/// **A cluster is read from past the widest gap**, so ends either side
/// of the run's zero angle are one line, at the lesser in that reading:
/// the one just below a whole turn.
#[test]
fn ends_either_side_of_the_turns_start_are_one_line_at_the_lesser_in_the_reading() {
    let (e, f) = keys();
    let tiny = 1e-9;
    let lines = super::lines_at(
        8,
        0.0,
        &[
            fixed(super::TAU - tiny, e[0], f[0]),
            fixed(tiny, e[1], f[1]),
            fixed(2.0, e[2], f[2]),
        ],
        f[0],
        &super::Declined::new(),
    );
    assert_eq!(
        read(&lines).0,
        [2.0, super::TAU - tiny],
        "two lines, one at 2π − 10⁻⁹"
    );
    let both = lines
        .lines
        .iter()
        .find(|l| l.theta == super::TAU - tiny)
        .unwrap();
    assert_eq!(both.owners.len(), 2, "owned by both rims");
    assert_eq!(
        read(&lines).1,
        [1, 2, 3, 4, 5, 6, 7],
        "the zero point is the merged line"
    );
}

/// **A declined division point is not laid**, and the run's others are.
#[test]
fn a_declined_division_point_is_laid_on_no_line() {
    let (_, f) = keys();
    let declined: super::Declined = [super::DivisionPoint { run: f[0], k: 3 }].into();
    let lines = super::lines_at(8, 0.0, &[], f[0], &declined);
    assert_eq!(read(&lines).1, [0, 1, 2, 4, 5, 6, 7]);
}

/// **The lines read no order of their points**: the same lines, bit for
/// bit, from the fixed points met in every rotation and reversed.
#[test]
fn the_lines_read_no_order_of_their_points() {
    let (e, f) = keys();
    let step = super::TAU / 8.0;
    let pts: Vec<super::Fixed> = [
        0.3,
        0.3 + 0.5 * super::LINE_MERGE * step,
        2.0,
        step,
        6.0,
        6.2830,
    ]
    .iter()
    .enumerate()
    .map(|(i, &t)| fixed(t, e[i], f[i % f.len()]))
    .collect();
    let none = super::Declined::new();
    let first = super::lines_at(8, 0.0, &pts, f[0], &none).lines;
    for k in 0..pts.len() {
        let mut turned = pts.clone();
        turned.rotate_left(k);
        assert_eq!(
            super::lines_at(8, 0.0, &turned, f[0], &none).lines,
            first,
            "rotated by {k}"
        );
        turned.reverse();
        assert_eq!(
            super::lines_at(8, 0.0, &turned, f[0], &none).lines,
            first,
            "rotated by {k}, reversed"
        );
    }
}
