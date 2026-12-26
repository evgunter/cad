//! **A plane splits a loft its walls stand across**: both halves are
//! finished bodies, their meshes close, and their volumes are the
//! integral of the loft's own cross-sections clipped by the plane.
//!
//! The lofts are squares and circles of radius `r(z)`, the quadratic (or
//! the polyline) through its stations, which the loft of similar sections
//! reproduces at every height, so each half's volume is
//! `∫ area(section(z) ∩ half-plane) dz`, integrated here with no kernel
//! reading.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeSet;

use geom_core::{Point2, Point3, Tol, Vec3};
use profile::test_support::bulge_loop;
use profile::{ProfileLoop, RawLoop};
use sweep::Section;
use sweep::test_support::{brick, finished, stacked_at};
use topo::splitting::WallSectionFault;
use topo::{
    AtRestBody, Cell, CensusContact, ContactRecords, SplitError, SplitReduceError, SplitResult,
    ValidationError,
};

/// Three stations' radii, at `z = 0, 1, 2`: a belly, and a waist.
const BELLY: [f64; 3] = [1.0, 1.4, 1.0];
const WAIST: [f64; 3] = [1.4, 1.0, 1.4];

fn tol() -> Tol {
    Tol::witness()
}

/// What a loft's sections are, scaled by `r(z)`.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Shape {
    /// The square of half-side 1, turned by this angle a station.
    Square(f64),
    /// The unit circle.
    Round,
    /// The square of half-side 1 less the one of half-side 1/2.
    Hollow,
}

/// A loft of `shape` through `radii`: smooth at degree 2, two frusta at 1.
#[derive(Clone, Copy, Debug)]
struct Loft {
    shape: Shape,
    radii: [f64; 3],
    degree: usize,
    /// Whether a flat wall keeps its net, for the split's spline arms.
    nets: bool,
}

impl Loft {
    const fn on_nets(self) -> Self {
        Self { nets: true, ..self }
    }

