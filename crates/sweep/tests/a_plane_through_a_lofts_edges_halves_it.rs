//! **A plane that holds a loft's spline edges whole cuts it**: through the
//! seam edges of a round loft, the corner edges of a square one, and one
//! edge alone, by the split and by the three Booleans with a box whose face
//! is the plane, in both orders. Every part has the volume its sections
//! integrate to, a closed mesh, and the faces the cut leaves it.
//!
//! The lofts run through `z = 0, 1, 2` at half-width or radius `r = 1, 1.4,
//! 1`, so `r(z) = 1 + 0.8z − 0.4z²` at degree 2, two straight lines at
//! degree 1, and a section is `r(z)²` times its own at `r = 1`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{PI, TAU};

use geom_brep::{ConicDeparture, EntersMaterial, ReferenceNormal, conic_bend_side};
use geom_core::{Band, Point2, Point3, Tol, Vec3};
use profile::test_support::bulge_loop;
use profile::{ProfileLoop, RawLoop};
use sweep::Section;
use sweep::test_support::{finished, prism_at, stacked_at};
use topo::{
    AtRestBody, BooleanError, BooleanResult, CurveGeom, SplitError, SplitReduceError, SplitResult,
};

/// `∫ r(z)² dz` over the loft's height, at degree 2 and at degree 1.
const SMOOTH: f64 = 2.0 + 0.8 * 4.0 / 3.0 + 0.16 * 16.0 / 15.0;
const STRAIGHT: f64 = 2.0 * (1.0 + 0.4 + 0.16 / 3.0);

const ORIGIN: Point3<f64> = Point3::new(0.0, 0.0, 0.0);

fn tol() -> Tol {
    Tol::witness()
}

/// The loft through three sections, at `z = 0, 1, 2`.
fn loft(sections: [ProfileLoop<f64>; 3], degree: usize) -> AtRestBody<f64> {
    let sections: Vec<Section> = sections.into_iter().map(|s| vec![s]).collect();
    let body = sweep::loft_body::<f64>(
        &sections,
        &stacked_at(&[0.0, 1.0, 2.0]),
        &sweep::LoftMatch::InOrder,
        degree,
        tol(),
    )
    .expect("the loft builds")
    .body
    .into_body();
    finished("the loft", body, tol())
}

/// The round loft whose circle is `walls` equal arcs, the first starting at
/// the angle `from`.
fn round(walls: u32, from: f64, degree: usize) -> AtRestBody<f64> {
    let arc = TAU / f64::from(walls);
    let circle = |r: f64| {
        let vertex = |k: u32| {
            let (s, c) = (from + arc * f64::from(k)).sin_cos();
            (Point2::new(r * c, r * s), (arc / 4.0).tan())
        };
        bulge_loop((0..walls).map(vertex).collect())
    };
    loft([1.0, 1.4, 1.0].map(circle), degree)
}

/// The square loft standing on its corners, `(0, −r), (r + bow, bow), …`,
/// whose edge at `x > 0` is bowed by `bow` off `y = 0` at the middle
/// station.
fn diamond(bow: f64, degree: usize) -> AtRestBody<f64> {
    let square = |(r, bow): (f64, f64)| {
        let corners = [(0.0, -r), (r, bow), (0.0, r), (-r, 0.0)];
        RawLoop::polygon(corners.map(|(x, y)| Point2::new(x, y)))
    };
    loft([(1.0, 0.0), (1.4, bow), (1.0, 0.0)].map(square), degree)
}

fn split(
    body: &AtRestBody<f64>,
    at: Point3<f64>,
    n: Vec3<f64>,
) -> Result<SplitResult<f64>, SplitError> {
    topo::split(body, &topo::test_support::split_plane(at, n, tol()), tol())
}

/// Vertices, edges and faces.
fn counts(body: &AtRestBody<f64>) -> [usize; 3] {
    [
        body.vertices().count(),
        body.edges().count(),
        body.faces().count(),
    ]
}

