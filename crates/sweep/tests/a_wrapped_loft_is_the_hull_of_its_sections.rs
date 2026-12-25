//! **The match `wrap` joins the points where the sections face the same
//! way** (`crates/sweep/README.md`, "A loft's correspondence is written
//! on the loft"), so that between two convex sections in parallel planes
//! the body is their convex hull.
//!
//! Every volume is held against the hull's own, read off the two
//! outlines' areas and support functions ([`hull_volume`]). Nothing in it
//! knows a strut.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI, TAU};

use geom_core::{Affine3, Arc2, Dual, Interval, Point2, Tol, Vec3};
use profile::test_support::bulge_loop;
use profile::{ProfileLoop, RawLoop, Segment, SketchPlane};
use sweep::test_support::{lift_places, rectangle_to_circle, rigid_places, stacked_at, turn_about};
use sweep::{
    LoftError, LoftMatch, Lofted, MatchError, MatchSite, Rim, SkinError, StrutEnd, loft_body,
    loft_geometry,
};

/// A convex outline, counterclockwise: each corner with the bulge of the
/// side that leaves it.
type Outline = Vec<(f64, f64, f64)>;

fn tol() -> Tol {
    Tol::witness()
}

fn lp(outline: &Outline) -> ProfileLoop<f64> {
    bulge_loop(
        outline
            .iter()
            .map(|&(x, y, b)| (Point2::new(x, y), b))
            .collect(),
    )
}

fn straight(corners: &[(f64, f64)]) -> Outline {
    corners.iter().map(|&(x, y)| (x, y, 0.0)).collect()
}

fn rectangle(w: f64, h: f64) -> Outline {
    straight(&[
        (-w / 2.0, -h / 2.0),
        (w / 2.0, -h / 2.0),
        (w / 2.0, h / 2.0),
        (-w / 2.0, h / 2.0),
    ])
}

/// The regular polygon of `n` corners on the circle of radius `r`.
fn regular(n: usize, r: f64, from: f64) -> Outline {
    let at = |k: usize| from + TAU * k as f64 / n as f64;
    straight(
        &(0..n)
            .map(|k| (r * at(k).cos(), r * at(k).sin()))
            .collect::<Vec<_>>(),
    )
}

/// A circle drawn as arcs that start at `starts`, ascending.
fn circle((x, y): (f64, f64), r: f64, starts: &[f64]) -> Outline {
    (0..starts.len())
        .map(|k| {
            let a = starts[k];
            let b = starts.get(k + 1).copied().unwrap_or(starts[0] + TAU);
            (x + r * a.cos(), y + r * a.sin(), ((b - a) / 4.0).tan())
        })
        .collect()
}

/// A `w` × `h` rectangle with its corners rounded to `r`.
fn rounded(w: f64, h: f64, r: f64) -> Outline {
    let (x, y, q) = (w / 2.0, h / 2.0, (PI / 8.0).tan());
    vec![
        (r - x, -y, 0.0),
        (x - r, -y, q),
        (x, r - y, 0.0),
        (x, y - r, q),
        (x - r, y, 0.0),
        (r - x, y, q),
        (-x, y - r, 0.0),
        (-x, r - y, q),
    ]
}

/// The outline from its corner `k` on.
fn from(outline: &Outline, k: usize) -> Outline {
    let mut out = outline.clone();
    out.rotate_left(k);
    out
}

fn moved(outline: &Outline, (dx, dy): (f64, f64)) -> Outline {
    outline
        .iter()
        .map(|&(x, y, b)| (x + dx, y + dy, b))
        .collect()
}

/// One side as the oracle reads it, by the directions it faces.
enum Facing {
    /// A line: the direction it faces and its length.
    One(f64, f64),
    /// An arc: its centre, radius and range.
    Range([f64; 2], f64, [f64; 2]),
}

