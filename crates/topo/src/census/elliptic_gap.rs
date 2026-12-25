//! **A face apart from an elliptic cylinder's wall** ([`apart_from_a_wall`]):
//! the reading of a face pair that the shared directions and depths leave
//! where one of the two is an elliptic wall.
//!
//! A wall's points stand at no one distance from its axis, and its face's
//! cover is its boundary's hull, which is filled in, so no depth clears what
//! the wall goes round. What stands for a depth is the wall's **reach** along
//! each direction `n` square to its axis: the wall is a section
//! `x²/a² + y²/b² = 1` run along the axis, its reach along `n = (c, s)` is
//! `h(n) = √(a²c² + b²s²)`, and any region's is its cover's support
//! ([`Cover::support_from`]). Both are lengths, so a difference of them is one.
//!
//! - **Inside** ([`Wall::holds`]): the wall goes round a face whose reach
//!   falls short of the wall's along every `n`, by the least shortfall.
//! - **Outside** ([`Wall::misses`]): a face that starts past the wall's
//!   reach along some one `n` is off the wall by as much. A convex region
//!   that misses the whole wall has such an `n`, since the wall runs on along
//!   its axis.
//! - **In slabs** ([`in_slabs`]): a wall runs on past its face's ends, and
//!   where the partner meets it there, or lies inside it at one height and
//!   round it at another, two faces on cylinders are cut into slabs along the
//!   rims of one, each slab parted on its own.
//!
//! Each reads its partner by its cover alone, so a partner of any kind that
//! has a cover is read, as closely as its cover holds it. Each says "apart"
//! or nothing: a pair that touches has no gap.

use geom::cover::{Around, Cover};
use geom::{Frame, Surface};
use geom_core::k_stats::{OneSided, Wanting, one_sided};
use geom_core::work::{Allowed, Cap, Counted};
use geom_core::{Band, Decide, Margin, Point3, Sign, Vec3, is_finite_length};

use super::depth_gap::Read;
use crate::boxes::sweep_pad_width;

geom_core::decisions! {
    /// How a face stands off an elliptic wall.
    pub enum EllipticGapRead {
        /// The wall goes round the face, or the face stands off it.
        Gap,
        /// No direction of a piece of the turn parts the two.
        NoneHere,
    }
}

/// The most pieces of one turn read for one pair. A gap `g` beside a wall
/// that bends to the radius `ρ` is seen from pieces of about `√(g/ρ)`, and
/// only the pieces beside it are cut so fine.
const TURN: Cap = Cap::new(
    &Counted {
        name: "turn_about_an_elliptic_wall",
        unit: "pieces of the turn about an elliptic wall's axis",
    },
    512,
);

/// The most slabs one pair is cut into along one axis.
const SLABS: Cap = Cap::new(
    &Counted {
        name: "slabs_across_an_elliptic_wall",
        unit: "slabs of two cylinder faces along one's axis",
    },
    64,
);

/// What a gap is read with: the band, both faces' pads, and the undecided
/// readings that a pair left unparted rests on.
struct Reader<T> {
    band: Band,
    pads: T,
    wanting: Wanting,
}

impl<T: Decide> Reader<T> {
    fn new(band: Band) -> Self {
        Self {
            band,
            pads: sweep_pad_width(band).times(geom_core::lit!(2.0)).at::<T>(),
            wanting: Wanting::default(),
        }
    }

    fn read(&self, name: EllipticGapRead, margin: T) -> OneSided {
        const WHY: &str = "a piece not shown apart is halved, and a pair never shown apart is not \
                           cleared";
        one_sided(name, Margin::of(margin), self.band, WHY)
    }

    /// Whether `gap`, a length, is shown past both pads.
    fn clears(&mut self, gap: T) -> bool {
        let shown = self.read(EllipticGapRead::Gap, gap - self.pads);
        if shown.shows_positive() {
            return true;
        }
        self.wanting.note(&shown);
        false
    }
}