/// Holds `body` to its volume, a closed mesh and its counts. The volume's
/// error bar covers a boundary moved by 1024·ε (`pinned_resolution`), under
/// 120 m² here, and stops near 5e-6 where the question's budget does.
fn held(told: &str, body: &AtRestBody<f64>, want: f64, faces: Option<[usize; 3]>) {
    let read = topo::mass_properties(body, tol(), topo::test_support::pinned_resolution(tol()))
        .unwrap_or_else(|e| panic!("{told}: {e:?}"))
        .enclosure;
    assert!(
        (read.volume - want).abs() <= read.volume_pad + 1e-9 + 10.0 * tol().eps()
            && read.volume_pad <= 5e-6 + 1.2e5 * tol().eps(),
        "{told}: {} ± {:e}, and its sections integrate to {want}",
        read.volume,
        read.volume_pad
    );
    let mesh = mesh::tessellate(body, 0.02, tol()).unwrap_or_else(|e| panic!("{told}: {e:?}"));
    mesh::validate::check_mesh(&mesh).unwrap_or_else(|e| panic!("{told}: {e:?}"));
    if let Some(faces) = faces {
        assert_eq!(counts(body), faces, "{told}: vertices, edges, faces");
    }
}

/// Splits `body` through the axis by the plane of normal `n` and holds each
/// side to half of `whole` and to `half`'s counts.
fn halved(told: &str, body: &AtRestBody<f64>, n: Vec3<f64>, whole: f64, half: [usize; 3]) {
    let got = split(body, ORIGIN, n).unwrap_or_else(|e| panic!("{told}: {e:?}"));
    for (side, part) in [("above", &got.above), ("below", &got.below)] {
        let part = part.body().expect("the plane cuts the loft");
        held(&format!("{told}, {side}"), part, 0.5 * whole, Some(half));
    }
}

type Op = fn(&AtRestBody<f64>, &AtRestBody<f64>, Tol) -> Result<BooleanResult<f64>, BooleanError>;

/// The box `6 × 3 × 4` on the side of the plane through the axis that its
/// normal, `(−sin turn, cos turn, 0)`, points to.
fn beside(turn: f64) -> AtRestBody<f64> {
    let (s, c) = turn.sin_cos();
    let corners = [(-3.0, 0.0), (3.0, 0.0), (3.0, 3.0), (-3.0, 3.0)]
        .map(|(x, y): (f64, f64)| (Point2::new(c * x - s * y, s * x + c * y), 0.0));
    finished(
        "the box",
        prism_at(corners.to_vec(), -1.0, 4.0, tol()),
        tol(),
    )
}

/// The three Booleans of `body` and the box [`beside`] the plane, in both
/// orders. `body` has half of `whole` in the box, and what is left of it is
/// held to `half`'s counts.
fn booled(told: &str, body: &AtRestBody<f64>, turn: f64, whole: f64, half: [usize; 3]) {
    // The operation, whether the loft is its first operand, the result's
    // volume, and its counts where they are held.
    type Run<'a> = (&'a str, Op, bool, f64, Option<[usize; 3]>);
    let cut = beside(turn);
    let (part, all) = (0.5 * whole, 72.0);
    let runs: [Run<'_>; 6] = [
        ("loft ∩ box", topo::intersect, true, part, Some(half)),
        ("box ∩ loft", topo::intersect, false, part, Some(half)),
        ("loft − box", topo::subtract, true, part, Some(half)),
        ("box − loft", topo::subtract, false, all - part, None),
        ("loft ∪ box", topo::union, true, all + part, None),
        ("box ∪ loft", topo::union, false, all + part, None),
    ];
    for (name, op, first, want, counts) in runs {
        let told = format!("{told}, {name}");
        let (a, b) = if first { (body, &cut) } else { (&cut, body) };
        match op(a, b, tol()) {
            Ok(BooleanResult::Body(got)) => held(&told, &got.body, want, counts),
            Ok(_) => panic!("{told}: no body"),
            Err(e) => panic!("{told}: {e:?}"),
        }
    }
}

const Y: Vec3<f64> = Vec3::new(0.0, 1.0, 0.0);
/// The turn of the plane that holds one edge of a turned loft.
const TURN: f64 = 0.4;
/// Vertices, edges and faces of half a four-walled loft, the plane through
/// two of its edges: two spline walls, two caps and the cut. (A round loft of
/// two half circles has four: the loft halves them.)
const SMOOTH_HALF: [usize; 3] = [6, 9, 5];
/// The same at degree 1, whose walls are two faces each.
const STRAIGHT_HALF: [usize; 3] = [9, 14, 7];
/// One side of a plane that holds one edge of a five-walled loft: two walls
/// and half of the one across from that edge.
const ONE_EDGE_HALF: [usize; 3] = [8, 12, 6];

