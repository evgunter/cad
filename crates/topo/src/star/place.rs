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
//! valid one, so it is made on the value channel, and two gaps as wide as
//! each other to rounding may be picked either way. What does hang on it is
//! whether a reading falls in band, so a pose that builds with a corner cut
//! at one place may refuse with it cut at another.

use core::f64::consts::{FRAC_PI_2, PI, TAU};

use geom_core::{Band, Decide, Point3, Real, Vec3};

use crate::bound_side::FaceBend;

/// **What the corners at one point are read against**: the edges leaving
/// it, the plane faces and tangent planes through it, and the dividers
/// its corners have. It is the point's and not a pair's: two readings of
/// one vertex must cut its corners at one place, their cuts being ordered
/// by the pieces they lie in, and two corners in one plane are read against
/// each other's dividers, which one set puts at one place where they turn
/// alike.
/// Each is held by its value, so a dual or a symbolic build divides a
/// corner where its base does.
#[derive(Clone, Debug, Default)]
pub(crate) struct Around {
    /// The edges, by the unit directions they leave along.
    edges: Vec<Beside>,
    /// The planes, by their unit normals.
    planes: Vec<Beside>,
    /// The dividers the walk cut the corners there at. A coplanar corner's
    /// own is read against them, so they put it in doubt; none is a place
    /// that a new one keeps clear of, since the corners in one plane are cut
    /// again together.
    dividers: Vec<Beside>,
}

/// One edge or plane at the point.
#[derive(Clone, Copy, Debug)]
pub(super) struct Beside {
    dir: Vec3<f64>,
    /// How far out a side is read against it.
    reach: f64,
    /// How the face of a plane bends: its normal section along each axis
    /// `x`, `y`, `z`, then along `y + z`, `z + x`, `x + y`; zero for an
    /// edge, a flat face, and a spline's, whose bend is not certified.
    bend: [f64; 6],
    /// The most that the face of a plane curves any way, which a reader
    /// charges a divider for that has no curve of its own to go by.
    most: Curves,
    /// Whether a side of the face is read past the band's zero alone, its
    /// divider being followed out from there
    /// (`boolean::sectors::flat_divider_departure`).
    followed: bool,
}

/// **The most that a face curves**, and who is charged for it ([`curves`]).
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Curves {
    /// A bound on its curvature, no less than one over the lever that a side
    /// of it is charged at.
    most: f64,
    /// Whether a divider of any face is charged, as it is beside a screw's
    /// wall, and not one of a flat or a spline face alone. An analytic curved
    /// face's divider is its section by a plane, and of any other face that is
    /// read by where it goes.
    any: bool,
}

impl Beside {
    /// The face's normal section along the unit `dir`.
    fn section(&self, dir: Vec3<f64>) -> f64 {
        let [xx, yy, zz, yz, zx, xy] = self.bend;
        let cross = dir.y * dir.z * (yz - yy - zz)
            + dir.z * dir.x * (zx - zz - xx)
            + dir.x * dir.y * (xy - xx - yy);
        dir.x.powi(2) * xx + dir.y.powi(2) * yy + dir.z.powi(2) * zz + cross
    }

    /// Whether this plane and `other` tilt apart by less than reads clear,
    /// at the shorter reach of the two.
    pub(super) fn lies_along(&self, other: &Self, band: Band) -> bool {
        self.dir.cross(other.dir).norm() * self.reach.min(other.reach) < band.escalate()
    }

    /// How much this one's component along a turning ray swings, `(a, b)`
    /// its [`wave`]'s, or `None` where that is within the band's zero read
    /// no further out than `reach`: then no direction the ray sweeps through
    /// is beside it.
    fn swing(&self, (a, b): (f64, f64), (reach, band): (f64, Band)) -> Option<f64> {
        let swing = (a.powi(2) + b.powi(2)).sqrt();
        (swing * self.reach.min(reach) > band.zero()).then_some(swing)
    }

    /// How far the tip of a divider along the unit `dir`, out at the
    /// shorter reach of the two, stands off this plane, or off its face at
    /// the least where that is charged ([`Self::charged`]).
    fn off_plane(&self, dir: Vec3<f64>, (reach, band): (f64, Band)) -> f64 {
        self.stands(self.dir.dot(dir), (self.reach.min(reach), band))
    }

    /// [`Self::charged`], and scaled where its divider is followed out, so that
    /// twice the band's zero reads clear: that reader needs the charge past the
    /// zero by the wall's distance from its screw, which is less than it.
    fn stands(&self, slope: f64, (reach, band): (f64, Band)) -> f64 {
        let off = self.charged(slope, reach);
        if self.followed {
            return off * (band.escalate() / (2.0 * band.zero()));
        }
        off
    }

