//! **What a fill adds is read whole against another piece of the body**: every
//! corner and window of the piece's faces, at any lean, and no place that the
//! fill or the piece does not have. Round the corner that two fills turn at
//! too: past both walls of an outside corner only the turn's own region holds
//! what they add (`blend/reach.rs`, `turn_reach`).
//!
//! The oracle is the blend of the host alone: a point in it, out of the host as
//! it was and in the other piece, is an overlap that the fill makes.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Affine3, Band, Interval, Mat3, Point3, RigidMotion, Tol, Vec3};
use sweep::blend::{BlendRefusal, Blended, chamfer_edges, fillet_edges};
use sweep::test_support::{at_rest, brick, corners, prism_at, realized};
use topo::boolean::{BooleanError, BooleanOp};
use topo::{AtRestBody, Body, EdgeKey, SolidContainment};

use crate::band_mixed_corner::{Scalar, edge, inset_at, l_prism};
use crate::common::beside::{Said, said};

fn tol() -> Tol {
    Tol::witness()
}

/// The fillet or the chamfer of `edges` at `r`.
fn blended<T: Scalar>(
    round: bool,
    body: &AtRestBody<T>,
    edges: &[EdgeKey],
    r: f64,
) -> Result<Blended<T>, BlendRefusal> {
    let r = T::from_f64(r);
    if round {
        fillet_edges(body, edges, r, tol())
    } else {
        chamfer_edges(body, edges, r, tol())
    }
}

/// Whether `at` is certainly in the one solid of `body`; `None` where it is on
/// the boundary or does not read.
fn holds(body: &Body<f64>, at: Point3<f64>) -> Option<bool> {
    match topo::point_in_solid(body, at, Band::linear(tol()).unwrap(), tol()) {
        Ok(SolidContainment::In) => Some(true),
        Ok(SolidContainment::Out) => Some(false),
        _ => None,
    }
}

/// A host, its edges to fill at `r`, and it filled alone.
struct Host {
    body: AtRestBody<f64>,
    edges: Vec<EdgeKey>,
    alone: AtRestBody<f64>,
    round: bool,
    r: f64,
}

impl Host {
    fn of(body: &Body<f64>, edges: Vec<EdgeKey>, round: bool, r: f64) -> Self {
        let body = at_rest(body, tol());
        let alone = blended(round, &body, &edges, r).expect("the host alone builds");
        Self {
            body,
            edges,
            alone: alone.body,
            round,
            r,
        }
    }

    /// Whether `at` is certainly in what the fill adds.
    fn adds(&self, at: Point3<f64>) -> bool {
        holds(&self.alone, at) == Some(true) && holds(&self.body, at) == Some(false)
    }

    /// What the blend says with `other` laid beside the host, a piece apart.
    fn says(&self, other: &Body<f64>) -> Said {
        self.says_blending(other, &[])
    }

    /// [`Self::says`], the request blending the edges `too` of `other` as well.
    fn says_blending(&self, other: &Body<f64>, too: &[EdgeKey]) -> Said {
        let mut both = topo::Assembled::<f64>::new();
        let mut edges = Vec::new();
        for (body, of_it) in [(&self.body, &self.edges[..]), (&at_rest(other, tol()), too)] {
            let keys = both.graft_finished(body, None, tol()).unwrap();
            edges.extend(of_it.iter().map(|&e| keys.edge(e).unwrap()));
        }
        let both = topo::finish_assembled(both, tol()).unwrap().body;
        let out = blended(self.round, &both, &edges, self.r)
            .unwrap_or_else(|e| panic!("another piece refuses nothing: {:?}", e.error));
        said(&out.made)
    }
}

/// Every point of the lattice of `n` places a side over `[lo, hi]³`.
fn lattice(lo: f64, hi: f64, n: u32) -> impl Iterator<Item = Point3<f64>> {
    let at = move |k: u32| lo + (hi - lo) * (f64::from(k) + 0.5) / f64::from(n);
    (0..n.pow(3)).map(move |k| Point3::new(at(k % n), at(k / n % n), at(k / n / n)))
}