fn facing(outline: &Outline) -> Vec<Facing> {
    (0..outline.len())
        .map(|k| {
            let (x, y, b) = outline[k];
            let (x1, y1, _) = outline[(k + 1) % outline.len()];
            let (dx, dy) = (x1 - x, y1 - y);
            let chord = dx.hypot(dy);
            let right = (-dx).atan2(dy);
            if b == 0.0 {
                return Facing::One(right, chord);
            }
            let half = 2.0 * b.atan();
            let r = chord / (2.0 * half.sin());
            let apothem = r * half.cos();
            let centre = [
                (x + x1) / 2.0 - apothem * dy / chord,
                (y + y1) / 2.0 + apothem * dx / chord,
            ];
            Facing::Range(centre, r, [right - half, right + half])
        })
        .collect()
}

/// How far the outline reaches in the direction `at`.
fn support(outline: &Outline, sides: &[Facing], at: f64) -> f64 {
    let (s, c) = at.sin_cos();
    let corners = outline.iter().map(|&(x, y, _)| x * c + y * s);
    let arcs = sides.iter().filter_map(|f| match f {
        Facing::Range([x, y], r, [a, b]) => {
            ((at - a).rem_euclid(TAU) <= b - a).then(|| x * c + y * s + r)
        }
        Facing::One(..) => None,
    });
    corners.chain(arcs).fold(f64::NEG_INFINITY, f64::max)
}

fn area(outline: &Outline) -> f64 {
    let n = outline.len();
    let fan: f64 = (0..n)
        .map(|k| {
            let (a, b) = (outline[k], outline[(k + 1) % n]);
            (a.0 * b.1 - b.0 * a.1) / 2.0
        })
        .sum();
    let bows: f64 = facing(outline)
        .iter()
        .map(|f| match f {
            Facing::Range(_, r, [a, b]) => r * r * ((b - a) - (b - a).sin()) / 2.0,
            Facing::One(..) => 0.0,
        })
        .sum();
    fan + bows
}

/// **The volume of the convex hull of two outlines `h` apart.** Its slice
/// at height `t` is the blend `(1 − t)·A + t·B`, of area
/// `(1 − t)²·|A| + 2t(1 − t)·V + t²·|B|`, with `V` the mixed area: half
/// the sum over `B`'s sides of their lengths times how far `A` reaches in
/// the direction each faces.
fn hull_volume(a: &Outline, b: &Outline, h: f64) -> f64 {
    let (sa, sb) = (facing(a), facing(b));
    let steps = 40_000;
    let mixed: f64 = sb
        .iter()
        .map(|f| match f {
            Facing::One(at, length) => length * support(a, &sa, *at),
            Facing::Range(_, r, [from, to]) => {
                let step = (to - from) / f64::from(steps);
                (0..steps)
                    .map(|i| support(a, &sa, from + step * (f64::from(i) + 0.5)))
                    .sum::<f64>()
                    * step
                    * r
            }
        })
        .sum::<f64>()
        / 2.0;
    h * (area(a) + mixed + area(b)) / 3.0
}

const H: f64 = 6.0;

fn wrapped(sections: &[&Outline]) -> Result<Lofted<f64>, LoftError> {
    let zs: Vec<f64> = (0..sections.len()).map(|i| H * i as f64).collect();
    let sections: Vec<_> = sections.iter().map(|s| vec![lp(s)]).collect();
    loft_body::<f64>(&sections, &stacked_at(&zs), &LoftMatch::Wrap, 1, tol())
}

/// The body between two outlines, which is their hull with `walls` walls.
fn is_the_hull(what: &str, a: &Outline, b: &Outline, walls: usize) -> Lofted<f64> {
    let l = wrapped(&[a, b]).unwrap_or_else(|e| panic!("{what}: builds, got {e}"));
    assert_eq!(l.struts.walls(0), walls, "{what}: {:?}", l.struts);
    let m = topo::mass_properties(&l.body, tol(), topo::test_support::pinned_resolution(tol()))
        .unwrap_or_else(|e| panic!("{what}: measured, got {e}"))
        .enclosure;
    let want = hull_volume(a, b, H);
    assert!(
        (m.volume - want).abs() <= m.volume_pad + 1e-7 * want,
        "{what}: volume {} ± {} and the hull's {want}",
        m.volume,
        m.volume_pad
    );
    let mesh = mesh::tessellate(&l.body, 5e-2, tol()).unwrap_or_else(|e| panic!("{what}: {e}"));
    mesh::validate::check_mesh(&mesh).unwrap_or_else(|e| panic!("{what}: watertight, got {e:?}"));
    l
}

