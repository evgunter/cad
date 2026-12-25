//! **What a meeting is: a crossing, or a touch and how it parts**
//! ([`MeetingKind`]; C5, `crates/geom-brep/README.md`, "Two curves").
//!
//! It is decided once, with the meeting, and mostly by the reading that
//! found it: the candidate's [`Root`] already says a crossing or a contact,
//! and the kind is that. Only a pair whose reading decided no angle
//! ([`Root::Unread`], [`Root::Beside`]) is read here, as the walk's stop
//! would read its window (`walk::crosses`): a crossing where that is proved,
//! and otherwise [`MeetingKind::Undecided`], never a touch.
//!
//! **A crossing reading asks more than a definite sine.** A touch reports
//! one point of its arc, and which one is arbitrary. The sine there is zero
//! at the extremum and about `√(2zκ)` at the ends of the band's zero, `κ`
//! the relative curvature, which is definite at any lever a reader has. So
//! what is asked is that the curves leave the band before they could turn
//! parallel, which no point of a touch's arc satisfies.
//!
//! **Two crossings one meeting stands for are [`MeetingKind::Undecided`]**
//! (`Found::offer`): the curves pass each other twice there or not at all,
//! and a reader that counts would count one.

use geom_core::k_stats::prove_one_sided;
use geom_core::period::Period;
use geom_core::{Band, Decide, Margin, Real, Sign, Vec3};

use super::pose::EdgePairPose;
use super::{Hit, Root, Span};

/// **What two spans do at a meeting**, decided with it.
///
/// Every reader matches it whole: [`Self::Undecided`] is an answer of its
/// own, and a reader that must tell a crossing from a touch has none there.
///
/// A curve that meets a face has a kind of its own
/// (`crate::curve_face::MeetingKind`), whose touch gives the stretch that
/// may be in the band. This one's gives the opposite, two places decidedly
/// out of it ([`Parting::ends`]).
#[derive(Clone, Copy, Debug)]
pub enum MeetingKind<T: Real> {
    /// The two curves cross: they stand at an angle all the way out of the
    /// band, wherever their spans run that far.
    Crossing,
    /// The two curves touch and do not cross.
    Touch {
        /// Which side of each the other runs on, and where they have parted.
        parting: Parting<T>,
    },
    /// The meeting is at an end of one of the spans at least. That curve
    /// stops there, so the two neither cross nor touch as whole curves do.
    /// It does not say whether they are also tangent there: an end can lie
    /// within a touch's arc, and its tangents are then as arbitrary as an
    /// off-extremum touch's
    /// (`work/atrest/an-edge-that-stops-inside-a-kisss-arc-reads-shared-material`).
    AtEnd,
    /// A point of a run the two share, which is neither.
    Along,
    /// No reading decided whether they cross once: a pair whose angle was
    /// not read, or two crossings the band makes one meeting.
    Undecided,
}

/// A side of a curve in a plane, read about the plane's normal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flank {
    /// Along `normal × d`, `d` the curve's own direction.
    Left,
    /// Against it.
    Right,
}

impl Flank {
    /// The other side.
    #[must_use]
    pub fn other(self) -> Self {
        match self {
            Self::Left => Self::Right,
            Self::Right => Self::Left,
        }
    }
}

/// **How two curves that touch part from each other**: each runs on one
/// side of the other, and either side of the touch they stand clear.
///
/// **The sides are the touch's, and no point's.** The pose that found the
/// touch decided them: which side of the second curve the first lies on is
/// the sign of its residual off the touch. The way from the first to the
/// second is the opposite of the way back, so the second's side of the first
/// is the other one where the two run alike, and the same one where they run
/// opposite ways.
/// So a reader that asks which side a face lies on compares these, and
/// measures nothing.
#[derive(Clone, Copy, Debug)]
pub struct Parting<T: Real> {
    /// The unit normal of the plane both curves lie in, about which the two
    /// sides are read.
    pub normal: Vec3<T>,
    /// The side of the first curve that the second runs on.
    pub of_first: Flank,
    /// The side of the second curve that the first runs on.
    pub of_second: Flank,
    /// The parameters on the first carrier and on the second where the two
    /// stand clear of the band, before the touch along the first and after
    /// it, with nothing but the touch between.
    ///
    /// **On each carrier they lie either side of the meeting's own
    /// parameter, on the turn it is on**, so a parameter of the span is
    /// within the touch's arc where it lies between them, or its copy a
    /// period off does. On a carrier that comes round they are never more
    /// than a whole turn apart.
    ///
    /// Each is a place where that curve stands twice the band's escalation
    /// or more off the other, or, where it never parts that far, as far as it
    /// does. A line and a conic have each their own places. Of two conics the
    /// second's are the feet of the first's. Beside a small circle or a
    /// slanted ellipse those can fall short of that, or both on one side of
    /// the touch (`work/ovoid/of-two-conics-the-seconds-arc-about-a-touch-is-the-feet-of-the-firsts.md`).
    /// A place may lie past an end of its span, on the carrier.
    pub ends: [(T, T); 2],
}

