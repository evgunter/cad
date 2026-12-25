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
//! **A face that is part of a turn** lies on one side of its chord ([`Chord`]),
//! and only what the partner has on that side can meet it. A pin in a slot
//! stands across the chord of the slot's round end: past the chord it is
//! inside the wall, and short of it there is no wall. So "inside" is asked of
//! the partner's part past the chord, and "outside" of the wall's. The rest of
//! the outline, the slot's flat sides, is faces of its own, each a pair of its
//! own with the partner.
//!
//! **Every bound carries its rounding.** A length here is taken for an upper or
//! a lower bound, so it is charged by the size of the numbers that it was made
//! from ([`rounding_charge`]): a gap by both regions' sizes from the point they
//! are read from ([`size_from`]), a chord by its face's, and a section
//! ([`Wall::section`]) by its numbers over the cosine that they are divided by,
//! which is zero to rounding where the plane runs along the wall.
//!
//! Each reads its partner by its cover alone, so a partner of any kind that
//! has a cover is read, as closely as its cover holds it. Each says "apart"
//! or nothing: a pair that touches has no gap.

use geom::cover::{Around, Cover};
use geom::{Frame, Surface};
use geom_core::k_stats::{OneSided, Wanting, one_sided};
use geom_core::work::{Allowed, Cap, Counted};
use geom_core::{Band, Decide, Margin, Point3, Sign, Vec3, is_finite_length, rounding_charge};

use super::depth_gap::{Read, pads};