/// The refusal of a match.
fn refusal(got: Result<Lofted<f64>, LoftError>) -> MatchError {
    match got {
        Err(LoftError::Skin(SkinError::Match(e))) => e,
        Err(e) => panic!("another refusal: {e}"),
        Ok(l) => panic!("a body with {} walls", l.struts.walls(0)),
    }
}

/// The oracle itself, against closed forms: a cone's frustum, a box, and
/// the rectangle and circle's `h·(A/3 + πr²/3 + P·r/6)`.
#[test]
fn the_hulls_volume_is_the_closed_forms() {
    let disc = |r| circle((0.0, 0.0), r, &[0.3, 2.0, 4.0]);
    for (a, b, want) in [
        (disc(4.0), disc(1.0), PI * H * 21.0 / 3.0),
        (rectangle(3.0, 2.0), rectangle(3.0, 2.0), 6.0 * H),
        (
            rectangle(20.0, 10.0),
            disc(4.0),
            H * (200.0 / 3.0 + PI * 16.0 / 3.0 + 60.0 * 4.0 / 6.0),
        ),
    ] {
        for (a, b) in [(&a, &b), (&b, &a)] {
            let got = hull_volume(a, b, H);
            assert!((got - want).abs() < 1e-8 * want, "{got} and {want}");
        }
    }
}

/// **The rectangle to the circle is the body its hand-written struts
/// give**, strut for strut.
#[test]
fn a_rectangle_wraps_to_a_circle_as_its_struts_say() {
    let (sections, places, by_hand) = rectangle_to_circle(4.0, H);
    let rounds = |matching: &LoftMatch<f64>| {
        let g = loft_geometry(&sections, &places, matching, 1, &[0.0, 1.0], tol()).unwrap();
        [0, 1].map(|s| g.struts.round(0, s).clone())
    };
    assert_eq!(rounds(&LoftMatch::Wrap), rounds(&by_hand));
}

/// **Where the circle is drawn from moves nothing**, and neither does
/// where it stands: always the hull, with a strut more for each vertex of
/// the circle that faces as no side does.
#[test]
fn a_circle_anywhere_drawn_from_anywhere_wraps_to_the_hull() {
    let quarters = |from: f64| [0.0, 1.0, 2.0, 3.0].map(|k| from + k * FRAC_PI_2);
    let r = rectangle(20.0, 10.0);
    for (what, at, starts, walls) in [
        ("quarters", (0.0, 0.0), quarters(0.0).to_vec(), 8),
        ("off centre", (3.0, -1.5), quarters(0.0).to_vec(), 8),
        ("outside", (30.0, 4.0), quarters(FRAC_PI_2).to_vec(), 8),
        ("turned a little", (0.0, 0.0), quarters(0.1).to_vec(), 12),
        ("two halves", (1.0, 1.0), vec![0.0, PI], 8),
        ("two halves, turned", (1.0, 1.0), vec![0.7, 0.7 + PI], 10),
        ("a wide arc", (-2.0, 0.0), vec![0.2, 1.4], 10),
    ] {
        is_the_hull(what, &r, &circle(at, 4.0, &starts), walls);
        is_the_hull(what, &circle(at, 4.0, &starts), &from(&r, 2), walls);
    }
}

/// Two circles of unlike arcs are a frustum of a cone, cut wherever either
/// has a vertex.
#[test]
fn circles_wrap_to_a_cone() {
    let (a, b) = (
        circle((0.0, 0.0), 4.0, &[0.0, PI]),
        circle((1.0, 0.5), 2.0, &[0.5, 2.5, 4.5]),
    );
    is_the_hull("two and three arcs", &a, &b, 5);
}

