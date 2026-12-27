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
//! The walk's own cut is kept where no reader is in doubt of it
//! ([`Around::doubts`]): where it stands clear, and where it ties. The
//! walk cuts square to an edge, which is where a partner's edge or face
//! most often lies, and a cut along one is read as the tie it is, while a
//! cut anywhere else in the corner would only be another valid one.
//!
//! A gap is an angle and a side is read as a length, no further out than
//! the shorter of the two that are read. Beside an edge only a little
//! longer than the band even the middle of a gap reads in band, where the
//! walk's own place, along a face or square to it, may not. So a corner
//! is cut anew only where every new divider reads clear, and is left as
//! the walk cut it elsewhere.
//!
//! The corners in one plane at a point are cut again together: one cut
//! beside another's old divider leaves pieces of neither corner's. They are
//! cut in no order, each against the one set, which holds none of the
//! others' new cuts. So two corners that turn alike are cut at one place.
//! Nothing holds two others' new cuts apart, and a corner too short to be
//! cut clear keeps the walk's cut beside its neighbours' new ones: a cut a
//! few ε from another's has been seen to be read in band and refuse, which is
//! not shown for every reader.
//!
//! It is a choice, and no body hangs on it: every place it can pick is a
//! valid one. What does hang on it is whether a reading falls in band, so a
//! pose that builds with a corner cut at one place may refuse with it cut at
//! another.
//!
//! **The doubt is asked of the values, and the new place of their middles.**
//! Over a box the middles of two values that move together are no member's, so
//! a cut that ties at every member would read a hair off, in doubt or clear of
//! it by how good the middles are ([`Around::doubts`]). Where the new cut goes
//! is made on the value channel ([`Around::middles`]): two gaps as wide as each
//! other to rounding may be picked either way.

use core::f64::consts::{FRAC_PI_2, PI, TAU};

use geom_core::{Band, Decide, Margin, Real, Vec3};

geom_core::decisions! {
    /// Whether a divider that the walk chose reads clear of what is around it,
    /// or ties with it ([`Around::doubts`]).
    pub enum DividerRead {
        /// How far a divider and an edge or another divider stand apart as
        /// lines, at the shorter reach of the two.
        OffLine,
        /// How far a divider's tip, out at a reach it is read at, stands off a
        /// face, with the two bends or at first order.
        OffFace,
    }
}

/// **What the corners at one point are read against**: the edges leaving
/// it, the plane faces and tangent planes through it, and the dividers
/// its corners have. It is the point's and not a pair's: two readings of
/// one vertex must cut its corners at one place, their cuts being ordered
/// by the pieces they lie in, and two corners in one plane are read against
/// each other's dividers, which one set puts at one place where they turn
/// alike.
/// Each is held at the scalar, for whether a cut is in doubt; where a new one
/// goes is read off their middles ([`Self::middles`]), so a dual build divides
/// a corner where its base does.
#[derive(Clone, Debug)]
pub(crate) struct Around<T: Real> {
    /// The edges, by the unit directions they leave along.
    edges: Vec<Beside<T>>,
    /// The planes, by their unit normals.
    planes: Vec<Beside<T>>,
    /// The dividers the walk cut the corners there at. A coplanar corner's
    /// own is read against them, so they put it in doubt; none is a place
    /// that a new one keeps clear of, since the corners in one plane are cut
    /// again together.
    dividers: Vec<Beside<T>>,
}

impl<T: Real> Default for Around<T> {
    fn default() -> Self {
        Self {
            edges: Vec::new(),
            planes: Vec::new(),
            dividers: Vec::new(),
        }
    }
}

/// One edge or plane at the point.
#[derive(Clone, Copy, Debug)]
pub(super) struct Beside<T: Real> {
    dir: Vec3<T>,
    /// How far out a side is read against it; `None` as far as what is read
    /// against it.
    reach: Option<T>,
    /// How the face of a plane bends: its normal section along each axis
    /// `x`, `y`, `z`, then along `y + z`, `z + x`, `x + y`; zero for an
    /// edge, a flat face, and a spline's, whose bend is not certified.
    bend: [T; 6],
}

