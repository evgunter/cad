//! **The quadric between two spline walls** ([`super`]): graphs over the
//! tangent plane of their edge, `z = f(x, y)` for `x ≥ 0` beside the edge
//! `x = 0`, whose relative curvature, opening and edge are written down.

use geom_core::spline::{KnotVector, Knots};
use geom_core::test_support::fixture_lever;
use geom_core::{Affine3, Interval, Lever, Point3, Real as _, Sign, Vec3};

use super::super::margin_rows::{along, band, iv0, key};
use super::super::{
    Along, Ball, Boundary, Cache, ChartCurve, Curved, EndRead, FaceKey, Form, Harmonic, Local, Map,
    Piece, Presentation, Presented, Rim, Side, Surface, Unpresented, Use, VertexKey, Zero, at,
    between_splines, closing_crease, mid, second_order_edge,
};
use super::{Beside, JetFrame, Quadric, SplineRect, parted, parted_at};

/// `f`'s coefficients: `f = Σ c[i][j]·xⁱ·yʲ`.
pub(in crate::injective) type Height = [[f64; 4]; 4];

/// `κ·x²/2`, a wall of curvature `κ` across the edge.
pub(in crate::injective) fn bent(kappa: f64) -> Height {
    let mut c = [[0.0; 4]; 4];
    c[2][0] = kappa / 2.0;
    c
}

/// `c` with `value` added to the coefficient of `xⁱ·yʲ`.
pub(in crate::injective) fn with(mut c: Height, (i, j): (usize, usize), value: f64) -> Height {
    c[i][j] += value;
    c
}

/// The pose every wall is read in: as written, and turned and moved.
pub(in crate::injective) fn poses() -> [Affine3<f64>; 2] {
    let axis = Vec3::new(2.0 / 7.0, 3.0 / 7.0, 6.0 / 7.0);
    [
        Affine3::identity(),
        Affine3::rotation_about_axis(Point3::new(0.3, -0.2, 0.1), axis, 0.7),
    ]
}

fn knots(values: Vec<f64>, degree: usize) -> Knots<Interval> {
    Knots::from(KnotVector::clamped(values, degree).unwrap()).fixture_at(Interval::from_f64)
}

/// **The graph of `c` over the unit square as a bicubic patch**, exact but
/// for the control points' rounding: a power's Bernstein coefficients of
/// degree 3 are `C(k, i)/C(3, i)`.
pub(in crate::injective) fn wall(c: &Height, pose: &Affine3<f64>) -> Surface<Interval> {
    wall_within(c, pose, 0.0)
}

/// [`wall`], each control point's coordinate known to within `loose`.
fn wall_within(c: &Height, pose: &Affine3<f64>, loose: f64) -> Surface<Interval> {
    patch(c, 1.0, Side::XLo, pose, loose)
}

/// [`wall_within`] over `x ∈ [0, speed]`, its chart running across the edge
/// at `speed` metres a unit, and the edge on its side `edge`.
pub(in crate::injective) fn patch(
    c: &Height,
    speed: f64,
    edge: Side,
    pose: &Affine3<f64>,
    loose: f64,
) -> Surface<Interval> {
    let bernstein = |i: usize, k: usize| -> f64 {
        const CHOOSE: [[f64; 4]; 4] = [
            [1.0, 0.0, 0.0, 0.0],
            [1.0, 1.0, 0.0, 0.0],
            [1.0, 2.0, 1.0, 0.0],
            [1.0, 3.0, 3.0, 1.0],
        ];
        CHOOSE[k][i] / CHOOSE[3][i]
    };
    let third = [0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0];
    let mut points = Vec::new();
    for p in 0..4 {
        for q in 0..4 {
            // The control's place across the edge, and along it.
            let (k, l) = match edge {
                Side::XLo => (p, q),
                Side::XHi => (3 - p, q),
                Side::YLo => (q, p),
                Side::YHi => (3 - q, p),
            };
            let z: f64 = (0..4u8)
                .flat_map(|i| (0..4).map(move |j| (i, j)))
                .map(|(i, j)| {
                    let across = speed.powi(i32::from(i)) * bernstein(usize::from(i), k);
                    c[usize::from(i)][j] * across * bernstein(j, l)
                })
                .sum();
            points.push(
                pose.transform_point(Point3::new(speed * third[k], third[l], z))
                    .map(|w| Interval::from_bounds(w - loose, w + loose)),
            );
        }
    }
    net(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3, points)
}

/// **The curve `(x(w), z(w))`, by its powers' coefficients, swept along
/// `y`** over `[0, 1]`: a wall whose chart's `w` is not its `x`.
fn swept(x: [f64; 4], z: [f64; 4], pose: &Affine3<f64>) -> Surface<Interval> {
    // The Bernstein coefficients of `Σ cₖ·wᵏ`, of degree 3.
    let bezier = |c: [f64; 4]| {
        let [c0, c1, c2, c3] = c;
        [
            c0,
            c0 + c1 / 3.0,
            c0 + (2.0 * c1 + c2) / 3.0,
            c0 + c1 + c2 + c3,
        ]
    };
    let third = [0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0];
    let points = bezier(x)
        .into_iter()
        .zip(bezier(z))
        .flat_map(|(x, z)| third.map(|y| pose.transform_point(Point3::new(x, y, z)).map(at)))
        .collect();
    net(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3, points)
}

/// A spline surface of `u` knots `u`, bicubic in `v` over `[0, 1]`.
pub(in crate::injective) fn net(
    u: Vec<f64>,
    degree: usize,
    points: Vec<Point3<Interval>>,
) -> Surface<Interval> {
    let weights = vec![at(1.0); points.len()];
    let v = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
    Surface::Nurbs(std::sync::Arc::new(
        geom::NurbsSurface::new(knots(u, degree), knots(v, 3), points, weights).unwrap(),
    ))
}

/// `surface` over `x × y`, its side `x.0` on the edge.
fn piece(surface: &Surface<Interval>, x: (f64, f64), y: (f64, f64)) -> Presented<'_> {
    beside(surface, Side::XLo, (x, y))
}

/// `surface` over the rectangle `r`, its side `edge` on the edge.
fn beside(surface: &Surface<Interval>, edge: Side, r: SplineRect) -> Presented<'_> {
    Presented {
        surface,
        map: Map::Chart,
        x: r.0,
        y: r.1,
        zero: Zero::Side(edge, along(1)),
        corner: false,
        cache: Cache::default(),
        origin: None,
    }
}

/// A face met on its side `x.0`.
fn at_x_lo<'p, 'a>(p: &'p Presented<'a>) -> Beside<'p, 'a> {
    Beside { p, side: Side::XLo }
}

/// The cell `depth` deep beside the stretch `y` of the side `edge`.
fn cell(edge: Side, depth: f64, y: (f64, f64)) -> SplineRect {
    match edge {
        Side::XLo => ((0.0, depth), y),
        Side::XHi => ((1.0 - depth, 1.0), y),
        Side::YLo => (y, (0.0, depth)),
        Side::YHi => (y, (1.0 - depth, 1.0)),
    }
}