/// **A circle drawn as one arc**, whose one vertex is a strut like any
/// other: to a rectangle, and to another, where it is the only one.
#[test]
fn a_circle_of_one_arc_wraps() {
    let one = |r: f64, from: f64| {
        let start = Point2::new(r * from.cos(), r * from.sin());
        let arc = Arc2 {
            centre: Point2::new(0.0, 0.0),
            radius: r,
            sweep: TAU,
        };
        RawLoop::new([(start, Segment::Arc(arc))])
    };
    // The oracle reads the same circle, of three arcs.
    let read = |r: f64| circle((0.0, 0.0), r, &[0.0, 2.0, 4.0]);
    let base = rectangle(20.0, 10.0);
    for (what, below, above, walls, want) in [
        (
            "a rectangle",
            lp(&base),
            one(4.0, 1.0),
            9,
            hull_volume(&base, &read(4.0), H),
        ),
        (
            "another",
            one(4.0, 0.5),
            one(2.0, 0.5),
            1,
            hull_volume(&read(4.0), &read(2.0), H),
        ),
        (
            "another, turned",
            one(4.0, 0.5),
            one(2.0, 2.0),
            2,
            hull_volume(&read(4.0), &read(2.0), H),
        ),
    ] {
        let l = loft_body::<f64>(
            &[vec![below], vec![above]],
            &stacked_at(&[0.0, H]),
            &LoftMatch::Wrap,
            1,
            tol(),
        )
        .unwrap_or_else(|e| panic!("{what}: {e}"));
        assert_eq!(l.struts.walls(0), walls, "{what}");
        let m = topo::mass_properties(&l.body, tol(), topo::test_support::pinned_resolution(tol()))
            .unwrap()
            .enclosure;
        assert!(
            (m.volume - want).abs() <= m.volume_pad + 1e-7 * want,
            "{what}"
        );
    }
}

/// **Outlines of lines and arcs both**: a rounded rectangle, and a D.
#[test]
fn outlines_of_lines_and_arcs_wrap() {
    let disc = circle((0.0, 0.0), 3.0, &[0.0, FRAC_PI_2, PI, 3.0 * FRAC_PI_2]);
    let slab = rounded(20.0, 10.0, 2.0);
    is_the_hull("rounded rectangle to circle", &slab, &disc, 8);
    is_the_hull("two rounded rectangles", &slab, &rounded(8.0, 8.0, 1.0), 8);
    // A chord on the left and a half turn on the right.
    let d = vec![(0.0, -4.0, 1.0), (0.0, 4.0, 0.0)];
    is_the_hull("D to rectangle", &d, &rectangle(12.0, 6.0), 6);
    is_the_hull("D to rounded rectangle", &d, &moved(&slab, (5.0, 0.0)), 8);
}

/// **Polygons**: no two sides parallel give a triangle on each, and two
/// equal ones give the prism.
#[test]
fn polygons_wrap_to_triangles_and_quads() {
    let square = regular(4, 5.0, PI / 4.0);
    is_the_hull("a square turned 45°", &square, &regular(4, 4.0, 0.0), 8);
    let triangle = straight(&[(-6.0, -4.0), (6.0, -4.0), (0.0, 7.0)]);
    // The bases are parallel.
    is_the_hull("triangle to square", &triangle, &square, 6);
    for k in 0..4 {
        let l = is_the_hull("the box", &square, &from(&square, k), 4);
        assert_eq!(l.body.faces().count(), 6);
    }
    // Neighbouring corners of one section fan over one of the other's.
    is_the_hull(
        "a needle",
        &straight(&[(0.0, 0.0), (9.0, 0.1), (0.0, 0.2)]),
        &square,
        6,
    );
    is_the_hull(
        "many sides",
        &regular(17, 5.0, 0.2),
        &regular(12, 3.0, 0.1),
        29,
    );
}

