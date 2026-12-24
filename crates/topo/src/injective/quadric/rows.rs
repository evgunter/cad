//! **The quadric between two spline walls** ([`super`]): graphs over the
//! tangent plane of their edge, `z = f(x, y)` for `x ≥ 0` beside the edge
//! `x = 0`, whose relative curvature, opening and edge are written down.

use geom_core::spline::{KnotVector, Knots};
use geom_core::test_support::fixture_lever;
use geom_core::{Affine3, Interval, Lever, Point3, Real as _, Sign, Vec3};

use super::super::margin_rows::{along, band, iv0, key};
use super::super::{
    Ball, Boundary, Cache, ChartCurve, Curved, EndRead, Form, Harmonic, Local, Map, Piece,
    Presentation, Presented, Rim, Side, Surface, Unpresented, Use, Zero, at, between_splines,
    closing_crease,
};
use super::{Beside, Quadric, closed, parted};

/// `f`'s coefficients: `f = Σ c[i][j]·xⁱ·yʲ`.
type Height = [[f64; 4]; 4];

/// `κ·x²/2`, a wall of curvature `κ` across the edge.
fn bent(kappa: f64) -> Height {
    let mut c = [[0.0; 4]; 4];
    c[2][0] = kappa / 2.0;
    c
}

/// `c` with `value` added to the coefficient of `xⁱ·yʲ`.
fn with(mut c: Height, (i, j): (usize, usize), value: f64) -> Height {
    c[i][j] += value;
    c
}

