//! **Where a corner is divided** ([`place()`]).
//!
//! A divider is a direction the walk chose, not one the body holds: any
//! direction inside a corner that leaves less than a half turn on either
//! side cuts it into convex pieces. A reader still asks which side of a
//! partner's face a divider leaves to, and which side of a divider a
//! partner's edge does, so a divider that leaves along either, but for a
//! few ε, refuses a pose that nothing in the operands is in band of.
//!
//! So a corner's dividers are placed against all that is read beside them
//! ([`Around`]), each in the middle of the widest gap those directions
//! leave where it may stand.
//!
//! Every divided corner is cut so, and none keeps the walk's cut for reading
//! clear of what is beside it. That choice would turn on the band: the walk
//! cuts square to an edge, which is where a partner's edge or face most often
//! lies, so two members of one parameter box would cut at two places and read
//! other directions, with nothing open to say so.
//!
//! A gap is an angle and a side is read as a length, no further out than
//! the shorter of the two that are read. Beside an edge only a little
//! longer than the band even the middle of a gap reads in band, where the
//! walk's own place, along a face or square to it, may not. So a corner
//! too short for every new divider to read clear is left as the walk cut it.
//!
//! The corners at a point are cut in no order, each against the one set, which
//! holds none of the others' new cuts. So two corners that turn alike are cut
//! at one place. Nothing holds two others' new cuts apart, and a corner too
//! short to be cut clear keeps the walk's cut beside its neighbours' new ones:
//! a cut a few ε from another's has been seen to be read in band and refuse,
//! which is not shown for every reader.
//!
//! It is a choice, and no body hangs on it: every place it can pick is a
//! valid one, so it is made on the value channel. What does hang on it is
//! whether a reading falls in band, so a pose that builds with a corner cut
//! at one place may refuse with it cut at another.
//!
//! **Where two gaps are as wide as each other the cut switches from one to the
//! other**, and no rule is free of such a place: a direction that crosses a
//! straight corner from edge to edge has a cut that stays clear of it on its
//! far side at one end and on its near side at the other. A box over a tie is
//! cut by its middles, at one place for the whole box, and a member past the
//! tie cuts at the other; the two leave different records.

use core::f64::consts::{FRAC_PI_2, PI, TAU};

use geom_core::{Band, Decide, Real, Vec3};

/// **What the corners at one point are read against**: the edges leaving
/// it, the plane faces and tangent planes through it, and the dividers
/// its corners have. It is the point's and not a pair's: two readings of
/// one vertex must cut its corners at one place, their cuts being ordered
/// by the pieces they lie in, and one set puts two corners of one plane that
/// turn alike at one place.
/// Each is held by its value, so a dual or a symbolic build divides a
/// corner where its base does.
#[derive(Clone, Debug, Default)]
pub(crate) struct Around {
    /// The edges, by the unit directions they leave along.
    edges: Vec<Beside>,
    /// The planes, by their unit normals.
    planes: Vec<Beside>,
}

/// One edge or plane at the point.
#[derive(Clone, Copy, Debug)]
pub(super) struct Beside {
    dir: Vec3<f64>,
    /// How far out a side is read against it.
    reach: f64,
}

impl Beside {
    /// How much this one's component along a turning ray swings, `(a, b)`
    /// its [`wave`]'s, or `None` where that is within the band's zero read
    /// no further out than `reach`: then no direction the ray sweeps through
    /// is beside it.
    fn swing(&self, (a, b): (f64, f64), (reach, band): (f64, Band)) -> Option<f64> {
        let swing = (a.powi(2) + b.powi(2)).sqrt();
        (swing * self.reach.min(reach) > band.zero()).then_some(swing)
    }

    /// How far the tip of a divider along the unit `dir`, out at the
    /// shorter reach of the two, stands off this plane.
    fn off_plane(&self, dir: Vec3<f64>, reach: f64) -> f64 {
        self.dir.dot(dir).abs() * self.reach.min(reach)
    }

    /// How far apart this edge and a divider along the unit `dir` stand as
    /// lines, at the shorter reach of the two. A reader asks which side of
    /// one the other leaves to, which is in band as much where they leave
    /// opposite ways.
    fn off_line(&self, dir: Vec3<f64>, reach: f64) -> f64 {
        self.dir.cross(dir).norm() * self.reach.min(reach)
    }
}