/// **A small cube past both walls of a turn is said**: a boss on a plate, its
/// two base edges from the corner at the origin filled at 0.1, at plan angles
/// sharp, square and blunt, and a cube of side 0.004 wholly in the fill, off the
/// end of either wall. Red where the wedge past both walls is in no reach: a cube there is said
/// nothing of.
#[test]
fn a_cube_past_both_walls_of_a_turn_is_said() {
    let h = 0.002;
    for phi in [0.95, 1.3, core::f64::consts::FRAC_PI_2, 2.0] {
        for round in [true, false] {
            let (body, edges) = inset_at::<f64>(phi);
            let host = Host::of(&body, edges[1..].to_vec(), round, 0.1);
            // The two edges run from the origin along these.
            let along = [(0.0, -1.0), (-phi.sin(), -phi.cos())];
            let past = |p: Point3<f64>| along.iter().all(|(x, y)| p.x * x + p.y * y < -h);
            let mut read = 0;
            let whole = |at: Point3<f64>| {
                let corner = |k: u32| {
                    let off = |bit: u32| if k >> bit & 1 == 0 { -h } else { h };
                    at + Vec3::new(off(0), off(1), off(2))
                };
                at.z > h && past(at) && (0..8).all(|k| host.adds(corner(k)))
            };
            // The first few by height, which stand all over the wedge's foot.
            for at in lattice(-0.1, 0.1, 10).filter(|&at| whole(at)).take(4) {
                read += 1;
                let span = |x: f64| (x - h, x + h);
                let cube = brick(span(at.x), span(at.y), span(at.z), tol());
                let says = host.says(&cube);
                assert_eq!(says, Said::Overlap, "φ {phi}, round {round}, at {at:?}");
            }
            assert!(read > 2, "φ {phi}, round {round}: {read} cubes in the fill");
        }
    }
}

/// **A block that comes to an outside corner is said, though no wall of it
/// meets either band beside a wall**: the same boss, and a block 0.7 wide over
/// the plate, off the corner along its bisector by 0.01 and turned about that
/// corner of its own. All that it shares with the fill is past both walls. At a
/// square corner, the block square to the walls, and at a sharp one, turned by
/// 0.4. At f64 and at Interval. Red where the wedge past both walls is in no
/// reach, by silence.
#[test]
fn a_blocks_corner_past_both_walls_of_a_turn_is_said() {
    a_blocks_corner_past_a_turn::<f64>();
    a_blocks_corner_past_a_turn::<Interval>();
}

fn a_blocks_corner_past_a_turn<T: Scalar + topo::CertifiedPolicy>() {
    for (phi, turn) in [(core::f64::consts::FRAC_PI_2, 0.0_f64), (1.3, 0.4)] {
        let (body, edges) = inset_at::<T>(phi);
        // The bisector out of the corner: against the sum of the two edges'
        // directions, (0, -1) and (-sin φ, -cos φ).
        let out = (phi / 2.0).sin_cos();
        let (ax, ay) = {
            let (s, c) = (turn - core::f64::consts::FRAC_PI_4).sin_cos();
            (c * out.0 - s * out.1, c * out.1 + s * out.0)
        };
        let near = (0.01 * out.0, 0.01 * out.1);
        let at = |p: f64, q: f64| (near.0 + p * ax - q * ay, near.1 + p * ay + q * ax);
        let ring = [at(0.0, 0.0), at(0.7, 0.0), at(0.7, 0.7), at(0.0, 0.7)];
        let (low, tall) = (T::from_f64(0.005), T::from_f64(0.7));
        let block = prism_at::<T>(corners(&ring), low, tall, tol());
        for round in [true, false] {
            let mut both = topo::Assembled::<T>::new();
            let keys = both.graft_finished(&at_rest(&body, tol()), None, tol());
            let keys = keys.unwrap();
            let filled = [edges[1], edges[2]].map(|e| keys.edge(e).unwrap());
            both.graft_finished(&at_rest(&block, tol()), None, tol())
                .unwrap();
            let both = topo::finish_assembled(both, tol()).unwrap().body;
            let out = blended(round, &both, &filled, 0.1);
            let out = out.unwrap_or_else(|e| panic!("φ {phi}, round {round}: {:?}", e.error));
            assert_eq!(said(&out.made), Said::Overlap, "φ {phi}, round {round}");
        }
    }
}