impl<T: Real> Beside<T> {
    /// The face's normal section along the unit `dir`.
    fn section(&self, dir: Vec3<T>) -> T {
        let [xx, yy, zz, yz, zx, xy] = self.bend;
        let cross = dir.y * dir.z * (yz - yy - zz)
            + dir.z * dir.x * (zx - zz - xx)
            + dir.x * dir.y * (xy - xx - yy);
        dir.x.powi(2) * xx + dir.y.powi(2) * yy + dir.z.powi(2) * zz + cross
    }

    /// The shorter of this one's reach and `reach`.
    fn within(&self, reach: T) -> T {
        self.reach.map_or(reach, |own| own.min(reach))
    }

    /// How far apart this edge and a divider along the unit `dir` stand as
    /// lines, at the shorter reach of the two. A reader asks which side of
    /// one the other leaves to, which is in band as much where they leave
    /// opposite ways.
    fn off_line(&self, dir: Vec3<T>, reach: T) -> T {
        self.dir.cross(dir).norm() * self.within(reach)
    }
}

impl Beside<f64> {
    /// Whether this plane and `other` tilt apart by less than reads clear,
    /// at the shorter reach of the two.
    pub(super) fn lies_along(&self, other: &Self, band: Band) -> bool {
        let reach = other.reach.unwrap_or(f64::INFINITY);
        self.dir.cross(other.dir).norm() * self.within(reach) < band.escalate()
    }

    /// How much this one's component along a turning ray swings, `(a, b)`
    /// its [`wave`]'s, or `None` where that is within the band's zero read
    /// no further out than `reach`: then no direction the ray sweeps through
    /// is beside it.
    fn swing(&self, (a, b): (f64, f64), (reach, band): (f64, Band)) -> Option<f64> {
        let swing = (a.powi(2) + b.powi(2)).sqrt();
        (swing * self.within(reach) > band.zero()).then_some(swing)
    }

    /// How far the tip of a divider along the unit `dir`, out at the
    /// shorter reach of the two, stands off this plane.
    fn off_plane(&self, dir: Vec3<f64>, reach: f64) -> f64 {
        self.dir.dot(dir).abs() * self.within(reach)
    }
}

/// **The corners of `stars`, each of its body and at one point, divided clear of
/// what they are read against**: `around`, and all the stars' edges and
/// faces. Which dividers are in doubt is read first, over every star and
/// against every other divider too ([`Around::doubts`]). Their corners, and
/// every divided corner in the plane of one of them, are then cut again
/// against that one set, so whichever solid is read first the cuts are the
/// same. A divider that stays lies in another plane, which the new ones are
/// clear of, or in a corner too short to be cut clear. A star is placed as
/// the walk left it, before it is refined: a datum's cut is a direction of
/// the datum's, and is not to be moved.
pub(crate) fn place<T: Decide>(
    stars: &mut [(&crate::body::Body<T>, &mut super::Star<T>)],
    around: Around<T::Value>,
    band: Band,
) {
    let around = (stars.iter()).fold(around, |around, (_, star)| around.with(star));
    let doubted: Vec<Vec<usize>> = (stars.iter())
        .map(|(_, star)| star.doubted(&around, band))
        .collect();
    let around = around.middles();
    let planes: Vec<Beside<f64>> = (stars.iter().zip(&doubted))
        .flat_map(|((_, star), doubted)| doubted.iter().filter_map(|&k| plane(&star.sectors[k])))
        .collect();
    let again: Vec<Vec<usize>> = (stars.iter().zip(&doubted))
        .map(|((_, star), doubted)| star.cut_again(doubted, &planes, band))
        .collect();
    for ((body, star), again) in stars.iter_mut().zip(&again) {
        star.recut(body, &around, again, band);
    }
}