fn run() -> Lever<Interval> {
    fixture_lever(iv0(1.0))
}

/// The two walls read over cells `x ≤ depth` beside the stretch `y`.
fn read(a: &Height, b: &Height, depth: f64, y: (f64, f64)) -> [EndRead; 2] {
    poses().map(|pose| {
        let (sa, sb) = (wall(a, &pose), wall(b, &pose));
        let (pa, pb) = (piece(&sa, (0.0, depth), y), piece(&sb, (0.0, depth), y));
        let side = |p| Beside { p, side: Side::XLo };
        parted(side(&pa), side(&pb), run(), band())
    })
}

const WHOLE: (f64, f64) = (0.0, 1.0);

/// **Two walls closing to a cusp are parted**, whichever bends more and to
/// whichever side of their tangent plane both bend: curvatures 1 and ½ (the
/// lune's), and one of them flat. Red if a face is asked to bend away from
/// the tangent plane and not from `ψ`.
#[test]
fn two_walls_at_a_cusp_are_parted_by_the_quadric_between_them() {
    for (a, b) in [
        (1.0, 0.5),
        (0.5, 1.0),
        (-1.0, -0.5),
        (0.0, 1.0),
        (1.0, -1.0),
    ] {
        assert_eq!(
            read(&bent(a), &bent(b), 1.0, WHOLE),
            [EndRead::Parted; 2],
            "curvatures {a} and {b}"
        );
    }
}

/// **Walls known to within a box are parted as their members are**, as an
/// `Interval` body's are read: the lune's, each control point a box a
/// thousandth of ε wide. Known to within a tenth of their size they hold no
/// common point of the edge within ε, and are not. Red if the edge's own
/// width is not read.
#[test]
fn walls_known_to_within_a_box_are_parted_by_what_the_box_leaves_decided() {
    let zero = band().zero();
    for (loose, want) in [(1e-3 * zero, EndRead::Parted), (0.1, EndRead::Undecided)] {
        for pose in poses() {
            let walls = [1.0, 0.5].map(|k| wall_within(&bent(k), &pose, loose));
            let [a, b] = walls.each_ref().map(|s| piece(s, (0.0, 0.5), WHOLE));
            let side = |p| Beside { p, side: Side::XLo };
            assert_eq!(
                parted(side(&a), side(&b), run(), band()),
                want,
                "within {loose:e}"
            );
        }
    }
}

/// **Two stretches of the edge that overlap or touch are read at a point of
/// both**, each wall on its own cell: on a straight edge, and on one curved
/// as `(y − ½)²/2`, whose stretches' middles, `10⁻³` apart, stand `5·10⁻⁷`
/// off one paraboloid. Red if each side is read at a point of its own
/// (under `ε = 10⁻⁶`, which concedes that height).
#[test]
fn the_separator_is_chosen_at_a_point_both_cells_hold() {
    let pose = &poses()[1];
    let curved = |c| with(with(with(c, (0, 0), 0.125), (0, 1), -0.5), (0, 2), 0.5);
    let wide = [
        ((0.0, 0.5), (0.5, 1.0)),
        ((0.0, 0.6), (0.4, 1.0)),
        ((0.0, 1.0), (0.7, 0.8)),
    ];
    let short = [((0.499, 0.5), (0.5, 0.501)), ((0.5, 0.501), (0.499, 0.5))];
    for (a, b, stretches) in [
        (bent(1.0), bent(0.5), wide.as_slice()),
        (curved(bent(1.0)), curved(bent(0.5)), short.as_slice()),
    ] {
        let (sa, sb) = (wall(&a, pose), wall(&b, pose));
        for &(ya, yb) in stretches {
            let (pa, pb) = (piece(&sa, (0.0, 0.1), ya), piece(&sb, (0.0, 0.1), yb));
            let side = |p| Beside { p, side: Side::XLo };
            assert_eq!(
                parted(side(&pa), side(&pb), run(), band()),
                EndRead::Parted,
                "stretches {ya:?} and {yb:?}"
            );
        }
    }
}

/// **Two walls of one curvature refuse at once**: they part at order three
/// (`x³`) or not at all, which this arm does not read at any depth. Red if
/// the point's own reading is not asked first (`Undecided`, which splits to
/// the pair budget).
#[test]
fn walls_of_one_curvature_are_read_at_no_depth() {
    let a = bent(1.0);
    for (what, b) in [("order three", with(a, (3, 0), 1.0)), ("one wall", a)] {
        for depth in [1.0, 1e-3] {
            assert_eq!(read(&a, &b, depth, WHOLE), [EndRead::Never; 2], "{what}");
        }
    }
}

/// **A relative curvature is held past the band at tier 3's run**: each
/// face bends `Δκ/2` off `ψ`, its sagitta at the unit run `Δκ/4`. Red if
/// the sign alone is asked.
#[test]
fn a_relative_curvature_in_the_band_is_read_at_no_depth() {
    let a = bent(1.0);
    let escalate = band().escalate();
    for (share, want) in [(0.9, EndRead::Never), (1.1, EndRead::Parted)] {
        let b = bent(1.0 + 4.0 * share * escalate);
        assert_eq!(read(&a, &b, 1e-6, WHOLE), [want; 2], "{share} of the band");
    }
}

/// **The curvature compared is the surface's, and not the chart's**: the
/// row above with each wall's chart crossing the edge at half a metre a
/// unit, and at two; and walls of curvature 10, whose slope a tenth of a
/// metre out takes the relative curvature there to under a half of what it
/// is at the edge, into the band. Red if the bend is not divided by the
/// chart's speed squared, or by the separator's gradient.
#[test]
fn a_relative_curvature_is_read_per_metre_square_to_the_separator() {
    let escalate = band().escalate();
    for pose in poses() {
        let of = |a: &Height, b: &Height, [p, q]: [f64; 2], depth: f64| {
            let (sa, sb) = (
                patch(a, p, Side::XLo, &pose, 0.0),
                patch(b, q, Side::XLo, &pose, 0.0),
            );
            let (pa, pb) = (
                piece(&sa, (0.0, depth), WHOLE),
                piece(&sb, (0.0, depth), WHOLE),
            );
            let side = |p| Beside { p, side: Side::XLo };
            parted(side(&pa), side(&pb), run(), band())
        };
        for speeds in [[0.5, 0.5], [2.0, 2.0], [0.5, 2.0]] {
            for (share, want) in [(0.9, EndRead::Never), (1.1, EndRead::Parted)] {
                let b = bent(1.0 + 4.0 * share * escalate);
                assert_eq!(
                    of(&bent(1.0), &b, speeds, 1e-6),
                    want,
                    "{share} of the band, at speeds {speeds:?}"
                );
            }
        }
        let (a, b) = (bent(10.0), bent(10.0 + 4.0 * 2.4 * escalate));
        assert_eq!(of(&a, &b, [1.0; 2], 0.1), EndRead::Undecided, "steep");
        assert_eq!(of(&a, &b, [1.0; 2], 1e-3), EndRead::Parted, "beside");
    }
}