/// The L of [`l_prism`], its inner edge at the origin filled at 0.5.
fn filled_ell(round: bool) -> Host {
    let ell = l_prism::<f64>(1.0);
    let inner = edge(&ell, (0.0, 0.0, 0.0), (0.0, 0.0, 1.0));
    Host::of(&ell, vec![inner], round, 0.5)
}

/// **A slab across a fill is said whichever corner its outline starts at**: a
/// plate 0.05 thick over the L's inner corner, from 0.1 past it, running into
/// both legs and far past them, below the L or over it. The fill adds an
/// overlap beside those there were. Red where a face's corners are taken in
/// the directions of its edges and not of the walk round it: one corner is
/// then missed, and the slab's faces read clear.
#[test]
fn a_slab_across_a_fill_is_said_from_every_corner() {
    for round in [true, false] {
        let host = filled_ell(round);
        for (lo, hi) in [(-0.6, 0.6), (-0.6, 3.0), (-3.0, 0.6)] {
            for z in [(0.25, 0.75), (-3.0, 1.2), (-0.2, 4.0)] {
                let diagonal = |(u, n): (f64, f64)| {
                    let s = core::f64::consts::FRAC_1_SQRT_2;
                    ((n - u) * s, (n + u) * s)
                };
                let mut ring = [(hi, 0.1), (lo, 0.1), (lo, 0.15), (hi, 0.15)].map(diagonal);
                let turns = |r: &[(f64, f64); 4]| {
                    let cross = |k: usize| {
                        let (a, b) = (r[k], r[(k + 1) % 4]);
                        a.0 * b.1 - a.1 * b.0
                    };
                    (0..4).map(cross).sum::<f64>()
                };
                if turns(&ring) < 0.0 {
                    ring.reverse();
                }
                for _ in 0..4 {
                    ring.rotate_left(1);
                    let slab = prism_at(corners(&ring), z.0, z.1 - z.0, tol());
                    let says = host.says(&slab);
                    assert_eq!(says, Said::Overlap, "round {round}, {ring:?}, z {z:?}");
                }
            }
        }
    }
}

/// Draws in `[0, 1)`.
struct Draws(u64);

impl Draws {
    // Splitmix64, its high 53 bits as a fraction.
    fn draw(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        let high = u32::try_from((z ^ (z >> 31)) >> 32).unwrap();
        f64::from(high) / (f64::from(u32::MAX) + 1.0)
    }

    fn within(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.draw()
    }

    fn vector(&mut self) -> Vec3<f64> {
        let mut one = || self.within(-1.0, 1.0);
        Vec3::new(one(), one(), one()).normalize()
    }
}

