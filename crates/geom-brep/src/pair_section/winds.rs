//! **How a fitted loop winds about a surface**: its integer turns about
//! each of the surface's essential channels, read over a chain limb 3
//! proved the loop one arc in, in ℝ³ — about the axis on a cylinder and on a cone;
//! about the axis and about the core circle on a ring torus. A sphere has none: every
//! loop on it is null. On the surface these are the loop's turns in the
//! chart's periodic parameters; they are read here in ℝ³, where they
//! stay defined off the surface.
//!
//! # The lever
//!
//! A channel is the angle of a point about a centre in a plane: about
//! the axis, the point's projection on the plane square to it; about the
//! core, its meridian coordinates `(ρ − R, h)`. The loop is read over
//! its pieces, each a stretch of the carrier beside a convex set holding
//! it, carried through the map in interval arithmetic into an interval
//! rectangle. Where that rectangle misses the centre, the angle turns by
//! less than `π` along the stretch, and its turning is the principal
//! difference of its ends' angles. The pieces' turnings sum to the
//! loop's, a whole number of turns where the loop closes.
//!
//! About an axis the convex set need not be a box. Where a piece comes as
//! smaller boxes that cover it, it misses the axis where they all lie on one
//! side of a plane through the axis ([`Channel::beside`]): the half-space
//! there is convex, and holds the piece. A box square to the world reaches
//! an axis askew to it well before the piece in it does.
//!
//! **The ends are read at `f64`**, uncertified: a piece's end is `C(t)`
//! evaluated, within its evaluation rounding of the true point, and the
//! rectangle puts the stretch at least the chain's rung from the centre
//! (the pieces are padded boxes, below), so its angle is off by at most
//! that rounding over the rung. The premise is that the rung is many
//! orders above the rounding (`1e-15` of the loop's size). The ladder's
//! narrowest rung is its twentieth, `2.4e-7` of the march's extent, and
//! never under its floor of eight ε; at the floor itself, a loop a
//! kilometre across at ε = `1e-12` reads its ends to about `1e-2` rad. Then a principal difference read within `3π/4`
//! of zero is the true turning to within far less than the `π/4` left
//! before a wrong branch, and a piece read past it refuses. Neighbouring
//! pieces share their end, evaluated once each side at the same
//! parameter, so the ends' errors cancel along the loop and only the
//! loop's own closing gap is left in the sum.
//!
//! # The pieces
//!
//! A loop certified on a spline's chart is read over its chart tube's
//! windows, each imaged on the wall
//! (`pair_section::cells`, `Enclosure::winding`, which
//! says why each box holds what a piece must). What follows is said of a
//! marched loop, and from the walk on it is said of both; no window is a
//! gate.
//!
//! A marched loop's pieces are its narrow chain: limb 3's cover of the
//! carrier at the narrowest rung it proves one arc over, each box padded
//! by that rung (C2 limb 3). The tube, the widest rung's chain, is
//! proved the same way and would read the same turns, but its boxes
//! reach across a small loop and meet far along the chain, which the
//! once-round reading below refuses. Each box
//! is convex and holds its stretch of the carrier (the hull's
//! convex-hull property). Limb 3 proves the section's points in the
//! chain one arc: one connected piece of it in each box, consecutive
//! boxes' pieces sharing a point. Walk the component through the pieces
//! in the chain's order, from a shared point to the next inside each
//! piece; the straight homotopy from that walk to the carrier, stretch
//! by stretch, stays inside the boxes, so where no box's rectangle
//! reaches a centre the walk winds as the carrier does. That needs no
//! bound on how far a point of the component lies from the carrier.
//!
//! **At the seam** the last box's piece and the first's share a point,
//! as every other neighbouring pair's do. Limb 3 proves it of an ℝ³
//! chain whose carrier's ends are not read apart and neither of which is
//! a node, and of a chart chain whose image closes in the chart as well
//! (`ssi::one_arc`). Of any other chain it is a premise, which nothing
//! checks (`work/ssi/winds-presumes-a-seam-link-that-limb-three-may-not-have-made.md`).
//! The homotopy, [`once_round`]'s wrap and [`gated`]'s
//! neighbour rest on it.
//!
//! **The walk winds as many times round the component as it goes
//! round it**, a number `m` limb 3 does not fix: it puts a piece in
//! every box and links neighbours, but a walk could double back
//! (`m = 0`) or go round twice. So the carrier's turns are `m` times
//! the component's. Where they are not zero the component is essential,
//! whatever `m` is. Where the box holding the whole chain clears a
//! centre, the component, inside it, is null about that channel. A null
//! reading that neither settles needs `m ≠ 0`, and the walk is then
//! shown once round ([`once_round`], [`gated`]), or the reading refuses
//! `Unordered`. A [`Winding`]'s numbers are the carrier's turns, the
//! component's where the walk is once round.
//!
//! Once round by runs ([`once_round`]): group the
//! chain into runs of consecutive boxes; each run's pieces form one
//! connected arc of the component (neighbours share a point), so the
//! runs cover the component by arcs. Where no box of a run meets a box
//! of a run that is not its neighbour, and there are at least four runs,
//! each arc meets only its two neighbours, so the arcs lie round the
//! component in the runs' order, and the walk, stepping from each to
//! the next, goes round once. Its turns are the component's, up to the
//! sign the component's orientation takes, which essentiality does not
//! read.
//!
//! Where the chain comes back near itself (two lobes of a loop near a
//! node), runs that far apart meet, and the walk is shown once round by
//! a gate instead ([`gated`]): one piece the walk must cross, at a
//! slice of its box that no other box reaches.