/// **The edge may be any side of either face's rectangle**: the lune's
/// walls, and two of one curvature, each side against each. Red if the axis
/// across the edge is taken for the chart's first.
#[test]
fn the_edge_is_read_on_any_side_of_either_rectangle() {
    let sides = [Side::XLo, Side::XHi, Side::YLo, Side::YHi];
    let pose = &poses()[1];
    for (kappa, want) in [(0.5, EndRead::Parted), (1.0, EndRead::Never)] {
        for ex in sides {
            for ey in sides {
                let (sa, sb) = (
                    patch(&bent(1.0), 1.0, ex, pose, 0.0),
                    patch(&bent(kappa), 1.0, ey, pose, 0.0),
                );
                let pa = beside(&sa, ex, cell(ex, 0.5, (0.0, 0.6)));
                let pb = beside(&sb, ey, cell(ey, 0.5, (0.4, 1.0)));
                let (x, y) = (Beside { p: &pa, side: ex }, Beside { p: &pb, side: ey });
                assert_eq!(
                    parted(x, y, run(), band()),
                    want,
                    "curvatures 1 and {kappa}, on {ex:?} and {ey:?}"
                );
            }
        }
    }
}

/// **Walls that cross off the edge are never parted over a cell that holds
/// the crossing**: `x²/2` and `x² − x³` meet again at `x = ½`. The second
/// bends off the quadric between them up to `x = 1/12`, and short of that
/// they are parted. Red if the bend is read at the edge and not
/// over the whole cell.
#[test]
fn walls_that_cross_off_the_edge_are_parted_only_short_of_the_crossing() {
    let (a, b) = (bent(1.0), with(bent(2.0), (3, 0), -1.0));
    assert_eq!(read(&a, &b, 1.0, WHOLE), [EndRead::Undecided; 2]);
    assert_eq!(read(&a, &b, 0.51, WHOLE), [EndRead::Undecided; 2]);
    assert_eq!(read(&a, &b, 0.05, WHOLE), [EndRead::Parted; 2]);
}

/// **Walls that change sides along the edge are never parted where they
/// do**: a flat wall and `x²·(y − ½)`, which cross at `y = ½`. The cell
/// whose middle is the crossing refuses at once, one that holds it aside is
/// left to a smaller cell, and beside it they are parted. Red if the bend
/// is read at one point of the edge.
#[test]
fn walls_that_change_sides_along_the_edge_are_parted_only_beside_the_change() {
    let (a, b) = (bent(0.0), with(with(bent(0.0), (2, 1), 1.0), (2, 0), -0.5));
    assert_eq!(read(&a, &b, 1e-2, WHOLE), [EndRead::Never; 2]);
    assert_eq!(read(&a, &b, 1e-2, (0.4, 1.0)), [EndRead::Undecided; 2]);
    assert_eq!(read(&a, &b, 1e-2, (0.7, 1.0)), [EndRead::Parted; 2]);
    assert_eq!(read(&a, &b, 1e-2, (0.0, 0.3)), [EndRead::Parted; 2]);
}

/// **Both faces on one side of a separator are not parted by it**: the
/// lune's walls under a paraboloid flatter than both, off which each bends
/// strictly up. The quadric between them parts them. Red if one sign each
/// is asked and not opposite ones.
#[test]
fn a_separator_both_walls_bend_off_to_one_side_parts_nothing() {
    for pose in poses() {
        let (sa, sb) = (wall(&bent(1.0), &pose), wall(&bent(0.5), &pose));
        let (pa, pb) = (piece(&sa, (0.0, 1.0), WHOLE), piece(&sb, (0.0, 1.0), WHOLE));
        let (x, y) = (
            Beside {
                p: &pa,
                side: Side::XLo,
            },
            Beside {
                p: &pb,
                side: Side::XLo,
            },
        );
        let psi = Quadric::between(x, 0.5, y, 0.5).expect("a quadric between them");
        let parts = |psi: Quadric| {
            let r = ((0.0, 1.0), WHOLE);
            psi.parts((x, r), (y, r), [0.5; 2], run(), band())
        };
        assert!(parts(psi), "midway");
        let low = Quadric { bb: at(0.0), ..psi };
        let sides = [x, y].map(|f| {
            let off = low.off((f, ((0.0, 1.0), WHOLE)), 0.5, run(), band());
            off.map(|off| off.side)
        });
        assert!(
            sides[0].is_some_and(|s| s != Sign::Zero) && sides[0] == sides[1],
            "each reads one strict side, the same: {sides:?}"
        );
        assert!(!parts(low), "flatter than both");
    }
}

/// **The two depths together are conceded within ε and not past it**: the
/// second wall leaves the edge toward the first at slope `s`, and crosses
/// it. The common normal halves the slope, so each face leaves `ψ` at `s/2`
/// against its bend of `¼`, for a depth of `(s/2)²/(2·¼) = s²/2` each and
/// `s²` together. At 0.55 ε each they are not parted. Red if the depth is not
/// read, is held within ε on each face, is read off the whole cell's rate, or
/// is off by the halving.
#[test]
fn the_depth_of_a_rate_is_conceded_within_eps_and_not_past_it() {
    let zero = band().zero();
    for (each, want) in [
        (0.45, EndRead::Parted),
        (0.4995, EndRead::Parted),
        (0.5005, EndRead::Never),
        (0.55, EndRead::Never),
    ] {
        let b = with(bent(0.5), (1, 0), (2.0 * each * zero).sqrt());
        assert_eq!(
            read(&bent(1.0), &b, 0.1, WHOLE),
            [want; 2],
            "a depth of {each} ε each"
        );
    }
}

/// **A rate toward the bend concedes nothing**: the same walls opening the
/// other way, by a slope of 0.1, whose square is far past ε, and against the
/// bend by the same slope, which is not parted; the edge on each side of the
/// rectangle. Red if the depth reads the rate by its size, or by its sign
/// along the chart and not into the cell.
#[test]
fn a_rate_toward_the_bend_is_no_depth() {
    let pose = &poses()[1];
    for (slope, want) in [(-0.1, EndRead::Parted), (0.1, EndRead::Never)] {
        for edge in [Side::XLo, Side::XHi, Side::YLo, Side::YHi] {
            let (sa, sb) = (
                patch(&bent(1.0), 1.0, edge, pose, 0.0),
                patch(&with(bent(0.5), (1, 0), slope), 1.0, edge, pose, 0.0),
            );
            let r = cell(edge, 0.1, WHOLE);
            let (pa, pb) = (beside(&sa, edge, r), beside(&sb, edge, r));
            let side = |p| Beside { p, side: edge };
            assert_eq!(
                parted(side(&pa), side(&pb), run(), band()),
                want,
                "slope {slope} on {edge:?}"
            );
        }
    }
}