/// The pose every wall is read in: as written, and turned and moved.
fn poses() -> [Affine3<f64>; 2] {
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
fn wall(c: &Height, pose: &Affine3<f64>) -> Surface<Interval> {
    wall_within(c, pose, 0.0)
}

/// [`wall`], each control point's coordinate known to within `loose`.
fn wall_within(c: &Height, pose: &Affine3<f64>, loose: f64) -> Surface<Interval> {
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
    for (k, x) in third.into_iter().enumerate() {
        for (l, y) in third.into_iter().enumerate() {
            let z: f64 = (0..4)
                .flat_map(|i| (0..4).map(move |j| (i, j)))
                .map(|(i, j)| c[i][j] * bernstein(i, k) * bernstein(j, l))
                .sum();
            points.push(
                pose.transform_point(Point3::new(x, y, z))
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
fn net(u: Vec<f64>, degree: usize, points: Vec<Point3<Interval>>) -> Surface<Interval> {
    let weights = vec![at(1.0); points.len()];
    let v = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
    Surface::Nurbs(std::sync::Arc::new(
        geom::NurbsSurface::new(knots(u, degree), knots(v, 3), points, weights).unwrap(),
    ))
}

/// `surface` over `x × y`, its side `x.0` on the edge.
fn piece(surface: &Surface<Interval>, x: (f64, f64), y: (f64, f64)) -> Presented<'_> {
    Presented {
        surface,
        map: Map::Chart,
        x,
        y,
        zero: Zero::Side(Side::XLo, along(1)),
        corner: false,
        cache: Cache::default(),
        origin: None,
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
            low.off((f, ((0.0, 1.0), WHOLE)), 0.5, run(), band())
                .map(|o| o.side)
        });
        assert!(
            sides[0].is_some_and(|s| s != Sign::Zero) && sides[0] == sides[1],
            "each reads one strict side, the same: {sides:?}"
        );
        assert!(!parts(low), "flatter than both");
    }
}

/// **The depth is conceded within ε of the pair and not past it**: the
/// second wall leaves the edge toward the first at slope `s`, and crosses
/// it. The common normal halves the slope, so each face leaves `ψ` at `s/2`
/// against its bend of `¼`, `(s/2)²/(2·¼) = s²/2` deep, and the pair `s²`.
/// Red if the depth is not read, if each face is held to ε alone, or if it is
/// read off the whole cell's rate.
#[test]
fn the_depth_of_a_rate_is_conceded_within_eps_and_not_past_it() {
    let zero = band().zero();
    for (share, want) in [(0.999, EndRead::Parted), (1.001, EndRead::Never)] {
        let b = with(bent(0.5), (1, 0), (share * zero).sqrt());
        assert_eq!(
            read(&bent(1.0), &b, 0.1, WHOLE),
            [want; 2],
            "depth {share} of ε"
        );
    }
}

/// **A rate toward the bend concedes nothing**: the same walls opening the
/// other way, by a slope of 0.1, whose square is far past ε. Red if the
/// depth reads the rate by its size.
#[test]
fn a_rate_toward_the_bend_is_no_depth() {
    let b = with(bent(0.5), (1, 0), -0.1);
    assert_eq!(read(&bent(1.0), &b, 0.1, WHOLE), [EndRead::Parted; 2]);
}

/// **A curved edge's height off the quadric is held within ε**: both walls
/// carry `c·y³`, whose third order the quadric does not follow, so at the
/// ends of a stretch `2h` long the edge stands `c·h³` off it. Past ε the
/// cell is left to a smaller one, which reads less. Red if the edge's
/// height is not read, or is read at one point.
#[test]
fn a_curved_edge_off_the_quadric_past_eps_is_left_to_a_smaller_cell() {
    let zero = band().zero();
    let walls = |c: f64| (with(bent(1.0), (0, 3), c), with(bent(0.5), (0, 3), c));
    let (a, b) = walls(8.0 * 1.001 * zero);
    assert_eq!(read(&a, &b, 0.1, WHOLE), [EndRead::Undecided; 2], "past ε");
    assert_eq!(
        read(&a, &b, 0.1, (0.4, 0.6)),
        [EndRead::Parted; 2],
        "shorter"
    );
    let (a, b) = walls(0.1 * zero);
    assert_eq!(read(&a, &b, 0.1, WHOLE), [EndRead::Parted; 2], "within ε");
}

/// **A chart with a crease is not read**: a wall of two straight pieces,
/// creased at `x = ½` down across a wall that bends up from it. Each
/// piece's second derivative is a certified zero, so the bend off `ψ` reads
/// one strict sign across the crease while the walls cross past it. Red if
/// the knots are not asked.
#[test]
fn a_chart_with_a_crease_is_not_read() {
    // x over the row, and z: flat to ½, then up at slope 1, across the
    // other wall's x²/2.
    let row = [
        (0.0, 0.0),
        (0.25, 0.0),
        (0.5, 0.0),
        (0.75, 0.25),
        (1.0, 0.5),
    ];
    let third = [0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0];
    let points = |lift: f64| {
        row.iter()
            .flat_map(|&(x, z)| third.map(|y| Point3::new(x, y, lift * z).map(at)))
            .collect::<Vec<_>>()
    };
    let creased = net(vec![0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0], 2, points(2.0));
    let smooth = wall(&bent(1.0), &Affine3::identity());
    let (pa, pb) = (
        piece(&creased, (0.0, 1.0), WHOLE),
        piece(&smooth, (0.0, 1.0), WHOLE),
    );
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
    let r = ((0.0, 1.0), WHOLE);
    assert!(
        Quadric::between(x, 0.5, y, 0.5).is_some_and(|psi| psi.parts(
            (x, r),
            (y, r),
            [0.5; 2],
            run(),
            band()
        )),
        "off the hull of the pieces' second derivatives they read parted"
    );
    assert_eq!(parted(x, y, run(), band()), EndRead::Never);
}

/// **What the arm asks the quadric of** ([`between_splines`]): an end
/// between two splines, each met along a side of its rectangle. A face that
/// is no spline, meets the edge along a curve of its chart, or holds its
/// end vertex alone is read at no depth; a cell the presentation left to a
/// smaller one, and a zero on an edge tier 3 classed no end, are left to a
/// smaller one here too. Red if a zero's edges are not asked their class,
/// which is what concedes nothing past it.
#[test]
fn the_quadric_is_asked_of_an_end_between_two_splines_met_along_sides() {
    let end = crate::EdgeClass::End(geom_brep::WedgeEnd::Cusp);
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
            (key(1), &[(key(1), Some(class))]),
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
    let mut corner = piece(&sa, (0.0, 1.0), WHOLE);
    corner.zero = Zero::Point(Side::XLo, Side::YLo, key(1));
    let corner = Ok(Presentation::Of(Box::new(corner)));
    assert_eq!(asked((&sa, corner), end), EndRead::Never);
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
/// the crease's end `(0, 0)`: whether it parts them, in each pose.
fn read_closed(a: &Height, b: &Height, depth: f64, far: f64) -> [bool; 2] {
    poses().map(|pose| {
        let (sa, sb) = (wall(a, &pose), wall(b, &pose));
        let cell = |s| piece(s, (0.0, depth), (0.0, far));
        let (pa, pb) = (cell(&sa), cell(&sb));
        let side = |p| Beside { p, side: Side::XLo };
        let v = pose.transform_point(Point3::origin()).map(at);
        closed(side(&pa), side(&pb), v, run(), band())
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
            [true; 2],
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
        (0.5, true),
        (0.999, true),
        (1.001, false),
        (2.0, false),
        (20.0, false),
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
            [true; 2],
            "short of a crossing {widths} widths out"
        );
        for reach in [1.0, 2.0, 8.0] {
            assert_eq!(
                read_closed(&bent(1.0), &b, (reach * cross).min(1.0), 0.1 * cross),
                [false; 2],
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
    for (far, want) in [(0.015, true), (0.1, false)] {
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
        for (far, want) in [(0.1, true), (1.0, false)] {
            let (pa, pb) = (
                piece(&curled, (0.0, far), WHOLE),
                piece(&other, (0.0, 0.1), WHOLE),
            );
            let side = |p| Beside { p, side: Side::XLo };
            assert_eq!(
                closed(side(&pa), side(&pb), v, run(), band()),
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
    for (from, want) in [(0.0, true), (0.05, false)] {
        let (pa, pb) = (cell(&sa, from), cell(&sb, from));
        let side = |p| Beside { p, side: Side::XLo };
        assert_eq!(
            closed(side(&pa), side(&pb), Point3::origin(), run(), band()),
            want,
            "from y = {from}"
        );
    }
}

/// **A closing crease is read only on tier 3's tie** ([`closing_crease`]):
/// the same two pieces with the tie between their rims at the vertex, and
/// with none, with a tie of the crease itself, with the edge an end or
/// unread, with a face on both sides of the edge, and with a cell that does
/// not hold the vertex. Red for each condition dropped.
#[test]
fn a_closing_crease_is_read_only_on_tier_threes_tie() {
    let pose = Affine3::identity();
    let (sa, sb) = (wall(&bent(1.0), &pose), wall(&opening(0.2), &pose));
    let crease = crate::EdgeClass::Crease(geom_brep::Convexity::Convex);
    let end = crate::EdgeClass::End(geom_brep::WedgeEnd::Cusp);
    // The crease is edge 1, from vertex 1 to vertex 2; the rims at vertex 1
    // are the first face's edge 2 and the second's edge 3.
    let rim = |n: u64, far: u64, uses: usize| Rim {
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
    };
    let face = |own: u64, far: u64, uses: usize| Boundary {
        edges: vec![rim(1, 2, uses), rim(own, far, 1)],
        vertices: [1, 2, far]
            .into_iter()
            .map(|n| (key(n), Point3::origin()))
            .collect(),
        ..Boundary::default()
    };
    let (ray, parting) = (
        Vec3::new(at(1.0), at(0.0), at(0.0)),
        Vec3::new(at(0.0), at(0.0), at(-0.5)),
    );
    let tied =
        |b: Boundary, edges: [u64; 2]| b.with_tie_between(key(1), edges.map(key), ray, parting);
    let holds = Local {
        vertices: vec![key(1)],
        ..Local::default()
    };
    let bare = Local::default();
    let asked = |x: Boundary, local: &Local, class| {
        let y = face(3, 4, 1);
        let of = |n: u64, s, b, local| Piece {
            toward: None,
            face: key(n),
            surface: s,
            whole: false,
            boundary: b,
            u: (0.0, 0.1),
            v: (0.0, 0.1),
            local,
            ball: Ball::holding(Point3::origin(), Point3::origin()),
        };
        let (px, py) = (of(1, &sa, &x, local), of(2, &sb, &y, &holds));
        let part = |s| Presentation::Of(Box::new(piece(s, (0.0, 0.1), (0.0, 0.1))));
        closing_crease(
            &px,
            &py,
            (&part(&sa), &part(&sb)),
            &[(key(1), class)],
            Some(run()),
            band(),
        )
    };
    let good = || tied(face(2, 3, 1), [2, 3]);
    assert!(asked(good(), &holds, Some(crease)), "tied");
    assert!(
        asked(tied(face(2, 3, 1), [3, 2]), &holds, Some(crease)),
        "tied, stored the other way"
    );
    for (what, x, local, class) in [
        ("no tie", face(2, 3, 1), &holds, Some(crease)),
        (
            "the crease's own tie",
            tied(face(2, 3, 1), [1, 3]),
            &holds,
            Some(crease),
        ),
        ("an end", good(), &holds, Some(end)),
        ("no class", good(), &holds, None),
        (
            "on both sides",
            tied(face(2, 3, 2), [2, 3]),
            &holds,
            Some(crease),
        ),
        ("off the vertex", good(), &bare, Some(crease)),
    ] {
        assert!(!asked(x, local, class), "{what}");
    }
}