use crate::ssi::enclose::Box3;
use geom::{Curve3, Surface};
use geom_core::{Bounds as _, Ends, Interval, Point3, Vec3};

/// **One piece of a loop**: a box holding the carrier over the
/// parameter span beside it and the section's stretch there, and the
/// axis limb 3 read that stretch a graph over the slices square to, where
/// it read one (module docs): a piece without one is no gate.
pub(crate) type Piece = (Box3, Option<Vec3<f64>>, (f64, f64));

/// The pieces a marched chain is: limb 3 read each link a graph over its
/// axis.
pub(crate) fn of_chain(chain: &[crate::ssi::certify::ChainBox<f64>]) -> Vec<Piece> {
    chain
        .iter()
        .map(|&(b, e, span)| (b, Some(e), span))
        .collect()
}

/// **A loop's turns about one surface's channels**: about its axis
/// (cylinder, cone and torus) and about its core circle (torus); zero on a
/// channel the surface does not have.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Winding {
    /// Turns about the axis.
    pub about_axis: i64,
    /// Turns about the core circle.
    pub about_core: i64,
}

impl Winding {
    /// Whether the loop is essential on the surface: it turns about one
    /// of its channels.
    #[must_use]
    pub fn essential(self) -> bool {
        self.about_axis != 0 || self.about_core != 0
    }
}

/// **Why a loop's winding was not read.**
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(any(test, feature = "test-support"), derive(strum::VariantArray))]
pub enum WindsRefusal {
    /// The carrier is not a spline.
    NotSpline,
    /// A piece's rectangle reaches a channel's centre, or turns too far
    /// to be read from its ends.
    Unseparated,
    /// The pieces do not tile the carrier's span in order.
    Untiled,
    /// The walk through the pieces is not shown to run round the
    /// component once ([`once_round`]).
    Unordered,
    /// The loop's turning is not a whole number of turns: it does not
    /// close.
    Open,
    /// A piece's turning is not a finite angle: a point of the carrier
    /// stands past the format's range.
    NotFinite,
}

impl WindsRefusal {
    /// **The one sentence this refusal is rendered by.**
    #[must_use]
    pub const fn sentence(self) -> &'static str {
        match self {
            Self::NotSpline => "the loop's carrier is not a spline",
            Self::Unseparated => {
                "a piece of the loop's tube reaches the axis or core it turns about, or turns \
                 too far to be read from its ends"
            }
            Self::Untiled => "the loop's tube does not tile its carrier in order",
            Self::Unordered => "the walk through the loop's tube is not shown to run round it once",
            Self::Open => "the loop's turns are not a whole number",
            Self::NotFinite => "a piece of the loop turns by an angle that is not finite",
        }
    }

    /// **The recourse every rendering of this refusal ends with**: a
    /// kernel defect where what the march built contradicts it, and "not
    /// yet" where the reading does not settle a loop, which a looser
    /// tolerance only makes worse by coarsening its chain, and the format's
    /// range where a carrier point is not finite.
    #[must_use]
    pub const fn recourse(self) -> &'static str {
        match self {
            // Unreachable through a carry: `Tube::of` refuses a carrier that
            // is not a spline as a desync before any winding is read, and so
            // does a chart loop's first reading (`Enclosure::first`). No row
            // reaches it.
            Self::NotSpline
            // The chain is one box per span of the carrier's refined
            // vector, or its halves, so it tiles the branch's span; the carry row that reads
            // marched loops' winding about a wall's axis
            // (`close_rings_carry_counted_and_marched`) refuses on a break. A
            // chart loop's pieces are its tube's windows, whose spans tile it
            // the same way (`a_loop_on_the_wall_is_carried_on_a_periodic_carrier`).
            | Self::Untiled
            // A closed fit's ends are one point to its rounding, a gap many
            // orders below `CLOSING_SLACK`; the same carry row refuses on a
            // regression.
            | Self::Open => geom_core::KERNEL_DEFECT_ENDING,
            Self::Unseparated | Self::Unordered => geom_core::NOT_YET_ENDING,
            Self::NotFinite => geom_core::RANGE_ENDING,
        }
    }
}

/// **The largest principal difference trusted as a piece's turning**:
/// `3π/4`, leaving `π/4` before the branch cut, which an end's angle
/// error (its rounding over the chain's rung, module docs) cannot cross.
pub(super) const TRUSTED_TURN: f64 = 0.75 * core::f64::consts::PI;

/// **How far the turns may miss a whole number and still close**, in
/// radians: the loop's closing gap (its fitted ends one point to the
/// fit's rounding) over its distance from the centre, at least the
/// chain's rung, is many orders below `0.25`; a sum past it is a loop
/// that does not close.
const CLOSING_SLACK: f64 = 0.25;