/// **The pair has one ε, however the two faces share it**, for the depths
/// and, apart from them, for the edge's heights: the lune's walls against
/// the quadric between them, each then tilted by the slope of its depth
/// (`2r²`) and lifted by its height. Parted at 0.45 ε each, and with one
/// face taking 0.95 ε; not at 0.55 ε each. Red if either is held within ε on
/// each face, or the two are summed together.
#[test]
fn a_pair_is_conceded_one_eps_however_its_faces_share_it() {
    let zero = band().zero();
    let (each, past, one) = ([0.45, 0.45], [0.55, 0.55], [0.0, 0.95]);
    let none = [0.0, 0.0];
    for pose in poses() {
        let lune = [1.0, 0.5];
        let [a, b] = lune.map(|k| wall(&bent(k), &pose));
        let r = ((0.0, 0.1), WHOLE);
        let (pa, pb) = (piece(&a, r.0, r.1), piece(&b, r.0, r.1));
        let psi =
            Quadric::between(at_x_lo(&pa), 0.5, at_x_lo(&pb), 0.5).expect("a quadric between");
        for (depths, heights, want) in [
            (none, none, true),
            (each, none, true),
            (past, none, false),
            (one, none, true),
            (none, each, true),
            (none, past, false),
            (none, one, true),
            (one, one, true),
        ] {
            for swapped in [false, true] {
                let share = |of: [f64; 2], i: usize| of[if swapped { 1 - i } else { i }] * zero;
                let walls = [0, 1].map(|i| {
                    // Each against its bend off `ψ`: the first bends up.
                    let against = if i == 0 { -1.0 } else { 1.0 };
                    let tilted = with(
                        bent(lune[i]),
                        (1, 0),
                        against * (share(depths, i) / 2.0).sqrt(),
                    );
                    wall(&with(tilted, (0, 0), against * share(heights, i)), &pose)
                });
                let [qa, qb] = walls.each_ref().map(|s| piece(s, r.0, r.1));
                assert_eq!(
                    psi.parts(
                        (at_x_lo(&qa), r),
                        (at_x_lo(&qb), r),
                        [0.5; 2],
                        run(),
                        band()
                    ),
                    want,
                    "depths {depths:?} and heights {heights:?} of ε, swapped {swapped}"
                );
            }
        }
    }
}

/// **The depth is read off the least bend of the cell**: the second wall
/// opens at slope `s` and carries `x³`, so its bend off `ψ` falls from `¼` at
/// the edge to `⅛` at the cell's far side. The depths are `s²/2` and `s²`,
/// and 1.2 ε together, where the bend at the edge would give 0.8 ε. A cell
/// that ends nearer the edge is parted. Red if the greatest bend is read.
#[test]
fn the_depth_is_read_off_the_least_bend() {
    let slope = (0.8 * band().zero()).sqrt();
    let b = with(with(bent(0.5), (3, 0), 0.125 / 0.6), (1, 0), slope);
    assert_eq!(read(&bent(1.0), &b, 0.1, WHOLE), [EndRead::Undecided; 2]);
    assert_eq!(read(&bent(1.0), &b, 0.01, WHOLE), [EndRead::Parted; 2]);
}

/// **The rate is read along the whole stretch**: the second wall turns
/// about the edge as `s·x·(y − ½)`, at no slope at the middle and `s/2` at
/// the ends, half of it off `ψ` on each face, so the depths are `s²/4`
/// together: 1.3 ε, and a quarter of it over the middle half. Red if the
/// rate is read at the stretch's middle alone.
#[test]
fn a_rate_that_grows_along_the_edge_is_read_at_its_ends() {
    let s = 2.0 * (1.3 * band().zero()).sqrt();
    let b = with(with(bent(0.5), (1, 1), s), (1, 0), -s / 2.0);
    assert_eq!(read(&bent(1.0), &b, 0.1, WHOLE), [EndRead::Undecided; 2]);
    assert_eq!(
        read(&bent(1.0), &b, 0.1, (0.25, 0.75)),
        [EndRead::Parted; 2]
    );
}

/// **A curved edge's height off the quadric is held within ε**: both walls
/// carry `c·y³`, whose third order the quadric does not follow, so at the
/// ends of a stretch `2h` long the edge stands `c·h³` off it, and is read
/// within three times that on each face. Past ε the cell is left to a
/// smaller one, which reads less. Red if the edge's height is not read, or
/// is read at one point.
#[test]
fn a_curved_edge_off_the_quadric_past_eps_is_left_to_a_smaller_cell() {
    let zero = band().zero();
    let walls = |c: f64| (with(bent(1.0), (0, 3), c), with(bent(0.5), (0, 3), c));
    // 0.501 ε at the ends on each face.
    let (a, b) = walls(8.0 * 0.501 * zero);
    assert_eq!(read(&a, &b, 0.1, WHOLE), [EndRead::Undecided; 2], "past ε");
    assert_eq!(
        read(&a, &b, 0.1, (0.4, 0.6)),
        [EndRead::Parted; 2],
        "shorter"
    );
    let (a, b) = walls(0.1 * zero);
    assert_eq!(read(&a, &b, 0.1, WHOLE), [EndRead::Parted; 2], "within ε");
}

/// **A height is read over a stretch the separator was not chosen in the
/// middle of**: the walls of the row above, one along the whole edge and one
/// beside its start alone, so `ψ` is chosen at `y = 0.01` and the first
/// wall's edge stands `0.97·c` off it at its far end. Not parted at
/// `c = 1.1 ε`; parted at 0.7 ε. Red if the height's rate along the edge at
/// the stretch's middle is left out.
#[test]
fn an_edges_height_is_read_from_where_the_separator_was_chosen() {
    let zero = band().zero();
    for (c, want) in [(1.1, EndRead::Undecided), (0.7, EndRead::Parted)] {
        for pose in poses() {
            let of = |k| wall(&with(bent(k), (0, 3), c * zero), &pose);
            let (sa, sb) = (of(1.0), of(0.5));
            let pa = piece(&sa, (0.0, 0.1), WHOLE);
            let pb = piece(&sb, (0.0, 0.1), (0.0, 0.02));
            let side = |p| Beside { p, side: Side::XLo };
            assert_eq!(
                parted(side(&pa), side(&pb), run(), band()),
                want,
                "c = {c} ε"
            );
        }
    }
}