/// **The round loft through its axis**, along two planes square to each
/// other.
#[test]
fn a_round_loft_is_halved_through_its_axis() {
    let x = Vec3::new(1.0, 0.0, 0.0);
    let smooth = round(2, 0.0, 2);
    halved("round, y = 0", &smooth, Y, PI * SMOOTH, SMOOTH_HALF);
    halved("round, x = 0", &smooth, x, PI * SMOOTH, SMOOTH_HALF);
    let straight = round(2, 0.0, 1);
    halved("frusta, y = 0", &straight, Y, PI * STRAIGHT, STRAIGHT_HALF);
}

/// **One edge in the plane, and a wall crossed at its middle across from
/// it**, at two turns of the plane.
#[test]
fn a_five_walled_loft_is_halved_through_one_edge() {
    for turn in [0.0, TURN] {
        let n = Vec3::new(-f64::sin(turn), f64::cos(turn), 0.0);
        let body = round(5, turn, 2);
        let told = format!("five walls turned {turn}");
        halved(&told, &body, n, PI * SMOOTH, ONE_EDGE_HALF);
    }
}

/// **The square loft along two corner edges**, whose walls stand at a slope
/// to the plane on either side.
#[test]
fn a_square_loft_is_halved_through_its_corners() {
    let (smooth, straight) = (diamond(0.0, 2), diamond(0.0, 1));
    halved("square", &smooth, Y, 2.0 * SMOOTH, SMOOTH_HALF);
    halved("pyramids", &straight, Y, 2.0 * STRAIGHT, STRAIGHT_HALF);
}

/// The round loft and the box beside its seam edges' plane.
#[test]
fn the_booleans_halve_a_round_loft_through_its_axis() {
    booled("round", &round(2, 0.0, 2), 0.0, PI * SMOOTH, SMOOTH_HALF);
}

/// The same at degree 1.
#[test]
fn the_booleans_halve_two_round_frusta_through_their_axis() {
    let body = round(2, 0.0, 1);
    booled("frusta", &body, 0.0, PI * STRAIGHT, STRAIGHT_HALF);
}

/// The loft with one edge in the plane, turned off the axes.
#[test]
fn the_booleans_halve_a_turned_loft_through_one_edge() {
    let body = round(5, TURN, 2);
    booled("five walls", &body, TURN, PI * SMOOTH, ONE_EDGE_HALF);
}

/// The square lofts of both degrees.
#[test]
fn the_booleans_halve_a_square_loft_through_its_corners() {
    booled("square", &diamond(0.0, 2), 0.0, 2.0 * SMOOTH, SMOOTH_HALF);
    let straight = diamond(0.0, 1);
    booled("pyramids", &straight, 0.0, 2.0 * STRAIGHT, STRAIGHT_HALF);
}

/// The refusal of a split.
fn refusal(body: &AtRestBody<f64>, at: Point3<f64>, told: &str) -> SplitReduceError {
    match split(body, at, Y) {
        Err(SplitError::Reduce(e)) => e,
        other => panic!("{told}: {other:?}"),
    }
}

/// **A plane beside the edges, and an edge bowed off the plane**, on either
/// side: within the band it halves the loft as the plane through them does,
/// and in the band's gap it refuses. A bow of a third of the zero already
/// refuses, though the edge is within it: the three reaches that show an
/// edge in the plane are summed (`geom_brep::BendBounds::Within`).
#[test]
fn a_plane_within_the_band_of_a_lofts_edges_halves_it() {
    let eps = tol().eps();
    let square = diamond(0.0, 2);
    for side in [1.0, -1.0] {
        let off = Point3::new(0.0, side * 0.3 * eps, 0.0);
        let told = format!("a plane {} off", off.y);
        let got = split(&square, off, Y).unwrap_or_else(|e| panic!("{told}: {e:?}"));
        for part in [&got.above, &got.below] {
            let part = part.body().expect("the plane cuts the loft");
            held(&told, part, SMOOTH, Some(SMOOTH_HALF));
        }
        let bowed = diamond(side * 0.1 * eps, 2);
        halved(
            "bowed within the band",
            &bowed,
            Y,
            2.0 * SMOOTH,
            SMOOTH_HALF,
        );

        let gap = Point3::new(0.0, side * 3.0 * eps, 0.0);
        let refused = refusal(&square, gap, "a plane in the gap");
        assert!(
            matches!(refused, SplitReduceError::SliverVertex { .. }),
            "{refused:?}"
        );
        for bow in [0.3, 3.0] {
            let refused = refusal(&diamond(side * bow * eps, 2), ORIGIN, "a bow");
            assert!(
                matches!(
                    refused,
                    SplitReduceError::SliverSector { .. }
                        | SplitReduceError::CrossingEscalated { .. }
                ),
                "bowed {bow} of the zero: {refused:?}"
            );
        }
    }
}