/// **A vertex part way along a straight run** meets the point as far
/// along a run that is parallel to it, and the vertex there if one is.
#[test]
fn a_vertex_on_a_straight_run_is_carried_across() {
    let square = rectangle(8.0, 8.0);
    let cut = straight(&[
        (-4.0, -4.0),
        (-2.0, -4.0),
        (4.0, -4.0),
        (4.0, 4.0),
        (-4.0, 4.0),
    ]);
    let l = is_the_hull("one cut", &cut, &rectangle(4.0, 4.0), 5);
    let within = l.struts.round(0, 1).points().iter().find_map(|p| match *p {
        StrutEnd::Within { side, fraction } => Some((side, fraction)),
        StrutEnd::Vertex(_) => None,
    });
    assert!(
        within.is_some_and(|(side, f)| side == 0 && (f - 0.25).abs() < 1e-12),
        "{within:?}"
    );
    is_the_hull("both cut there", &cut, &cut, 5);
    // A vertex a few bands from the other's own is not taken for it.
    let off = 3.0 * tol().eps();
    let beside = straight(&[
        (-4.0, -4.0),
        (-2.0 + off, -4.0),
        (4.0, -4.0),
        (4.0, 4.0),
        (-4.0, 4.0),
    ]);
    let e = refusal(wrapped(&[&cut, &beside]));
    assert!(matches!(e, MatchError::StationUndecided { .. }), "{e}");
    is_the_hull("from the cut", &from(&cut, 1), &square, 5);
    is_the_hull("to a corner", &cut, &regular(4, 3.0, 0.0), 9);
}

/// **Two sides nearly parallel**, `apart` across the shorter's length:
/// one quad inside the band, refused in it, and two triangles past it.
#[test]
fn a_nearly_parallel_pair_is_decided_by_the_band() {
    let eps = tol().eps();
    // Its bottom side is 4 long and falls `apart` over it.
    let near = |apart: f64| straight(&[(-2.0, -2.0), (2.0, -2.0 - apart), (2.0, 2.0), (-2.0, 2.0)]);
    let square = rectangle(8.0, 8.0);
    let struts = |apart: f64| {
        let sections = [vec![lp(&square)], vec![lp(&near(apart))]];
        loft_geometry(
            &sections,
            &stacked_at(&[0.0, H]),
            &LoftMatch::Wrap,
            1,
            &[0.0, 1.0],
            tol(),
        )
        .map(|g| g.struts.walls(0))
    };
    for sign in [1.0, -1.0] {
        assert_eq!(struts(sign * 0.3 * eps).unwrap(), 4);
        assert_eq!(struts(sign * 40.0 * eps).unwrap(), 5);
        // The finish reads the flat crease between the two as it is.
        let just_past = wrapped(&[&square, &near(sign * 12.0 * eps)]);
        assert_eq!(just_past.unwrap().struts.walls(0), 5);
        let Err(SkinError::Match(e)) = struts(sign * 3.0 * eps) else {
            panic!("in the band the pair is undecided")
        };
        let MatchError::FacingUndecided { sides, .. } = e else {
            panic!("another refusal: {e}")
        };
        for section in [0, 1] {
            assert!(
                sides.contains(&MatchSite::Side {
                    section,
                    loop_index: 0,
                    side: 0
                }),
                "{sides:?}"
            );
        }
    }
    is_the_hull("well past the band", &square, &near(1e-2), 5);
}

/// **An outline that bends inward refuses**, naming where, and so does a
/// section in a plane of its own.
#[test]
fn what_wrap_does_not_take_refuses() {
    let square = rectangle(8.0, 8.0);
    let ell = straight(&[
        (0.0, 0.0),
        (4.0, 0.0),
        (4.0, 2.0),
        (2.0, 2.0),
        (2.0, 4.0),
        (0.0, 4.0),
    ]);
    let bitten = vec![
        (-4.0, -4.0, 0.0),
        (4.0, -4.0, -0.3),
        (4.0, 4.0, 0.0),
        (-4.0, 4.0, 0.0),
    ];
    for (section, at) in [
        (
            &ell,
            MatchSite::Vertex {
                section: 1,
                loop_index: 0,
                vertex: 3,
            },
        ),
        (
            &bitten,
            MatchSite::Side {
                section: 1,
                loop_index: 0,
                side: 1,
            },
        ),
    ] {
        let e = refusal(wrapped(&[&square, section]));
        // `in_order` is offered where it has the vertices to join.
        let in_order = section.len() == square.len();
        assert_eq!(e, MatchError::NotConvex { at, in_order });
        let said = e.to_string();
        assert!(
            said.contains("in_order") == in_order && said.contains("struts"),
            "{said}"
        );
    }
    // Turned about an axis of the plane, then lifted.
    let turned = |angle: f64| {
        let up = Affine3::translation(Vec3::new(0.0, 0.0, H));
        rigid_places(&[up * turn_about([0.0; 3], [1.0, 0.0, 0.0], angle)], tol())[0]
    };
    for (what, plane) in [("tilted", turned(0.1)), ("facing back", turned(PI))] {
        let got = loft_body::<f64>(
            &[vec![lp(&square)], vec![lp(&square)]],
            &[SketchPlane::xy(), plane],
            &LoftMatch::Wrap,
            1,
            tol(),
        );
        assert_eq!(
            refusal(got),
            MatchError::NotParallel {
                section: 1,
                in_order: true
            },
            "{what}"
        );
    }
}