/// **The corners of `stars`, each of its body and at one point, divided clear of
/// what they are read against**: `around`, and all the stars' edges and
/// faces, whichever solid is read first. A corner too short to be cut clear
/// keeps the walk's cut. A star is placed as the walk left it, before it is
/// refined: a datum's cut is a direction of the datum's, and is not to be moved.
pub(crate) fn place<T: Decide>(
    stars: &mut [(&crate::body::Body<T>, &mut super::Star<T>)],
    around: Around,
    band: Band,
) {
    let around = (stars.iter()).fold(around, |around, (_, star)| around.with(star));
    for (body, star) in stars.iter_mut() {
        star.recut(body, &around, band);
    }
}

/// The direction `dir` read out to `reach`.
fn beside<T: Decide>(dir: Vec3<T>, reach: geom_core::Lever<T>) -> Option<Beside> {
    Some(Beside {
        dir: value(dir)?,
        reach: reach.length().middle()?,
    })
}

/// `x`'s value; `None` where it reads none.
fn value<T: Decide>(x: Vec3<T>) -> Option<Vec3<f64>> {
    Some(Vec3::new(x.x.middle()?, x.y.middle()?, x.z.middle()?))
}

impl Around {
    /// One plane through the point, by its normal, read as far out as
    /// what is read against it: a splitting plane, a pierced face's
    /// tangent plane.
    pub(crate) fn plane<T: Decide>(normal: Vec3<T>) -> Self {
        let plane = value(normal).map(|dir| Beside {
            dir,
            reach: f64::INFINITY,
        });
        Self {
            planes: plane.into_iter().collect(),
            ..Self::default()
        }
    }

    /// `star`'s edges and faces too, each as far out as it is read. A corner's
    /// pieces are on one face, held once, at its edge.
    fn with<T: Decide>(mut self, star: &super::Star<T>) -> Self {
        for (bound, sector) in star.bounds.iter().zip(&star.sectors) {
            if !bound.real() {
                continue;
            }
            let lever = bound.support().lever();
            self.edges.extend(beside(bound.dir.get(), lever));
            if let super::StarFace::Tangent(normal) = sector.at {
                self.planes.extend(beside(normal.vec(), sector.seam));
            }
        }
        self
    }

    /// The least length that a divider along the unit `dir`, read out to
    /// `reach`, reads of anything around. `along` are the planes that lie
    /// along the corner's face, which read no side of it.
    fn least(&self, dir: Vec3<f64>, reach: f64, along: impl Fn(&Beside) -> bool) -> f64 {
        let edges = self.edges.iter().map(|e| e.off_line(dir, reach));
        let planes = self.planes.iter().filter(|n| !along(n));
        edges
            .chain(planes.map(|n| n.off_plane(dir, reach)))
            .fold(reach, f64::min)
    }

    /// The directions that `ray` sweeps through beside what is around,
    /// as angles from its start in `[0, 2π)`. `ray(ψ)` turns about an
    /// axis, in a plane or on a cone, so its component along any `x` is
    /// `c + a·cos ψ + b·sin ψ`: it passes an edge's line where that peaks
    /// and where it is least, and a
    /// plane where the component along its normal is zero. An `x` with no
    /// [`Beside::swing`] is passed nowhere: the ray's own plane, one that
    /// lies along it, an edge square to it.
    fn beside<T: Decide>(
        &self,
        ray: impl Fn(f64) -> Vec3<T>,
        read: (f64, Band),
    ) -> Option<Vec<f64>> {
        let wave = wave(ray)?;
        let mut angles = Vec::new();
        for x in &self.edges {
            let (a, b, _) = wave(&x.dir);
            if x.swing((a, b), read).is_some() {
                // atan2: turn — the phase of a wave in the turning ray's angle
                let peak = Real::atan2(b, a);
                angles.extend([peak, peak + PI]);
            }
        }
        for n in &self.planes {
            let (a, b, c) = wave(&n.dir);
            if let Some(r) = n.swing((a, b), read).filter(|r| c.abs() < *r) {
                // atan2: turn — the phase of a wave in the turning ray's angle
                let (peak, off) = (Real::atan2(b, a), Real::acos(-c / r));
                angles.extend([peak - off, peak + off]);
            }
        }
        // period: angle — an angle by construction at f64, where Period::angle() would read the
        // same τ
        Some(angles.into_iter().map(|t| t.rem_euclid(TAU)).collect())
    }
}