/// **`ψ`'s value, rate, second derivative and gradient are one function's**,
/// at a quadric whose three coefficients differ: the value is zero on the
/// paraboloid; the rate is half the value's difference across a point, and
/// the second derivative the second difference, both exact on a quadric;
/// and along a path that turns, the second derivative takes the rate along
/// the turn too. Red if the value drops its cross term, or the second
/// derivative the gradient's own turn.
#[test]
fn the_quadrics_value_and_derivatives_are_one_functions() {
    let world = JetFrame::about(
        Point3::origin(),
        Vec3::new(0.0, 0.0, 1.0),
        Vec3::new(1.0, 0.0, 0.0),
    );
    let psi = Quadric {
        frame: world,
        tt: at(0.7),
        tb: at(-0.4),
        bb: at(1.3),
    };
    let v3 = |x: f64, y: f64, z: f64| Vec3::new(at(x), at(y), at(z));
    let is = |read: Interval, want: f64, what: &str| {
        assert!(
            (mid(read) - want).abs() < 1e-12,
            "{what}: {read:?}, not {want}"
        );
    };
    let (x, y): (f64, f64) = (0.3, -0.5);
    let on = 0.5 * (0.7 * x * x - 0.8 * x * y + 1.3 * y * y);
    is(psi.value(v3(x, y, on)), 0.0, "on the paraboloid");
    is(psi.value(v3(x, y, on + 0.25)), 0.25, "a height along n");
    let (w, v, a) = (v3(x, y, 0.1), v3(0.2, 0.6, -0.3), v3(-0.9, 0.4, 0.5));
    let value = |w| mid(psi.value(w));
    is(
        psi.rate(w, v),
        (value(w + v) - value(w - v)) / 2.0,
        "the rate",
    );
    let twice = value(w + v) + value(w - v) - 2.0 * value(w);
    let zero = v3(0.0, 0.0, 0.0);
    is(psi.second(w, (v, v), zero), twice, "along a line");
    let turned = twice + (value(w + a) - value(w - a)) / 2.0;
    is(psi.second(w, (v, v), a), turned, "along a path that turns");
    let axes = [v3(1.0, 0.0, 0.0), v3(0.0, 1.0, 0.0), v3(0.0, 0.0, 1.0)];
    let norm = axes
        .map(|e| mid(psi.rate(w, e)).powi(2))
        .iter()
        .sum::<f64>();
    is(psi.gradient_norm(w), norm.sqrt(), "the gradient");
}

/// A wall flat to `x = ½`, then up at slope 1, creased there.
fn creased_across() -> Surface<Interval> {
    // x over the row, and z: flat to ½, then up at slope 1, across the
    // other wall's x²/2.
    let row = [(0.0, 0.0), (0.25, 0.0), (0.5, 0.0), (0.75, 0.5), (1.0, 1.0)];
    let third = [0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0];
    let points = row
        .iter()
        .flat_map(|&(x, z)| third.map(|y| Point3::new(x, y, z).map(at)))
        .collect();
    net(vec![0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0], 2, points)
}

/// **A crease in the cell but off the edge is left to a smaller cell**: a
/// wall of two straight pieces, creased at `x = ½` up across a wall that
/// bends up from it. Each piece's second derivative is a certified zero, so
/// the bend off `ψ` reads one strict sign across the crease while the walls
/// cross past it. The cell that ends on the crease is parted. Red if the
/// knots are not asked, or are asked of the whole surface.
#[test]
fn a_cell_with_a_crease_off_the_edge_is_left_to_a_smaller_one() {
    let creased = creased_across();
    let smooth = wall(&bent(1.0), &Affine3::identity());
    let read = |depth: f64| {
        let (pa, pb) = (
            piece(&creased, (0.0, depth), WHOLE),
            piece(&smooth, (0.0, depth), WHOLE),
        );
        let side = |p| Beside { p, side: Side::XLo };
        let (x, y) = (side(&pa), side(&pb));
        let r = ((0.0, depth), WHOLE);
        let hull = Quadric::between(x, 0.5, y, 0.5)
            .is_some_and(|psi| psi.parts((x, r), (y, r), [0.5; 2], run(), band()));
        assert!(hull, "off the hulls alone they read parted to x = {depth}");
        parted(x, y, run(), band())
    };
    assert_eq!(read(1.0), EndRead::Undecided, "across the crease");
    assert_eq!(read(0.5), EndRead::Parted, "to the crease");
}

/// **A crease across the edge is left to a cut on its line**: both walls
/// follow an edge flat to `y = ½` and rising at slope 1 past it. A stretch
/// across `½` is not read, wherever its middle is, and one ending there from
/// either side is parted. Red if only the knots across the edge are asked,
/// or if a crease at the separator's own point refuses at once.
#[test]
fn a_crease_across_the_edge_is_left_to_a_cut_on_it() {
    // y over the row, and the edge's height.
    let row = [
        (0.0, 0.0),
        (0.25, 0.0),
        (0.5, 0.0),
        (0.75, 0.25),
        (1.0, 0.5),
    ];
    let across = [
        (0.0, 0.0),
        (1.0 / 3.0, 0.0),
        (2.0 / 3.0, 1.0 / 3.0),
        (1.0, 1.0),
    ];
    let creased = |kappa: f64| {
        let points = row
            .iter()
            .flat_map(|&(y, z)| {
                across.map(|(x, square)| Point3::new(x, y, z + kappa / 2.0 * square).map(at))
            })
            .collect();
        net(vec![0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0], 2, points)
    };
    let (sa, sb) = (creased(1.0), creased(0.5));
    for (stretch, want) in [
        (WHOLE, EndRead::Undecided),
        ((0.0, 0.9), EndRead::Undecided),
        ((0.0, 0.5), EndRead::Parted),
        ((0.5, 1.0), EndRead::Parted),
    ] {
        let of = |s| beside(s, Side::YLo, (stretch, (0.0, 0.1)));
        let (pa, pb) = (of(&sa), of(&sb));
        let side = |p| Beside { p, side: Side::YLo };
        assert_eq!(
            parted(side(&pa), side(&pb), run(), band()),
            want,
            "over {stretch:?}"
        );
    }
}

/// **A face that ends on a crease is read by its own side of it**: a wall
/// of curvature 1 over `u ∈ [0, ½]` with the edge at `u = ½`, where its net
/// turns up at slope 1.2 and bends the other way. Beside a wall of
/// curvature ½ it is parted. Red if the net's next span is read at the edge.
#[test]
fn a_face_ending_on_a_crease_is_read_by_its_own_side() {
    let row = [
        (0.5, 0.125),
        (0.25, 0.0),
        (0.0, 0.0),
        (-0.25, 0.3),
        (-0.5, 0.3),
    ];
    let third = [0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0];
    let points = row
        .iter()
        .flat_map(|&(x, z)| third.map(|y| Point3::new(x, y, z).map(at)))
        .collect();
    let ending = net(vec![0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0], 2, points);
    let other = wall(&bent(0.5), &Affine3::identity());
    let (pa, pb) = (
        beside(&ending, Side::XHi, ((0.0, 0.5), WHOLE)),
        piece(&other, (0.0, 0.5), WHOLE),
    );
    let (x, y) = (
        Beside {
            p: &pa,
            side: Side::XHi,
        },
        Beside {
            p: &pb,
            side: Side::XLo,
        },
    );
    assert_eq!(parted(x, y, run(), band()), EndRead::Parted);
}