/// **A section's own axes do not matter**: the same outline, drawn in a
/// frame turned about the normal, gives the same body.
#[test]
fn a_section_is_read_in_space_and_not_in_its_axes() {
    let (square, target) = (rectangle(8.0, 6.0), rectangle(4.0, 3.0));
    let turn = 0.4f64;
    let (s, c) = turn.sin_cos();
    let drawn: Outline = target
        .iter()
        .map(|&(x, y, b)| (c * x + s * y, c * y - s * x, b))
        .collect();
    let up = Affine3::translation(Vec3::new(0.0, 0.0, H));
    let place = rigid_places(&[up * turn_about([0.0; 3], [0.0, 0.0, 1.0], turn)], tol())[0];
    let l = loft_body::<f64>(
        &[vec![lp(&square)], vec![lp(&drawn)]],
        &[SketchPlane::xy(), place],
        &LoftMatch::Wrap,
        1,
        tol(),
    )
    .unwrap();
    assert_eq!(l.struts.walls(0), 4);
}

/// **A hole wraps as an outline does**, each to the hole of its number.
#[test]
fn a_hole_wraps_to_its_hole() {
    let (plate, square) = (rectangle(20.0, 20.0), rectangle(6.0, 6.0));
    let disc = circle((1.0, 0.5), 2.0, &[0.3, 2.0, 4.0]);
    let sections = [vec![lp(&plate), lp(&square)], vec![lp(&plate), lp(&disc)]];
    let l = loft_body::<f64>(
        &sections,
        &stacked_at(&[0.0, H]),
        &LoftMatch::Wrap,
        1,
        tol(),
    )
    .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!([l.struts.walls(0), l.struts.walls(1)], [4, 11]);
    let m = topo::mass_properties(&l.body, tol(), topo::test_support::pinned_resolution(tol()))
        .unwrap()
        .enclosure;
    let want = 400.0 * H - hull_volume(&square, &disc, H);
    assert!((m.volume - want).abs() <= m.volume_pad + 1e-7 * want);
}

/// **One set of directions cuts every section**, so a strut runs through
/// all of them.
#[test]
fn three_sections_are_cut_by_one_set_of_directions() {
    let (a, b, c) = (
        rectangle(8.0, 8.0),
        regular(4, 5.0, 0.0),
        circle((0.0, 0.0), 2.0, &[0.1, 2.0, 4.0]),
    );
    let l = wrapped(&[&a, &b, &c]).unwrap_or_else(|e| panic!("{e}"));
    let want = hull_volume(&a, &b, H) + hull_volume(&b, &c, H);
    let m = topo::mass_properties(&l.body, tol(), topo::test_support::pinned_resolution(tol()))
        .unwrap()
        .enclosure;
    assert!(
        (m.volume - want).abs() <= m.volume_pad + 1e-7 * want,
        "{} and {want}",
        m.volume
    );
}

/// **Parallel sides in one slab and not the next**: a square to a square
/// to a circle, both ways up. Two struts are one edge between the squares
/// and part on the way to the circle.
#[test]
fn a_square_a_square_and_a_circle() {
    let (a, b) = (rectangle(8.0, 8.0), rectangle(6.0, 5.0));
    for starts in [vec![0.0, PI], vec![0.4, 2.0, 5.0]] {
        let disc = circle((0.0, 0.0), 2.0, &starts);
        let want = hull_volume(&a, &b, H) + hull_volume(&b, &disc, H);
        for sections in [[&a, &b, &disc], [&disc, &b, &a]] {
            let l = wrapped(&sections).unwrap_or_else(|e| panic!("{e}"));
            let m =
                topo::mass_properties(&l.body, tol(), topo::test_support::pinned_resolution(tol()))
                    .unwrap()
                    .enclosure;
            assert!(
                (m.volume - want).abs() <= m.volume_pad + 1e-7 * want,
                "{} and {want}",
                m.volume
            );
            let mesh = mesh::tessellate(&l.body, 5e-2, tol()).unwrap();
            mesh::validate::check_mesh(&mesh).unwrap();
        }
    }
}