/// The component of an `x` along `ray(ψ)` as `(a, b, c)`, for
/// `c + a·cos ψ + b·sin ψ`.
fn wave<T: Decide>(ray: impl Fn(f64) -> Vec3<T>) -> Option<impl Fn(&Vec3<f64>) -> (f64, f64, f64)> {
    let [start, side, back] = [ray(0.0), ray(FRAC_PI_2), ray(PI)].map(value);
    let (start, side, back) = (start?, side?, back?);
    Some(move |x: &Vec3<f64>| {
        let c = 0.5 * (x.dot(start) + x.dot(back));
        (x.dot(start) - c, x.dot(side) - c, c)
    })
}

/// **Where a corner that `ray` sweeps from its start (`ψ = 0`) to `end`,
/// its other edge's direction, is divided**: the dividers' angles from
/// the end back to the start, the orbit's order. One divider, or three
/// where a corner near a whole turn leaves one no room: whichever stand
/// clearer. The corner is read out to `reach`. `None` where a divider would
/// not read clear of the band, or a component reads no value. Clear is at
/// first order: a face tangent to the corner's own turns no divider, so one
/// placed beside it stands as far off it as the two bend apart, which may
/// be in band.
pub(super) fn dividers<T: Decide>(
    around: &Around,
    ray: impl Fn(f64) -> Vec3<T>,
    end: Vec3<T>,
    (reach, band): (f64, Band),
) -> Option<Vec<f64>> {
    let wave = wave(&ray)?;
    let (a, b, _) = wave(&value(end)?);
    // atan2: turn — the angle the ray turns through to the corner's end
    // period: angle — an angle by construction at f64, where Period::angle() would read the
    // same τ
    let turn = Real::atan2(b, a).rem_euclid(TAU);
    // A divided corner is no less than a half turn but by the band, so an
    // end read just past the start stands a whole turn round.
    // period: angle — an angle by construction at f64, where Period::angle() would read the
    // same τ
    let turn = if turn < FRAC_PI_2 { TAU } else { turn };
    let beside = around.beside(&ray, (reach, band))?;
    let one = widest(&beside, (turn - PI).max(0.0), turn.min(PI));
    // Each a quarter of the turn from the next, give or take an eighth:
    // no piece is wider than half the turn.
    let quarters =
        [0.75, 0.5, 0.25].map(|k| widest(&beside, turn * (k - 0.125), turn * (k + 0.125)));
    let gap = quarters.iter().fold(f64::INFINITY, |m, q| m.min(q.1));
    let placed = if one.1 >= gap {
        vec![one.0]
    } else {
        quarters.map(|q| q.0).to_vec()
    };
    let along = |n: &Beside| {
        let (a, b, _) = wave(&n.dir);
        n.swing((a, b), (reach, band)).is_none()
    };
    for angle in &placed {
        if around.least(value(ray(*angle))?, reach, along) < band.escalate() {
            return None;
        }
    }
    Some(placed)
}