/// **The quadric is asked of an end, and of no other tangent edge**
/// ([`second_order_edge`]): the lune's walls, whose edge tier 3 classed a
/// cusp, are parted; under the class of a smooth edge, a crease or none they
/// are read at no depth. How often a face uses the edge is not asked: the
/// rectangle is on one side of it either way. Red if the class is not asked
/// there.
#[test]
fn the_quadric_is_asked_only_across_an_end() {
    let pose = Affine3::identity();
    let (sa, sb) = (wall(&bent(1.0), &pose), wall(&bent(0.5), &pose));
    let local = Local::default();
    let using = |uses: usize| Boundary {
        edges: vec![rim(1, 2, uses)],
        ..Boundary::default()
    };
    let (once, twice) = (using(1), using(2));
    let whole = |surface, boundary| Piece {
        toward: None,
        face: FaceKey::default(),
        surface,
        whole: false,
        boundary,
        u: (0.0, 1.0),
        v: WHOLE,
        local: &local,
        ball: Ball::holding(Point3::origin(), Point3::origin()),
    };
    let of = |s| Ok(Presentation::Of(Box::new(piece(s, (0.0, 1.0), WHOLE))));
    let (px, py) = (of(&sa), of(&sb));
    let cusp = Some(crate::EdgeClass::End(geom_brep::WedgeEnd::Cusp));
    for (class, boundary, want) in [
        (cusp, &once, EndRead::Parted),
        (cusp, &twice, EndRead::Parted),
        (Some(crate::EdgeClass::Seam), &once, EndRead::Never),
        (
            Some(crate::EdgeClass::Crease(geom_brep::Convexity::Convex)),
            &once,
            EndRead::Never,
        ),
        (None, &once, EndRead::Never),
    ] {
        let read = second_order_edge(
            &whole(&sa, boundary),
            &whole(&sb, &once),
            &px,
            &py,
            (key(1), &[(key(1), class)]),
            Some(run()),
            band(),
        );
        assert_eq!(read, want, "{class:?}");
    }
}

/// **What the arm asks the quadric of** ([`between_splines`]): an end
/// between two splines, each met along a side of its rectangle. A face that
/// is no spline, meets the edge along a curve of its chart, or is met at a
/// corner on the edge's end vertex, that vertex alone or two shared edges
/// there, is read at no depth; a corner off the edge, a cell the
/// presentation left to a smaller one, and a zero on an edge tier 3 classed
/// no end, are left to a smaller one here too. Red if a zero's edges are not
/// asked their class, which is what concedes nothing past it, or if a corner
/// splits.
#[test]
fn the_quadric_is_asked_of_an_end_between_two_splines_met_along_sides() {
    let end = crate::EdgeClass::End(geom_brep::WedgeEnd::Cusp);
    let end_vertex: VertexKey = key(1);
    let crease = crate::EdgeClass::Crease(geom_brep::Convexity::Convex);
    let (sa, sb) = (
        wall(&bent(1.0), &Affine3::identity()),
        wall(&bent(0.5), &Affine3::identity()),
    );
    let of = |s| Ok(Presentation::Of(Box::new(piece(s, (0.0, 1.0), WHOLE))));
    let asked = |(s, p): (&Surface<Interval>, _), class| {
        between_splines(
            (s, &p),
            (&sb, &of(&sb)),
            (key(1), &[end_vertex], &[(key(1), Some(class))]),
            run(),
            band(),
        )
    };
    assert_eq!(asked((&sa, of(&sa)), end), EndRead::Parted);
    assert_eq!(asked((&sa, of(&sa)), crease), EndRead::Undecided);
    let local = Err(Unpresented::Local(None));
    assert_eq!(asked((&sa, local), end), EndRead::Undecided);
    let mut curved = piece(&sa, (0.0, 1.0), WHOLE);
    curved.zero = Zero::Curve(
        Side::XLo,
        Box::new(Curved {
            form: Form::Row(ChartCurve::harmonic_for_tests(Harmonic {
                p0: [at(0.0); 2],
                pa: [at(0.1), at(0.0)],
                pb: [at(0.0), at(0.1)],
                pl: [at(0.0); 2],
            })),
            t: (0.0, 1.0),
            along: along(1),
            past: None,
            run: None,
            next: None,
        }),
    );
    let curved = Ok(Presentation::Of(Box::new(curved)));
    assert_eq!(asked((&sa, curved), end), EndRead::Never);
    let two = |a, b| Zero::Corner((Side::XLo, along(a)), (Side::YLo, along(b)));
    for (zero, want) in [
        (
            Zero::Point(Side::XLo, Side::YLo, end_vertex),
            EndRead::Never,
        ),
        (
            Zero::Point(Side::XLo, Side::YLo, key(7)),
            EndRead::Undecided,
        ),
        (two(1, 2), EndRead::Never),
        (two(2, 1), EndRead::Never),
        (two(2, 3), EndRead::Undecided),
    ] {
        let what = format!("{zero:?}");
        let mut corner = piece(&sa, (0.0, 1.0), WHOLE);
        corner.zero = zero;
        let corner = Ok(Presentation::Of(Box::new(corner)));
        assert_eq!(asked((&sa, corner), end), want, "{what}");
    }
    let floor = Surface::Plane {
        frame: geom::Frame::new(
            Point3::origin(),
            Vec3::new(at(0.0), at(0.0), at(1.0)),
            Vec3::new(at(1.0), at(0.0), at(0.0)),
        ),
    };
    assert_eq!(asked((&floor, of(&floor)), end), EndRead::Never);
}

/// The two walls over `x ≤ depth`, `y ≤ far`, read by the quadric chosen at
/// the crease's end `(0, 0)`, in each pose.
fn read_closed(a: &Height, b: &Height, depth: f64, far: f64) -> [EndRead; 2] {
    poses().map(|pose| {
        let (sa, sb) = (wall(a, &pose), wall(b, &pose));
        let cell = |s| piece(s, (0.0, depth), (0.0, far));
        let (pa, pb) = (cell(&sa), cell(&sb));
        let side = |p| Beside { p, side: Side::XLo };
        let v = pose.transform_point(Point3::origin()).map(at);
        parted_at(side(&pa), side(&pb), v, run(), band())
    })
}

/// The lune's second wall, opening from the first along the edge from
/// `(0, 0)` at the rate `opens`: the walls part by `x²/4 + opens·x·y`, a
/// crease closing to a cusp at that end.
fn opening(opens: f64) -> Height {
    with(bent(0.5), (1, 1), -opens)
}

/// **A crease that closes to a cusp is parted beside its end**, over cells a
/// tenth wide: the opening is toward the bend, and costs nothing. Red if the
/// depth reads the rate by its size.
#[test]
fn a_crease_closing_to_a_cusp_is_parted_beside_its_end() {
    for opens in [0.2, 1.0] {
        assert_eq!(
            read_closed(&bent(1.0), &opening(opens), 0.1, 0.1),
            [EndRead::Parted; 2],
            "opening at {opens}"
        );
    }
}