    fn body(self) -> AtRestBody<f64> {
        let station = |(i, &r): (usize, &f64)| -> Section {
            let square = |half: f64, turn: f64| {
                let (s, c) = turn.sin_cos();
                [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
                    .map(|(x, y)| Point2::new(c * x - s * y, s * x + c * y))
                    .map(|p| Point2::new(p.x * half, p.y * half))
            };
            let outer: ProfileLoop<f64> = match self.shape {
                #[allow(clippy::cast_precision_loss)]
                Shape::Square(turn) => RawLoop::polygon(square(r, turn * i as f64)),
                Shape::Hollow => RawLoop::polygon(square(r, 0.0)),
                Shape::Round => bulge_loop(vec![
                    (Point2::new(r, 0.0), 1.0),
                    (Point2::new(-r, 0.0), 1.0),
                ]),
            };
            let mut loops = vec![outer];
            if self.shape == Shape::Hollow {
                let mut hole = square(0.5 * r, 0.0);
                hole.reverse();
                loops.push(RawLoop::polygon(hole));
            }
            loops
        };
        let sections: Vec<Section> = self.radii.iter().enumerate().map(station).collect();
        let places = stacked_at(&[0.0, 1.0, 2.0]);
        let built = if self.nets {
            sweep::test_support::loft_body_on_nets::<f64>(
                &sections,
                &places,
                &sweep::LoftMatch::InOrder,
                self.degree,
                tol(),
            )
        } else {
            sweep::loft_body::<f64>(
                &sections,
                &places,
                &sweep::LoftMatch::InOrder,
                self.degree,
                tol(),
            )
        };
        let body = built.expect("the loft builds").body.into_body();
        finished("the loft", body, tol())
    }

    /// The loft's interpolation weights of its stations at height `z`.
    fn weights(self, z: f64) -> [f64; 3] {
        match self.degree {
            2 => [
                0.5 * (z - 1.0) * (z - 2.0),
                z * (2.0 - z),
                0.5 * z * (z - 1.0),
            ],
            _ if z <= 1.0 => [1.0 - z, z, 0.0],
            _ => [0.0, 2.0 - z, z - 1.0],
        }
    }

    /// The area of the section at `z` on the side `a·x + b·y ≥ c`.
    fn area(self, z: f64, (a, b, c): (f64, f64, f64)) -> f64 {
        let w = self.weights(z);
        let radius: f64 = w.iter().zip(self.radii).map(|(w, r)| w * r).sum();
        let square = |half: f64, turn: f64| {
            let corner = |x: f64, y: f64| {
                let mut p = (0.0, 0.0);
                for (i, w) in w.iter().enumerate() {
                    #[allow(clippy::cast_precision_loss)]
                    let (s, co) = (turn * i as f64).sin_cos();
                    p.0 += w * self.radii[i] * half * (co * x - s * y);
                    p.1 += w * self.radii[i] * half * (s * x + co * y);
                }
                p
            };
            clipped(
                &[
                    corner(-1.0, -1.0),
                    corner(1.0, -1.0),
                    corner(1.0, 1.0),
                    corner(-1.0, 1.0),
                ],
                (a, b, c),
            )
        };
        match self.shape {
            Shape::Square(turn) => square(1.0, turn),
            Shape::Hollow => square(1.0, 0.0) - square(0.5, 0.0),
            Shape::Round => {
                let n = a.hypot(b);
                let whole = core::f64::consts::PI * radius * radius;
                if n == 0.0 {
                    return if c <= 0.0 { whole } else { 0.0 };
                }
                let d = (c / n).clamp(-radius, radius);
                radius * radius * (d / radius).acos() - d * (radius * radius - d * d).sqrt()
            }
        }
    }

    /// The loft's volume on the side of the plane its normal points to,
    /// by the midpoint rule on each unit of height, the cut heights of a
    /// level plane a breakpoint.
    fn above(self, plane: Plane) -> f64 {
        self.above_between(plane, (0.0, 2.0))
    }

    /// [`Self::above`] between two heights.
    fn above_between(self, (at, n): Plane, (from, to): (f64, f64)) -> f64 {
        const STEPS: u32 = 40_000;
        let level = n.x == 0.0 && n.y == 0.0;
        let mut breaks = vec![from, 1.0, to];
        if level {
            breaks.push(at.z);
        }
        breaks.retain(|z| (from..=to).contains(z));
        breaks.sort_by(f64::total_cmp);
        breaks
            .windows(2)
            .map(|span| {
                let h = (span[1] - span[0]) / f64::from(STEPS);
                (0..STEPS)
                    .map(|k| {
                        let z = span[0] + h * (f64::from(k) + 0.5);
                        let c = n.x * at.x + n.y * at.y + n.z * (at.z - z);
                        self.area(z, (n.x, n.y, c)) * h
                    })
                    .sum::<f64>()
            })
            .sum()
    }
}

/// The area of `polygon` on the side `a·x + b·y ≥ c`.
fn clipped(polygon: &[(f64, f64)], (a, b, c): (f64, f64, f64)) -> f64 {
    let side = |p: (f64, f64)| a * p.0 + b * p.1 - c;
    let mut kept: Vec<(f64, f64)> = Vec::new();
    for (i, &p) in polygon.iter().enumerate() {
        let q = polygon[(i + 1) % polygon.len()];
        let (sp, sq) = (side(p), side(q));
        if sp >= 0.0 {
            kept.push(p);
        }
        if (sp >= 0.0) != (sq >= 0.0) {
            let t = sp / (sp - sq);
            kept.push((p.0 + t * (q.0 - p.0), p.1 + t * (q.1 - p.1)));
        }
    }
    let twice: f64 = (0..kept.len())
        .map(|i| {
            let (p, q) = (kept[i], kept[(i + 1) % kept.len()]);
            p.0 * q.1 - p.1 * q.0
        })
        .sum();
    0.5 * twice
}

/// A point of the plane and its normal.
type Plane = (Point3<f64>, Vec3<f64>);

const ACROSS: Plane = (Point3::new(0.0, 0.0, 0.7), Vec3::new(0.0, 0.0, 1.0));
const ALONG: Plane = (Point3::new(0.3, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0));
/// Through the middle station, leaning: across every wall.
const LEANING: Plane = (Point3::new(0.0, 0.0, 1.0), Vec3::new(0.2, 0.3, 1.0));
/// Through the frusta's corner ring, a vertex on each corner edge.
const AT_THE_RING: Plane = (Point3::new(0.0, 0.0, 1.0), Vec3::new(0.0, 0.0, 1.0));

/// Through the corner (1, 1, 0), which the loft's walls and floor share.
const AT_A_CORNER: Plane = (Point3::new(1.0, 1.0, 0.0), Vec3::new(1.0, 1.0, 1.0));

fn split(body: &AtRestBody<f64>, (at, n): Plane) -> Result<SplitResult<f64>, SplitError> {
    topo::split(body, &topo::test_support::split_plane(at, n, tol()), tol())
}

/// Splits `loft` by `plane` and holds both halves to the module's claims:
/// `[above, below]`.
fn halves(loft: Loft, plane: Plane) -> [AtRestBody<f64>; 2] {
    let got = split(&loft.body(), plane).unwrap_or_else(|e| panic!("{loft:?} {plane:?}: {e:?}"));
    let (at, n) = plane;
    let want = [loft.above(plane), loft.above((at, -n))];
    held(&got, want, &format!("{loft:?} {plane:?}"))
}

/// The widest error bar a volume here may state. The rows ask for 1024·ε of
/// displacement over the boundary (`pinned_resolution`), under 30 m² here.
/// Near the least ε the question's budget stops it first, which leaves a bar
/// of its own size whatever ε is: 3.5e-6 m³ at the widest.
fn widest_pad() -> f64 {
    5e-6 + 3e4 * tol().eps()
}

/// Holds the two halves of a split to their volumes and to closed meshes:
/// `[above, below]`.
fn held(got: &SplitResult<f64>, want: [f64; 2], told: &str) -> [AtRestBody<f64>; 2] {
    let mut out = Vec::new();
    for (part, want) in [&got.above, &got.below].into_iter().zip(want) {
        let half = part.body().expect("the plane cuts the loft");
        measured(half, want, told);
        let mesh = mesh::tessellate(half, 0.02, tol()).expect("the half tessellates");
        mesh::validate::check_mesh(&mesh).expect("the half's mesh is closed");
        out.push(half.clone());
    }
    out.try_into().unwrap_or_else(|_| unreachable!("two sides"))
}

/// Holds `half` to its volume, and answers it with its error bar.
fn measured(half: &AtRestBody<f64>, want: f64, told: &str) -> (f64, f64) {
    let read = topo::mass_properties(half, tol(), topo::test_support::pinned_resolution(tol()))
        .expect("the half has a volume")
        .enclosure;
    assert!(
        (read.volume - want).abs() <= read.volume_pad + 1e-7 && read.volume_pad <= widest_pad(),
        "{told}: {} ± {:e}, and the clipped sections integrate to {want}",
        read.volume,
        read.volume_pad
    );
    (read.volume, read.volume_pad)
}

const BARREL: Loft = Loft {
    shape: Shape::Square(0.0),
    radii: BELLY,
    degree: 2,
    nets: false,
};
const FRUSTA: Loft = Loft {
    shape: Shape::Square(0.0),
    radii: BELLY,
    degree: 1,
    nets: false,
};
const PINCHED: Loft = Loft {
    radii: WAIST,
    ..FRUSTA
};
/// Narrower at each station, faster below the middle one.
const NARROWING: Loft = Loft {
    radii: [1.4, 1.0, 0.8],
    ..FRUSTA
};
const ROUND: Loft = Loft {
    shape: Shape::Round,
    radii: BELLY,
    degree: 2,
    nets: false,
};
const HOLLOW: Loft = Loft {
    shape: Shape::Hollow,
    radii: BELLY,
    degree: 2,
    nets: false,
};
const TWISTED: Loft = Loft {
    shape: Shape::Square(0.3),
    radii: BELLY,
    degree: 2,
    nets: false,
};

/// The bits of every spline wall's control net, and of every spline edge's
/// control points whichever way it runs, of `body`.
fn splines(body: &AtRestBody<f64>) -> [BTreeSet<Vec<[u64; 3]>>; 2] {
    let bits = |points: &[Point3<f64>]| -> Vec<[u64; 3]> {
        points
            .iter()
            .map(|p| [p.x.to_bits(), p.y.to_bits(), p.z.to_bits()])
            .collect()
    };
    let walls = body
        .faces()
        .filter_map(|(f, _)| match body.face_surface(f) {
            Ok(geom::Surface::Nurbs(net)) => Some(bits(net.control())),
            _ => None,
        })
        .collect();
    let edges = body
        .edges()
        .filter_map(|(_, e)| {
            match body
                .get_curve_geom(e.curve)
                .and_then(topo::CurveGeom::certified)?
                .carrier()
            {
                geom::Curve3::Nurbs(c) => {
                    let forward = bits(c.control());
                    let backward = forward.iter().rev().copied().collect();
                    Some(forward.min(backward))
                }
                _ => None,
            }
        })
        .collect();
    [walls, edges]
}

/// **Across**: the four walls are cut once each. Each half keeps the
/// operand's four wall surfaces bit for bit, and the two halves run along
/// the same four section curves, each described as the intersection of the
/// wall and the cap, witnessed at its own middle.
#[test]
fn a_barrel_cut_across_shares_its_cut_and_keeps_its_walls() {
    let halves = halves(BARREL, ACROSS);
    for half in &halves {
        let witnessed = half
            .edges()
            .filter_map(|(_, e)| half.get_curve_geom(e.curve)?.certified())
            .filter(|c| (c.mid_point().z - 0.7).abs() < 1e-6)
            .filter(|c| match c.description() {
                geom_brep::EdgeDescription::Intersection {
                    selector: geom_brep::CurveSelector::Witness(at),
                    ..
                } => at.same_bits(c.mid_point()),
                _ => false,
            })
            .count();
        assert_eq!(witnessed, 4, "the cap's four edges");
    }
    let [above, below] = halves.map(|half| splines(&half));
    let [walls, edges] = splines(&BARREL.body());
    assert_eq!(walls.len(), 4);
    assert_eq!((&above[0], &below[0]), (&walls, &walls));
    let cut: Vec<_> = above[1]
        .intersection(&below[1])
        .filter(|c| !edges.contains(*c))
        .collect();
    assert_eq!(
        cut.len(),
        4,
        "one section curve on each wall, in both halves"
    );
}

/// The square barrel of four stations, half-widths 1, 1.4, 1.4 and 1 at
/// `z = 0, 1, 2, 3`: smooth at degree 2 with one inner knot, at its middle.
fn knotted() -> AtRestBody<f64> {
    let sections: Vec<Section> = [1.0, 1.4, 1.4, 1.0]
        .iter()
        .map(|&r: &f64| {
            let square: ProfileLoop<f64> = RawLoop::polygon(
                [(-r, -r), (r, -r), (r, r), (-r, r)].map(|(x, y)| Point2::new(x, y)),
            );
            vec![square]
        })
        .collect();
    let body = sweep::loft_body::<f64>(
        &sections,
        &stacked_at(&[0.0, 1.0, 2.0, 3.0]),
        &sweep::LoftMatch::InOrder,
        2,
        tol(),
    )
    .expect("the loft builds")
    .body
    .into_body();
    finished("the loft", body, tol())
}

/// The volume of [`knotted`] below its middle, and that between its middle
/// and `d` above it.
///
/// The loft's stations stand at the chord lengths of its corner edges,
/// `√1.32`, 1 and `√1.32`, so its half-width and its height are the
/// quadratic splines through them with one knot at the middle. Below it
/// each is one quadratic of the share `x` of the way there: with
/// `v = 1 − x`, the half-width is `c − (c − 1)·v²` and the height has the
/// Bézier heights 0, `h`, 3/2, where the station at `z = 1` fixes `c` and
/// `h`. A section's area is four times the half-width squared.
fn knotted_volumes(d: f64) -> (f64, f64) {
    let chord = 1.32_f64.sqrt();
    let x = 2.0 * chord / (2.0 * chord + 1.0);
    let v = 1.0 - x;
    let c = (1.4 - v * v) / (1.0 - v * v);
    let h = (1.0 - 1.5 * x * x) / (2.0 * x * v);
    let b = c - 1.0;
    // The half-width squared, and it times `v`, over the stretch.
    let square = c * c - 2.0 * c * b / 3.0 + b * b / 5.0;
    let moment = c * c / 2.0 - c * b / 2.0 + b * b / 6.0;
    let below = 4.0 * ((3.0 - 2.0 * h) * square + 2.0 * (2.0 * h - 1.5) * moment);
    // The half-width is level at the middle, so over `d` it is `c` to `d²`.
    (below, 4.0 * c * c * d)
}

/// A plane level at `d` past the knot of [`knotted`].
fn past_the_knot(d: f64) -> Plane {
    (Point3::new(0.0, 0.0, 1.5 + d), Vec3::new(0.0, 0.0, 1.0))
}

/// **A cut at a loft's knot, or within a few ε of it, is two halves**, by
/// the plane and by a block on each side of it: at the knot, one float step
/// to either side, and at ±0.3, ±1 and ±30 ε. Each edge the plane cuts
/// leaves a sliver of a knot span on one half or the other, which is no
/// feature of the solid. Red where such a sliver is a refusal: of the
/// crossing at the edge's end, or of the wall's row it is a part of.
///
/// *Not yet*: the halves' meshes. Where the cut leaves a strip of wall a
/// float step tall, the mesher asks more rows than it can hold (the SECTARMS
/// row named `how-near-a-bound-cell-a-wall-is-cut-sets-its-whole-lattice`).
#[test]
fn a_barrel_cut_beside_its_knot_is_two_halves() {
    let loft = knotted();
    let e = tol().eps();
    let step = 1.5_f64.next_up() - 1.5;
    for d in [
        0.0,
        step,
        -step,
        0.3 * e,
        -0.3 * e,
        e,
        -e,
        30.0 * e,
        -30.0 * e,
    ] {
        let slab = |z| {
            let slab = brick::<f64>((-5.0, 5.0), (-5.0, 5.0), z, tol());
            let slab = finished("the block", slab, tol());
            topo::intersect(&loft, &slab, tol())
                .unwrap_or_else(|e| panic!("{d:e} past the knot, the block {z:?}: {e:?}"))
                .body()
                .expect("the block holds part of the loft")
                .body
                .clone()
        };
        let got = split(&loft, past_the_knot(d))
            .unwrap_or_else(|e| panic!("{d:e} past the knot, the plane: {e:?}"));
        let side = |part: &topo::splitting::SplitPart<f64>| part.body().expect("a half").clone();
        let (half, past) = knotted_volumes(d);
        for (name, part, want) in [
            ("above, split", side(&got.above), half - past),
            ("below, split", side(&got.below), half + past),
            ("above, cut", slab((1.5 + d, 9.0)), half - past),
            ("below, cut", slab((-5.0, 1.5 + d)), half + past),
        ] {
            let read =
                topo::mass_properties(&part, tol(), topo::test_support::pinned_resolution(tol()))
                    .expect("the half has a volume")
                    .enclosure;
            assert!(
                (read.volume - want).abs() <= read.volume_pad + 1e-9
                    && read.volume_pad <= widest_pad(),
                "{d:e} past the knot, {name}: {} ± {:e}, and the closed form is {want}",
                read.volume,
                read.volume_pad
            );
        }
    }
}

/// **A cut a few ε from a knot builds where the wall is not widest**: a
/// loft of five stations, half-widths 1, 1.4, 1, 1.4 and 1 at `z = 0` to
/// 4, has knots at `z = 1.5` and 2.5, where its walls lean. Cut at the
/// first and at ±3 and ±9 ε from it, its two halves are bodies whose
/// volumes make up the whole's. Red where the sliver of a knot span the
/// cut leaves on one half is a refusal.
#[test]
fn a_leaning_wall_cut_a_few_eps_from_its_knot_is_two_halves() {
    let sections: Vec<Section> = [1.0, 1.4, 1.0, 1.4, 1.0]
        .iter()
        .map(|&r: &f64| {
            let square: ProfileLoop<f64> = RawLoop::polygon(
                [(-r, -r), (r, -r), (r, r), (-r, r)].map(|(x, y)| Point2::new(x, y)),
            );
            vec![square]
        })
        .collect();
    let body = sweep::loft_body::<f64>(
        &sections,
        &stacked_at(&[0.0, 1.0, 2.0, 3.0, 4.0]),
        &sweep::LoftMatch::InOrder,
        2,
        tol(),
    )
    .expect("the loft builds")
    .body
    .into_body();
    let loft = finished("the loft", body, tol());
    let volume = |body: &AtRestBody<f64>| {
        topo::mass_properties(body, tol(), topo::test_support::pinned_resolution(tol()))
            .expect("a volume")
            .enclosure
    };
    let whole = volume(&loft);
    for k in [0.0, 3.0, -3.0, 9.0, -9.0] {
        let got = split(&loft, past_the_knot(k * tol().eps()))
            .unwrap_or_else(|e| panic!("{k} ε past the knot: {e:?}"));
        let [above, below] = [&got.above, &got.below].map(|part| {
            volume(&finished(
                "a half",
                part.body().expect("a half").clone(),
                tol(),
            ))
        });
        let pad = above.volume_pad + below.volume_pad + whole.volume_pad;
        assert!(
            (above.volume + below.volume - whole.volume).abs() <= pad + 1e-9
                && pad <= 3.0 * widest_pad(),
            "{k} ε past the knot: {above:?} and {below:?}, and the whole is {whole:?}"
        );
    }
}

/// **A cut 3 to 9 ε from where the barrel is widest refuses by name**: the
/// divider the star draws square to each corner edge lies that near the
/// plane
/// (`work/sectarms/a-divider-the-star-picks-itself-refuses-where-it-lies-a-few-eps-off-the-plane.md`).
#[test]
fn a_barrel_cut_a_few_eps_from_its_widest_refuses_on_a_divider() {
    let loft = knotted();
    for k in [3.0, -3.0, 9.0, -9.0] {
        let got = split(&loft, past_the_knot(k * tol().eps()));
        assert!(
            matches!(
                got,
                Err(SplitError::Reduce(SplitReduceError::SliverSector { .. }))
            ),
            "{k} ε past the knot: {got:?}"
        );
    }
}

#[test]
fn a_barrel_cut_along_is_two_halves() {
    halves(BARREL, ALONG);
}

#[test]
fn a_barrel_cut_on_a_lean_is_two_halves() {
    halves(BARREL, LEANING);
}

/// Two frusta, cut across, along, and along the ring of edges they meet
/// in, which the plane holds and no chord is minted beside.
#[test]
fn two_frusta_cut_across_along_and_at_their_ring_are_two_halves() {
    for loft in [FRUSTA, FRUSTA.on_nets()] {
        for plane in [ACROSS, ALONG] {
            halves(loft, plane);
        }
        for half in halves(loft, AT_THE_RING) {
            assert_eq!(half.faces().count(), 6, "a frustum");
        }
    }
}

/// **A plane that holds an edge between two walls** cuts there where one
/// wall leaves it to each side (a ring the loft narrows through), and cuts
/// nothing where both fold away from it (a belly's). The two walls' dihedral
/// is read on their own charts.
///
/// Where both leave it to one side with the material round them, a waist's
/// ring, the plane cuts, and that side is two solids that touch along the
/// ring, as a prism over the same outline is. *Not yet*: a block that takes
/// the same side refuses
/// (`work/sectarms/a-boolean-with-a-spline-edge-in-the-others-face-reads-no-normal.md`).
#[test]
fn a_plane_holding_a_ring_edge_cuts_or_only_touches() {
    let x = Vec3::new(1.0, 0.0, 0.0);
    let at_the_ring = (Point3::new(1.0, 0.0, 0.0), x);
    for on in [|l: Loft| l, Loft::on_nets] {
        halves(on(NARROWING), at_the_ring);
        let touched = split(&on(FRUSTA).body(), (Point3::new(1.4, 0.0, 0.0), x)).unwrap();
        assert!(touched.above.body().is_none() && touched.below.body().is_some());
        let [above, below] = halves(on(PINCHED), at_the_ring);
        assert_eq!((above.solids().count(), below.solids().count()), (2, 1));
    }
}

/// **Two pieces that overlap along a spline edge are refused**: the two
/// that touch along a waist's ring, turned to voids of a block, leave the
/// block's own material on both sides of the ring, round one piece and
/// round the other, so its wedges there overlap.
#[test]
fn pieces_that_overlap_along_a_spline_edge_are_refused() {
    let at_the_ring = (Point3::new(1.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0));
    let [pieces, _] = halves(PINCHED.on_nets(), at_the_ring);
    let mut voided = brick::<f64>((0.0, 3.0), (-3.0, 3.0), (-1.0, 3.0), tol());
    let (solid, _) = voided.solids().next().expect("the block's solid");
    let evidence = topo::VoidEvidence {
        shells: pieces
            .shells()
            .map(|(s, _)| (s, topo::VoidContainment::Probed(topo::SolidContainment::In)))
            .collect(),
    };
    let solids = vec![solid; pieces.solids().count()];
    topo::insert_voids(&mut voided, &solids, (*pieces).clone(), &evidence).expect("two voids");
    let sides = |held: &ContactRecords| {
        topo::validate_pseudomanifold(&voided, held, tol()).expect_err("the ring")
    };
    let along_the_ring = sides(&ContactRecords::default())
        .iter()
        .filter_map(|e| match e {
            ValidationError::UnrecordedContact {
                contact: CensusContact::EdgeEdgeOverlap { a, b },
                ..
            } => Some((Cell::Edge(*a), Cell::Edge(*b))),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(along_the_ring.len(), 1, "the ring's two edges");
    let found = sides(&topo::test_support::records(&voided, along_the_ring));
    assert!(
        found
            .iter()
            .any(|e| matches!(e, ValidationError::CoincidentWedgesOverlap { .. })),
        "{found:?}"
    );
}

/// A plane through a corner cuts the two walls that meet there and touches
/// others at the corner alone, whose section with it is that point of
/// their charts: nothing of it is cut along.
#[test]
fn a_loft_cut_through_a_corner_is_two_halves() {
    halves(FRUSTA, AT_A_CORNER);
    halves(FRUSTA.on_nets(), AT_A_CORNER);
    halves(BARREL, AT_A_CORNER);
}

/// A round loft cut across: the section is one closed curve on the two
/// walls' surface, read in every wall's own arcs of it.
#[test]
fn a_round_loft_cut_across_is_two_halves() {
    halves(ROUND, ACROSS);
}

#[test]
fn a_round_loft_cut_along_is_two_halves() {
    halves(ROUND, ALONG);
}

/// A hollow loft: its section across is a ring, whose hole the spline
/// outline around it holds, and along it the cap is two pieces.
#[test]
fn a_hollow_loft_cut_across_and_along_is_two_halves() {
    for half in halves(HOLLOW, ACROSS) {
        assert_eq!(half.shells().count(), 1);
    }
    halves(HOLLOW, ALONG);
}

#[test]
fn a_twisted_loft_cut_across_and_along_is_two_halves() {
    halves(TWISTED, ACROSS);
    halves(TWISTED, ALONG);
}

/// **A cut that clips a belly** leaves on one side a piece of wall with two
/// edges, an arc of the section and the stretch of the wall's own edge
/// between its ends.
#[test]
fn a_cut_that_clips_a_belly_is_two_halves() {
    let x = |c| (Point3::new(c, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0));
    halves(BARREL, x(1.1));
    halves(ROUND, x(1.2));
}

/// **A half is cut again**, across the wall and the cap that the first cut
/// left.
#[test]
fn a_half_is_cut_again_across_its_cap() {
    let first = split(&BARREL.body(), ALONG).unwrap();
    let above = first.above.body().expect("the plane cuts the loft");
    let again = split(above, ACROSS).unwrap_or_else(|e| panic!("the second cut: {e:?}"));
    let want = [(0.7, 2.0), (0.0, 0.7)].map(|z| BARREL.above_between(ALONG, z));
    held(&again, want, "the half cut again");
}

/// **A cut through a notch's inner corner on a wall is two halves**: the
/// frusta less the box `x > 0.3`, `y < 0.2`, `z > 1.5`, cut by a plane that
/// holds the notch's inner edge along `x`, and by one that meets it at the
/// wall alone. The section passes the point on the wall twice, between
/// sides that are splines. Each half is held to the clipped sections, the
/// two to the body they are cut from, and to closed meshes, but for the one
/// whose spline wall passes the point twice. The walls are read as the loft
/// stores them, planes, and on nets
/// (`work/tesslane/a-spline-wall-that-passes-one-point-twice-does-not-mesh.md`).
///
/// Red against: a spline side with no direction at a pinch.
#[test]
fn a_cut_through_a_notchs_corner_on_a_wall_is_two_halves() {
    let notch = brick::<f64>((0.3, 3.0), (-3.0, 0.2), (1.5, 3.0), tol());
    let notch = finished("the notch", notch, tol());
    let at = Point3::new(1.2, 0.2, 1.5);
    // The clipped sections less what the notch takes off them, by the
    // midpoint rule as they are.
    let above = |n: Vec3<f64>| {
        let steps = 40_000;
        let h = 0.5 / f64::from(steps);
        let gone = |z: f64| {
            let r = 1.4 - 0.4 * (z - 1.0);
            let c = n.x * at.x + n.y * at.y + n.z * (at.z - z);
            clipped(&[(0.3, -r), (r, -r), (r, 0.2), (0.3, 0.2)], (n.x, n.y, c))
        };
        let gone: f64 = (0..steps)
            .map(|k| gone(1.5 + h * (f64::from(k) + 0.5)) * h)
            .sum();
        FRUSTA.above((at, n)) - gone
    };
    for (loft, on_nets) in [(FRUSTA, false), (FRUSTA.on_nets(), true)] {
        let notched = topo::subtract(&loft.body(), &notch, tol()).unwrap();
        let notched = &notched.body().unwrap().body;
        for (n, meshes) in [
            (Vec3::new(0.0, -1.0, 1.0), [true, true]),
            (Vec3::new(0.2, -1.0, 1.0), [!on_nets, true]),
        ] {
            let told = format!("the notched frusta, on nets {on_nets}, {n:?}");
            let got = split(notched, (at, n)).unwrap_or_else(|e| panic!("{told}: {e:?}"));
            let halves = [&got.above, &got.below].map(|part| part.body().expect("a half"));
            let [a, b] =
                [(halves[0], n), (halves[1], -n)].map(|(half, n)| measured(half, above(n), &told));
            for (half, _) in halves.iter().zip(meshes).filter(|(_, meshes)| *meshes) {
                let mesh = mesh::tessellate(half, 0.02, tol()).expect("the half tessellates");
                mesh::validate::check_mesh(&mesh).expect("the half's mesh is closed");
            }
            let whole = measured(notched, above(n) + above(-n), "the notched frusta");
            assert!(
                (a.0 + b.0 - whole.0).abs() <= a.1 + b.1 + whole.1 + 1e-12,
                "{told}: {a:?} and {b:?} of {whole:?}"
            );
        }
    }
}

/// **Along two corner edges**, which the plane `x + y = 0` holds whole.
#[test]
fn a_barrel_cut_along_two_corner_edges_is_two_halves() {
    for loft in [BARREL, FRUSTA] {
        halves(loft, (Point3::origin(), Vec3::new(1.0, 1.0, 0.0)));
    }
}

/// **What still refuses, by name**, each as the boolean refuses the same
/// cut:
/// - a plane whose section closes inside a wall, meeting none of its
///   edges (a round loft near its belly), at the wall.
#[test]
fn the_cuts_that_refuse_do_so_by_name() {
    let got = split(
        &ROUND.body(),
        (Point3::new(0.92, 0.92, 1.0), Vec3::new(1.0, 1.0, 0.0)),
    );
    assert!(
        matches!(
            got,
            Err(SplitError::Reduce(SplitReduceError::WallSection {
                why: WallSectionFault::InnerLoop,
                ..
            }))
        ),
        "the section is a loop inside one wall: {:?}",
        got.err()
    );
}

/// The section query states straight edges and conic arcs alone, so it
/// refuses a cut across a spline wall by the edge it cannot state.
#[test]
fn a_section_query_across_a_spline_wall_names_the_edge_it_cannot_state() {
    let (at, n) = ACROSS;
    let plane = topo::test_support::split_plane(at, n, tol());
    let got = topo::splitting::plane_section(&BARREL.body(), &plane, tol());
    assert!(
        matches!(got, Err(topo::splitting::SectionError::EdgeUnstated { .. })),
        "{:?}",
        got.err()
    );
}