/// One channel: the angle of a point about its centre, and a piece's
/// box clearing it.
#[derive(Clone, Copy, Debug)]
enum Channel {
    /// About the surface's axis, read in its frame (`u_ref`, `v_ref`).
    Axis(geom::Frame<f64>),
    /// About a torus's core circle: the circle of its major radius on
    /// its frame. Its seam is the torus's own and no reading here reads
    /// it.
    Core(geom::Circle<f64>),
}

/// An `f64` as its point interval.
fn lift(v: f64) -> Interval {
    // from_f64: concrete — a literal, a stored radius or a stored direction's component,
    //   each the f64 it is held as
    <Interval as geom_core::Real>::from_f64(v)
}

/// Whether the interval `x` excludes zero; never where it is refused.
fn clears(x: Interval) -> bool {
    x.ends().is_some_and(|x| x.mig() > 0.0)
}

impl Channel {
    #[expect(
        clippy::disallowed_methods,
        reason = "a circle's centre frame, which a circle stores: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
    )]
    fn azimuth(self, p: Point3<f64>) -> geom::Azimuth<f64> {
        match self {
            Self::Axis(frame) => frame.azimuth(p),
            Self::Core(circle) => {
                let frame = circle.frame();
                let (_, rho) = super::square_part(p - frame.origin(), frame.axis());
                geom::Azimuth::tube(frame.height(p), rho, circle.radius())
            }
        }
    }

    /// Whether the box `b` clears the centre in the channel's plane: a
    /// certified sign, so the frame is read as every certified partner
    /// read takes a stored frame, the enclosure of its polar factor
    /// ([`crate::ssi::residual::certified_frame`]). The channel's `f64`
    /// azimuth ([`Self::azimuth`]) reads the stored entries, which are
    /// that rotation to rounding: the box is cleared on the carrier the
    /// azimuth rounds.
    #[expect(
        clippy::disallowed_methods,
        reason = "a circle's centre frame, which a circle stores: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
    )]
    fn clear(self, b: Box3) -> bool {
        let b = Vec3::new(b.x, b.y, b.z);
        match self {
            Self::Axis(frame) => {
                let [x, y] = in_plane(&frame, b);
                clears(x) || clears(y)
            }
            Self::Core(circle) => {
                let (h, rho) = over_core(&circle.frame(), b);
                clears(rho - lift(circle.radius())) || clears(h)
            }
        }
    }
}

impl Channel {
    /// Whether every one of `parts` lies strictly on `toward`'s side of the
    /// plane through the axis square to `toward`'s direction from it, a
    /// certified sign as [`Self::clear`]'s is. Any `toward` is sound. Never
    /// about a core, about which no half-plane is a convex set of ℝ³, and
    /// never where there are no parts.
    fn beside(self, parts: &[Box3], toward: Point3<f64>) -> bool {
        let Self::Axis(frame) = self else {
            return false;
        };
        let point = Vec3::new(lift(toward.x), lift(toward.y), lift(toward.z));
        let [x, y] =
            in_plane(&frame, point).map(|c| c.ends().map(|c| geom::mid_param(c.lo(), c.hi())));
        let (Some(x), Some(y)) = (x, y) else {
            return false;
        };
        !parts.is_empty()
            && parts.iter().all(|b| {
                let [p, q] = in_plane(&frame, Vec3::new(b.x, b.y, b.z));
                (p * lift(x) + q * lift(y))
                    .ends()
                    .is_some_and(|s| s.lo() > 0.0)
            })
    }
}

/// The box `b`'s offset from `frame`'s origin along its polar factor's
/// `u` and `v` ([`crate::ssi::residual::certified_frame`]).
fn in_plane(frame: &geom::Frame<f64>, b: Vec3<Interval>) -> [Interval; 2] {
    let (o, [u, v, _]) = crate::ssi::residual::certified_frame(frame);
    let w = b - o;
    [w.dot(u), w.dot(v)]
}

/// The box `b`'s height over the core's plane and its reach from the
/// core's axis, the frame read on its polar factor as [`in_plane`] reads
/// it.
fn over_core(frame: &geom::Frame<f64>, b: Vec3<Interval>) -> (Interval, Interval) {
    let (o, [_, _, a]) = crate::ssi::residual::certified_frame(frame);
    let w = b - o;
    (w.dot(a), a.cross(w.cross(a)).norm())
}

/// The essential channels of `surface`.
fn channels(surface: &Surface<f64>) -> Vec<Channel> {
    match (surface, surface.frame()) {
        (
            Surface::Cylinder { .. } | Surface::EllipticCylinder { .. } | Surface::Cone(_),
            Some(frame),
        ) => vec![Channel::Axis(frame)],
        // The core's radius is the ring's major, a size.
        (Surface::Torus { ring, .. }, Some(frame)) => vec![
            Channel::Axis(frame),
            Channel::Core(geom::Circle::new(frame, ring.major())),
        ],
        _ => Vec::new(),
    }
}