/// A cylinder's whole wall, round or elliptic, by its frame and its section's
/// semi-axes.
struct Wall<T: geom_core::Real> {
    frame: Frame<T>,
    semi: (T, T),
}

/// How far a region runs from a point along a direction: an upper bound,
/// linear in the direction, as [`Cover::support_from`].
type Support<'r, T> = &'r dyn Fn(Point3<T>, Vec3<T>) -> T;

/// A direction square to a frame's axis, by its cosine and sine from the
/// frame's `u_ref`.
#[derive(Clone, Copy)]
struct Turned<T>(T, T);

impl<T: Decide> Turned<T> {
    fn dir(self, frame: &Frame<T>) -> Vec3<T> {
        frame.u_ref() * self.0 + frame.v_ref() * self.1
    }

    /// The direction midway to `other`, less than a half turn off.
    fn midway(self, other: Self) -> Self {
        let (c, s) = (self.0 + other.0, self.1 + other.1);
        let size = (c.powi(2) + s.powi(2)).sqrt();
        Self(c / size, s / size)
    }

    /// The turn's four quarters.
    fn quarters() -> [(Self, Self); 4] {
        let (one, no) = (T::one(), T::zero());
        let at = [Self(one, no), Self(no, one), Self(-one, no), Self(no, -one)];
        [
            (at[0], at[1]),
            (at[1], at[2]),
            (at[2], at[3]),
            (at[3], at[0]),
        ]
    }
}

impl<T: Decide> Wall<T> {
    fn of(surface: &Surface<T>) -> Option<Self> {
        match *surface {
            Surface::EllipticCylinder { frame, section } => Some(Self {
                frame,
                semi: (section.semi_u(), section.semi_v()),
            }),
            Surface::Cylinder { frame, radius } => Some(Self {
                frame,
                semi: (radius.get(), radius.get()),
            }),
            _ => None,
        }
    }

    /// The wall's reach along `n` ([module docs](self)).
    fn reach(&self, Turned(c, s): Turned<T>) -> T {
        ((self.semi.0 * c).powi(2) + (self.semi.1 * s).powi(2)).sqrt()
    }

    /// **The wall goes round everything `other` holds**: its reach along
    /// every direction square to the wall's axis falls short of the wall's.
    ///
    /// Over the piece from `n₀` to `n₁` the wall is read by one point `p` of
    /// its section, where the piece's middle touches it. A direction between
    /// is `αn₀ + βn₁` with `α, β ≥ 0` and `α + β ≥ 1`. The wall's reach along
    /// it is at least `p`'s, and the region's at most `α` and `β` of its reach
    /// along the two. So the shortfall over the piece is at least the lesser
    /// of the two `p·nᵢ` less the region's reach along `nᵢ`, where that is
    /// positive.
    fn holds(&self, other: Support<'_, T>, reader: &mut Reader<T>) -> bool {
        let at = |n: Turned<T>| (n, other(self.frame.origin(), n.dir(&self.frame)));
        let (a, b) = self.semi;
        let most = Allowed::fixed(TURN).limit();
        let mut level: Vec<_> = Turned::quarters()
            .into_iter()
            .map(|(n, m)| (at(n), at(m)))
            .collect();
        let mut read = 0;
        while !level.is_empty() {
            read += level.len();
            if read > most {
                return false;
            }
            let mut next = Vec::new();
            for (first, last) in level {
                let mid = at(first.0.midway(last.0));
                let h = self.reach(mid.0);
                // Along this one direction the wall falls short: no piece
                // that holds it is ever shown.
                let short = reader.read(EllipticGapRead::Gap, h - mid.1 - reader.pads);
                if matches!(short.shows(), Some(Sign::Negative | Sign::Zero)) {
                    return false;
                }
                let p = (a.powi(2) * mid.0.0 / h, b.powi(2) * mid.0.1 / h);
                let over = |(n, reach): (Turned<T>, T)| p.0 * n.0 + p.1 * n.1 - reach;
                if !reader.clears(over(first).min(over(last))) {
                    next.extend([(first, mid), (mid, last)]);
                }
            }
            level = next;
        }
        true
    }