/// **Two holes keep clear of each other exactly where one direction parts
/// them on both sections**: a hole that goes round another crosses it,
/// though both sections are valid.
#[test]
fn holes_that_change_places_refuse() {
    let plate = rectangle(40.0, 40.0);
    let peg = rectangle(2.0, 2.0);
    let disc = circle((0.0, 0.0), 1.0, &[0.0, 2.0, 4.0]);
    let struts = |holes: [[(&Outline, (f64, f64)); 2]; 2]| {
        let sections = holes.map(|two| {
            let mut section = vec![lp(&plate)];
            section.extend(two.map(|(o, at)| lp(&moved(o, at))));
            section
        });
        loft_geometry(
            &sections,
            &stacked_at(&[0.0, H]),
            &LoftMatch::Wrap,
            1,
            &[0.0, 1.0],
            tol(),
        )
        .map(|_| ())
    };
    let crossed = |got: Result<(), SkinError>| match got {
        Err(SkinError::Match(e @ MatchError::HolesCross { .. })) => {
            assert_eq!(
                e,
                MatchError::HolesCross {
                    holes: [1, 2],
                    slab: 0
                }
            );
            let said = e.to_string();
            assert!(said.contains("loop 2") && said.contains("loop 3"), "{said}");
            assert!(said.contains("section 2"), "{said}");
        }
        other => panic!("the holes cross, got {other:?}"),
    };
    for (a, b) in [(&peg, &peg), (&peg, &disc), (&disc, &peg), (&disc, &disc)] {
        let (l, r, up) = ((-5.0, 0.0), (5.0, 0.0), (0.0, 5.0));
        // Side by side, or one turned about the other by a right angle.
        struts([[(a, l), (b, r)], [(a, l), (b, r)]]).unwrap();
        struts([[(a, (0.0, 0.0)), (b, r)], [(a, (0.0, 0.0)), (b, up)]]).unwrap();
        // Changing places.
        crossed(struts([[(a, l), (b, r)], [(a, r), (b, l)]]));
        // Past each other, half way round and more.
        crossed(struts([
            [(a, l), (b, r)],
            [(a, (1.1, -0.5)), (b, (-1.1, 0.5))],
        ]));
    }
    // Two unit discs whose centres are apart by (3, 0) and then by
    // (−c, 3): the difference is a disc of radius 2 carried along the line
    // between those, which passes zero at 9/√((3 + c)² + 9).
    let eps = tol().eps();
    let gap = |c: f64| 9.0 / ((3.0 + c).powi(2) + 9.0f64).sqrt() - 2.0;
    // The `c` at which the gap is `g`.
    let at = |g: f64| ((81.0 / (2.0 + g).powi(2)) - 9.0).sqrt() - 3.0;
    let turn = |c: f64| {
        struts([
            [(&disc, (0.0, 0.0)), (&disc, (3.0, 0.0))],
            [(&disc, (0.0, 0.0)), (&disc, (-c, 3.0))],
        ])
    };
    assert!((gap(at(0.1)) - 0.1).abs() < 1e-12);
    turn(at(1e-2)).unwrap();
    turn(at(30.0 * eps)).unwrap();
    crossed(turn(at(-1e-2)));
    crossed(turn(at(0.0)));
    crossed(turn(at(-30.0 * eps)));
    assert!(matches!(
        turn(at(3.0 * eps)),
        Err(SkinError::Match(MatchError::HolesUndecided {
            holes: [1, 2],
            slab: 0,
            ..
        }))
    ));
}