/// **The winding of the closed carrier over `span` about `surface`**,
/// read over `pieces` (module docs), which tile the span in order and
/// whose walk runs round the component once. `parts` holds, piece by piece,
/// boxes that cover what the piece's box holds of the carrier and of the
/// section, where the caller has them, and is empty where it has none.
///
/// # Errors
///
/// [`WindsRefusal`].
pub(crate) fn winding(
    surface: &Surface<f64>,
    carrier: &Curve3<f64>,
    (lo, hi): (f64, f64),
    pieces: &[Piece],
    parts: &[Vec<Box3>],
) -> Result<Winding, WindsRefusal> {
    let chans = channels(surface);
    if chans.is_empty() {
        return Ok(Winding::default());
    }
    let Some(Ok(net)) = carrier.clamped_net((lo, hi)) else {
        return Err(WindsRefusal::NotSpline);
    };
    let tiled = pieces.first().is_some_and(|(_, _, (a, _))| *a == lo)
        && pieces.last().is_some_and(|(_, _, (_, b))| *b == hi)
        && pieces.windows(2).all(|w| w[0].2.1 == w[1].2.0);
    if !tiled {
        return Err(WindsRefusal::Untiled);
    }
    let mut turns = [0i64; 2];
    for (k, &chan) in chans.iter().enumerate() {
        let mut total = 0.0;
        for (i, &(enclosure, _, (a, b))) in pieces.iter().enumerate() {
            let delta = {
                let from = chan.azimuth(net.eval(a)).near(0.0);
                chan.azimuth(net.eval(b)).near(from) - from
            };
            if !delta.is_finite() {
                return Err(WindsRefusal::NotFinite);
            }
            let beside = || {
                let toward = net.eval(geom::mid_param(a, b));
                parts.get(i).is_some_and(|p| chan.beside(p, toward))
            };
            if delta.abs() > TRUSTED_TURN || !(chan.clear(enclosure) || beside()) {
                return Err(WindsRefusal::Unseparated);
            }
            total += delta;
        }
        // period: owed — should read its carrier's or chart's period; filed in
        // work/onecopy/a-turn-read-off-a-value-or-a-literal-remains-at-f64.md
        let whole = (total / core::f64::consts::TAU).round();
        // period: owed — should read its carrier's or chart's period; filed in
        // work/onecopy/a-turn-read-off-a-value-or-a-literal-remains-at-f64.md
        if (total - whole * core::f64::consts::TAU).abs() > CLOSING_SLACK {
            return Err(WindsRefusal::Open);
        }
        #[allow(clippy::cast_possible_truncation)]
        {
            turns[k] = whole as i64;
        }
    }
    // A null reading the whole chain's box does not settle needs the
    // walk once round (module docs).
    let hull = hull(pieces);
    let unsettled = chans
        .iter()
        .zip(turns)
        .any(|(chan, t)| t == 0 && !hull.is_some_and(|h| chan.clear(h)));
    if unsettled && !(once_round(pieces) || gated(pieces)) {
        return Err(WindsRefusal::Unordered);
    }
    Ok(Winding {
        about_axis: turns[0],
        about_core: turns[1],
    })
}

/// **Whether the walk through `pieces` runs round once** (module docs):
/// for some run length `k` (`1, 2, 4, …`) giving at least four runs of
/// consecutive pieces (the last taking the remainder, the runs read
/// round the closed chain), every pair of boxes that are not certainly
/// apart lies in one run or in neighbouring ones.
fn once_round(pieces: &[Piece]) -> bool {
    let n = pieces.len();
    let met: Vec<(usize, usize)> = (0..n)
        .flat_map(|i| (i + 1..n).map(move |j| (i, j)))
        .filter(|&(i, j)| !matches!(meet(pieces[i].0, pieces[j].0), Meet::Apart))
        .collect();
    let mut k = 1;
    while n / k >= 4 {
        let runs = n / k;
        let run = |i: usize| (i / k).min(runs - 1);
        let near = |i: usize, j: usize| {
            let d = run(j) - run(i);
            d <= 1 || d == runs - 1
        };
        if met.iter().all(|&(i, j)| near(i, j)) {
            return true;
        }
        k *= 2;
    }
    false
}

/// The box holding every piece, `None` where one is refused. Both
/// sides certified, the hull of their brackets is a sound bracket of
/// the hull, so minting it from their endpoints launders nothing.
fn hull(pieces: &[Piece]) -> Option<Box3> {
    let join = |p: Interval, q: Interval| {
        let (p, q) = (p.ends()?, q.ends()?);
        Some(Interval::from_bounds(
            p.lo().min(q.lo()),
            p.hi().max(q.hi()),
        ))
    };
    let (first, rest) = pieces.split_first()?;
    rest.iter().try_fold(first.0, |h, (b, _, _)| {
        Some(Box3 {
            x: join(h.x, b.x)?,
            y: join(h.y, b.y)?,
            z: join(h.z, b.z)?,
        })
    })
}

/// Two boxes against each other: certainly apart, meeting in a box, or
/// not read (a refused side).
enum Meet {
    Apart,
    In(Box3),
    Unread,
}