    /// **Whether what `other` holds starts past the wall along some direction
    /// square to its axis**, no point of it farther than `far` from the axis.
    ///
    /// The gap along `n` changes by no more than how far the wall and the
    /// region together run from the axis, for each unit that `n` moves, so a
    /// piece of the turn whose middle falls short by more than that parts
    /// nothing and is dropped.
    fn misses(&self, other: Support<'_, T>, far: T, reader: &mut Reader<T>) -> bool {
        let most = self.semi.0.max(self.semi.1) + far;
        if !is_finite_length(most) {
            return false;
        }
        let allowed = Allowed::fixed(TURN).limit();
        let mut level = Turned::quarters().to_vec();
        let mut read = 0;
        while !level.is_empty() {
            read += level.len();
            if read > allowed {
                return false;
            }
            let mut next = Vec::new();
            for (first, last) in level {
                let mid = first.midway(last);
                let dir = mid.dir(&self.frame);
                let gap = -other(self.frame.origin(), -dir) - self.reach(mid);
                if reader.clears(gap) {
                    return true;
                }
                let moved = (dir - first.dir(&self.frame)).norm();
                let none = reader.pads - gap - most * moved;
                if !reader
                    .read(EllipticGapRead::NoneHere, none)
                    .shows_positive()
                {
                    next.extend([(first, mid), (mid, last)]);
                }
            }
            level = next;
        }
        false
    }

    /// The wall's section by the plane at `height` along `m` from `o`. `None`
    /// where the plane runs along the wall, or is not shown not to.
    fn section(&self, (o, m): (Point3<T>, Vec3<T>), height: T) -> Option<Rim<T>> {
        let (axis, origin) = (self.frame.axis(), self.frame.origin());
        let along = m.dot(axis);
        let slid = |v: Vec3<T>| v - axis * (m.dot(v) / along);
        let rim = Rim {
            centre: origin + axis * ((height - m.dot(origin - o)) / along),
            half: (
                slid(self.frame.u_ref() * self.semi.0),
                slid(self.frame.v_ref() * self.semi.1),
            ),
        };
        let sizes = [
            (rim.centre - o).norm(),
            rim.half.0.norm(),
            rim.half.1.norm(),
        ];
        sizes.into_iter().all(is_finite_length).then_some(rim)
    }
}

/// An ellipse, by its centre and two conjugate halves: its points are
/// `centre + half.0·cos θ + half.1·sin θ`.
struct Rim<T: geom_core::Real> {
    centre: Point3<T>,
    half: (Vec3<T>, Vec3<T>),
}

impl<T: Decide> Rim<T> {
    fn support(&self, from: Point3<T>, e: Vec3<T>) -> T {
        let half = (self.half.0.dot(e).powi(2) + self.half.1.dot(e).powi(2)).sqrt();
        (self.centre - from).dot(e) + half
    }
}

/// A face on a cylinder's wall, by its wall and its cover.
type OnWall<'r, T> = (&'r Wall<T>, &'r Cover<T>);