/// **A piece at any lean beside a fill is said where it overlaps, and only
/// there**: boxes and frames, turned every way, a wall of each through a place
/// in the fill or a little off it, beside an L's one fill and a trough's two.
/// Against the points of the fill at the origin, a sixteenth of its box apart:
/// a piece that holds one is never passed over, and one that is said for
/// certain to overlap holds one, or shares a definite volume more with the
/// filled host than with the host. Red where an overlap is silent, and where
/// one is said that is not there.
#[test]
fn a_leaning_piece_beside_a_fill_is_said_as_its_points_say() {
    let mut draws = Draws(11);
    for round in [true, false] {
        let trough = [
            (-1.0, -1.0),
            (1.9, -1.0),
            (1.9, 1.0),
            (0.9, 1.0),
            (0.9, 0.0),
            (0.0, 0.0),
            (0.0, 1.0),
            (-1.0, 1.0),
        ];
        let trough = prism_at::<f64>(corners(&trough), 0.0, 1.0, tol());
        let edges = [0.0, 0.9].map(|x| edge(&trough, (x, 0.0, 0.0), (x, 0.0, 1.0)));
        for host in [
            filled_ell(round),
            Host::of(&trough, edges.to_vec(), round, 0.3),
        ] {
            let r = host.r;
            let places = lattice(-r, r, 16);
            let fill: Vec<Point3<f64>> = places.filter(|&at| host.adds(at)).collect();
            assert!(fill.len() > 80, "{} points of the fill", fill.len());
            let (mut in_it, mut said_so) = (0, 0);
            for k in 0..20 {
                let size = [0.0; 3].map(|_| r * draws.within(0.05, 1.5));
                let [x, y, z] = size.map(|s| (-s, s));
                let mut piece = brick(x, y, z, tol());
                if k % 3 == 0 {
                    let hole = [size[0], size[1]].map(|s| s * draws.within(0.2, 0.9));
                    let [x, y] = hole.map(|s| (-s, s));
                    let hole = brick(x, y, (z.0 - 1.0, z.1 + 1.0), tol());
                    piece = realized(BooleanOp::Subtract, &piece, &hole, tol());
                }
                // A wall of the piece near a place in the fill.
                let near = fill[k * 97 % fill.len()] + draws.vector() * (0.05 * r);
                let axis = draws.vector();
                let other = draws.vector();
                let (u, v) = (axis.cross(other).normalize(), axis);
                let turn = Mat3::from_cols(u, v, u.cross(v));
                let on_wall = Vec3::new(size[0], draws.within(-1.0, 1.0) * size[1], 0.0);
                let at = Affine3::from_parts(turn, near - Point3::origin() - turn * on_wall);
                let at: RigidMotion<f64> = geom_core::test_support::rigid(&at, tol());
                let piece = topo::transform_rigid(&piece, &at).unwrap();
                let held = fill.iter().any(|&p| holds(&piece, p) == Some(true));
                let says = host.says(&piece);
                let what = format!("round {round}, r {r}, draw {k}: {says:?}");
                in_it += usize::from(held);
                said_so += usize::from(says == Said::Overlap);
                assert!(
                    !held || says != Said::Clear,
                    "{what}, and it holds the fill"
                );
                if says == Said::Overlap && !held {
                    let body = at_rest(&piece, tol());
                    let shares = [&host.alone, &host.body].map(|of| shared(of, &body));
                    let more = match shares {
                        [Some(filled), Some(bare)] => filled > bare,
                        // A meet in the band says nothing: finer points do.
                        _ => lattice(-r, r, 64)
                            .any(|p| holds(&piece, p) == Some(true) && host.adds(p)),
                    };
                    assert!(more, "{what}, and it shares no more: {shares:?}");
                }
            }
            assert!(in_it > 5 && said_so > 5, "{in_it} overlap, {said_so} said");
        }
    }
}