geom_core::decisions! {
    /// How a face stands off an elliptic wall.
    pub enum EllipticGapRead {
        /// The wall goes round the face, or the face stands off it.
        Gap,
        /// The two faces' rims lie in parallel planes.
        SameLine,
        /// A section of the wall is shorter along its axis than its face.
        Shorter,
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

/// The most times a slab is halved. A pair that meets has a slab that no
/// halving parts, and is left at the first one this deep, so what it costs is
/// this many slabs and their neighbours, and not all of them.
const HALVINGS: Cap = Cap::new(
    &Counted {
        name: "halvings_across_an_elliptic_wall",
        unit: "halvings of a slab of two cylinder faces",
    },
    10,
);

/// The most slabs one pair is cut into along one axis.
const SLABS: Cap = Cap::new(
    &Counted {
        name: "slabs_across_an_elliptic_wall",
        unit: "slabs of two cylinder faces along one's axis",
    },
    256,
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
            pads: pads(band),
            wanting: Wanting::default(),
        }
    }

    fn read(&self, name: EllipticGapRead, margin: T) -> OneSided {
        const WHY: &str = "a piece not shown apart is halved, and a pair never shown apart is not \
                           cleared";
        one_sided(name, Margin::of(margin), self.band, WHY)
    }

    /// Whether `gap`, a difference of lengths no larger than `size`, is shown
    /// past both pads and its rounding.
    fn clears(&mut self, gap: T, size: T) -> bool {
        let charged = gap - self.pads - rounding_charge(size);
        let shown = self.read(EllipticGapRead::Gap, charged);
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
    chord: Option<Chord<T>>,
}

/// What a search round the turn makes of one piece.
enum Piece<P> {
    /// It is settled.
    Settled,
    /// Its two halves are read.
    Halved([P; 2]),
    /// It ends the search.
    Ends,
}

/// How a search round the turn came out.
#[derive(PartialEq, Eq)]
enum Turn {
    /// Every piece was settled.
    Settled,
    /// A piece ended it.
    Ended,
    /// It ran out of pieces to read ([`TURN`]).
    Spent,
}

/// **Reads the pieces of a turn, each settled, halved or ending the search**,
/// the widest first.
fn round_the_turn<P>(mut level: Vec<P>, mut read: impl FnMut(P) -> Piece<P>) -> Turn {
    let allowed = Allowed::fixed(TURN).limit();
    let mut seen = 0;
    while !level.is_empty() {
        seen += level.len();
        if seen > allowed {
            return Turn::Spent;
        }
        let mut next = Vec::new();
        for piece in level {
            match read(piece) {
                Piece::Settled => {}
                Piece::Halved(halves) => next.extend(halves),
                Piece::Ends => return Turn::Ended,
            }
        }
        level = next;
    }
    Turn::Settled
}

/// How far from `from` anything that `cover` holds is, at most: the size of the
/// numbers in a support read from there.
fn size_from<T: Decide>(cover: &Cover<T>, from: Point3<T>) -> T {
    let (centre, radius) = cover.ball();
    (centre - from).norm() + radius
}

/// **The side of its chord that a face lies on**: every point `x` of the face
/// has `x·m ≥ at` from the wall's origin, `m` square to the wall's axis, so the
/// plane runs along the rulings and is one plane at every height.
///
/// A region's support past the plane is at most `h(n + λm) − λ·at` for any
/// `λ ≥ 0`, `h` its own, since `λ(x·m − at)` is no less than zero there. So
/// each `λ` tried gives a bound, and the least of them is one.
///
/// `at` stands off the face by both faces' pads. A miss at the plane counts
/// `λ` times in the bound, so a partner that ends within the pads short of the
/// plane would read as many times farther off than it is.
#[derive(Clone, Copy)]
struct Chord<T> {
    m: Turned<T>,
    at: T,
}

impl<T: Decide> Chord<T> {
    /// The bound along `n` of a region whose support is `support`, no point of
    /// it farther than `size` from the wall's origin.
    fn past(self, n: Turned<T>, support: impl Fn(Turned<T>) -> T, size: T) -> T {
        // The first turns a direction that points back over the chord along
        // it, which is the least at a region that reaches the chord's ends;
        // the others find a region's corner on the chord.
        let back = (-(n.0 * self.m.0 + n.1 * self.m.1)).max(T::zero());
        let tried = [0.125, 0.25, 0.5, 1.0, 2.0, 4.0, 8.0].map(T::from_f64);
        core::iter::once(back)
            .chain(tried)
            .map(|by| {
                let bound =
                    support(Turned(n.0 + self.m.0 * by, n.1 + self.m.1 * by)) - by * self.at;
                // Its terms are a support along a vector no longer than
                // `1 + λ`, and `λ` of the chord.
                bound + rounding_charge((T::one() + by) * (size + self.at.abs()))
            })
            .fold(support(n), T::min)
    }
}

/// How far a region runs from a point along a direction: an upper bound,
/// linear in the direction, as [`Cover::support_from`].
type Support<'r, T> = &'r dyn Fn(Point3<T>, Vec3<T>) -> T;

/// A region by its support, and how far from the origin of the wall it is read
/// about any point of it is, at most ([`size_from`]).
type Region<'r, T> = (Support<'r, T>, T);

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
    /// The wall that the face read as `face` lies on.
    fn of(surface: &Surface<T>, face: &Read<T>, pads: T) -> Option<Self> {
        let (frame, semi) = match *surface {
            Surface::EllipticCylinder { frame, section } => {
                (frame, (section.semi_u(), section.semi_v()))
            }
            Surface::Cylinder { frame, radius } => (frame, (radius.get(), radius.get())),
            _ => return None,
        };
        let chord = face.rim_ends().and_then(|(p, q)| {
            let across = frame.axis().cross(q - p);
            let (c, s) = (across.dot(frame.u_ref()), across.dot(frame.v_ref()));
            let size = (c.powi(2) + s.powi(2)).sqrt();
            // A rim that closes has no chord.
            if !(T::one() / size).is_bounded() {
                return None;
            }
            let m = Turned(c / size, s / size);
            let run = face.cover.range_along(frame.origin(), m.dir(&frame));
            // The side that the face runs farther to from the chord. Either
            // side holds the face, so a wrong one only bounds nothing.
            let on = (p - frame.origin()).dot(m.dir(&frame));
            let far = (run.1 - on) - (on - run.0);
            let sign = far.select_le_zero(-T::one(), T::one());
            let at = far.select_le_zero(-run.1, run.0)
                - pads
                - rounding_charge(size_from(&face.cover, frame.origin()));
            is_finite_length(at.abs()).then_some(Chord {
                m: Turned(m.0 * sign, m.1 * sign),
                at,
            })
        });
        Some(Self { frame, semi, chord })
    }

    /// The support along `(e, f)` of the unit circle's points that the face's
    /// turn may hold: `cos t` and `sin t` are the parts that a wall point's
    /// two halves are taken in, at every height. Past a chord at `k` along the
    /// unit direction `m`, that is the circle's own support where the
    /// direction meets the arc, and else the nearer of the chord's two ends.
    fn arc(&self, (e, f): (T, T)) -> T {
        let size = (e.powi(2) + f.powi(2)).sqrt();
        let Some(Chord { m, at }) = self.chord else {
            return size;
        };
        let (c, s) = (m.0 * self.semi.0, m.1 * self.semi.1);
        let long = (c.powi(2) + s.powi(2)).sqrt();
        let (c, s) = (c / long, s / long);
        let k = (at / long).max(-T::one()).min(T::one());
        let (along, across) = (e * c + f * s, f * c - e * s);
        let half = (T::one() - k.powi(2)).max(T::zero()).sqrt();
        (k * size - along).select_le_zero(size, k * along + half * across.abs())
    }

    /// The reach along `n` of the wall's part past the face's chord.
    fn own(&self, Turned(c, s): Turned<T>) -> T {
        self.arc((self.semi.0 * c, self.semi.1 * s))
    }

    /// `support` past the face's chord, where it has one.
    fn past(&self, n: Turned<T>, support: impl Fn(Turned<T>) -> T, size: T) -> T {
        match self.chord {
            Some(chord) => chord.past(n, support, size),
            None => support(n),
        }
    }

    /// The wall's reach along `n` ([module docs](self)).
    fn reach(&self, Turned(c, s): Turned<T>) -> T {
        ((self.semi.0 * c).powi(2) + (self.semi.1 * s).powi(2)).sqrt()
    }

    /// **The wall goes round everything `other` holds past the face's
    /// chord**: its reach along
    /// every direction square to the wall's axis falls short of the wall's.
    ///
    /// Over the piece from `n₀` to `n₁` the wall is read by one point `p` of
    /// its section, where the piece's middle touches it. A direction between
    /// is `αn₀ + βn₁` with `α, β ≥ 0` and `α + β ≥ 1`. The wall's reach along
    /// it is at least `p`'s, and the region's at most `α` and `β` of its reach
    /// along the two. So the shortfall over the piece is at least the lesser
    /// of the two `p·nᵢ` less the region's reach along `nᵢ`, where that is
    /// positive.
    fn holds(&self, (other, size): Region<'_, T>, reader: &mut Reader<T>) -> bool {
        let support = |n: Turned<T>| other(self.frame.origin(), n.dir(&self.frame));
        let at = |n: Turned<T>| (n, self.past(n, support, size));
        let (a, b) = self.semi;
        let quarters = Turned::quarters().map(|(n, m)| (at(n), at(m)));
        let turn = round_the_turn(quarters.to_vec(), |(first, last)| {
            let mid = at(first.0.midway(last.0));
            let h = self.reach(mid.0);
            // Along this one direction the wall falls short: no piece that
            // holds it is ever shown.
            let short = reader.read(EllipticGapRead::Gap, h - mid.1 - reader.pads);
            if matches!(short.shows(), Some(Sign::Negative | Sign::Zero)) {
                return Piece::Ends;
            }
            let p = (a.powi(2) * mid.0.0 / h, b.powi(2) * mid.0.1 / h);
            let over = |(n, reach): (Turned<T>, T)| p.0 * n.0 + p.1 * n.1 - reach;
            if reader.clears(over(first).min(over(last)), size + a + b) {
                Piece::Settled
            } else {
                Piece::Halved([(first, mid), (mid, last)])
            }
        });
        turn == Turn::Settled
    }

    /// **Whether what `other` holds starts past the wall's part past the
    /// face's chord along some direction
    /// square to its axis**, no point of it farther than `far` from the axis.
    ///
    /// The gap along `n` changes by no more than how far the wall and the
    /// region together run from the axis, for each unit that `n` moves, so a
    /// piece of the turn whose middle falls short by more than that parts
    /// nothing and is dropped.
    fn misses(&self, (other, size): Region<'_, T>, far: T, reader: &mut Reader<T>) -> bool {
        let most = self.semi.0.max(self.semi.1) + far;
        if !is_finite_length(most) {
            return false;
        }
        let turn = round_the_turn(Turned::quarters().to_vec(), |(first, last)| {
            let mid = first.midway(last);
            let dir = mid.dir(&self.frame);
            let gap = -other(self.frame.origin(), -dir) - self.own(mid);
            if reader.clears(gap, size + self.semi.0 + self.semi.1) {
                return Piece::Ends;
            }
            let moved = (dir - first.dir(&self.frame)).norm();
            let none = reader.pads - gap - most * moved;
            if reader
                .read(EllipticGapRead::NoneHere, none)
                .shows_positive()
            {
                Piece::Settled
            } else {
                Piece::Halved([(first, mid), (mid, last)])
            }
        });
        turn == Turn::Ended
    }

    /// **The wall's section by the plane at `height` along `m` from `o`**, for
    /// a face on it whose cover is `face`.
    ///
    /// `None` where the section runs on along the axis as far as the face does
    /// or farther, or is not shown not to: it narrows nothing there, and as the
    /// plane turns to run along the wall its numbers grow without end.
    ///
    /// Each of its numbers is a quotient by `m·axis`, whose own rounding is that
    /// of a unit. So what the numerators and the quotients carry is their
    /// rounding over it.
    fn section(
        &self,
        (o, m): (Point3<T>, Vec3<T>),
        height: T,
        face: &Cover<T>,
        reader: &Reader<T>,
    ) -> Option<Rim<T>> {
        let (axis, origin) = (self.frame.axis(), self.frame.origin());
        let gap = m.dot(origin - o) - height;
        let (centre, half) = geom_brep::oblique_section(&self.frame, self.semi, m, (origin, gap));
        let rise = (half[0].dot(axis), half[1].dot(axis));
        let (lo, hi) = face.range_along(origin, axis);
        let shorter = (hi - lo) - self.arc(rise) - self.arc((-rise.0, -rise.1));
        let shown = reader.read(EllipticGapRead::Shorter, shorter);
        if !shown.shows_positive() {
            return None;
        }
        let far = (centre - origin).norm() + half[0].norm() + half[1].norm();
        let made = height.abs() + (origin - o).norm() + self.semi.0 + self.semi.1 + far;
        let placed = (origin - Point3::origin()).norm();
        let charge = rounding_charge(made / m.dot(axis).abs() + placed);
        is_finite_length(charge).then_some(Rim {
            centre,
            half,
            charge,
        })
    }
}