/// **Walls that open the wrong way cross from the crease's end on**, along
/// `x = 4ℓy` for `opens = −ℓ`, and a cell is parted only while that crossing
/// is within ε deep. Each face runs against its bend by `ℓ·h/2` at the far
/// end of a cell `h` long, so the pair's depth is `(ℓh)²`: ε at `h₀ = √ε/ℓ`.
/// Red if the depth is not read, or is read at the end alone, where the rate
/// is zero.
#[test]
fn walls_that_open_the_wrong_way_are_parted_only_while_they_cross_within_eps() {
    let leans = 0.2;
    let least = band().zero().sqrt() / leans;
    for (widths, want) in [
        (0.5, EndRead::Parted),
        (0.999, EndRead::Parted),
        (1.001, EndRead::Undecided),
        (2.0, EndRead::Undecided),
        (20.0, EndRead::Undecided),
    ] {
        let far = widths * least;
        assert_eq!(
            read_closed(&bent(1.0), &opening(-leans), far, far),
            [want; 2],
            "{widths} of the length whose depth is ε"
        );
    }
}

/// **A cell that holds a crossing off the edge is never parted**, however
/// near the crease's end it is: walls that open the right way and cross again
/// at `x₀`, half, 2 and 20 widths of a cell at the end away, by a cubic term
/// `x³/(4x₀)`. Every cell from `x₀` up to eight times as far is refused, and
/// one a tenth of the way there is parted. Red if the bend is read on the
/// edge and not over the cell.
#[test]
fn walls_that_cross_near_a_creases_end_are_never_parted_over_the_crossing() {
    const WIDTH: f64 = 2e-2;
    for widths in [0.5, 2.0, 20.0] {
        let cross = widths * WIDTH;
        let b = with(opening(0.2), (3, 0), 1.0 / (4.0 * cross));
        assert_eq!(
            read_closed(&bent(1.0), &b, 0.1 * cross, 0.1 * cross),
            [EndRead::Parted; 2],
            "short of a crossing {widths} widths out"
        );
        for reach in [1.0, 2.0, 8.0] {
            assert_eq!(
                read_closed(&bent(1.0), &b, (reach * cross).min(1.0), 0.1 * cross),
                [EndRead::Undecided; 2],
                "to {reach} times a crossing {widths} widths out"
            );
        }
    }
}

/// **The rate is read along the whole stretch**: walls that open the right
/// way at the crease's end and at the stretch's middle, and the wrong way
/// past `y = 0.04`. The rate off `ψ` is `10y² − 0.4y`, whose own rate along
/// the edge is read over the whole stretch, so the stretch is parted while
/// that keeps its sign (`y < 0.02`), and not over one that holds the turn.
/// Red if the rate is read at the end or at the middle alone, or off the
/// middle of the stretch and not its end.
#[test]
fn a_rate_against_the_bend_at_the_far_end_alone_is_not_parted() {
    let b = with(opening(0.8), (1, 2), 10.0);
    for (far, want) in [(0.015, EndRead::Parted), (0.1, EndRead::Undecided)] {
        assert_eq!(
            read_closed(&bent(1.0), &b, 0.02, far),
            [want; 2],
            "to y = {far}"
        );
    }
}

/// **A wall that turns back over its edge is read along its own chart, and
/// is not parted once it comes back**: `(w − w², 2w²(1 − w))` leaves the
/// edge, turns over at `w = ½` and meets the edge again at `w = 1`. Over the
/// first tenth it is parted from a wall that bends the other way; over the
/// whole it is not. Red if the bend is read at the edge alone.
#[test]
fn a_wall_that_turns_back_over_its_edge_is_not_parted_where_it_returns() {
    for pose in poses() {
        let curled = swept([0.0, 1.0, -1.0, 0.0], [0.0, 0.0, 2.0, -2.0], &pose);
        let other = wall(&bent(-1.0), &pose);
        let v = pose.transform_point(Point3::origin()).map(at);
        for (far, want) in [(0.1, EndRead::Parted), (1.0, EndRead::Undecided)] {
            let (pa, pb) = (
                piece(&curled, (0.0, far), WHOLE),
                piece(&other, (0.0, 0.1), WHOLE),
            );
            let side = |p| Beside { p, side: Side::XLo };
            assert_eq!(
                parted_at(side(&pa), side(&pb), v, run(), band()),
                want,
                "over w ≤ {far}"
            );
        }
    }
}

/// **The quadric is chosen at the crease's end, or nothing is read**: a
/// cell whose side stops short of it. Red if the separator is chosen at an
/// end of the side that is not the crease's.
#[test]
fn a_cell_that_stops_short_of_the_creases_end_is_not_read() {
    let pose = Affine3::identity();
    let (sa, sb) = (wall(&bent(1.0), &pose), wall(&opening(0.2), &pose));
    let cell = |s, from| piece(s, (0.0, 0.1), (from, 0.1));
    for (from, want) in [(0.0, EndRead::Parted), (0.05, EndRead::Undecided)] {
        let (pa, pb) = (cell(&sa, from), cell(&sb, from));
        let side = |p| Beside { p, side: Side::XLo };
        assert_eq!(
            parted_at(side(&pa), side(&pb), Point3::origin(), run(), band()),
            want,
            "from y = {from}"
        );
    }
}

/// Edge `n` from vertex 1 to vertex `far`, used `uses` times by its face.
fn rim(n: u64, far: u64, uses: usize) -> Rim {
    Rim {
        key: key(n),
        ends: [key(1), key(far)],
        uses: (0..uses)
            .map(|_| Use {
                plus: true,
                image: None,
                iso: None,
                curve: None,
            })
            .collect(),
        ..Rim::bare()
    }
}

/// **A closing crease's cell with a crease of the net in it is not read**:
/// the wall creased at `x = ½` of
/// [`a_cell_with_a_crease_off_the_edge_is_left_to_a_smaller_one`], from the
/// edge's end. Red if the knots are not asked here.
#[test]
fn a_closing_cell_across_a_crease_of_the_net_is_not_read() {
    let (creased, smooth) = (creased_across(), wall(&bent(1.0), &Affine3::identity()));
    for (depth, want) in [(1.0, EndRead::Undecided), (0.5, EndRead::Parted)] {
        let (pa, pb) = (
            piece(&creased, (0.0, depth), WHOLE),
            piece(&smooth, (0.0, depth), WHOLE),
        );
        assert_eq!(
            parted_at(at_x_lo(&pa), at_x_lo(&pb), Point3::origin(), run(), band()),
            want,
            "to x = {depth}"
        );
    }
}

/// **Walls the quadric does not part at the crease's end refuse at once, where
/// they are tangent there**: two of one curvature, over any cell, as no
/// smaller one reads the point otherwise. Walls that open there by an angle,
/// against their bends, are left to a smaller cell, which may read them at
/// first order: they cross four tenths out, and not before. Red if the end is
/// not asked alone, or their tangency is not.
#[test]
fn a_pair_the_creases_end_does_not_part_refuses_at_once_where_it_is_tangent() {
    for (what, b, want) in [
        ("of one curvature", bent(1.0), EndRead::Never),
        (
            "open by an angle",
            with(bent(0.5), (1, 0), 0.1),
            EndRead::Undecided,
        ),
    ] {
        for cell in [1.0, 1e-2, 1e-4] {
            assert_eq!(
                read_closed(&bent(1.0), &b, cell, cell),
                [want; 2],
                "{what}, over a cell {cell} wide"
            );
        }
    }
}