/// The volume that `a` and `b` share; `None` where how they meet is within the
/// band.
fn shared(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> Option<f64> {
    let sweep = topo::boolean::SweepStrategy::Realized;
    let met = topo::boolean::boolean_op_with(BooleanOp::Intersect, a, b, sweep, tol());
    let met = match met {
        Ok(met) => met,
        Err(BooleanError::Escalated(_)) => return None,
        Err(e) => panic!("the two meet: {e:?}"),
    };
    Some(met.body().map_or(0.0, |b| {
        topo::test_support::pinned_volume("what they share", &b.body, tol()).volume
    }))
}

/// **A wall a hair off a chamfer's face overlaps nothing**, and one in it by
/// more than the band does: a slab whose wall is parallel to the strip on
/// `x + y = 0.5` of the L, on its far side, at each gap `δ` from it. Off it by
/// `1e-3` down to `30 ε` the slab is clear, and in it by as much it overlaps.
/// Within ε either way it rests on the strip, and overlaps nothing, as the
/// filled L and the slab assembled say. Beside the round, whose own face is
/// nowhere near, all of them are clear. Red where a place outside the material
/// by less than some slack is taken as in it.
#[test]
fn a_wall_a_hair_off_a_strip_overlaps_nothing() {
    for round in [true, false] {
        let host = filled_ell(round);
        let eps = tol().eps();
        for gap in [1e-3, 100.0 * eps, 30.0 * eps, 0.5 * eps] {
            for side in [1.0, -1.0] {
                // The wall `x + y = 0.5 + √2·δ`, half a metre wide.
                let s = core::f64::consts::FRAC_1_SQRT_2;
                let place = |along: f64, out: f64| {
                    let d = 0.5 * s + side * gap + out;
                    ((d - along) * s, (d + along) * s)
                };
                let ring = [
                    place(-0.15, 0.0),
                    place(-0.15, 0.2),
                    place(0.15, 0.2),
                    place(0.15, 0.0),
                ];
                let slab = prism_at(corners(&ring), 0.25, 0.5, tol());
                let rests = gap < eps;
                let want = if side < 0.0 && !round && !rests {
                    Said::Overlap
                } else {
                    Said::Clear
                };
                assert_eq!(host.says(&slab), want, "round {round}, {side} × {gap}");
                let mut both = topo::Assembled::<f64>::new();
                for body in [&host.alone, &at_rest(&slab, tol())] {
                    both.graft_finished(body, None, tol()).unwrap();
                }
                let found = topo::finish_assembled(both, tol()).unwrap().findings;
                let what = format!("round {round}, {side} × {gap}, assembled: {found:?}");
                assert_eq!(!found.is_empty(), want == Said::Overlap, "{what}");
            }
        }
    }
}

/// **What the other piece held of the host is no overlap of the fill's.** A
/// rod lies across the L's filled corner, along the strip and off it by half
/// the band's zero width, so that it is not read clear, and its ends are in the
/// L's legs. Undecided is all that can be said. Red where an end of the rod in
/// the blended L counts without having been out of the L as it was.
#[test]
fn a_rod_whose_ends_were_in_the_host_is_not_said_in_its_fill() {
    let host = filled_ell(false);
    let (s, r) = (core::f64::consts::FRAC_1_SQRT_2, 0.05);
    let origin = geom_core::Point2::new(0.0, 0.0);
    let rod = sweep::test_support::cylinder_of_arcs_at(2, r, origin, -0.5, 1.0, tol());
    let along = Vec3::new(s, -s, 0.0);
    let out = Vec3::new(s, s, 0.0);
    let turn = Mat3::from_cols(out, Vec3::new(0.0, 0.0, 1.0), along);
    let off = 0.5 * s + r + 5e-10;
    let at = Affine3::from_parts(turn, out * off + Vec3::new(0.0, 0.0, 0.5));
    let at: RigidMotion<f64> = geom_core::test_support::rigid(&at, tol());
    let rod = topo::transform_rigid(&rod, &at).unwrap();
    let end = Point3::origin() + out * off + along * 0.49 + Vec3::new(0.0, 0.0, 0.5);
    assert_eq!(holds(&host.body, end), Some(true), "its end is in a leg");
    assert_eq!(host.says(&rod), Said::Undecided);
}

/// **What the request takes off the other piece overlaps no fill.** A block's
/// convex corner at `(0.2, 0.2)` holds the middle of the L's fill, and the
/// request chamfers that corner too, back past the whole of the fill. Red where
/// a place in the block as it was counts, though the request does not leave it
/// there.
#[test]
fn a_block_the_request_cuts_back_from_the_fill_is_not_said_in_it() {
    let host = filled_ell(false);
    let block = brick((-1.0, 0.2), (-1.0, 0.2), (-0.5, 1.5), tol());
    let corner = edge(&block, (0.2, 0.2, -0.5), (0.2, 0.2, 1.5));
    assert_eq!(
        host.says(&block),
        Said::Overlap,
        "as it was, it is in the fill"
    );
    let says = host.says_blending(&block, &[corner]);
    assert_ne!(says, Said::Overlap, "cut back, it is not");
}