/// An ellipse, by its centre and two conjugate halves: its points are
/// `centre + half[0]·cos θ + half[1]·sin θ`, each within `charge` of the wall's
/// own.
struct Rim<T: geom_core::Real> {
    centre: Point3<T>,
    half: [Vec3<T>; 2],
    charge: T,
}

impl<T: Decide> Rim<T> {
    /// The support of the part of it that a face on `wall` may hold.
    fn support(&self, wall: &Wall<T>, from: Point3<T>, e: Vec3<T>) -> T {
        (self.centre - from).dot(e)
            + wall.arc((self.half[0].dot(e), self.half[1].dot(e)))
            + self.charge * e.norm()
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
    let along = |cover: &Cover<T>| cover.range_along(line.0, line.1);
    let ((xl, xh), (yl, yh)) = (along(x.1), along(y.1));
    let size = size_from(x.1, line.0) + size_from(y.1, line.0);
    if reader.clears((yl - xh).max(xl - yh), size) {
        return true;
    }
    let past = reader.pads + rounding_charge(size);
    let run = (xl.max(yl) - past, xh.min(yh) + past);
    if !(is_finite_length(run.0.abs()) && is_finite_length(run.1.abs())) {
        return false;
    }
    let far =
        |w: &Wall<T>, cover: &Cover<T>| cover.farthest_about(&Around::Line(w.frame.axis_line()));
    let (far_y, far_x) = (far(x.0, y.1), far(y.0, x.1));
    let sizes = (
        size_from(y.1, x.0.frame.origin()),
        size_from(x.1, y.0.frame.origin()),
    );
    let allowed = Allowed::fixed(SLABS).limit();
    let deep = Allowed::fixed(HALVINGS).limit();
    let mut open = vec![(run, 0)];
    let mut read = 0;
    while let Some(((lo, hi), halved)) = open.pop() {
        read += 1;
        if read > allowed {
            return false;
        }
        let ends = |(w, face): OnWall<'_, T>, reader: &Reader<T>| {
            let at = |height| w.section(line, height, face, reader);
            at(lo).zip(at(hi))
        };
        let (ex, ey) = (ends(x, reader), ends(y, reader));
        let support = |ends: &Option<(Rim<T>, Rim<T>)>, (wall, cover): OnWall<'_, T>, from, e| {
            let whole = cover.support_from(from, e);
            ends.as_ref().map_or(whole, |(a, b)| {
                a.support(wall, from, e)
                    .max(b.support(wall, from, e))
                    .min(whole)
            })
        };
        let of_x = |from, e| support(&ex, x, from, e);
        let of_y = |from, e| support(&ey, y, from, e);
        let in_x: Region<'_, T> = (&of_y, sizes.0);
        let in_y: Region<'_, T> = (&of_x, sizes.1);
        let apart = x.0.holds(in_x, reader)
            || y.0.holds(in_y, reader)
            || x.0.misses(in_x, far_y, reader)
            || y.0.misses(in_y, far_x, reader);
        if !apart {
            // With no section to cut either face by, a thinner slab reads the
            // same.
            if halved == deep || (ex.is_none() && ey.is_none()) {
                return false;
            }
            let mid = geom::mid_param(lo, hi);
            open.extend([((mid, hi), halved + 1), ((lo, mid), halved + 1)]);
        }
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
    let walls = (Wall::of(a, ra, reader.pads), Wall::of(b, rb, reader.pads));
    let read = |wall: &Wall<T>, other: &Cover<T>, reader: &mut Reader<T>| {
        let support = |from, e| other.support_from(from, e);
        let far = other.farthest_about(&Around::Line(wall.frame.axis_line()));
        let region: Region<'_, T> = (&support, size_from(other, wall.frame.origin()));
        wall.holds(region, reader) || wall.misses(region, far, reader)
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
        let lines = [(x, ra), (y, rb)].map(|(wall, read)| {
            let line = read.rim().unwrap_or_else(|| wall.frame.axis_line());
            (line.origin, line.dir.get())
        });
        let slabs = ((x, &ra.cover), (y, &rb.cover));
        if in_slabs(slabs, lines[0], &mut reader) {
            return true;
        }
        // Two parallel lines cut the same slabs.
        let sine = lines[0].1.cross(lines[1].1).norm();
        let size = size_from(&ra.cover, lines[0].0) + size_from(&rb.cover, lines[0].0);
        let parallel = reader.read(EllipticGapRead::SameLine, sine * size);
        if !matches!(parallel.shows(), Some(Sign::Zero)) && in_slabs(slabs, lines[1], &mut reader) {
            return true;
        }
    }
    let _ = reader.wanting.rests();
    false
}