/// The hole test against a brute one: the holes' slices, sampled.
#[test]
fn holes_part_as_their_slices_do() {
    let plate = rectangle(60.0, 60.0);
    // How far two convex polygons are apart, less than zero where they
    // overlap, by every direction in a fine fan.
    let apart = |a: &Outline, b: &Outline| {
        let (sa, sb) = (facing(a), facing(b));
        (0..720)
            .map(|i| f64::from(i) * TAU / 720.0)
            .map(|n| -support(a, &sa, n) - support(b, &sb, n + PI))
            .fold(f64::NEG_INFINITY, f64::max)
    };
    let blend = |a: &Outline, b: &Outline, t: f64| -> Outline {
        a.iter()
            .zip(b)
            .map(|(p, q)| (p.0 + t * (q.0 - p.0), p.1 + t * (q.1 - p.1), 0.0))
            .collect()
    };
    // A fixed stream of numbers in 0..1.
    let mut state = 7u64;
    let mut next = move || {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        (state >> 40) as f64 / (1u64 << 24) as f64
    };
    let (mut clear, mut cross) = (0, 0);
    for _ in 0..60 {
        let hole = regular(5, 1.5, next());
        let mut at = || moved(&hole, (8.0 * next() - 4.0, 8.0 * next() - 4.0));
        let ([a0, b0], [a1, b1]) = ([at(), at()], [at(), at()]);
        if apart(&a0, &b0).min(apart(&a1, &b1)) < 0.2 {
            continue;
        }
        let least = (0..=200)
            .map(|i| f64::from(i) / 200.0)
            .map(|t| apart(&blend(&a0, &a1, t), &blend(&b0, &b1, t)))
            .fold(f64::INFINITY, f64::min);
        if least.abs() < 0.05 {
            continue;
        }
        let got = loft_geometry(
            &[
                vec![lp(&plate), lp(&a0), lp(&b0)],
                vec![lp(&plate), lp(&a1), lp(&b1)],
            ],
            &stacked_at(&[0.0, H]),
            &LoftMatch::Wrap,
            1,
            &[0.0, 1.0],
            tol(),
        );
        match got {
            Ok(_) => {
                assert!(least > 0.0, "{least}: {a0:?} {b0:?} {a1:?} {b1:?}");
                clear += 1;
            }
            Err(SkinError::Match(MatchError::HolesCross { .. })) => {
                assert!(least < 0.0, "{least}: {a0:?} {b0:?} {a1:?} {b1:?}");
                cross += 1;
            }
            Err(e) => panic!("{e}"),
        }
    }
    assert!(clear > 5 && cross > 5, "{clear} clear and {cross} crossed");
}

/// The struts are one answer at every scalar: a rectangle to a hexagon at
/// `Interval`, and at a `Dual`, whose rows a wall with a corner does not
/// complete, a hexagon to a hexagon.
#[test]
fn the_struts_are_the_same_at_every_scalar() {
    fn walls<T: geom_core::Decide + topo::AtRestPolicy>(
        outlines: [&Outline; 2],
    ) -> Vec<Vec<(bool, usize)>> {
        let sections = outlines.map(|o| vec![lp(o)]);
        let l = sweep::test_support::loft_body_construction::<T>(
            &sweep::test_support::lift_sections(&sections),
            &lift_places::<T>(&stacked_at(&[0.0, H]), tol()),
            &LoftMatch::Wrap,
            1,
            tol(),
        )
        .unwrap_or_else(|e| panic!("{e}"));
        [0, 1]
            .map(|s| {
                (0..l.struts.walls(0))
                    .map(|k| match l.struts.round(0, s).rim(k) {
                        Rim::Point(p) => (true, p.leaves()),
                        Rim::Side { side, .. } => (false, side),
                    })
                    .collect()
            })
            .to_vec()
    }
    let (base, six, small) = (
        rectangle(20.0, 10.0),
        regular(6, 4.0, 0.1),
        regular(6, 3.0, 0.1),
    );
    assert_eq!(
        walls::<f64>([&base, &six]),
        walls::<Interval>([&base, &six])
    );
    assert_eq!(
        walls::<f64>([&six, &small]),
        walls::<Dual<f64>>([&six, &small])
    );
}