/// The middle of the tangent plane of `sector`'s face, as far out as its
/// corner is read; `None` at a cone's apex.
pub(super) fn plane<T: Decide>(sector: &super::walk::Sector<T>) -> Option<Beside<f64>> {
    match sector.at {
        super::StarFace::Tangent(normal) => beside(normal.vec(), sector.seam).middle(),
        super::StarFace::Apex(_) => None,
    }
}

/// The direction `dir` read out to `reach`, unbent.
fn beside<T: Real>(dir: Vec3<T>, reach: geom_core::Lever<T>) -> Beside<T> {
    Beside {
        dir,
        reach: Some(reach.length()),
        bend: [T::zero(); 6],
    }
}

/// `x`'s value; `None` where it reads none.
fn value<T: Decide>(x: Vec3<T>) -> Option<Vec3<f64>> {
    Some(Vec3::new(x.x.middle()?, x.y.middle()?, x.z.middle()?))
}

impl<T: Decide> Beside<T> {
    /// This one on the value channel, where a side is read.
    fn projected(&self) -> Beside<T::Value> {
        Beside {
            dir: self.dir.map(Real::without_tangent),
            reach: self.reach.map(Real::without_tangent),
            bend: self.bend.map(Real::without_tangent),
        }
    }

    /// This one by its middles; `None` where its direction or its reach reads
    /// no value. A bend that reads none is taken as flat.
    fn middle(&self) -> Option<Beside<f64>> {
        Some(Beside {
            dir: value(self.dir)?,
            reach: match self.reach {
                Some(reach) => Some(reach.middle()?),
                None => None,
            },
            bend: self.bend.map(|bend| bend.middle().unwrap_or(0.0)),
        })
    }
}

/// What a length read against the band comes to over a box.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Off {
    /// Zero at every member.
    Tie,
    /// Past the band at every member.
    Clear,
    /// In the band at every member: no smaller box decides it.
    InBand,
    /// Open by its width, or no number.
    Open,
}

impl Off {
    /// `length` read as `read` against `band`.
    fn of<T: Decide>(read: DividerRead, length: T, band: Band) -> Self {
        match geom_core::k_stats::decide(read, Margin::of(length), band) {
            Ok(geom_core::Sign::Zero) => Self::Tie,
            Ok(_) => Self::Clear,
            Err(why) if why.erased().in_band() => Self::InBand,
            Err(_) => Self::Open,
        }
    }
}

impl<T: Decide> Around<T> {
    /// One plane through the point, by its normal, read as far out as
    /// what is read against it: a splitting plane, a pierced face's
    /// tangent plane.
    pub(crate) fn plane(normal: Vec3<T>) -> Self {
        Self {
            planes: vec![Beside {
                dir: normal,
                reach: None,
                bend: [T::zero(); 6],
            }],
            ..Self::default()
        }
    }

    /// What is around by its middles, for where a new cut goes: one that
    /// reads no value is left out.
    fn middles(&self) -> Around<f64> {
        let middles = |held: &[Beside<T>]| held.iter().filter_map(Beside::middle).collect();
        Around {
            edges: middles(&self.edges),
            planes: middles(&self.planes),
            dividers: middles(&self.dividers),
        }
    }

    /// `star`'s edges, faces and dividers too, each as far out as it is
    /// read. A face whose bend reads no value is taken as flat: a cut it
    /// bends from may then be kept or placed where its reader refuses, and
    /// no answer hangs on it.
    fn with<S: Decide<Value = T>>(mut self, star: &super::Star<S>) -> Self {
        let (x, y, z) = (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z());
        let axes = [x, y, z, y + z, z + x, x + y];
        for (bound, sector) in star.bounds.iter().zip(&star.sectors) {
            let lines = if bound.real() {
                &mut self.edges
            } else {
                &mut self.dividers
            };
            lines.push(beside(bound.dir.get(), bound.support().lever()).projected());
            // A corner's pieces are on one face, held once, at its edge.
            if let super::StarFace::Tangent(normal) = sector.at
                && bound.real()
            {
                let section = |axis| {
                    let bend = sector.bend.section(axis, normal.vec())?;
                    bend.middle().map(|_| bend)
                };
                let plane = Beside {
                    bend: axes.map(|axis| section(axis).unwrap_or(S::zero())),
                    ..beside(normal.vec(), sector.seam)
                };
                self.planes.push(plane.projected());
            }
        }
        self
    }