/// One of the two faces [`Crossed`] asks about.
#[derive(Clone)]
struct Beheld {
    /// How often it uses the crease.
    uses: usize,
    /// Whether its cell holds vertex 1.
    holds: bool,
    /// The edges and the vertex its side lies on.
    edges: Vec<u64>,
    vertex: Option<u64>,
    /// Whether it is a plane and no spline, or is in two pieces.
    plane: bool,
    pieces: bool,
}

/// **A closing crease and what the arm asks of it**: the crease is edge 1,
/// from vertex 1 to `to`. The first face's rims are edge 2 at vertex 1 and
/// edge 4 at vertex 2, the second's edges 3 and 5, and edge 6 is another both
/// share. Tier 3 ties the two edges of `tie` at its vertex.
#[derive(Clone)]
struct Crossed {
    to: u64,
    tie: Option<(u64, [u64; 2])>,
    classes: Vec<(u64, Option<crate::EdgeClass>)>,
    faces: [Beheld; 2],
}

impl Crossed {
    fn read(&self) -> EndRead {
        let pose = Affine3::identity();
        let floor = || Surface::Plane {
            frame: geom::Frame::new(
                Point3::origin(),
                Vec3::new(at(0.0), at(0.0), at(1.0)),
                Vec3::new(at(1.0), at(0.0), at(0.0)),
            ),
        };
        let walls = [wall(&bent(1.0), &pose), wall(&opening(0.2), &pose)];
        let surfaces: [Surface<Interval>; 2] = std::array::from_fn(|i| {
            if self.faces[i].plane {
                floor()
            } else {
                walls[i].clone()
            }
        });
        let boundaries: [Boundary; 2] = std::array::from_fn(|i| {
            let n = i as u64;
            let mut crease = rim(1, self.to, self.faces[i].uses);
            crease.ends = [key(1), key(self.to)];
            let mut far = rim(4 + n, 6 + n, 1);
            far.ends = [key(2), key(6 + n)];
            let b = Boundary {
                edges: vec![crease, rim(2 + n, 3 + n, 1), far, rim(6, 5, 1)],
                vertices: (1..=7).map(|n| (key(n), Point3::origin())).collect(),
                ..Boundary::default()
            };
            let (ray, parting) = (
                Vec3::new(at(1.0), at(0.0), at(0.0)),
                Vec3::new(at(0.0), at(0.0), at(-0.5)),
            );
            match self.tie {
                Some((v, edges)) => b.with_tie_between(key(v), edges.map(key), ray, parting),
                None => b,
            }
        });
        let locals: [Local; 2] = std::array::from_fn(|i| Local {
            vertices: self.faces[i].holds.then(|| key(1)).into_iter().collect(),
            ..Local::default()
        });
        let cells: [Piece<'_>; 2] = std::array::from_fn(|i| Piece {
            toward: None,
            face: key(1 + i as u64),
            surface: &surfaces[i],
            whole: false,
            boundary: &boundaries[i],
            u: (0.0, 0.1),
            v: (0.0, 0.1),
            local: &locals[i],
            ball: Ball::holding(Point3::origin(), Point3::origin()),
        });
        let parts: [Presentation<'_>; 2] = std::array::from_fn(|i| {
            let face = &self.faces[i];
            let part = || {
                let mut p = piece(&surfaces[i], (0.0, 0.1), (0.0, 0.1));
                p.zero = Zero::Side(
                    Side::XLo,
                    Along {
                        edges: face.edges.iter().map(|&e| key(e)).collect(),
                        vertex: face.vertex.map(key),
                        ..along(1)
                    },
                );
                Box::new(p)
            };
            if face.pieces {
                Presentation::Pair(part(), part())
            } else {
                Presentation::Of(part())
            }
        });
        let classes: Vec<_> = self.classes.iter().map(|&(e, c)| (key(e), c)).collect();
        closing_crease(
            &cells[0],
            &cells[1],
            (&parts[0], &parts[1]),
            &classes,
            Some(run()),
            band(),
        )
    }
}

/// **What a closing crease is read on** ([`closing_crease`]): two walls with
/// tier 3's tie between their rims at the vertex, stored either way round,
/// and then each thing the arm asks undone alone, on either face where it is
/// asked of both. Red for each condition dropped. That a face is a spline is
/// asked by the quadric, which has no net to read otherwise
/// ([`Beside::smooth`]): the planes here pin the answer.
#[test]
fn a_closing_crease_is_read_only_on_tier_threes_tie() {
    type Undo = fn(&mut Crossed, usize);
    const CREASE: Option<crate::EdgeClass> =
        Some(crate::EdgeClass::Crease(geom_brep::Convexity::Convex));
    let face = Beheld {
        uses: 1,
        holds: true,
        edges: vec![1],
        vertex: None,
        plane: false,
        pieces: false,
    };
    let good = Crossed {
        to: 2,
        tie: Some((1, [2, 3])),
        classes: vec![(1, CREASE)],
        faces: [face.clone(), face],
    };
    assert_eq!(good.read(), EndRead::Parted, "tied");
    let mut other = good.clone();
    other.tie = Some((1, [3, 2]));
    assert_eq!(other.read(), EndRead::Parted, "tied, stored the other way");
    let undone: [(&str, Undo); 17] = [
        ("no tie", |c, _| c.tie = None),
        ("a tie at the crease's other end", |c, _| {
            c.tie = Some((2, [4, 5]));
        }),
        ("a tie with another face's edge", |c, i| {
            c.tie = Some((1, [[9, 3], [2, 9]][i]));
        }),
        ("a tie of the crease itself", |c, i| {
            c.tie = Some((1, [[1, 3], [2, 1]][i]));
        }),
        ("an end", |c, _| {
            c.classes[0].1 = Some(crate::EdgeClass::End(geom_brep::WedgeEnd::Cusp));
        }),
        ("a seam", |c, _| {
            c.classes[0].1 = Some(crate::EdgeClass::Seam)
        }),
        ("no class", |c, _| c.classes[0].1 = None),
        ("near no edge", |c, _| c.classes.clear()),
        ("near another edge too", |c, _| c.classes.push((6, CREASE))),
        ("a closed crease", |c, _| c.to = 1),
        ("used twice", |c, i| c.faces[i].uses = 2),
        ("off the vertex", |c, i| c.faces[i].holds = false),
        ("along another edge too", |c, i| c.faces[i].edges.push(6)),
        ("along another edge alone", |c, i| {
            c.faces[i].edges = vec![6]
        }),
        ("a side collapsed to a vertex", |c, i| {
            c.faces[i].vertex = Some(1);
        }),
        ("a plane", |c, i| c.faces[i].plane = true),
        ("in two pieces", |c, i| c.faces[i].pieces = true),
    ];
    for (what, undo) in undone {
        for i in 0..2 {
            let mut c = good.clone();
            undo(&mut c, i);
            assert_eq!(c.read(), EndRead::Undecided, "{what}, face {i}");
        }
    }
}