    /// What a side read at `slope` off the plane, out to `reach`, stands off
    /// by once the most that the face curves is charged, as its reader
    /// charges it ([`crate::bound_side::sagitta_charge`]).
    fn charged(&self, slope: f64, reach: f64) -> f64 {
        let slope = slope.abs();
        let most = self.most.most;
        if most == 0.0 {
            return slope * reach;
        }
        let l = (0.5 * slope / most).min(reach);
        slope * l - most * l.powi(2)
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
    around: Around,
    band: Band,
) {
    let around = (stars.iter()).fold(around, |around, (body, star)| around.with(body, star));
    let doubted: Vec<Vec<usize>> = (stars.iter())
        .map(|(_, star)| star.doubted(&around, band))
        .collect();
    let planes: Vec<Beside> = (stars.iter().zip(&doubted))
        .flat_map(|((_, star), doubted)| doubted.iter().filter_map(|&k| plane(&star.sectors[k])))
        .collect();
    let again: Vec<Vec<usize>> = (stars.iter().zip(&doubted))
        .map(|((_, star), doubted)| star.cut_again(doubted, &planes, band))
        .collect();
    for ((body, star), again) in stars.iter_mut().zip(&again) {
        star.recut(body, &around, again, band);
    }
}

/// The tangent plane of `sector`'s face, as far out as its corner is read;
/// `None` at a cone's apex.
pub(super) fn plane<T: Decide>(sector: &super::walk::Sector<T>) -> Option<Beside> {
    match sector.at {
        super::StarFace::Tangent(normal) => {
            beside(normal.vec(), sector.seam, ([0.0; 6], Curves::default()))
        }
        super::StarFace::Apex(_) => None,
    }
}

/// A bound as a line beside a divider.
fn line<T: Decide>(bound: &super::Bound<T>) -> Option<Beside> {
    let flat = ([0.0; 6], Curves::default());
    beside(bound.dir.get(), bound.support().lever(), flat)
}

/// The most that `surface` curves by its point `at`: a screw's wall's bound over
/// the whole of it, and one over the least radius that an analytic face's side
/// is charged at (`boolean::sectors::PierceLever`), a cone's at the nearest to
/// its axis that a charge reads. Zero for a plane, and where none is read.
pub(crate) fn curves<T: Decide>(surface: &geom::Surface<T>, at: Point3<T>) -> Curves {
    use geom::Surface;
    if surface.spline_chart().is_some() {
        let net = surface.approx().and_then(|a| a.screw_net());
        let most = net.and_then(|net| net.bend()).unwrap_or(0.0);
        return Curves { most, any: true };
    }
    let radius = match surface {
        Surface::Plane { .. } => return Curves::default(),
        Surface::EllipticCylinder { frame, section } => {
            geom_brep::bend_radius_about(frame, *section, at)
        }
        Surface::Cone(_) => {
            geom_brep::min_radius_of_curvature(surface, at) * T::from_f64(2.0 / 3.0)
        }
        _ => geom_brep::spheroid_radius_beside(surface, at)
            .unwrap_or_else(|| geom_brep::min_radius_of_curvature(surface, at)),
    };
    let most = radius.middle().map_or(0.0, |r| 1.0 / r);
    Curves {
        most: if most.is_finite() { most } else { 0.0 },
        any: false,
    }
}

/// The direction `dir` read out to `reach`, `bend` its face's, at the point and
/// at the most ([`Beside`]).
fn beside<T: Decide>(
    dir: Vec3<T>,
    reach: geom_core::Lever<T>,
    (bend, most): ([f64; 6], Curves),
) -> Option<Beside> {
    Some(Beside {
        dir: value(dir)?,
        reach: reach.length().middle()?,
        bend,
        most,
        followed: false,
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
        Self::face(normal, Curves::default())
    }

    /// [`Self::plane`] of a pierced face that curves no more than `most`
    /// ([`curves`]).
    pub(crate) fn face<T: Decide>(normal: Vec3<T>, most: Curves) -> Self {
        let plane = value(normal).map(|dir| Beside {
            dir,
            reach: f64::INFINITY,
            bend: [0.0; 6],
            most,
            followed: false,
        });
        Self {
            planes: plane.into_iter().collect(),
            ..Self::default()
        }
    }

    /// `star`'s edges, faces and dividers too, each as far out as it is
    /// read. A face whose bend reads no value is taken as flat: a cut it
    /// bends from may then be kept or placed where its reader refuses, and
    /// no answer hangs on it.
    fn with<T: Decide>(mut self, body: &crate::body::Body<T>, star: &super::Star<T>) -> Self {
        let (x, y, z) = (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z());
        let axes = [x, y, z, y + z, z + x, x + y];
        let at = body.resolve_vertex_point(star.vertex, crate::live::Proven);
        for (bound, sector) in star.bounds.iter().zip(&star.sectors) {
            let lines = if bound.real() {
                &mut self.edges
            } else {
                &mut self.dividers
            };
            lines.extend(line(bound));
            // A corner's pieces are on one face, held once, at its edge.
            if let super::StarFace::Tangent(normal) = sector.at
                && bound.real()
            {
                let section = |axis| sector.bend.section(axis, normal.vec())?.middle();
                let bend = axes.map(|axis| section(axis).unwrap_or(0.0));
                let most = (body.face_surface(sector.face))
                    .map_or(Curves::default(), |surface| curves(surface, at));
                self.planes
                    .extend(beside(normal.vec(), sector.seam, (bend, most)));
            }
        }
        self
    }

    /// What is around as a divider of a face that bends as `own` reads it. One
    /// of an analytic curved face is charged for no other's bend but a screw's
    /// wall's ([`Curves::any`]), and one of a flat face is followed out from
    /// that.
    pub(super) fn read_by<T: Real>(&self, own: &FaceBend<T>) -> Self {
        let mut read = self.clone();
        for n in &mut read.planes {
            match own {
                FaceBend::Plane => n.followed = n.most.any,
                FaceBend::Implicit { .. } if !n.most.any => n.most = Curves::default(),
                FaceBend::Implicit { .. } | FaceBend::Fitted => {}
            }
        }
        read
    }

    /// What is around with no analytic face's bend charged.
    pub(super) fn uncharged(&self) -> Self {
        let mut read = self.clone();
        for n in read.planes.iter_mut().filter(|n| !n.most.any) {
            n.most = Curves::default();
        }
        read
    }

    /// The least length that a divider along the unit `dir`, read out to
    /// `reach`, reads of anything around. `along` are the planes that lie
    /// along the corner's face, which read no side of it.
    fn least(
        &self,
        dir: Vec3<f64>,
        (reach, band): (f64, Band),
        along: impl Fn(&Beside) -> bool,
    ) -> f64 {
        let edges = self.edges.iter().map(|e| e.off_line(dir, reach));
        let planes = self.planes.iter().filter(|n| !along(n));
        edges
            .chain(planes.map(|n| n.off_plane(dir, (reach, band))))
            .fold(reach, f64::min)
    }

    /// **Whether a divider along the unit `dir`, its corner read out to
    /// `reach`, is in doubt**: a side read of it falls in band. Each is read
    /// here as its reader reads it: an edge or another divider as a line, at
    /// the shorter reach of the two, and a face at the divider's own reach,
    /// a face having none, and charged for the most that it curves where that
    /// reader charges it. So one divider and one thing beside it have one
    /// reading, a tie, clear or in band, and no two readers part over it.
    /// `section` is how the divider's own face bends along it, which with
    /// the other face's bend sets the two apart where their directions tie;
    /// a bend is read over an extent of the reader's own, anywhere between
    /// the shortest reach here and the longest.
    pub(super) fn doubts<T: Decide>(
        &self,
        dir: Vec3<T>,
        section: Option<Vec3<T>>,
        reach: geom_core::Lever<T>,
        band: Band,
    ) -> bool {
        let (Some(dir), Some(reach)) = (value(dir), reach.length().middle()) else {
            return false;
        };
        let section = section.and_then(value).unwrap_or(Vec3::zero());
        let lines = || self.edges.iter().chain(&self.dividers);
        let near = lines().map(|e| e.reach).fold(reach, f64::min);
        let far = lines().map(|e| e.reach).fold(reach, f64::max);
        let tie = |off: f64| off.abs() <= band.zero();
        let clear = |off: f64| off.abs() >= band.escalate();
        let decided = |off: f64| tie(off) || clear(off);
        let face = |n: &Beside| {
            let (slope, bend) = (n.dir.dot(dir), n.dir.dot(section) - n.section(dir));
            let off = |r: f64| slope * r + 0.5 * bend * r.powi(2);
            let first = tie(slope * reach) || clear(n.stands(slope, (reach, band)));
            first && (bend == 0.0 || tie(off(far)) || clear(off(near)))
        };
        !(lines().all(|e| decided(e.off_line(dir, reach))) && self.planes.iter().all(face))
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
/// first order, less what a divider there is charged for a face's bend: a face
/// tangent to the corner's own turns no divider, so one placed beside it
/// stands as far off it as the two bend apart, which may be in band.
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
    let least = |angle: f64| Some(around.least(value(ray(angle))?, (reach, band), along));
    let mut clear = true;
    for angle in &placed {
        clear &= least(*angle)? >= band.escalate();
    }
    if clear {
        return Some(placed);
    }
    // The middle of a gap is as far as it can be from what bounds it, and is not
    // where a charged face stands farthest: that is square to the line that it
    // leaves the corner's plane along, which may be at an edge.
    let mut best = (0.0, 0.0);
    for share in ASIDE {
        let angle = one.0 + share * one.1;
        let stands = least(angle)?;
        if stands > best.1 {
            best = (angle, stands);
        }
    }
    (best.1 >= band.escalate()).then(|| vec![best.0])
}

/// Where else in a gap a divider is tried, as shares of the way from its middle
/// to either end.
const ASIDE: [f64; 6] = [-0.75, -0.5, -0.25, 0.25, 0.5, 0.75];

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
        let bend = [0.0; 6];
        Beside {
            dir,
            reach,
            bend,
            most: Curves::default(),
            followed: false,
        }
    }

    fn around(edges: &[f64], planes: &[Vec3<f64>]) -> Around {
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
        let reach = geom_core::test_support::fixture_lever(1.0);
        let doubts = |around: Around, section: Option<Vec3<f64>>| {
            around.doubts(ray(0.0), section, reach, band())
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

    /// **A divider is cut clear of a screw's wall by what its reader charges
    /// that for its bend**: one that leaves it at a slope that reads clear as a
    /// length, and not once the most that the wall curves is charged, is in
    /// doubt, and the new one is not.
    #[test]
    fn a_divider_stands_clear_of_a_walls_charged_bend() {
        let clear = band().escalate();
        let reach = geom_core::test_support::fixture_lever(1.0);
        // A wall that leans off the corner's plane, and crosses it at `t`.
        let wall = |t: f64, most: f64| {
            let most = Curves { most, any: true };
            let across = ray(t + FRAC_PI_2);
            Around {
                planes: vec![Beside {
                    most,
                    ..at((across + Vec3::unit_z()).normalize(), f64::INFINITY)
                }],
                ..Around::default()
            }
        };
        // At the charge's peak a slope `s` stands `s²/4k` off.
        let k = 2000.0;
        for (off, want) in [(0.9, true), (1.1, false)] {
            let slope = off * (4.0 * k * clear).sqrt();
            let t = -(slope * 2.0_f64.sqrt()).asin();
            let doubts = |most| wall(t, most).doubts(ray(0.0), None, reach, band());
            assert!(!doubts(0.0), "{off}");
            assert_eq!(doubts(k), want, "{off}");
        }
        // A flat face's is followed out from past the band's zero, and it and a
        // spline's are charged for any other face's bend too, which a round
        // face's is not.
        let round = FaceBend::ball(Vec3::unit_z(), 1.0);
        let (flat, fitted) = (FaceBend::Plane, FaceBend::Fitted);
        for (off, any, own, want) in [
            (1.5, true, flat, true),
            (2.5, true, flat, false),
            (2.5, true, round, true),
            (2.5, true, fitted, true),
            (2.5, false, flat, true),
            (2.5, false, fitted, true),
            (2.5, false, round, false),
        ] {
            let slope = (4.0 * k * off * band().zero()).sqrt();
            let mut around = wall(-(slope * 2.0_f64.sqrt()).asin(), k);
            around.planes[0].most.any = any;
            let got = around.read_by(&own).doubts(ray(0.0), None, reach, band());
            assert_eq!(got, want, "{off}, {any}, {own:?}");
        }
        // A wall near the corner's own plane that crosses it square to the edges
        // stands off it most at either of them, and at the middle of the gap by
        // half of that.
        let most = Curves { most: k, any: true };
        let lean = (4.0 * k * 3.0 * band().zero()).sqrt();
        let along = Around {
            planes: vec![Beside {
                most,
                ..at(Vec3::new(lean, 0.0, 1.0).normalize(), f64::INFINITY)
            }],
            ..around(&[ray(0.0), ray(PI)], &[])
        };
        let read = along.read_by(&flat);
        let cut = dividers(&read, ray, ray(PI), unit()).expect("a place aside");
        assert_eq!(cut.len(), 1);
        assert!(!read.doubts(ray(cut[0]), None, reach, band()), "{cut:?}");
        for turn in [0.0, 0.4, 1.3, 2.9] {
            let around = wall(turn, k);
            let cut = dividers(&around, ray, ray(PI), unit()).expect("a clear place");
            for angle in cut {
                assert!(
                    !around.doubts(ray(angle), None, reach, band()),
                    "{turn}: {angle}"
                );
            }
        }
    }
}