    /// **Whether a divider along the unit `dir`, its corner read out to
    /// `reach`, is in doubt**: a side read of it falls in band. Each is read
    /// here as its reader reads it: an edge or another divider as a line, at
    /// the shorter reach of the two, and a face at the divider's own reach,
    /// a face having none. So one divider and one thing beside it have one
    /// reading, a tie, clear or in band, and no two readers part over it.
    /// `section` is how the divider's own face bends along it, which with
    /// the other face's bend sets the two apart where their directions tie;
    /// a bend is read over an extent of the reader's own, anywhere between
    /// the shortest reach here and the longest.
    ///
    /// **Over a box a cut is in doubt where one reading is in band at every
    /// member**, which is where each member moves it. A reading left open by the
    /// box's width puts none in doubt: the cut stays, and whoever reads that
    /// side finds it open too and has the box split. Moved, it would read clear
    /// at the new place, with nothing open to say that a member keeps the old
    /// one. Taken off the record (ledger F100).
    pub(super) fn doubts(
        &self,
        dir: Vec3<T>,
        section: Option<Vec3<T>>,
        reach: T,
        band: Band,
    ) -> bool {
        let section = section.unwrap_or(Vec3::zero());
        let lines = || self.edges.iter().chain(&self.dividers);
        let reaches = || lines().filter_map(|e| e.reach);
        let near = reaches().fold(reach, Real::min);
        let far = reaches().fold(reach, Real::max);
        let line = |e: &Beside<T>| {
            Off::of(DividerRead::OffLine, e.off_line(dir, reach), band) == Off::InBand
        };
        let face = |n: &Beside<T>| {
            let read = |off: T| Off::of(DividerRead::OffFace, off, band);
            let (slope, bend) = (n.dir.dot(dir), n.dir.dot(section) - n.section(dir));
            let flat = read(slope * reach);
            if flat == Off::InBand || bend.point_value() == Some(0.0) {
                return flat == Off::InBand;
            }
            let half = T::from_f64(0.5);
            let bent = |r: T| read(slope * r + half * bend * r.powi(2));
            // Neither a tie as far out as it is read nor clear as near.
            matches!(bent(far), Off::Clear | Off::InBand)
                && matches!(bent(near), Off::Tie | Off::InBand)
        };
        let new = geom_core::k_stats::unlogged("F100", || {
            lines().any(line) || self.planes.iter().any(face)
        });
        let old = shadow(
            &self.middles(),
            value(dir),
            value(section),
            reach.middle(),
            band,
        );
        {
            use std::io::Write;
            let kind = if core::any::type_name::<T>() == "f64" {
                "f64"
            } else {
                "box"
            };
            let mut f = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open("/home/user/draws/shadow.log")
                .unwrap();
            let _ = f.write_all(format!("{kind} old {old} new {new}\n").as_bytes());
        }
        if std::env::var_os("MID").is_some() {
            old
        } else {
            new
        }
    }
}