/// `a ∩ b`. Both sides certified, the intersection of their brackets
/// is a sound bracket of the intersection, so minting it from their
/// endpoints launders nothing.
fn meet(a: Box3, b: Box3) -> Meet {
    let mut out = [lift(0.0); 3];
    for (k, (p, q)) in [(a.x, b.x), (a.y, b.y), (a.z, b.z)].into_iter().enumerate() {
        let Some((p, q)) = p.ends().zip(q.ends()) else {
            return Meet::Unread;
        };
        let (lo, hi) = (p.lo().max(q.lo()), p.hi().min(q.hi()));
        if lo > hi {
            return Meet::Apart;
        }
        out[k] = Interval::from_bounds(lo, hi);
    }
    Meet::In(Box3 {
        x: out[0],
        y: out[1],
        z: out[2],
    })
}

/// The range of `x · e` over the box `b`, `None` where refused.
fn along(b: Box3, e: Vec3<f64>) -> Option<(f64, f64)> {
    let s = b.x * lift(e.x) + b.y * lift(e.y) + b.z * lift(e.z);
    s.ends().map(Ends::pair)
}

/// **Whether some piece is a gate the walk crosses once** (module
/// docs): a box `K` whose meets with its two neighbours lie, along its
/// axis `e`, on either side of a slice `x · e = σ` that no other box's
/// meet with `K` reaches. The piece in `K` is a graph over the slices,
/// so the component crosses that slice inside `K` at one point `x`, on
/// no other box; the walk passes `x` only on its stretch through `K`,
/// which runs from one side of the slice to the other, monotone along
/// `e`, so once. The walk's degree is one.
fn gated(pieces: &[Piece]) -> bool {
    let n = pieces.len();
    n >= 3
        && (0..n).any(|i| {
            let (k, Some(e), _) = pieces[i] else {
                return false;
            };
            if !(e.x.is_finite() && e.y.is_finite() && e.z.is_finite()) {
                return false;
            }
            let side = |j: usize| match meet(pieces[j].0, k) {
                Meet::In(m) => along(m, e),
                Meet::Apart | Meet::Unread => None,
            };
            let (Some(a), Some(b)) = (side((i + n - 1) % n), side((i + 1) % n)) else {
                return false;
            };
            let gap = if a.1 < b.0 {
                (a.1, b.0)
            } else if b.1 < a.0 {
                (b.1, a.0)
            } else {
                return false;
            };
            let mut others = Vec::new();
            for j in (0..n).filter(|&j| j != i && j != (i + 1) % n && j != (i + n - 1) % n) {
                match meet(pieces[j].0, k) {
                    Meet::Apart => {}
                    Meet::In(m) => match along(m, e) {
                        Some(r) => others.push(r),
                        None => return false,
                    },
                    Meet::Unread => return false,
                }
            }
            others.sort_by(|p, q| p.0.total_cmp(&q.0));
            let mut from = gap.0;
            for (lo, hi) in others {
                if hi <= from {
                    continue;
                }
                if lo > from {
                    return from < gap.1.min(lo);
                }
                from = hi;
            }
            from < gap.1
        })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::{
        Box3, Piece, Winding, WindsRefusal, gated, in_plane, lift, once_round, over_core, winding,
    };
    use geom::{Curve3, Surface};
    use geom_core::{Interval, Point3, Real as _, Vec3};

    /// **A channel clears a box on its frame's polar factor** (decision
    /// 1, PR 7131), the carrier the `Interval` lift reads: on 4,096 tilted
    /// frames placed out to 10 km, a point a near-graze `≤ 1e-12` off each
    /// stored plane 10 to 20 km out along its seam, the axis channel's
    /// in-plane offsets and the core's height hold their double-double
    /// truths on the polar factor ([`crate::ssi::residual::polar_truth`]).
    /// Red under the stored entries lifted as points (the old `clear`),
    /// and under them squared at the scalar.
    #[test]
    fn a_channel_clears_a_box_on_its_frames_polar_factor() {
        use crate::ssi::residual::polar_truth::{coordinate, holds, poses};
        for (n, (frame, p)) in poses(4096, 1e4).into_iter().enumerate() {
            let b = Vec3::new(p.x, p.y, p.z).map(Interval::from_f64);
            let [x, y] = in_plane(&frame, b);
            let (h, _) = over_core(&frame, b);
            for (j, got) in [(0, x), (1, y), (2, h)] {
                assert!(
                    holds(got, coordinate(&frame, p, j)),
                    "draw {n}, column {j}: {got:?} misses the polar truth"
                );
            }
        }
    }

    /// The loop's pieces: each knot span's control hull, padded by `pad`.
    fn pieces(c: &Curve3<f64>, pad: f64) -> Vec<Piece> {
        let Curve3::Nurbs(net) = c else {
            return Vec::new();
        };
        let lifted = net.fixture_at(lift);
        let g = Interval::from_bounds(-pad, pad);
        let knots: Vec<f64> = net.knot_values().breakpoints().collect();
        knots
            .windows(2)
            .map(|w| {
                let b = lifted.span_enclosure(w[0], w[1]).expect("a hull");
                (
                    Box3 {
                        x: b.x + g,
                        y: b.y + g,
                        z: b.z + g,
                    },
                    Some((net.eval(w[1]) - net.eval(w[0])).normalize()),
                    (w[0], w[1]),
                )
            })
            .collect()
    }

    /// A closed spline through the points of `f` at `n` stations round
    /// a turn, interpolated piecewise-linearly (degree 1), so the test
    /// fixes what the loop is.
    fn polygon(n: usize, f: impl Fn(f64) -> Point3<f64>) -> Curve3<f64> {
        use core::num::NonZeroUsize;
        let one = NonZeroUsize::new(1).unwrap();
        let two = NonZeroUsize::new(2).unwrap();
        #[allow(clippy::cast_precision_loss)]
        let t = |i: usize| i as f64 / n as f64;
        let mut runs = vec![(0.0, two)];
        runs.extend((1..n).map(|i| (t(i), one)));
        runs.push((1.0, two));
        let knots = geom_core::spline::Knots::new(runs, 1).unwrap();
        let control: Vec<_> = (0..=n)
            .map(|i| f(core::f64::consts::TAU * t(i % n)))
            .collect();
        let net = geom::NurbsCurve3::new(knots, control, vec![1.0; n + 1]).unwrap();
        Curve3::Nurbs(std::sync::Arc::new(net))
    }

    fn torus() -> Surface<f64> {
        Surface::Torus {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            ring: geom::RingTorus::fixture(2.0, 0.5, geom_core::Tol::witness()),
        }
    }

    /// **The torus's two channels read apart**: a longitude turns once
    /// about the axis, a meridian once about the core, a `(1, 1)` curve
    /// once about each, and a small loop on the tube's outer side about
    /// neither; a longitude run twice round reads its carrier's two
    /// turns.
    #[test]
    fn a_torus_loop_turns_as_it_runs() {
        let (big_r, r) = (2.0, 0.5);
        let on = |u: f64, v: f64| {
            let rho = big_r + r * v.cos();
            Point3::new(rho * u.cos(), rho * u.sin(), r * v.sin())
        };
        let read = |c: &Curve3<f64>| winding(&torus(), c, (0.0, 1.0), &pieces(c, 1e-9), &[]);
        let longitude = polygon(64, |s| on(s, 0.3));
        let twice = polygon(128, |s| on(2.0 * s, 0.3));
        let meridian = polygon(64, |s| on(0.4, s));
        let diagonal = polygon(128, |s| on(s, s));
        let small = polygon(32, |s| on(0.1 * s.cos(), 0.2 * s.sin()));
        let w = |a, c| {
            Ok(Winding {
                about_axis: a,
                about_core: c,
            })
        };
        assert_eq!(read(&longitude), w(1, 0), "a longitude");
        assert_eq!(read(&twice), w(2, 0), "a longitude run twice round");
        assert_eq!(read(&meridian), w(0, 1), "a meridian");
        assert_eq!(read(&diagonal), w(1, 1), "a (1, 1) curve");
        assert_eq!(read(&small), w(0, 0), "a null loop");
    }

    /// **The tube's own chain reads as the knot spans do**: the winding
    /// over `ssi::certify::tube_chain`'s boxes (the march's handover) of
    /// a longitude, a meridian and a null loop on the torus, at a tube
    /// radius of `1e-3`; and boxes padded past the tube refuse.
    #[test]
    fn the_tube_chain_is_read_as_pieces() {
        let (big_r, r) = (2.0, 0.5);
        let on = |u: f64, v: f64| {
            let rho = big_r + r * v.cos();
            Point3::new(rho * u.cos(), rho * u.sin(), r * v.sin())
        };
        // The chain is read against a pair. Two planes whose common line
        // no edge of these polygons is square to make every box a graph
        // as it stands, so the chain is the knot spans'.
        let plane = |n: Vec3<f64>| Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), n, n.orthonormal_basis().0),
        };
        let planes = (
            plane(Vec3::new(1.0, -1.0, 0.0).normalize()),
            plane(Vec3::new(1.0, 1.0, -2.0).normalize()),
        );
        let chain = |c: &Curve3<f64>, radius: f64| match c {
            Curve3::Nurbs(net) => super::of_chain(&crate::ssi::certify::tube_chain(
                net,
                (&planes.0, &planes.1),
                radius,
            )),
            _ => Vec::new(),
        };
        for (what, c, want) in [
            ("a longitude", polygon(64, |s| on(s, 0.3)), (1, 0)),
            ("a meridian", polygon(64, |s| on(0.4, s)), (0, 1)),
            (
                "a null loop",
                polygon(32, |s| on(0.1 * s.cos(), 0.2 * s.sin())),
                (0, 0),
            ),
        ] {
            let pieces = chain(&c, 1e-3);
            let spans = if what == "a null loop" { 32 } else { 64 };
            assert_eq!(pieces.len(), spans, "{what}: one box a knot span");
            assert_eq!(
                winding(&torus(), &c, (0.0, 1.0), &pieces, &[]),
                Ok(Winding {
                    about_axis: want.0,
                    about_core: want.1,
                }),
                "{what}"
            );
        }
        let meridian = polygon(64, |s| on(0.4, s));
        assert_eq!(
            winding(&torus(), &meridian, (0.0, 1.0), &chain(&meridian, 0.6), &[]),
            Err(WindsRefusal::Unseparated),
            "a meridian's boxes padded past the tube's radius reach the core"
        );
    }

    /// **A loop whose pieces reach a centre refuses**: a loop round the
    /// cylinder's axis read over boxes padded past its radius; a null
    /// path whose walk is not shown once round refuses `Unordered`; and
    /// pieces that leave a gap in the span, or a carrier point that is
    /// not a number, refuse.
    #[test]
    fn a_piece_reaching_the_axis_refuses() {
        let wall = Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(0.5, geom_core::Tol::witness()),
        };
        let ring = polygon(64, |s| {
            Point3::new(0.5 * s.cos(), 0.5 * s.sin(), 0.1 * s.sin())
        });
        assert_eq!(
            winding(&wall, &ring, (0.0, 1.0), &pieces(&ring, 1e-9), &[]).map(Winding::essential),
            Ok(true),
            "a ring round the wall"
        );
        assert_eq!(
            winding(&wall, &ring, (0.0, 1.0), &pieces(&ring, 0.6), &[]),
            Err(WindsRefusal::Unseparated),
            "boxes past the radius"
        );
        // Out along half the ring and back along the same arc: no turn,
        // and no box clears the axis, but the walk is not shown once
        // round. A thin loop over the same half, out above and back
        // below, is once round and null.
        let half = |s: f64| core::f64::consts::FRAC_PI_2 * (1.0 - s.cos());
        let back = polygon(64, |s| {
            Point3::new(0.5 * half(s).cos(), 0.5 * half(s).sin(), 0.0)
        });
        assert_eq!(
            winding(&wall, &back, (0.0, 1.0), &pieces(&back, 1e-9), &[]),
            Err(WindsRefusal::Unordered),
            "a path out and back along one arc"
        );
        let thin = polygon(64, |s| {
            Point3::new(0.5 * half(s).cos(), 0.5 * half(s).sin(), 0.1 * s.sin())
        });
        assert_eq!(
            winding(&wall, &thin, (0.0, 1.0), &pieces(&thin, 1e-9), &[]),
            Ok(Winding::default()),
            "a thin loop over the half ring"
        );
        let mut gap = pieces(&ring, 1e-9);
        gap.remove(7);
        assert_eq!(
            winding(&wall, &ring, (0.0, 1.0), &gap, &[]),
            Err(WindsRefusal::Untiled),
            "a span no piece covers"
        );
        // A carrier point that is not a number reads a turning that is
        // not one: refused, not read as no turn.
        let at = core::f64::consts::TAU * 10.0 / 64.0;
        let poisoned = polygon(64, |s| {
            if (s - at).abs() < 1e-12 {
                Point3::new(f64::NAN, 0.0, 0.0)
            } else {
                Point3::new(0.5 * s.cos(), 0.5 * s.sin(), 0.1 * s.sin())
            }
        });
        assert_eq!(
            winding(&wall, &poisoned, (0.0, 1.0), &pieces(&ring, 1e-9), &[]),
            Err(WindsRefusal::NotFinite),
            "a carrier point that is not a number"
        );
    }

    /// **A piece whose box reaches the axis is read by its parts, where
    /// they lie on one side of it** (module docs): the ring round the wall,
    /// each piece's box padded past the radius and its parts the narrow
    /// boxes of the pieces beside it. Twelve either way is 140° of the ring,
    /// which a plane through the axis leaves on one side; twenty is 230°,
    /// which none does; and a part that holds the axis stands on no side of
    /// it. Red where the parts are not read, where one part on the side is
    /// taken for all, and where a part that reaches the side is taken for
    /// one that lies on it.
    #[test]
    fn a_piece_is_read_by_its_parts_on_one_side_of_the_axis() {
        let ring = polygon(64, |s| {
            Point3::new(0.5 * s.cos(), 0.5 * s.sin(), 0.1 * s.sin())
        });
        let (wide, narrow) = (pieces(&ring, 0.6), pieces(&ring, 1e-9));
        let beside = |reach: usize| -> Vec<Vec<Box3>> {
            let around = |k: usize| k + 64 - reach..=k + 64 + reach;
            (0..64)
                .map(|k| around(k).map(|i| narrow[i % 64].0).collect())
                .collect()
        };
        assert_eq!(
            winding(&wall(), &ring, (0.0, 1.0), &wide, &beside(12)).map(Winding::essential),
            Ok(true)
        );
        assert_eq!(
            winding(&wall(), &ring, (0.0, 1.0), &wide, &beside(20)),
            Err(WindsRefusal::Unseparated)
        );
        let itself: Vec<Vec<Box3>> = wide.iter().map(|(b, ..)| vec![*b]).collect();
        assert_eq!(
            winding(&wall(), &ring, (0.0, 1.0), &wide, &itself),
            Err(WindsRefusal::Unseparated),
            "each piece's one part holds the axis"
        );
    }

    /// The cylinder of radius `1/2` about `z`.
    fn wall() -> Surface<f64> {
        Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(0.5, geom_core::Tol::witness()),
        }
    }

    /// **A gate alone shows a pinched walk once round**: a thin null
    /// loop on the wall, out along `0.95` of a turn above and back below,
    /// its two passes `1e-3` apart at the half turn, read over boxes
    /// padded by `2e-3`. Its hull holds the axis, so the null reading
    /// needs the walk once round; the pinched passes meet across runs,
    /// so the runs test fails, and a box away from the pinch is a gate.
    #[test]
    fn a_pinched_null_loop_is_read_by_its_gate() {
        let c = polygon(96, |s| {
            let phi = 0.95 * core::f64::consts::PI * (1.0 - s.cos());
            let w = 0.01 + 0.99 * ((phi - core::f64::consts::PI) / core::f64::consts::PI).powi(2);
            Point3::new(0.5 * phi.cos(), 0.5 * phi.sin(), 0.1 * w * s.sin())
        });
        let p = pieces(&c, 2e-3);
        assert_eq!(
            (once_round(&p), gated(&p)),
            (false, true),
            "the runs test fails and a gate holds"
        );
        assert_eq!(
            winding(&wall(), &c, (0.0, 1.0), &p, &[]),
            Ok(Winding::default()),
            "the pinched loop reads null"
        );
    }

    /// **The runs alone show a walk once round**: a thin null loop over
    /// half the wall, out above and back below, read over boxes padded
    /// by `5e-2`, wider than its `64` spans, so each box's neighbours
    /// cover it and no box is a gate; its passes stand apart away from
    /// its ends, so the runs test holds.
    #[test]
    fn a_wide_padded_null_loop_is_read_by_its_runs() {
        // Out at an even pace to the half turn, and back.
        let half = |s: f64| core::f64::consts::PI - (core::f64::consts::PI - s).abs();
        let c = polygon(64, |s| {
            Point3::new(0.5 * half(s).cos(), 0.5 * half(s).sin(), 0.1 * s.sin())
        });
        let p = pieces(&c, 5e-2);
        assert_eq!(
            (once_round(&p), gated(&p)),
            (true, false),
            "the runs test holds and no gate does"
        );
        assert_eq!(
            winding(&wall(), &c, (0.0, 1.0), &p, &[]),
            Ok(Winding::default()),
            "the loop reads null"
        );
    }

    /// **Three runs show nothing**: a null triangle far off the axis
    /// read over three boxes that each clear the axis but whose hull
    /// holds it, all three meeting. Three runs are each other's
    /// neighbours, so they cannot order a walk; it refuses.
    #[test]
    fn a_three_box_null_loop_refuses() {
        let c = polygon(3, |s| {
            let k = (3.0 * s / core::f64::consts::TAU).round();
            [(1.0, 1.0), (2.0, 1.0), (1.0, 2.0)]
                .get(k as usize % 3)
                .map(|&(x, y)| Point3::new(x, y, 0.0))
                .unwrap_or(Point3::origin())
        });
        let iv = |lo, hi| Interval::from_bounds(lo, hi);
        let z = iv(-1.0, 1.0);
        let boxes = [
            (iv(0.5, 3.0), iv(0.5, 3.0)),
            (iv(-3.0, 3.0), iv(0.5, 3.0)),
            (iv(0.5, 3.0), iv(-3.0, 3.0)),
        ];
        let p: Vec<Piece> = boxes
            .iter()
            .enumerate()
            .map(|(i, &(x, y))| {
                #[allow(clippy::cast_precision_loss)]
                let span = (i as f64 / 3.0, (i + 1) as f64 / 3.0);
                let span = (
                    if i == 0 { 0.0 } else { span.0 },
                    if i == 2 { 1.0 } else { span.1 },
                );
                (Box3 { x, y, z }, Some(Vec3::unit_x()), span)
            })
            .collect();
        assert_eq!(
            winding(&wall(), &c, (0.0, 1.0), &p, &[]),
            Err(WindsRefusal::Unordered),
            "a three-box null loop"
        );
    }

    /// **A refused side clears nothing**: a ring round the axis whose
    /// first box has its `x` side refused, with endpoints `[5, 7]` that
    /// would clear the axis, and its `y` side across it; it refuses.
    #[test]
    fn a_refused_side_does_not_clear_the_axis() {
        let ring = polygon(64, |s| Point3::new(0.5 * s.cos(), 0.5 * s.sin(), 0.0));
        let mut p = pieces(&ring, 1e-9);
        let refused = Interval::from_bounds(-1.0, 4.0).sqrt() + lift(5.0);
        assert!(!refused.is_certified(), "the side is refused");
        p[0].0.x = refused;
        p[0].0.y = Interval::from_bounds(-1.0, 1.0);
        assert_eq!(
            winding(&wall(), &ring, (0.0, 1.0), &p, &[]),
            Err(WindsRefusal::Unseparated),
            "a refused side"
        );
    }

    /// **A ring round an elliptic wall winds once about it**, and is
    /// essential.
    ///
    /// Mutant: the kind left without a channel, on which nothing winds.
    #[test]
    fn a_ring_round_an_elliptic_wall_winds() {
        let wall = Surface::EllipticCylinder {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            section: geom::SectionAxes::fixture(2.0, 0.5, geom_core::Tol::witness()),
        };
        let ring = polygon(64, |s| {
            Point3::new(2.0 * s.cos(), 0.5 * s.sin(), 0.1 * s.sin())
        });
        assert_eq!(
            winding(&wall, &ring, (0.0, 1.0), &pieces(&ring, 1e-9), &[]).map(Winding::essential),
            Ok(true)
        );
    }
}