/// **Whether two faces on cylinders are apart in every slab square to
/// `line`** that both reach.
///
/// A point of both would lie in one slab, so each slab is read alone. There a
/// face lies in the hull of its wall's two sections by the slab's ends, since
/// each ruling's stretch in the slab runs between them, and in its own cover.
fn in_slabs<T: Decide>(
    walls: (OnWall<'_, T>, OnWall<'_, T>),
    line: (Point3<T>, Vec3<T>),
    reader: &mut Reader<T>,
) -> bool {
    let (x, y) = walls;
    // cover-reader: refuses — how far two faces run along one axis, cut into slabs that hold what both reach: a looser cover adds slabs, each to be parted
    let along = |cover: &Cover<T>| cover.range_along(line.0, line.1);
    let ((xl, xh), (yl, yh)) = (along(x.1), along(y.1));
    if reader.clears((yl - xh).max(xl - yh)) {
        return true;
    }
    let run = (xl.max(yl) - reader.pads, xh.min(yh) + reader.pads);
    if !(is_finite_length(run.0.abs()) && is_finite_length(run.1.abs())) {
        return false;
    }
    let allowed = Allowed::fixed(SLABS).limit();
    let mut level = vec![run];
    let mut read = 0;
    while !level.is_empty() {
        read += level.len();
        if read > allowed {
            return false;
        }
        let mut next = Vec::new();
        for (lo, hi) in level {
            let ends = |w: &Wall<T>| w.section(line, lo).zip(w.section(line, hi));
            let (ex, ey) = (ends(x.0), ends(y.0));
            let reach = |ends: &Option<(Rim<T>, Rim<T>)>, cover: &Cover<T>, from, e| {
                // cover-reader: refuses — a face's reach in a slab about the other's wall: a looser cover reaches farther, so it leaves a slab, never clears one
                let whole = cover.support_from(from, e);
                ends.as_ref().map_or(whole, |(a, b)| {
                    a.support(from, e).max(b.support(from, e)).min(whole)
                })
            };
            let of_x = |from, e| reach(&ex, x.1, from, e);
            let of_y = |from, e| reach(&ey, y.1, from, e);
            // cover-reader: refuses — how far a face runs from a wall's axis, which drops a piece of the turn: a looser cover drops fewer, and none is cleared by it
            let far = |w: &Wall<T>, cover: &Cover<T>| {
                cover.farthest_about(&Around::Line(w.frame.axis_line()))
            };
            let apart = x.0.holds(&of_y, reader)
                || y.0.holds(&of_x, reader)
                || x.0.misses(&of_y, far(x.0, y.1), reader)
                || y.0.misses(&of_x, far(y.0, x.1), reader);
            if !apart {
                let mid = geom::mid_param(lo, hi);
                next.extend([(lo, mid), (mid, hi)]);
            }
        }
        level = next;
    }
    true
}

/// **Whether two faces, read as `ra` and `rb` ([`super::depth_gap::face_read`])
/// in one frame, are apart about an elliptic wall that one of them lies on**
/// ([module docs](self)). `false` where neither lies on one.
///
/// Where nothing parts the two, the readings that stayed undecided go on the
/// record.
pub(super) fn apart_from_a_wall<T: Decide>(
    (a, ra): (&Surface<T>, &Read<T>),
    (b, rb): (&Surface<T>, &Read<T>),
    band: Band,
) -> bool {
    let mut reader = Reader::new(band);
    let elliptic = |s: &Surface<T>| s.kind() == geom::SurfaceKind::EllipticCylinder;
    let walls = (Wall::of(a), Wall::of(b));
    let read = |wall: &Wall<T>, other: &Cover<T>, reader: &mut Reader<T>| {
        // cover-reader: refuses — a face's reach about the wall it is inside or off: a looser cover reaches farther, so it leaves a pair, never clears one
        let reach = |from, e| other.support_from(from, e);
        // cover-reader: refuses — how far a face runs from a wall's axis, which drops a piece of the turn: a looser cover drops fewer, and none is cleared by it
        let far = other.farthest_about(&Around::Line(wall.frame.axis_line()));
        wall.holds(&reach, reader) || wall.misses(&reach, far, reader)
    };
    let whole = [(a, &walls.0, &rb.cover), (b, &walls.1, &ra.cover)]
        .into_iter()
        .filter(|(s, ..)| elliptic(s))
        .any(|(_, wall, other)| {
            wall.as_ref()
                .is_some_and(|wall| read(wall, other, &mut reader))
        });
    if whole {
        return true;
    }
    if let (Some(x), Some(y)) = &walls
        && (elliptic(a) || elliptic(b))
    {
        for (wall, read) in [(x, ra), (y, rb)] {
            let line = read.rim().unwrap_or_else(|| wall.frame.axis_line());
            let line = (line.origin, line.dir.get());
            if in_slabs(((x, &ra.cover), (y, &rb.cover)), line, &mut reader) {
                return true;
            }
        }
    }
    let _ = reader.wanting.rests();
    false
}