/// The middle of the widest gap `beside` leaves between `lo` and `hi`,
/// and how far it stands from what bounds the gap.
fn widest(beside: &[f64], lo: f64, hi: f64) -> (f64, f64) {
    let mut stops: Vec<f64> = beside
        .iter()
        .copied()
        .filter(|t| lo < *t && *t < hi)
        .collect();
    stops.extend([lo, hi]);
    stops.sort_by(f64::total_cmp);
    stops
        .windows(2)
        .map(|gap| {
            (
                geom_core::mid_param(gap[0], gap[1]),
                0.5 * (gap[1] - gap[0]),
            )
        })
        .reduce(|a, b| if b.1 > a.1 { b } else { a })
        .unwrap_or((lo, 0.0))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    fn band() -> Band {
        Band::linear(geom_core::Tol::witness()).unwrap()
    }

    /// A corner read a unit out.
    fn unit() -> (f64, Band) {
        (1.0, band())
    }

    fn ray(t: f64) -> Vec3<f64> {
        Vec3::new(t.cos(), t.sin(), 0.0)
    }

    /// `dir` read out to `reach`, unbent.
    fn at(dir: Vec3<f64>, reach: f64) -> Beside {
        Beside { dir, reach }
    }

    fn around(edges: &[f64], planes: &[Vec3<f64>]) -> Around {
        Around {
            edges: edges.iter().map(|&t| at(ray(t), 1.0)).collect(),
            planes: planes.iter().map(|&n| at(n, 1.0)).collect(),
        }
    }

    /// With nothing beside it a straight corner is cut square to its
    /// edges, a reflex one at its bisector and a whole turn in quarters.
    #[test]
    fn a_corner_beside_nothing_is_cut_evenly() {
        for (end, want) in [
            (PI, vec![0.5 * PI]),
            (1.3 * PI, vec![0.65 * PI]),
            (0.0, vec![1.5 * PI, PI, 0.5 * PI]),
        ] {
            let got = dividers(&Around::default(), ray, ray(end), unit()).unwrap_or_default();
            assert_eq!(got.len(), want.len(), "{end}: {got:?}");
            for (g, w) in got.iter().zip(&want) {
                assert!((g - w).abs() < 1e-12, "{end}: {got:?}");
            }
        }
    }

    /// **Every divider stands clear of what is beside it, and every piece
    /// is under a half turn**, over corners from a half turn to a whole
    /// one, an edge and a plane beside them at every place: clear by a
    /// share of the turn that falls only with how much is beside it.
    #[test]
    fn a_divider_stands_clear_and_leaves_convex_pieces() {
        for i in 0..=40 {
            let end = PI * (1.0 + f64::from(i) / 40.0);
            for j in 0..72 {
                let edge = f64::from(j) * TAU / 72.0;
                for k in 0..36 {
                    let trace = f64::from(k) * PI / 36.0;
                    let normal = Vec3::new(-trace.sin(), trace.cos(), 0.4);
                    let got = dividers(&around(&[edge], &[normal]), ray, ray(end), unit())
                        .unwrap_or_default();
                    assert!(got.len() == 1 || got.len() == 3, "{got:?}");
                    for d in &got {
                        for t in [edge, trace, trace + PI] {
                            let off = (d - t).cos().acos();
                            assert!(off > PI / 33.0, "{end}, {edge}, {trace}: {got:?}");
                        }
                    }
                    let mut stops = vec![end];
                    stops.extend(&got);
                    stops.push(0.0);
                    for w in stops.windows(2) {
                        assert!(w[0] > w[1] && w[0] - w[1] < PI, "{end}: {stops:?}");
                    }
                }
            }
        }
    }

    /// Two gaps as wide as each other are picked between by rounding, and
    /// either pick stands as clear.
    #[test]
    fn two_equal_gaps_leave_either_pick_as_clear() {
        for nudge in [-1e-15, 0.0, 1e-15] {
            let trace = Vec3::new(-1.0, nudge, 0.0);
            let got = dividers(&around(&[], &[trace]), ray, ray(PI), unit()).unwrap_or_default();
            assert_eq!(got.len(), 1);
            assert!((got[0] - FRAC_PI_2).abs() > 0.25 * PI - 1e-12, "{got:?}");
        }
    }

    /// **Two corners in one plane, one of each solid, are cut at one place
    /// or well apart**: each is read against the other's dividers, so the
    /// two are placed against one set, both corners' edges in it. The
    /// corners turn opposite ways, as two solids' faces that meet do, at
    /// every angle to each other, either first, with an edge beside them
    /// that makes two gaps equal or none.
    #[test]
    fn two_coplanar_corners_are_cut_at_one_place_or_apart() {
        let back = |t: f64| ray(-t);
        for i in 0..720 {
            let turn = f64::from(i) * TAU / 720.0 + 3e-9;
            for beside in [None, Some(0.5 * PI), Some(turn + 0.5 * PI)] {
                for flip in [false, true] {
                    let mut edges = vec![0.0, PI, turn, turn + PI];
                    edges.extend(beside);
                    if flip {
                        edges.reverse();
                    }
                    let around = around(&edges, &[]);
                    let a = dividers(&around, ray, ray(PI), unit()).unwrap();
                    // The other's ray starts at `turn` and turns back.
                    let from = |t: f64| back(t - turn);
                    let b = dividers(&around, from, from(PI), unit()).unwrap();
                    for (x, y) in a
                        .iter()
                        .flat_map(|&x| b.iter().map(move |&y| (x, turn - y)))
                    {
                        let apart = (x - y).cos().clamp(-1.0, 1.0).acos();
                        assert!(
                            !(1e-7..=PI / 24.0).contains(&apart),
                            "turned {turn}, {beside:?}: {apart} apart"
                        );
                    }
                }
            }
        }
    }

    /// **Where a corner is cut does not hang on the order its surroundings
    /// are read in**, so not on which of the corners in one plane is cut
    /// first: every rotation of the set, and its reverse, cuts at one place.
    #[test]
    fn a_corner_is_cut_at_one_place_in_every_order_around() {
        for i in 0..90 {
            let turn = f64::from(i) * TAU / 90.0 + 0.013;
            let mut edges = vec![0.0, PI, turn, turn + 1.9, turn + 0.4];
            let mut planes = vec![Vec3::unit_z(), ray(0.7 * turn), ray(turn + 2.6)];
            let cut = |edges: &[f64], planes: &[Vec3<f64>]| {
                dividers(&around(edges, planes), ray, ray(1.4 * PI), unit()).unwrap()
            };
            let first = cut(&edges, &planes);
            for flip in [false, true] {
                if flip {
                    edges.reverse();
                    planes.reverse();
                }
                for _ in 0..edges.len() * planes.len() {
                    edges.rotate_left(1);
                    planes.rotate_left(1);
                    assert_eq!(cut(&edges, &planes), first, "turned {turn}");
                }
            }
        }
    }

    /// **A corner whose reach is little longer than the band is left as it
    /// was, and so is one beside an edge or a plane as short**: a plane
    /// square to it at its middle leaves no divider that reads more than
    /// the sine of an eighth of a turn.
    #[test]
    fn a_corner_too_short_to_read_clear_is_left_alone() {
        let trace = around(&[], &[Vec3::unit_x()]);
        let cut = |reach| dividers(&trace, ray, ray(PI), (reach * band().escalate(), band()));
        assert!(cut(1.5).is_some());
        assert_eq!(cut(1.4), None);
        let beside = |reach: f64| {
            let reach = reach * band().escalate();
            let edge = Around {
                edges: vec![at(ray(FRAC_PI_2), reach)],
                ..Around::default()
            };
            let plane = Around {
                planes: vec![at(Vec3::unit_x(), reach)],
                ..Around::default()
            };
            [edge, plane].map(|around| dividers(&around, ray, ray(PI), unit()).is_some())
        };
        assert_eq!(beside(1.5), [true, true]);
        assert_eq!(beside(1.4), [false, false]);
    }

    /// Two directions beside each other within the band count as one: the
    /// gap between them is never the one a divider stands in, nor does
    /// the second move it by more than their distance.
    #[test]
    fn two_directions_within_the_band_count_as_one() {
        for t in [0.3, 0.5 * PI, 2.0] {
            let place = |edges: &[f64]| {
                dividers(&around(edges, &[]), ray, ray(PI), unit()).unwrap_or_default()[0]
            };
            let (one, two) = (place(&[t]), place(&[t, t + 1e-8]));
            assert!((one - t).abs() > 0.25 * PI - 1e-7 && (two - t).abs() > 0.25 * PI - 1e-7);
            assert!(
                (one - two).abs() < 2e-8 || (t - 0.5 * PI).abs() < 1e-7,
                "{one}, {two}"
            );
        }
    }

    /// A plane along the corner's own has no trace in it: rounding turns
    /// no divider.
    #[test]
    fn a_plane_along_the_corners_own_turns_no_divider() {
        let along = Vec3::new(3e-17, -2e-17, 1.0);
        let got = dividers(&around(&[], &[along]), ray, ray(PI), unit()).unwrap_or_default();
        assert!(
            got.len() == 1 && (got[0] - FRAC_PI_2).abs() < 1e-12,
            "{got:?}"
        );
    }

    /// An edge square to the corner's plane, but for less than the band,
    /// turns no divider: which way it leans is no direction in the plane.
    #[test]
    fn an_edge_square_to_the_corner_turns_no_divider() {
        let edge = Vec3::new(0.0, 0.5 * band().zero(), 1.0);
        let around = Around {
            edges: vec![at(edge, 1.0)],
            ..Around::default()
        };
        let got = dividers(&around, ray, ray(PI), unit()).unwrap();
        assert!(
            got.len() == 1 && (got[0] - FRAC_PI_2).abs() < 1e-12,
            "{got:?}"
        );
    }
}