/// **An edge that leaves the plane and comes back to it at its far end** is
/// not in it: the loft bowed at its middle station alone is cut beside that
/// edge, into the parts its bowed sections integrate to.
#[test]
fn an_edge_that_comes_back_to_the_plane_is_cut_beside() {
    const STEPS: u32 = 100_000;
    for bow in [0.1, -0.1] {
        // Above `y = 0` stand the triangle at `x < 0`, `r²/2`, and at
        // `x > 0` the fan of the origin, the side's crossing (or the corner
        // itself, below the plane), the corner `(r, b)` and `(0, r)`.
        let above = |z: f64| {
            let lift = z * (2.0 - z);
            let (r, b) = (1.0 + 0.4 * lift, bow * lift);
            let right = if b > 0.0 {
                0.5 * (r * r / (r + b) * b + r * r)
            } else {
                0.5 * r * r * r / (r - b)
            };
            0.5 * r * r + right
        };
        let h = 2.0 / f64::from(STEPS);
        let above: f64 = (0..STEPS)
            .map(|k| above(h * (f64::from(k) + 0.5)) * h)
            .sum();
        let told = format!("bowed {bow}");
        let got = split(&diamond(bow, 2), ORIGIN, Y).unwrap_or_else(|e| panic!("{told}: {e:?}"));
        for (part, want) in [(&got.above, above), (&got.below, 2.0 * SMOOTH - above)] {
            let part = part.body().expect("the plane cuts the loft");
            held(&told, part, want, None);
        }
    }
}