impl<T: Real> Parting<T> {
    /// Whether the two curves run the same way at the touch.
    #[must_use]
    pub fn alike(&self) -> bool {
        self.of_first != self.of_second
    }

    /// How far inside the touch's arc the first carrier's parameter `t` is,
    /// in parameter ([`Self::ends`]): positive within it, negative out.
    /// `round` is that carrier's period, where it comes round.
    #[must_use]
    pub fn inside_first_by(&self, t: T, round: Option<Period<T>>) -> T {
        let [(before, _), (after, _)] = self.ends;
        match round {
            Some(period) => period.inside_by(t, (before, after)),
            None => (t - before).min(after - t),
        }
    }

    /// The parting with the two curves' roles swapped.
    #[must_use]
    pub fn swapped(self) -> Self {
        let [before, after] = self.ends.map(|(a, b)| (b, a));
        Self {
            normal: self.normal,
            of_first: self.of_second,
            of_second: self.of_first,
            ends: if self.alike() {
                [before, after]
            } else {
                [after, before]
            },
        }
    }
}

impl<T: Decide> Parting<T> {
    /// The parting of the touch at the first conic's angle `theta` and the
    /// second's `other`, in the plane of `normal`: the first curve on the
    /// second's side `of_second`, the two running as their directions there
    /// `d` say, clear at `ends`. `None` where a box is too wide to say
    /// whether they run alike.
    pub(super) fn read(
        normal: Vec3<T>,
        of_second: Flank,
        (da, db): (Vec3<T>, Vec3<T>),
        ends: [(T, T); 2],
    ) -> Option<Self> {
        // `±1` at a touch, so the sign is a proof's and claims no length. Not
        // shown, the box is too wide to say, and the reading stands: a member
        // reads one way or the other.
        let cosine = Margin::sign_of(da.normalize().dot(db.normalize()));
        let why = "the touch's kind is left undecided, and this stands beside it";
        let alike = prove_one_sided(EdgePairPose::TouchAlike, cosine, why).rests();
        let of_first = match alike.ok()?.sign {
            Sign::Positive => of_second.other(),
            Sign::Negative => of_second,
            Sign::Zero => return None,
        };
        Some(Self {
            normal,
            of_first,
            of_second,
            ends,
        })
    }

    /// Its ends named either side of the meeting's own parameters `(s, t)`
    /// ([`Self::ends`]), on carriers of these periods.
    fn about(
        self,
        (s, t): (T, T),
        (round_a, round_b): (Option<Period<T>>, Option<Period<T>>),
    ) -> Self {
        let named = |period: Option<Period<T>>, at: T, [before, after]: [T; 2]| match period {
            Some(period) => [
                at - period.run_from(before, at),
                at + period.run_from(at, after),
            ],
            None => [before, after],
        };
        let [(a0, b0), (a1, b1)] = self.ends;
        let [a0, a1] = named(round_a, s, [a0, a1]);
        let [b0, b1] = if self.alike() {
            named(round_b, t, [b0, b1])
        } else {
            let [b1, b0] = named(round_b, t, [b1, b0]);
            [b0, b1]
        };
        Self {
            ends: [(a0, b0), (a1, b1)],
            ..self
        }
    }
}

impl<T: Real> MeetingKind<T> {
    /// The kind with the two spans' roles swapped.
    #[must_use]
    pub fn swapped(self) -> Self {
        match self {
            Self::Touch { parting } => Self::Touch {
                parting: parting.swapped(),
            },
            Self::Crossing | Self::AtEnd | Self::Along | Self::Undecided => self,
        }
    }
}

/// The kind of the meeting placed `on_a` and `on_b`, a candidate of `root`
/// (module docs).
pub(super) fn of<T: geom::StoresFoot>(
    (a, b): (&Span<'_, T>, &Span<'_, T>),
    root: Root<T>,
    (on_a, on_b): (Hit<T>, Hit<T>),
    band: Band,
) -> MeetingKind<T> {
    let (Hit::On { t: s, .. }, Hit::On { t, .. }) = (on_a, on_b) else {
        return MeetingKind::AtEnd;
    };
    match root {
        Root::Own => MeetingKind::Along,
        Root::Crossing => MeetingKind::Crossing,
        Root::Contact(parting) => MeetingKind::Touch {
            parting: parting.about((s, t), (a.carrier().period(), b.carrier().period())),
        },
        Root::Unread | Root::Beside => {
            if super::walk::crosses(a, b, (s, t), band) {
                MeetingKind::Crossing
            } else {
                MeetingKind::Undecided
            }
        }
    }
}