impl Around<f64> {
    /// The least length that a divider along the unit `dir`, read out to
    /// `reach`, reads of anything around. `along` are the planes that lie
    /// along the corner's face, which read no side of it.
    fn least(&self, dir: Vec3<f64>, reach: f64, along: impl Fn(&Beside<f64>) -> bool) -> f64 {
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
    fn beside<S: Decide>(
        &self,
        ray: impl Fn(f64) -> Vec3<S>,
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
    around: &Around<f64>,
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
    let along = |n: &Beside<f64>| {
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
    fn at(dir: Vec3<f64>, reach: f64) -> Beside<f64> {
        let bend = [0.0; 6];
        let reach = Some(reach);
        Beside { dir, reach, bend }
    }

    fn around(edges: &[f64], planes: &[Vec3<f64>]) -> Around<f64> {
        Around {
            edges: edges.iter().map(|&t| at(ray(t), 1.0)).collect(),
            planes: planes.iter().map(|&n| at(n, 1.0)).collect(),
            dividers: Vec::new(),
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

    /// **A divider is in doubt where a side of it reads in band, at the
    /// reach its reader reads it at**: an edge's or another divider's at the
    /// shorter of the two, whichever way along its line it leaves, and a
    /// face's at the divider's own, however short the face's corner is.
    #[test]
    fn a_divider_is_in_doubt_where_a_side_of_it_reads_in_band() {
        let (zero, clear) = (band().zero(), band().escalate());
        let doubts = |around: Around<f64>, section: Option<Vec3<f64>>| {
            around.doubts(ray(0.0), section, 1.0, band())
        };
        for (off, want) in [
            (0.0, false),
            (0.9 * zero, false),
            (1.1 * zero, true),
            (0.9 * clear, true),
            (1.1 * clear, false),
        ] {
            let tilted = Vec3::new(off, 0.0, 1.0);
            // A line a tenth as long is read at a tenth.
            let short = ray(10.0 * off);
            for (at, what) in [
                ((vec![at(ray(-off), 9.0)], vec![], vec![]), "an edge"),
                (
                    (vec![at(ray(PI + off), 9.0)], vec![], vec![]),
                    "one opposite",
                ),
                ((vec![at(short, 0.1)], vec![], vec![]), "a short edge"),
                ((vec![], vec![at(ray(-off), 9.0)], vec![]), "a divider"),
                ((vec![], vec![], vec![at(tilted, 9.0)]), "a face"),
                ((vec![], vec![], vec![at(tilted, 0.1)]), "a short face"),
            ] {
                let (edges, dividers, planes) = at;
                let around = Around {
                    edges,
                    planes,
                    dividers,
                };
                assert_eq!(doubts(around, None), want, "{what}, {off:e} off");
            }
        }
        // A face its direction ties with, bent away from it, read at the
        // shortest reach there as at the longest: `r²/2` off at a tenth, with
        // the divider's own face flat. Two faces bent alike tie.
        let bent = |k: f64| Beside {
            bend: [k, k, 0.0, k, k, 2.0 * k],
            ..at(Vec3::unit_z(), 1.0)
        };
        for (k, own, want) in [
            (0.0, 0.0, false),
            (1.0, 0.0, 0.005 < clear),
            (1.0, 1.0, false),
            (100.0 * clear, 0.0, true),
            (100.0 * clear, 100.0 * clear, false),
        ] {
            let section = Some(Vec3::unit_z() * own);
            let around = Around {
                edges: vec![at(ray(0.0), 0.1)],
                planes: vec![bent(k)],
                dividers: Vec::new(),
            };
            assert_eq!(doubts(around, section), want, "bent {k:e}, {own:e}");
        }
    }

    /// **Over a box a doubt is what every member has**: a divider, and a face
    /// tilted off it by a slope that one parameter moves, asked over a box of
    /// the parameter. It is in no doubt where each member ties with the face or
    /// stands clear of it, and in doubt where each is in band of it. Where the
    /// box alone leaves it open the cut stays, whatever its middle reads: the
    /// box is astride the band's zero, and its middle is in band.
    #[test]
    fn a_divider_is_in_doubt_over_a_box_where_every_member_is_in_band() {
        use geom_core::{Interval, ParamSymbol, Sym, SymBudget};
        type Boxed = Sym<Interval>;
        let (zero, clear) = (band().zero(), band().escalate());
        for (lo, hi, want) in [
            (-0.5 * zero, 0.5 * zero, false),
            (2.0 * clear, 3.0 * clear, false),
            (2.0 * zero, 0.5 * clear, true),
            (0.5 * zero, 3.0 * zero, false),
            (0.5 * clear, 2.0 * clear, false),
        ] {
            let budget = SymBudget {
                max_terms: 64,
                max_degree: 8,
            };
            let (doubt, _) = geom_core::sym::with_session(budget, || {
                let k = Boxed::from_f64;
                let by = ParamSymbol::new(test_utils::symbol_id("tilt"));
                let by = Sym::param_over(by, Interval::from_bounds(lo, hi), lo, hi);
                let around = Around {
                    planes: vec![beside(
                        Vec3::new(by, k(0.0), k(1.0)),
                        geom_core::test_support::fixture_lever(k(1.0)),
                    )],
                    ..Around::default()
                };
                let along = Vec3::new(k(1.0), k(0.0), k(0.0));
                around.doubts(along, None, k(1.0), band())
            });
            assert_eq!(doubt, want, "tilted by {lo:e} to {hi:e}");
        }
    }

    /// **A divider that turns with a face it lies in ties with it over any
    /// box**: both turned by one parameter, each coordinate as wide as the box.
    /// Red where the doubt is read off the middles, which are no member's: over
    /// some width they stand in band of each other.
    #[test]
    fn a_divider_that_turns_with_its_face_is_in_no_doubt() {
        use geom_core::{Interval, ParamSymbol, Sym, SymBudget};
        type Boxed = Sym<Interval>;
        for part in 1..60 {
            let half = band().zero().sqrt() * f64::from(part);
            let budget = SymBudget {
                max_terms: 256,
                max_degree: 16,
            };
            let (doubt, _) = geom_core::sym::with_session(budget, || {
                let by = ParamSymbol::new(test_utils::symbol_id("turn"));
                let by = Sym::param_over(by, Interval::from_bounds(-half, half), -half, half);
                let k = Boxed::from_f64;
                let (sin, cos) = (k(0.545) + by).sin_cos();
                let at = |x: f64, y: f64| {
                    let (x, y) = (k(x), k(y));
                    Vec3::new(x * cos - y * sin, x * sin + y * cos, k(0.0))
                };
                // An edge's direction, and the normal of the face along it.
                let along = (at(0.273, 0.65) - at(0.273, 0.389)).normalize();
                let across = (at(1.226, 0.389) - at(0.273, 0.389)).normalize();
                let around = Around {
                    planes: vec![beside(
                        across,
                        geom_core::test_support::fixture_lever(k(1.0)),
                    )],
                    ..Around::default()
                };
                around.doubts(along, None, Boxed::from_f64(1.0), band())
            });
            assert!(!doubt, "turned within {half:e}");
        }
    }
}

fn shadow(
    a: &Around<f64>,
    dir: Option<Vec3<f64>>,
    section: Option<Vec3<f64>>,
    reach: Option<f64>,
    band: Band,
) -> bool {
    let (Some(dir), Some(reach)) = (dir, reach) else {
        return false;
    };
    let section = section.unwrap_or(Vec3::zero());
    let lines = || a.edges.iter().chain(&a.dividers);
    let near = lines().filter_map(|e| e.reach).fold(reach, f64::min);
    let far = lines().filter_map(|e| e.reach).fold(reach, f64::max);
    let tie = |off: f64| off.abs() <= band.zero();
    let clear = |off: f64| off.abs() >= band.escalate();
    let decided = |off: f64| tie(off) || clear(off);
    let face = |n: &Beside<f64>| {
        let (slope, bend) = (n.dir.dot(dir), n.dir.dot(section) - n.section(dir));
        let off = |r: f64| slope * r + 0.5 * bend * r.powi(2);
        decided(slope * reach) && (bend == 0.0 || tie(off(far)) || clear(off(near)))
    };
    !(lines().all(|e| decided(e.off_line(dir, reach))) && a.planes.iter().all(face))
}