/// The sections `r` wide with a side on `y = 0` over `z = 0, 1, 2`, their
/// walls stored as they are or `on_nets`: a loft on one side of that side's
/// plane, and one on both, a step whose lower half ends at the plane.
fn along_the_plane(on_nets: bool) -> [(&'static str, AtRestBody<f64>); 2] {
    type Outline = fn(f64) -> Vec<(f64, f64)>;
    let one_side: Outline = |r| vec![(-r, 0.0), (r, 0.0), (r, 1.0), (-r, 1.0)];
    let step: Outline = |r| {
        vec![
            (-r, -1.0),
            (0.0, -1.0),
            (0.0, 0.0),
            (r, 0.0),
            (r, 1.0),
            (-r, 1.0),
        ]
    };
    [("one side", one_side), ("a step", step)].map(|(told, outline)| {
        let sections: Vec<Section> = [1.0, 1.4, 1.0]
            .map(|r| {
                let corners = outline(r).into_iter().map(|(x, y)| Point2::new(x, y));
                vec![RawLoop::polygon(corners)]
            })
            .to_vec();
        let loft = if on_nets {
            sweep::test_support::loft_body_on_nets::<f64>
        } else {
            sweep::loft_body::<f64>
        };
        let places = stacked_at(&[0.0, 1.0, 2.0]);
        let built = loft(&sections, &places, &sweep::LoftMatch::InOrder, 2, tol());
        let body = built.expect("the loft builds").body.into_body();
        (told, finished(told, body, tol()))
    })
}

/// **A spline wall that lies in the plane** is no crossing: the Booleans refuse
/// it by name, where the loft stands on one side of the wall's plane and where
/// it stands on both. The split leaves the first whole and refuses the second.
#[test]
fn a_spline_wall_in_the_plane_refuses_by_name() {
    let cut = beside(0.0);
    for (told, body) in along_the_plane(true) {
        if told == "one side" {
            let got = split(&body, ORIGIN, Y).unwrap();
            assert!(got.above.body().is_some() && got.below.body().is_none());
        } else {
            let refused = refusal(&body, ORIGIN, told);
            assert!(
                matches!(refused, SplitReduceError::TangencyUnsupported { .. }),
                "{told}: {refused:?}"
            );
        }
        let ops: [Op; 3] = [topo::subtract, topo::intersect, topo::union];
        for op in ops {
            let got = op(&body, &cut, tol());
            assert!(
                matches!(got, Err(BooleanError::CurvedBooleanUnsupported { .. })),
                "{told}: {got:?}"
            );
        }
    }
}

/// **The same wall as the loft stores it, a plane, is cut along**: the split
/// and the Booleans give each side of it the volume its sections integrate
/// to, `2∫r` above the plane, and below it `∫r` for the step and nothing for
/// the loft on one side.
#[test]
fn a_plane_wall_in_the_plane_is_cut_along() {
    const WIDTH: f64 = 2.0 + 0.8 * 2.0 - 0.4 * 8.0 / 3.0;
    let cut = beside(0.0);
    let lower = [0.0, WIDTH];
    for ((told, body), below) in along_the_plane(false).into_iter().zip(lower) {
        let above = 2.0 * WIDTH;
        let got = split(&body, ORIGIN, Y).unwrap_or_else(|e| panic!("{told}: {e:?}"));
        for (part, want) in [(&got.above, above), (&got.below, below)] {
            match part.body() {
                Some(part) => held(told, part, want, None),
                None => assert_eq!(want, 0.0, "{told}: no body"),
            }
        }
        let runs: [(&str, Op, bool, f64); 5] = [
            ("loft ∩ box", topo::intersect, true, above),
            ("loft − box", topo::subtract, true, below),
            ("box − loft", topo::subtract, false, 72.0 - above),
            ("loft ∪ box", topo::union, true, 72.0 + below),
            ("box ∪ loft", topo::union, false, 72.0 + below),
        ];
        for (name, op, first, want) in runs {
            let told = format!("{told}, {name}");
            let (a, b) = if first { (&body, &cut) } else { (&cut, &body) };
            match op(a, b, tol()) {
                Ok(BooleanResult::Body(got)) => held(&told, &got.body, want, None),
                Ok(_) => assert_eq!(want, 0.0, "{told}: no body"),
                Err(e) => panic!("{told}: {e:?}"),
            }
        }
    }
}

/// **The spiric edges a plane cuts on a torus lie in that plane**, read from
/// either end, and in no plane turned off it. No operation reaches this
/// reading with a spiric edge today: a plane face refuses one at its
/// crossing (`EdgeCarrierUnsupported`), so the row asks the departure itself.
#[test]
fn a_cut_toruss_spiric_edges_lie_in_the_plane_of_the_cut() {
    let normal = Vec3::new(1.0, 0.0, 0.0);
    let half = crate::germ_plane_torus_chord::half(Point3::new(0.3, 0.0, 0.0), normal).body;
    let torus = crate::germ_plane_torus_frame::torus(2.0, 0.5);
    let cut = topo::intersect(&torus, &finished("the half space", half, tol()), tol())
        .unwrap_or_else(|e| panic!("{e:?}"));
    let cut = &cut.body().expect("the plane cuts the torus").body;
    let band = Band::new(tol().eps(), 10.0 * tol().eps()).unwrap();
    let mut read = 0;
    for (_, edge) in cut.edges() {
        let curve = cut
            .get_curve_geom(edge.curve)
            .and_then(CurveGeom::certified);
        let Some(curve) = curve.filter(|c| c.carrier().kind() == geom::CurveKind::Spiric) else {
            continue;
        };
        for he_plus in [true, false] {
            let leaves = ConicDeparture::of(curve, he_plus);
            let side = |n: Vec3<f64>| {
                let n = ReferenceNormal::of_split_plane(n.normalize());
                let dir = leaves.tangent.get();
                conic_bend_side(dir, leaves.extent.length(), leaves.bend, n, band).ok()
            };
            assert_eq!(side(normal), Some(EntersMaterial::Tangent));
            assert_ne!(side(normal + Y * 0.1), Some(EntersMaterial::Tangent));
            read += 1;
        }
    }
    assert!(read >= 4, "two ovals, an edge or more each: {read} ends");
}
