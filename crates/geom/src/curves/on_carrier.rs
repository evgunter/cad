//! **A point against one carrier**: its foot ([`Curve3::foot`]) and
//! whether it lies on the carrier ([`Foot::on_carrier`]). These are the
//! one-carrier readings of a point on a curve (D3), homed in `geom`
//! beside the carrier's evaluators and its other banded decisions.
//!
//! **The foot** is a parameter of the carrier near the point's closest
//! point, held with the point and the carrier it was found for, and its
//! gap `|q − C(t)|`, which bounds the point's distance from the carrier
//! from above. Only [`Curve3::foot`] (the whole carrier) and
//! [`Curve3::foot_within`] (an interval of it, the foot a point-on-span
//! question reads) make one, so a foot cannot be read against another
//! point or another carrier. Where it is found:
//!
//! - a line: in closed form;
//! - a circle: the angle of the point about the centre, exact, the
//!   radius's sign read into it. A point on the axis, whose angle is
//!   undefined, takes a chosen parameter (below);
//! - an ellipse, a spiric oval, a spline: the one foot
//!   ([`super::one_foot`]) from a seed (an
//!   ellipse's unit-coordinate angle, a spiric's [`Curve3::param_near`]
//!   angle, a spline's caller's seed), searched at `f64`, its bracket
//!   posed and shown, and admitted at `T` with its reach along the
//!   carrier. The unit-coordinate angle alone is not a foot: its point
//!   lies up to `(1 + a/b)·d` from a point `d` off the ellipse. Over the
//!   whole carrier, a clamped spline's foot is held to its domain, and a
//!   periodic spline's is free to leave its turn, since the loop runs on.
//!
//! Over an interval, a line's and a circle's foot is the whole carrier's
//! nearest point, which the interval's own reading of its ends places
//! (the interval's nearest point is it, or an end); every other kind's
//! seed is read on the turn about the interval's middle and clamped
//! into it, and the search is held to it. A held end the residual does
//! not point into is that end, held at `T`. No sample is read: a foot is
//! a place to read, and a poor one costs an escalation, never a verdict
//! (below).
//! A closed kind's angle is read relative to the seed's direction, or to
//! its opposite where the point lies definitely behind it, so an
//! enclosure of the point's direction never crosses the angle's own cut.
//! A settled foot whose gap is decided greater than its seed's by more
//! than the band's zero is not taken, so the foot's gap is never worse
//! than its seed's past the zero. Where the
//! search shows no bracket, or the door refuses its candidate, the foot
//! is the seed, admitted by nothing ([`Foot::unsettled`] says why).
//!
//! **Nearest.** On a line and a circle the foot is the point's nearest
//! point of the whole carrier ([`Foot::nearest`], [`Curve3::nearest`]),
//! except where the point's computed direction about a circle's centre
//! has no angle to read ([`crate::Azimuth::is_undirected`]: a point on
//! the axis as its offset is computed). There every point of the circle
//! is nearest: a foot's parameter is chosen (an enclosure's middle, the
//! seed at a point scalar) and its gap read there, `Foot::nearest` is
//! `None`, and [`Curve3::nearest`] answers [`Nearest::Every`] with the
//! point's distance from the circle, naming no parameter. On an ellipse, a
//! spiric oval and a spline it is an admitted stationary point, which may
//! be a far branch's (a spline's hairpin, or a seed on the wrong side): a
//! reading that rests on the foot being nearest — that the point lies off
//! a span because its foot does — reads a certificate instead
//! ([`Curve3::clear_of`]).
//!
//! **A foot has no bare parameter.** The point's parameter is read only where
//! something certifies it: [`OnCarrier::On`] (the gap, lengthened by the
//! foot's reach, in the band's zero, or the exact distance to the nearest
//! point) or [`Foot::nearest`] (the kind). [`Foot::seed`] is the parameter as
//! found, for a further search, and certifies nothing. `On` certifies the
//! point up to the band's zero for every candidate the foot's admission
//! holds: the carrier passes within the zero of it at each. It certifies the
//! branch too only where the carrier's branches are decided apart. A carrier
//! that comes within the zero of itself near the point (a hairpin narrower
//! than the zero) reads `On` on either branch, so a reader of the branch's
//! own geometry (a tangent) rests on the carrier's branches being apart, not
//! on `On`. Which of two candidate feet was kept is compared outside the log
//! (`FootRead::Nearer`, ledger row F32), and where a box does not say, the
//! kept foot's reach covers the other's place, where a member may have its
//! own.
//!
//! **On the carrier** is decided on the foot's gap, zero in the band
//! (`CarrierRead::Gap`), for every candidate the foot's check admits, and
//! undecided where the nearest and the farthest do not agree.
//!
//! A line's and a circle's foot is the nearest point ([`Foot::nearest`]) and
//! has no other candidate, so at a point scalar its gap is one number. On
//! these two kinds the exact distance is read too, over a box where the gap
//! is undecided and its enclosure reaches the zero
//! ([`geom_core::Indeterminate::encloses_a_zero`]): the two are one number at
//! every member, and either can be the one that is shown zero (a circle's
//! foot goes through its angle and back, its distance through a root). A gap
//! that is decided, that lies in the band at a point scalar, or that is no
//! number leaves the distance no parameter to answer at (a seed many turns
//! away names a point its own rounding off).
//!
//! **Off the carrier** is decided only on a lower bound on the point's
//! distance from the whole carrier, past the band (`CarrierRead::Clear`), so
//! a poor foot can cost an escalation but never a wrong `Off`. The lower
//! bound, per kind:
//!
//! - a line and a circle: the exact distance;
//! - an ellipse: `2|F|/(g + √(g² + 4|F|/s²))` in its plane, with the
//!   height above the plane folded in. Here `F = X²/a² + Y²/b² − 1` at the
//!   point's in-plane image, `g = |∇F|`, and `s` is the smaller
//!   semi-axis. Along the segment from the image to its foot, `F` falls
//!   to zero while `|∇F|` grows at most at the Hessian's norm `2/s²`, so
//!   `|F| ≤ g·d + d²/s²`, whose positive root is the bound;
//! - a spiric oval: the greatest of the point's distance from the
//!   cutting plane, its distance from the torus, and how far it lies
//!   short of the oval's side of the plane's trace;
//! - a spline: the certified piece walk ([`geom_core::bisect`]) over the
//!   whole domain. A piece is cleared when its middle point's distance
//!   less its reach (its half-span times the greatest speed over the
//!   knot spans it meets, [`crate::carrier_speed`]) decides positive
//!   (`CarrierRead::PieceClear`).
//!   The point is off only where every piece clears, so the walk stops
//!   at the first piece that does not clear with its reach within the
//!   band (`CarrierRead::Piece`): no later piece can make it off. A
//!   walk past [`geom_core::bisect::PIECE_BUDGET`] refuses
//!   ([`PieceWalkRefusal::Exhausted`]), and a speed bound that is zero or
//!   poison refuses on kind ([`PieceWalkRefusal::Unbounded`]). A rational
//!   spline's speed bound is certified at `Interval`; at `f64` and
//!   extreme weights it is the same expression in round-to-nearest, not
//!   a bound.
//!
//! **Where the walk keeps a piece.** The spline's walk is also the one
//! home for where on the carrier the point can be near: the piece it
//! stops at (the first, in parameter order, whose reach is within the
//! band and that is not decided clear) is a place the carrier may come
//! within the band of the point. So where the foot's gap does not decide
//! zero, the foot is settled again once, from that piece's middle, and reads
//! `On` there where its gap decides zero. The seed order is the caller's
//! seed, then the walk's kept piece: the restart reads the certificate the
//! Off already reads rather than guessing a start, and the walk stops
//! where it always has, so it reads no more pieces than the Off does. A
//! restart whose gap does not decide zero, or that settles away from the
//! piece, is no answer, its reading superseded, and the walk's reading of the kept piece stands as before:
//! off where every piece clears, and otherwise the straddle below.
//!
//! The lower bound on the band's zero side and the gap past it straddle
//! the whole band (`CarrierRead::Straddle`): only a carrier bending
//! tighter than the band resolves, or a poor foot, allows it, and it
//! escalates.

use crate::curves::one_foot::FootRead;
use geom_core::SizedPass;
use geom_core::bisect::{Budget, PIECE_BUDGET, Step, bisect_within};
use geom_core::decision::Escalation;
use geom_core::k_stats::{
    Answer, Answered, AttemptEnd, Ended, Pick, Says, Unanswered, Value, Wanting, answered,
    decide_reported, one_sided, prove_one_sided, read_in_turn_with, search_step, steer, straddle,
};
use geom_core::solved::{Reach, decide_lengthened};
use geom_core::spline::SpanLocate as _;
use geom_core::{
    Arithmetic, Band, Decide, Decided, Held, Indeterminate, Margin, MarginDiag, Point3, Real, Sign,
    SupSpeed,
};

use super::Curve3;
use super::one_foot::{FootUnsettled, HeldEnd, StoresFoot};

geom_core::decisions! {
    /// **What a point is read against a carrier by** (module docs).
    pub enum CarrierRead {
        /// Whether a lower bound on the point's distance from the whole
        /// carrier clears the band.
        Clear,
        /// The lower bound in the band's zero and the gap past it: two
        /// decided readings of one distance no margin of either says.
        Straddle,
        /// The distance from the point to its foot on the carrier.
        Gap,
        /// A gap in the band's zero at a foot nothing admitted, which
        /// certifies no parameter.
        Unadmitted,
        /// Whether the carrier has a speed the piece walk can halve by.
        Speed,
        /// Whether a piece of the carrier stands past the band from the
        /// point.
        PieceClear,
        /// Whether a piece stands past the band from a ball about the point.
        PieceClearBy,
        /// Whether a piece's reach is within the band, where the walk stops.
        Piece,
        /// Whether the point lies on the carrier, the one question of
        /// [`Foot::on_carrier`]: zero on it, positive off it.
        On,
        /// Beside [`Self::On`]: the foot is the one settled from the piece
        /// the walk kept.
        OnRestarted,
        /// Whether the carrier runs one way over a stretch, by its
        /// velocity's change against its speed.
        OneWay,
    }
}

/// A point's foot on a carrier, made only by [`Curve3::foot`] and
/// [`Curve3::foot_within`], holding the point and the carrier it was
/// found for (module docs).
///
/// **A foot is a place to read from, and finding one records nothing**:
/// which decisions admitted it, or that none did, is the scalar's route
/// (ledger row F55). So it hands out nothing that rests on having been
/// found without saying so: [`Self::seed`] certifies nothing,
/// [`Self::gap`] bounds the distance from above and never from below, and
/// [`Self::on_carrier`] is a question of its own. A reader whose answer is
/// the foot asks [`Curve3::settle_foot`].
#[derive(Clone, Copy, Debug)]
pub struct Foot<'c, T: Real> {
    carrier: &'c Curve3<T>,
    q: Point3<T>,
    t: T,
    gap: T,
    held: Standing,
    /// **What the foot says of every member of a box**, or `None` where
    /// nothing is known of a member's: a search that did not settle over the
    /// box, whose member may settle anywhere, and whatever is kept beside one.
    /// Such a foot certifies nothing.
    ///
    /// At a scalar that is a point there is one member, and this is the foot's
    /// own gap and reach.
    own: Option<Own<T>>,
    /// The parameter was chosen, not found: the point's angle about a
    /// circle is undefined ([`Curve3::foot`]'s nearest kinds).
    chosen: bool,
}

/// **A place on a carrier to read at** ([`Curve3::seek_foot`]): a
/// parameter and how far along another candidate for it could lie, which
/// certify nothing. The parameter is not handed out: a caller has it only
/// inside a reading ([`Self::read_by`]), whose answer is then what it
/// stores. The foot as an answer is [`Curve3::settle_foot`]'s, another type.
#[derive(Clone, Copy, Debug)]
#[cfg_attr(any(test, feature = "test-support"), derive(PartialEq))]
#[must_use = "a place decides nothing until it is read"]
pub struct Sought<T> {
    t: T,
    along: Option<Reach>,
}

impl<T: Copy> Sought<T> {
    /// The place `t`, `along` how far along, in metres, another candidate
    /// for it could lie, `None` where it has none.
    pub const fn at(t: T, along: Option<Reach>) -> Self {
        Self { t, along }
    }

    /// `reading`'s answer at the place. The reading decides for every
    /// candidate within the reach, or says why it need not.
    pub fn read_by<R>(self, reading: impl FnOnce(T, Option<Reach>) -> R) -> R {
        reading(self.t, self.along)
    }
}

/// **What a foot says of every member of a box**: the gap of the foot that a
/// member keeps lies between `least` and `most`, in metres, and that foot's
/// place within `reach` along the carrier of this one's. The foot's own `t`,
/// `gap` and [`Standing`] are the kept foot's, and say nothing of a member that
/// keeps another.
///
/// *Not yet* of a member whose own search starts elsewhere than the box's and
/// leads to another branch within the zero of this one
/// (`work/leafrecord/a-search-over-a-box-starts-at-one-place-and-a-members-can-lead-to-another-branch.md`).
/// *Not yet* said beside a search that did not settle over the box
/// (`work/leafrecord/a-search-left-open-over-a-box-costs-a-foot-that-every-member-has.md`).
///
/// The bounds are asked only whether one gap is decided under another
/// ([`under`]). Over expressions the `min` of two, or a reach taken off, may
/// lose that their difference is zero, and an answer lost leaves more feet
/// stood for, never fewer.
#[derive(Clone, Copy, Debug)]
struct Own<T: Real> {
    least: Held<T>,
    most: Held<T>,
    /// `None` where every member has the one stated parameter.
    reach: Option<Reach>,
}

impl<T: Decide> Own<T> {
    /// One foot's, read at `gap` and admitted within `reach`: a distance to a
    /// point moves by no more than the point does.
    fn lone(gap: T, reach: Option<Reach>) -> Self {
        let gap = Held::read(gap);
        let (least, most) =
            reach.map_or((gap, gap), |reach| (gap - reach.held(), gap + reach.held()));
        Self { least, most, reach }
    }
}

/// Which members of a box read a candidate at all.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ReadBy {
    Every,
    /// Some may, and the rest keep what they have.
    Some,
}

/// What holds a foot's parameter.
#[derive(Clone, Copy, Debug)]
enum Standing {
    /// The model: a closed form.
    Model,
    /// The model too: an end of the interval the foot is held to, at `T`.
    End(HeldEnd),
    /// The one admission ([`super::one_foot`]). How far another candidate that
    /// its check admits can lie is [`Own::reach`]'s.
    Admitted,
    /// Nothing: the caller's seed, read at `T`, which no search admitted,
    /// with why where a search ran.
    Seed(Option<FootUnsettled>),
}

impl<'c, T: Decide> Foot<'c, T> {
    /// The carrier it was found on.
    pub fn carrier(&self) -> &'c Curve3<T> {
        self.carrier
    }

    /// The point it is the foot of.
    pub fn point(&self) -> Point3<T> {
        self.q
    }

    /// **The parameter as found, certifying nothing**: a seed for a
    /// further search of the carrier near the point, never the point's
    /// parameter. It is handed out without the reach an admitted foot
    /// carries, so no reader decides along on it (a reader that does
    /// reads [`OnCarrier::On`]'s `t` with its `reach`). Where two
    /// candidates tie, either may be kept (`FootRead::Nearer`), and the two
    /// can lie on different branches of a spline. The point's parameter is
    /// [`OnCarrier::On`]'s or [`Self::nearest`]'s. A closed carrier's is not
    /// reduced to any branch.
    ///
    /// `clippy.toml` lists it, so a production read says at the read what
    /// it seeds; a test reads it freely.
    pub fn seed(&self) -> T {
        self.t
    }

    /// **The place to read on from**, with how far along another candidate for
    /// it could lie: [`Self::seed`] with the reach that it goes without. One that
    /// no search admitted has a reach that bounds nothing.
    pub fn sought(&self) -> Sought<T> {
        let unbounded = Some(Reach::metres(f64::INFINITY));
        let along = match self.own {
            Some(own) if !matches!(self.held, Standing::Seed(_)) => own.reach,
            _ => unbounded,
        };
        Sought::at(self.t, along)
    }

    /// **The parameter of the point's nearest point of the whole
    /// carrier**, where the kind makes the foot that point (module docs:
    /// a line, a circle); `None` on every other kind, and on a foot whose
    /// parameter was chosen (a point on a circle's axis). A closed
    /// carrier's is not reduced to any branch.
    pub fn nearest(&self) -> Option<T> {
        (self.carrier.foot_is_nearest() && !self.chosen).then_some(self.t)
    }

    /// **Of two feet of one point on one carrier, the one whose gap is
    /// decided smaller**, `self` at a tie: the choice that the foot's own
    /// search makes (ledger row F32), for a reader holding feet found over
    /// several intervals (`geom-brep`'s site reading over its tube pieces).
    ///
    /// **Over a box, the foot kept stands for every member's** ([`Self::own`]):
    /// the one left out is dropped only where every member keeps the other,
    /// and its place is held by the kept one's reach where a member may have
    /// it. So it is however many feet are folded, in whichever order, and
    /// whatever each of them stands for already; the order moves how loose the
    /// reach is.
    ///
    /// At a scalar that is a point there is one member, and the foot kept is
    /// its own, whatever its gaps are: a tie, an unsettled search's, or no
    /// number. No answer at `f64` rests on this.
    #[must_use]
    pub fn least(self, other: Self) -> Self {
        self.nearer(other, ReadBy::Every)
    }

    /// [`Self::least`], `other` read by the members that `read` says: one that
    /// does not read it keeps what `self` stands for, however the gaps compare.
    fn nearer(self, other: Self, read: ReadBy) -> Self {
        let pick = steer(FootRead::Nearer, Margin::of(self.gap - other.gap), "F32");
        let (kept, left) = match pick {
            Pick::Positive => (other, self),
            Pick::Negative | Pick::Tie => (self, other),
        };
        if one_member::<T>() {
            return kept;
        }
        let (Some(own), Some(lost)) = (kept.own, left.own) else {
            return kept.unknown();
        };
        // Members that do not read `other` have none but what `self` stands for.
        let every_has_kept = read == ReadBy::Every || pick != Pick::Positive;
        if every_has_kept && under(own.most, lost.least) {
            return kept;
        }
        let most = match read {
            ReadBy::Every => Arithmetic::min(own.most, lost.most),
            ReadBy::Some if every_has_kept => own.most,
            ReadBy::Some => lost.most,
        };
        kept.standing_for(Own {
            least: Arithmetic::min(own.least, lost.least),
            most,
            reach: kept.reach_over(&left),
        })
    }

    /// This foot where nothing is known of a member's ([`Self::own`]).
    fn unknown(self) -> Self {
        Self { own: None, ..self }
    }

    /// This foot, standing for the feet that `own` holds. One that nothing
    /// admitted certifies no parameter, and so holds no other place.
    fn standing_for(self, own: Own<T>) -> Self {
        Self {
            own: (!matches!(self.held, Standing::Seed(_))).then_some(own),
            ..self
        }
    }

    /// How far along the carrier a member's place can lie: `None` where it is
    /// this one stated parameter, and a reach that bounds nothing where
    /// nothing is known of a member's. A foot that nothing admitted certifies
    /// no parameter whatever it reads, and has none.
    fn reach(&self) -> Option<Reach> {
        match (self.own, self.held) {
            (Some(own), _) => own.reach,
            (None, Standing::Seed(_)) => None,
            (None, Standing::Model | Standing::End(_) | Standing::Admitted) => {
                Some(Reach::metres(f64::INFINITY))
            }
        }
    }

    /// **The reach that holds `other`'s place too**: a member's lies within
    /// this one's reach, or within the way along the carrier to the other and
    /// the other's reach, and this is the larger.
    fn reach_over(&self, other: &Self) -> Option<Reach> {
        let way = self.carrier.way_between(self.t, other.t);
        let there = other.reach().map_or(way, |reach| way.plus(reach));
        Reach::larger_of(self.reach(), Some(there))
    }

    /// **Which members keep `at` to read, as no farther than their own foot by
    /// more than the band's zero**: `None` where none does. Where nothing is
    /// known of a member's gap, and at a scalar that is a point, the two feet's
    /// own gaps are asked.
    fn not_passed_by(&self, at: &Self, band: Band) -> Option<ReadBy> {
        let zero = Held::bound(band.zero());
        match (self.own, at.own) {
            (Some(own), Some(at)) if !one_member::<T>() => {
                if under(own.most + zero, at.least) {
                    None
                } else if under(at.most, own.least + zero) {
                    Some(ReadBy::Every)
                } else {
                    Some(ReadBy::Some)
                }
            }
            _ => {
                let past = Margin::of(at.gap - self.gap).less(band.zero());
                (steer(FootRead::Nearer, past, "F32") != Pick::Positive).then_some(ReadBy::Every)
            }
        }
    }

    /// **Why no foot was admitted here**, where a search ran and the
    /// search or the door refused ([`FootUnsettled`]): a
    /// [`FootRefusal::FlatSlope`](super::one_foot::FootRefusal::FlatSlope)
    /// at a dual among them. `None` for a closed form, a held end, an
    /// admitted foot, or a seed no search read.
    pub fn unsettled(&self) -> Option<FootUnsettled> {
        match self.held {
            Standing::Seed(why) => why,
            Standing::Model | Standing::End(_) | Standing::Admitted => None,
        }
    }

    /// `|q − C(t)|`, an upper bound on the point's distance from the carrier,
    /// whether or not a foot was found there, since it is the distance to one
    /// point of it: what [`Self::on_carrier`] reads first, and decides `On`
    /// on but where the exact distance does. It is no lower bound even at an
    /// admitted foot, which can be a far branch's: a reader that asks whether
    /// the point is farther than some length asks the whole carrier
    /// ([`Curve3::clear_by_or`]).
    pub fn gap(&self) -> T {
        self.gap
    }

    /// **Whether the point lies on the carrier** (module docs): on by the gap
    /// at the foot, or by the exact distance where the foot is the nearest
    /// point and the gap over a box may be zero, off by a lower bound on its
    /// distance from the whole carrier. One question of the reader door
    /// ([`geom_core::k_stats::read_in_turn_with`], `CarrierRead::On`): the
    /// gap is read, then the bound where the gap is no answer, and the record
    /// holds the answer ([`At`]) and neither reading.
    ///
    /// # Errors
    ///
    /// [`CarrierRefusal`]: an escalation where neither decides, the lower
    /// bound in the band's zero and the gap past it straddling the band
    /// (`CarrierRead::Straddle` on the record), or a spline's walk that
    /// cannot run, recorded as ended unanswered ([`geom_core::k_stats::unanswered`]) where no reading's
    /// escalation is.
    pub fn on_carrier(&self, band: Band) -> Result<OnCarrier<T>, CarrierRefusal>
    where
        T: StoresFoot,
    {
        Self::placed((self.carrier, self.q), || *self, band)
    }

    /// **[`Self::on_carrier`]'s one question, of the foot `found`
    /// finds** for `q` on `carrier`, inside its first reading: a search
    /// that finds the foot is part of the question. It leaves nothing on
    /// the record, so an admission it left undecided is this reading's
    /// ending where the gap there is no answer: a narrower box may find a
    /// foot.
    fn placed(
        (carrier, q): (&'c Curve3<T>, Point3<T>),
        found: impl Fn() -> Self,
        band: Band,
    ) -> Result<OnCarrier<T>, CarrierRefusal>
    where
        T: StoresFoot,
    {
        /// The two readings, in their order.
        enum Reading {
            Gap,
            Bound,
        }
        let read = read_in_turn_with(
            CarrierRead::On,
            [Reading::Gap, Reading::Bound],
            |reading, earlier| {
                let read = match reading {
                    Reading::Gap => {
                        let foot = found();
                        foot.read_gap(band).map_err(|unread| {
                            let mut ended = unread.ended();
                            if ended.ending == AttemptEnd::Unread
                                && let Some(why) =
                                    foot.unsettled().and_then(FootUnsettled::undecided)
                            {
                                ended.ending = why.into();
                            }
                            ended
                        })
                    }
                    // The gap says only whether it may be zero. The
                    // parameter is found again, in closed form.
                    Reading::Bound => carrier
                        .read_bound(q, band)
                        .or_else(|bound| {
                            let nearest = || {
                                let found_again = carrier.foot_is_nearest()
                                    && earlier.any(|_, gap: &Unread| gap.may_be_zero());
                                found_again.then(&found).and_then(|foot| foot.nearest())
                            };
                            bound.on_at(nearest)
                        })
                        .map_err(Unread::ended),
                };
                Ok::<_, core::convert::Infallible>(read)
            },
        );
        let unanswered = match read {
            Ok(Ok(Answered { answer, value })) => {
                return Ok(match value {
                    None => OnCarrier::Off,
                    Some((t, margin, FootReach(reach))) => OnCarrier::On {
                        t: match answer {
                            At::On { restarted: true } => FootParam::Restarted(t),
                            At::On { restarted: false } | At::Off => FootParam::Own(t),
                        },
                        margin,
                        reach,
                    },
                });
            }
            Ok(Err(unanswered)) => unanswered,
            Err(never) => match never {},
        };
        // reader_door: refusal — neither reading answered: whether the record says so already
        let escalated = matches!(unanswered, Unanswered::Escalated { .. });
        // reader_door: refusal — neither reading answered: which of the two it is refused on
        let reports = unanswered
            .into_attempts()
            .into_iter()
            .map(|(_, unread)| unread);
        let Some(unread) = reports.reduce(Unread::then) else {
            unreachable!("both readings are tried before the question is refused")
        };
        Err(match unread {
            Unread::Reading(Err(how)) => CarrierRefusal::Escalated(how),
            // One reading alone, decided and no answer: the bound's walk
            // would have refused in its place.
            Unread::Reading(Ok(_)) => unreachable!("the gap and the bound are both read"),
            Unread::Apart(low, high) => CarrierRefusal::Escalated(CarrierEscalation::Straddle(
                straddle(CarrierRead::Straddle, low, high, band).erased(),
            )),
            Unread::Unwalked(refusal) => {
                if !escalated {
                    geom_core::k_stats::unanswered();
                }
                refusal
            }
        })
    }

    /// The gap's attempt: on where it decides zero at an admitted foot. A
    /// gap past the band says nothing of the rest of the carrier.
    fn read_gap(&self, band: Band) -> Attempt<T> {
        match self.gap_reading(band) {
            Ok(Decided {
                sign: Sign::Zero,
                margin,
                ..
            }) => Ok(Answered::with(
                At::On { restarted: false },
                (self.t, margin, FootReach(self.reach())),
            )),
            gap => Err(Unread::Reading(gap)),
        }
    }
}

/// **What [`Foot::on_carrier`] answers**, as its record states it:
/// [`OnCarrier`] without the values it hands back, since an answer holds
/// nothing the record does not ([`Answer`]).
#[derive(Clone, Copy, PartialEq, Eq)]
enum At {
    /// On the carrier. `restarted` where the foot is the walk's kept
    /// piece's ([`Curve3::restart`]) and not the one the question was asked
    /// at: the two can lie on different branches, so a run that answers at
    /// one and a run that answers at the other part on the record. Two
    /// restarts are one place ([`Curve3::restart`]).
    On { restarted: bool },
    /// Past the band from the whole carrier.
    Off,
}

impl Answer for At {
    fn says(self) -> Says {
        let (sign, restart) = match self {
            Self::On { restarted } => (Sign::Zero, restarted),
            Self::Off => (Sign::Positive, false),
        };
        Says {
            sign,
            beside: [
                restart.then_some((CarrierRead::OnRestarted.erased(), Sign::Positive)),
                None,
            ],
        }
    }

    fn carries(self) -> bool {
        matches!(self, Self::On { .. })
    }
}

/// What the readings of [`Foot::on_carrier`] keep for its refusal.
enum Unread {
    /// One reading, no answer: the gap at the foot, or the lower bound.
    Reading(Result<Decided, CarrierEscalation>),
    /// Both decided, and neither an answer: the bound in the band's zero
    /// and the gap past it.
    Apart(Decided, Decided),
    /// The walk could not run.
    Unwalked(CarrierRefusal),
}

impl Unread {
    /// This reading's attempt, ended without answering.
    fn ended(self) -> Ended<Self> {
        let ending = match &self {
            Self::Reading(Err(how)) => how.diag().into(),
            Self::Reading(Ok(_)) | Self::Apart(..) => AttemptEnd::Unread,
            Self::Unwalked(_) => AttemptEnd::Unsettled,
        };
        Ended {
            ending,
            report: self,
        }
    }

    /// Whether this is a gap left undecided over an enclosure that holds
    /// distances in the band's zero ([`Indeterminate::encloses_a_zero`]).
    /// A gap past the band, one read alone in it at a point scalar, and one
    /// that is no number are not: the point at the foot's parameter is not
    /// known to be anywhere within the zero. A gap read over a reach is an
    /// enclosure at a point scalar too, but a foot with a nearest point
    /// ([`Curve3::foot_is_nearest`]) has none.
    fn may_be_zero(&self) -> bool {
        matches!(self, Self::Reading(Err(CarrierEscalation::Gap(gap))) if gap.encloses_a_zero())
    }

    /// The bound's reading as `On` at `nearest`, the point's nearest
    /// parameter where there is one to answer with: the bound is then the
    /// distance to the point there, and decides it where it is zero.
    fn on_at<T>(self, nearest: impl FnOnce() -> Option<T>) -> Attempt<T> {
        match self {
            Self::Reading(Ok(Decided {
                sign: Sign::Zero,
                margin,
                ..
            })) => nearest()
                .map(|t| Answered::with(At::On { restarted: false }, (t, margin, FootReach(None))))
                .ok_or(self),
            _ => Err(self),
        }
    }

    /// The gap's reading and then the bound's, as the one refusal: a walk
    /// that could not run, else the undecided gap, else the undecided
    /// bound.
    fn then(self, bound: Self) -> Self {
        match (self, bound) {
            (_, unwalked @ Self::Unwalked(_)) => unwalked,
            (Self::Reading(Ok(high)), Self::Reading(Ok(low))) => Self::Apart(low, high),
            (Self::Reading(Ok(_)), bound) => bound,
            (gap, _) => gap,
        }
    }
}

/// One reading's end: the place it answers with the foot's parameter, the
/// gap's margin and the foot's reach where it has one, or why it does not
/// answer.
type Attempt<T> = Result<Answered<At, (T, MarginDiag, FootReach)>, Unread>;

/// How far along the carrier a foot's other candidates could lie, `None`
/// where it has none ([`Foot::reach`]). Its absence hides no choice: every
/// use of the reach is a decided margin, on the record where it is taken.
#[derive(Clone, Copy)]
struct FootReach(Option<Reach>);

impl Value for FootReach {}

impl Standing {
    /// Whether a gap read in the zero certifies the parameter: it is the
    /// model's, or a check admitted it.
    fn certifies(self) -> bool {
        match self {
            Self::Model | Self::End(_) | Self::Admitted => true,
            Self::Seed(_) => super::one_foot::mutant("seed-admitted"),
        }
    }
}

impl<T: Decide> Foot<'_, T> {
    /// The gap read for every candidate the foot's check admits
    /// (`CarrierRead::Gap`, [`geom_core::solved::decide_lengthened`]): an
    /// admitted foot's is lengthened by its reach, and the model's, which
    /// has no other candidate, is read alone ([`Foot::reach`]).
    ///
    /// At a foot nothing admitted, a gap read in the zero certifies no
    /// parameter: it is refused under `CarrierRead::Unadmitted`, so the
    /// point's reading escalates where nothing else decides it.
    ///
    /// The gap is a value, and not a bound: its zero is the answer, that the
    /// point is on the carrier, so at `Sym` its proof is what is asked for.
    fn gap_reading(&self, band: Band) -> Result<Decided, CarrierEscalation> {
        let reach = if super::one_foot::mutant("on-without-reach") {
            None
        } else {
            self.reach()
        };
        let gap = decide_lengthened(CarrierRead::Gap, Margin::of(self.gap), reach, band)
            .map_err(|e| CarrierEscalation::Gap(e.erased()))?;
        if gap.sign != Sign::Zero || self.held.certifies() {
            return Ok(gap);
        }
        Err(CarrierEscalation::InBand(
            geom_core::k_stats::gate_rejection(
                CarrierRead::Unadmitted,
                gap,
                band,
                geom_core::SizedPass::NonZero,
            )
            .erased(),
        ))
    }
}

/// **A point's nearest point of a whole carrier, in closed form**
/// ([`Curve3::nearest`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Nearest<T> {
    /// The parameter of the nearest point: a line's projection, a
    /// circle's angle.
    At(T),
    /// Every point of the circle is equally near the point: its computed
    /// direction about the centre has no angle to read
    /// ([`crate::Azimuth::is_undirected`]). `clearance` is
    /// [`Curve3::clearance`], the point's distance from the whole circle,
    /// a one-sided bound: no point of the circle is nearer than it. At a
    /// point scalar on the axis every point is at that distance; at an
    /// enclosure reaching the axis it is a lower bound on each member's
    /// distance from each point of the circle, which a member's distance
    /// from a given point can exceed. It decides Off, never On.
    Every {
        /// The point's distance from the whole circle.
        clearance: T,
    },
    /// A kind whose nearest point is not read in closed form: an
    /// ellipse, a spiric oval, a spline ([`Curve3::clear_of`] reads them).
    Unread,
}

/// What [`Curve3::clear_of`] finds of a point against an interval of the
/// carrier.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Clearance {
    /// Every piece of the interval is decided past the band from the
    /// point: no point of the interval lies within the band of it.
    Clear,
    /// The first piece, in parameter order, whose reach is within the
    /// band and that is not decided clear: its clearance's reading (zero,
    /// negative, or the escalation).
    Near(Result<Decided, Indeterminate>),
}

/// **A point's parameter on its carrier, and which foot's it is**
/// ([`OnCarrier::On`]). The two can lie on different branches of a
/// carrier, so a reader that answers a question of its own with one says
/// on its record which it was: it has to match on this to have the number.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FootParam<T> {
    /// The foot the question was asked at.
    Own(T),
    /// The foot settled from the piece the Off's walk kept.
    Restarted(T),
}

impl<T> FootParam<T> {
    /// **The parameter, whichever foot's**, for a reader under whose
    /// record `CarrierRead::On` itself stands, which says which
    /// (`CarrierRead::OnRestarted`).
    pub fn recorded(self) -> T {
        match self {
            Self::Own(t) | Self::Restarted(t) => t,
        }
    }
}

/// Where [`Foot::on_carrier`] places a point.
#[derive(Clone, Copy, Debug)]
#[cfg_attr(any(test, feature = "test-support"), derive(PartialEq))]
pub enum OnCarrier<T> {
    /// Within the band of the carrier at the foot `t`.
    On {
        /// The point's parameter: the foot's, certified by a distance in
        /// the band's zero, and which foot's. A closed carrier's is not reduced
        /// to any branch.
        t: FootParam<T>,
        /// The margin of the reading that answered: the gap's, or the
        /// exact distance's on a line and a circle.
        margin: MarginDiag,
        /// How far along the carrier, in metres, another candidate the
        /// foot's check admits could lie from `t`'s point: the
        /// enclosure's length where it was searched
        /// ([`super::one_foot`]). `None` where the foot is a closed form
        /// or a held end, one stated number with no other candidate. A
        /// reader that decides where `t` stands along decides for every
        /// one ([`geom_core::solved::decide_lengthened`]).
        reach: Option<Reach>,
    },
    /// Definitely past the band from the whole carrier.
    Off,
}

/// Why [`Foot::on_carrier`] gives no answer: the band's escalation, or a
/// spline's walk that could not run. The two are one fact about the
/// refusal, so a consumer sorts them by these two arms
/// ([`Self::escalation`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CarrierRefusal {
    /// The band's escalation.
    Escalated(CarrierEscalation),
    /// A spline's piece walk could not run: no closed-form carrier
    /// walks. It stands as the walk's refusal does
    /// ([`PieceWalkRefusal::refusal`]).
    Unwalked(PieceWalkRefusal),
}

/// How the band escalated a carrier reading ([`CarrierRefusal::Escalated`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CarrierEscalation {
    /// The point's gap at its foot was not decided (`CarrierRead::Gap`): it
    /// fell in the band, or the candidates the foot's check admits do not
    /// agree on it, the margin then running from the nearest to the farthest.
    Gap(Indeterminate),
    /// Any other decision the answer rests on fell in the band's gap.
    InBand(Indeterminate),
    /// The lower bound on the band's zero side and the gap past it
    /// straddle the whole band (`CarrierRead::Straddle`): two decided
    /// readings of one distance that no margin of either says.
    Straddle(Indeterminate),
}

impl CarrierEscalation {
    /// The diagnostics, whichever it is.
    #[must_use]
    pub const fn diag(self) -> Indeterminate {
        match self {
            Self::Gap(diag) | Self::InBand(diag) | Self::Straddle(diag) => diag,
        }
    }
}

/// Why a spline's piece walk could not run ([`CarrierRefusal::Unwalked`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(any(test, feature = "test-support"), derive(strum::VariantArray))]
pub enum PieceWalkRefusal {
    /// The walk ran past its budget.
    Exhausted,
    /// The spline's greatest speed is zero or poison: its pieces have no
    /// reach to clear by.
    Unbounded,
}

impl PieceWalkRefusal {
    /// **This refusal's standing**, stated once for every reader of one
    /// ([`geom_core::ladder::Refusal`]): a walk past its budget is
    /// unsettled (no margin, and a coarser band may settle it); a spline
    /// with no speed bound is a limit no tolerance moves.
    #[must_use]
    pub const fn refusal(self) -> geom_core::ladder::Refusal {
        match self {
            Self::Exhausted => geom_core::ladder::Refusal::Unsettled,
            Self::Unbounded => geom_core::ladder::Refusal::Limit,
        }
    }

    /// **The recourse every rendering of this refusal ends with**: a walk
    /// past its budget is a kernel approximation limit, whose last resort
    /// is the tolerance; a spline with no speed bound is a carrier no walk
    /// reads yet. It is the standing's own ending ([`Self::refusal`],
    /// [`geom_core::ladder::Refusal::recourse`]), so the two cannot part.
    #[must_use]
    pub fn recourse(self) -> std::borrow::Cow<'static, str> {
        self.refusal().recourse().render()
    }
}

impl PieceWalkRefusal {
    /// **The one sentence this refusal is rendered by**, for a site that
    /// carries a `&'static str` ([`core::fmt::Display`] writes it too).
    #[must_use]
    pub const fn sentence(self) -> &'static str {
        match self {
            Self::Exhausted => "a spline's piece walk ran past its budget",
            Self::Unbounded => "a spline's speed bound is zero or poison",
        }
    }
}

impl core::fmt::Display for PieceWalkRefusal {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(self.sentence())
    }
}

impl CarrierRefusal {
    /// **The band's escalation this refusal is**, its diagnostics
    /// ([`CarrierEscalation::diag`]); `Err` where a spline's walk could not
    /// run.
    ///
    /// # Errors
    ///
    /// [`PieceWalkRefusal`]: the refusal is no escalation.
    pub fn escalation(self) -> Result<Indeterminate, PieceWalkRefusal> {
        match self {
            Self::Escalated(how) => Ok(how.diag()),
            Self::Unwalked(why) => Err(why),
        }
    }
}

impl From<Indeterminate> for CarrierRefusal {
    fn from(diag: Indeterminate) -> Self {
        Self::Escalated(CarrierEscalation::InBand(diag))
    }
}

impl From<PieceWalkRefusal> for CarrierRefusal {
    fn from(why: PieceWalkRefusal) -> Self {
        Self::Unwalked(why)
    }
}

/// A carrier kind whose foot is its nearest point, found in closed form
/// ([`Curve3::closed_form`]).
enum ClosedForm<'c, T: Real> {
    /// A line.
    Line(&'c crate::Line<T>),
    /// A circle.
    Circle(&'c crate::Circle<T>),
}

/// What a [`Curve3::point_walk`] visit makes of a piece.
pub enum PieceStep<R> {
    /// Nothing more to read in it.
    Settled,
    /// Read its two halves, the earlier first.
    Halve,
    /// [`Self::Halve`], for want of these one-sided tests: they are on the
    /// record where the walk runs out ([`geom_core::bisect::Step`]).
    HalveWanting(Wanting),
    /// The walk's question is answered, by `R`: stop.
    Stop(R),
}

/// A piece of a [`Curve3::point_walk`], as its visit reads it.
#[derive(Clone, Copy, Debug)]
pub struct PieceRead<T> {
    /// The piece's parameter run.
    pub span: (T, T),
    /// Its middle parameter ([`crate::mid_param`]).
    pub mid: T,
    /// The distance from the walk's point to the carrier's point at
    /// `mid`.
    pub gap: T,
    /// The most metres a point of the piece lies from that point
    /// ([`geom_core::bisect::reach`] at the walk's speed bound), so
    /// `gap − reach` is a floor on the piece's distance from the point.
    pub reach: T,
}

impl<T: Decide> Curve3<T> {
    /// **The point-against-span piece walk**: `(t0, t1)` halved depth
    /// first ([`geom_core::bisect`]), each piece read against `q` as
    /// [`PieceRead`], with `hi` a bound on the carrier's speed; on a
    /// clamped spline a piece's reach is read at the lesser of `hi` and
    /// the bound over the knot spans it meets. A point's
    /// distance from an interval of a line or a circle is closed-form
    /// ([`Self::distance_within`]); the walk is for what that does not
    /// answer, a kind with no closed form or a question other than the
    /// distance. What a reading settles is `visit`'s, and every caller of
    /// the walk is such a reading ([`Self::clear_of`] among them).
    ///
    /// # Errors
    ///
    /// [`geom_core::bisect::Exhausted`] past the piece budget.
    pub fn point_walk<R>(
        &self,
        q: Point3<T>,
        span: (T, T),
        hi: SupSpeed<T>,
        visit: impl FnMut(PieceRead<T>) -> PieceStep<R>,
    ) -> Result<Option<R>, geom_core::bisect::Exhausted> {
        self.point_walk_within(q, span, hi, PIECE_BUDGET, visit)
    }

    /// [`Self::point_walk`] in at most `most` pieces, for a caller whose
    /// bound on them is its own.
    ///
    /// # Errors
    ///
    /// [`geom_core::bisect::Exhausted`] past `most` pieces.
    pub fn point_walk_within<R>(
        &self,
        q: Point3<T>,
        (t0, t1): (T, T),
        hi: SupSpeed<T>,
        most: usize,
        mut visit: impl FnMut(PieceRead<T>) -> PieceStep<R>,
    ) -> Result<Option<R>, geom_core::bisect::Exhausted> {
        let spans = match self {
            Curve3::Nurbs(n) => Some(n.speeds_by_span()),
            _ => None,
        };
        bisect_within([(t0, t1)], &mut Budget::new(most), |(a, b)| {
            let mid = crate::mid_param(a, b);
            let own = spans.as_ref().and_then(|spans| spans.over((a, b)));
            let hi = own.map_or(hi, |own| SupSpeed::new(hi.get().min(own)));
            let read = PieceRead {
                span: (a, b),
                mid,
                gap: (self.eval(mid) - q).norm(),
                reach: geom_core::bisect::reach(hi, (a, b)),
            };
            match visit(read) {
                PieceStep::Settled => Step::Settled,
                PieceStep::Halve => Step::Halve([(a, mid), (mid, b)]),
                PieceStep::HalveWanting(want) => Step::HalveWanting([(a, mid), (mid, b)], want),
                PieceStep::Stop(answer) => Step::Stop(answer),
            }
        })
    }

    /// **Whether a point's foot on the carrier is its nearest point of
    /// the whole carrier** (module docs): on a line and a circle, where
    /// it is found in closed form. The one list of those kinds, matched
    /// exhaustively so a new kind decides here ([`Self::closed_form`]).
    pub fn foot_is_nearest(&self) -> bool {
        self.closed_form().is_some()
    }

    /// **Whether a boxed point's foot ([`Self::foot`]) holds every member's
    /// own**, so that what is read past it is read at each member: on a line,
    /// whose foot is an expression of the point. A circle's is one but where
    /// the box holds a point of the circle's axis, and there the foot is a
    /// place chosen for all of them ([`Nearest::Every`]). Any other kind's is
    /// searched from the box's middle and admitted as one number.
    pub fn foot_holds_its_members(&self) -> bool {
        match self.closed_form() {
            Some(ClosedForm::Line(_)) => true,
            Some(ClosedForm::Circle(_)) | None => false,
        }
    }

    /// **The kinds whose foot is their nearest point, found in closed
    /// form** (a line, a circle): the one list [`Self::foot_is_nearest`],
    /// [`Self::foot_holds_its_members`] and [`Self::distance_within`] read,
    /// matched exhaustively so a new kind decides here.
    fn closed_form(&self) -> Option<ClosedForm<'_, T>> {
        match self {
            Self::Line(line) => Some(ClosedForm::Line(line)),
            Self::Circle(circle) => Some(ClosedForm::Circle(circle)),
            Self::Ellipse(_) | Self::Spiric { .. } | Self::Nurbs(_) | Self::Periodic(_) => None,
        }
    }

    /// **`q`'s nearest point of the whole carrier, in closed form**
    /// ([`Nearest`]), the azimuth read once:
    /// - a line: its projection;
    /// - a circle: the angle of `q` about the centre read near `near`
    ///   ([`crate::Azimuth::near`]), or [`Nearest::Every`] where that
    ///   direction has no angle to read ([`crate::Azimuth::is_undirected`],
    ///   the one rule `near` reads: neither component of the computed
    ///   in-plane offset is held apart from zero, exactly zero at a point
    ///   scalar, reaching zero at an enclosure). No parameter is named there,
    ///   at any scalar, as [`Foot::nearest`] names none;
    /// - every other kind: [`Nearest::Unread`].
    pub fn nearest(&self, q: Point3<T>, near: T) -> Nearest<T> {
        match self.closed_form() {
            None => Nearest::Unread,
            Some(ClosedForm::Line(line)) => Nearest::At(line.param(q)),
            Some(ClosedForm::Circle(c)) => {
                let azimuth = crate::Conic::azimuth(c, q);
                if azimuth.is_undirected() {
                    Nearest::Every {
                        clearance: circle_clearance(c, q),
                    }
                } else {
                    Nearest::At(azimuth.near(near))
                }
            }
        }
    }

    /// Whether `q`'s direction about a circle's centre has no angle to
    /// read ([`Self::nearest`]'s [`Nearest::Every`]); `false` on every
    /// other kind.
    fn undirected(&self, q: Point3<T>) -> bool {
        matches!(self, Self::Circle(_))
            && self.azimuth(q).is_some_and(crate::Azimuth::is_undirected)
    }

    /// **`q`'s foot on the whole carrier** (module docs): [`Self::foot_within`]
    /// over the whole carrier, held to nothing but a spline's domain.
    /// `near` is a seed: the parameter a consumer already holds for `q`.
    pub fn foot(&self, q: Point3<T>, near: T, band: Band) -> Foot<'_, T>
    where
        T: StoresFoot,
    {
        self.foot_held(q, None, near, band)
    }

    /// **`q`'s foot over the interval `(t0, t1)` of the carrier** (module
    /// docs). **On a line and a circle it is not held to the interval**: it
    /// is the whole carrier's nearest point, in closed form, and its gap is
    /// no distance from the interval, which is [`Self::distance_within`].
    /// Its place against the interval says whether the interval's nearest
    /// point is it or an end. On any other kind the foot is
    /// settled from `near` clamped into the interval, the search held to
    /// it. The foot is no farther from `q` than the interval's own ends:
    /// an end nearer than the settled foot is settled from in turn.
    /// A periodic spline's ([`Curve3::Periodic`]) is held to the interval
    /// like any other spline's
    /// (`rows::a_periodic_cubics_foot_over_a_span_is_held_to_it`); its
    /// whole-carrier foot ([`Self::foot`]) is free, held to nothing, since
    /// the loop runs on past its base turn
    /// (`rows::a_periodic_cubics_whole_carrier_foot_runs_on_past_its_turn`).
    /// No sample is read: a poor foot costs an escalation, never a
    /// verdict, since `On` rests on its gap and `Off` on a lower bound on
    /// the distance from the whole carrier.
    pub fn foot_within(&self, q: Point3<T>, (t0, t1): (T, T), near: T, band: Band) -> Foot<'_, T>
    where
        T: StoresFoot,
    {
        self.foot_held(q, Some((t0.min(t1), t0.max(t1))), near, band)
    }

    /// [`Self::foot`] and [`Self::foot_within`]'s one search, `hold` the
    /// interval the foot is held to, `None` for the whole carrier: a
    /// clamped spline's whole carrier is its domain, and a periodic spline's
    /// runs on past its turn, held to nothing. A nearest kind's foot is
    /// held to nothing either: clamped, a circle's would name an end where
    /// a box of the point's angle lies astride the arc's gap, which only
    /// the place reads, by the copy a turn away. Over an interval the seed
    /// is read on the turn about its middle ([`Self::turn_near`]) and
    /// clamped into it.
    fn foot_held(&self, q: Point3<T>, hold: Option<(T, T)>, near: T, band: Band) -> Foot<'_, T>
    where
        T: StoresFoot,
    {
        let into =
            |t: T, (lo, hi): (T, T)| self.turn_near(t, crate::mid_param(lo, hi)).max(lo).min(hi);
        if let Some(net) = self.whole_net() {
            let hold = hold.or_else(|| {
                self.as_periodic()
                    .is_none()
                    .then(|| net.knot_values().domain())
            });
            let Some(hold) = hold else {
                return self.settle(q, self.foot_at(q, near), None, band);
            };
            return self.held(q, into(near, hold), hold, band);
        }
        let Some(seed) = self.param_near(q, near) else {
            unreachable!("only a spline reads no parameter near a point")
        };
        if self.foot_is_nearest() {
            // `gap` is `|q − C(t)|`, an upper bound on the distance at any
            // parameter, so where the point's angle is undefined a
            // parameter is chosen and the gap read there, at every
            // scalar. What is lost is the claim: `Foot::nearest` is `None`.
            if self.undirected(q) {
                return Foot {
                    chosen: true,
                    ..self.foot_at(q, at_a_point(seed))
                };
            }
            return self.foot_at(q, seed);
        }
        let Some(hold) = hold else {
            return self.settle(q, self.foot_at(q, seed), None, band);
        };
        self.held(q, into(seed, hold), hold, band)
    }

    /// **How far its parameter runs from a place of the whole carrier back to
    /// it**: a period, or a clamped spline's domain where its two ends are one
    /// point at every member. `None` for a carrier that does not close, or
    /// that a box does not show to.
    fn closes_after(&self) -> Option<T> {
        if let Some(turn) = self.period() {
            return Some(turn.length());
        }
        self.whole_net()?;
        let (a, b) = self.domain();
        let jump = self.eval(a) - self.eval(b);
        [jump.x, jump.y, jump.z]
            .into_iter()
            .all(zero_at_every_member)
            .then(|| b - a)
    }

    /// **A bound on the way along the carrier between its places at `s` and
    /// `t`**, by the shorter of the two ways where it closes. It is a length
    /// along the carrier, which a reader decides where a parameter stands by,
    /// and no distance in space: two branches near each other are far apart by
    /// it, and so are the two ends of a spline that nearly closes.
    ///
    /// The shorter way round a clamped loop crosses its seam, and its parameter
    /// is reduced to no turn: a box can be on at 0 and a member at 1. So a
    /// reader that decides where such a parameter stands along the loop must
    /// not take `t` less another for a length with this reach on it. None does:
    /// `topo`'s joins and `geom-brep`'s spans read a clamped spline's place by
    /// its ends first.
    fn way_between(&self, s: T, t: T) -> Reach {
        let length = |a, b| crate::carrier_speed::length_hi(self, a, b);
        let (first, last) = (s.min(t), s.max(t));
        let way = Reach::of(length(first, last));
        let Some(turn) = self.closes_after() else {
            return way;
        };
        way.either(Reach::of(if self.period().is_some() {
            length(last, first + turn)
        } else {
            let (a, b) = self.domain();
            length(a, first) + length(last, b)
        }))
    }

    /// **The foot held to `(lo, hi)`**, no farther from `q` than the
    /// interval's own ends: settled from `seed`, and from an end whose
    /// gap is decided smaller than the settled foot's. A seed clamped
    /// onto an end where the distance grows into the interval does not
    /// move, though the other end be nearer
    /// (`rows::a_foot_over_an_interval_is_no_farther_than_its_ends`); an
    /// end that is not decided farther than the foot in hand by the band's
    /// zero ([`Foot::not_passed_by`]) is settled from, held, so a nearer stationary
    /// point by it is found. An interval of a whole turn needs the slack:
    /// its two ends are one point up to rounding, and the distance falls
    /// into the interval from one of them alone
    /// (`rows::a_foot_over_a_whole_turn_is_found_from_either_end`).
    fn held<'c>(&'c self, q: Point3<T>, seed: T, (lo, hi): (T, T), band: Band) -> Foot<'c, T>
    where
        T: StoresFoot,
    {
        let settled = |from| self.settle(q, from, Some((lo, hi)), band);
        let mut best = settled(self.foot_at(q, seed));
        for end in [lo, hi] {
            let at = self.foot_at(q, end);
            if let Some(read) = best.not_passed_by(&at, band) {
                let next = settled(at);
                // This interval's one end found twice is one foot, however
                // wide its parameter is. Only here are two ends of one name
                // one end: another interval's is another place.
                if !matches!((best.held, next.held), (Standing::End(a), Standing::End(b)) if a == b)
                {
                    best = best.nearer(next, read);
                }
            }
        }
        best
    }

    /// The foot at `t` as read, unsearched: a closed form's foot is the
    /// model's, any other a seed.
    fn foot_at(&self, q: Point3<T>, t: T) -> Foot<'_, T> {
        let gap = (q - self.eval(t)).norm();
        Foot {
            carrier: self,
            q,
            t,
            gap,
            own: Some(Own::lone(gap, None)),
            held: if self.foot_is_nearest() {
                Standing::Model
            } else {
                Standing::Seed(None)
            },
            chosen: false,
        }
    }

    /// **The one foot from `from`** ([`Self::search_foot`]), as a
    /// [`Foot`]: the admitted parameter with its reach, the held end the
    /// model's, and otherwise `from`, a seed no reading certifies, with
    /// why the search or the door refused. Nothing it decides is on the
    /// record ([`Foot`]): what a foot certifies, it holds. **An admission
    /// left undecided is dropped with the rest, and no answer is built past
    /// it**: the foot is then `from` with that refusal ([`Standing::Seed`]), and
    /// what a reader can take from such a foot holds of any parameter
    /// ([`Self::foot`]'s gap, a place to read) or ends undecided on the
    /// refusal ([`Foot::on_carrier`]).
    #[expect(
        clippy::disallowed_methods,
        reason = "reader door, dropped (ledger row F55): a foot is a place, and what its search decided is the scalar's route"
    )]
    fn settle<'c>(
        &'c self,
        q: Point3<T>,
        from: Foot<'c, T>,
        hold: Option<(T, T)>,
        band: Band,
    ) -> Foot<'c, T>
    where
        T: StoresFoot,
    {
        use super::one_foot::Settled;
        // A carrier's own foot holds only a band: the session box stands
        // for the run's `R` until a `Tol` reaches it.
        let box_reach = geom_core::tolerance::SESSION_BOX_EXTENT;
        match geom_core::k_stats::unlogged("F55", || {
            self.search_foot(q, from.t, hold, band, box_reach)
        }) {
            // The foot's gap is never worse than its seed's by more than
            // the band's zero: an admitted foot decided farther than that
            // is not taken. Within the zero the two are one place, and the
            // admitted one is kept. Where a box leaves that open, some
            // members keep the seed's place and some their admitted one.
            Ok(Settled::Admitted { t, along }) => {
                let at = self.foot_at(q, t);
                let at = Foot {
                    held: Standing::Admitted,
                    own: Some(Own::lone(at.gap, along)),
                    ..at
                };
                match (from.not_passed_by(&at, band), from.own, at.own) {
                    (None, ..) => from,
                    // A member that keeps the seed's place has it nearer than
                    // its own admitted one.
                    (Some(ReadBy::Some), Some(seed), Some(own)) => at.standing_for(Own {
                        least: Arithmetic::min(own.least, seed.least),
                        most: own.most,
                        reach: at.reach_over(&from),
                    }),
                    (Some(_), ..) => at,
                }
            }
            Ok(Settled::End(end)) => {
                let Some((lo, hi)) = hold else {
                    unreachable!("an end is found only where an interval is held")
                };
                Foot {
                    held: Standing::End(end),
                    ..self.foot_at(
                        q,
                        match end {
                            HeldEnd::Lo => lo,
                            HeldEnd::Hi => hi,
                        },
                    )
                }
            }
            // A member's search may settle, at a place that nothing here
            // says, and an end that it finds is not compared with the seed.
            Err(why) => Foot {
                held: Standing::Seed(Some(why)),
                own: None,
                ..from
            },
        }
    }

    /// **The one foot of `q` on this carrier, as the answer**
    /// ([`super::one_foot`]): one question, `FootRead::Found`, with the
    /// search and the admission inside it, for a caller that stores the
    /// parameter or refuses without one. The record holds that a foot was
    /// found and nothing of how. A caller that reads on from the foot, and
    /// answers without one, asks [`Self::foot`] or [`Self::seek_foot`].
    ///
    /// The arguments are [`Self::search_foot`]'s.
    ///
    /// # Errors
    ///
    /// Why no foot was found, for the caller to refuse on: its escalation
    /// is on the record where the band left a reading undecided
    /// ([`FootUnsettled::undecided`]), and where it did not the record says
    /// that the question went unanswered ([`geom_core::k_stats::unanswered`]).
    pub fn settle_foot(
        &self,
        q: Point3<T>,
        seed: T,
        hold: Option<(T, T)>,
        band: Band,
        rounding_reach: f64,
    ) -> Result<super::one_foot::Settled<T>, FootUnsettled>
    where
        T: StoresFoot,
    {
        use super::one_foot::{Found, FoundAt};
        geom_core::k_stats::ask(
            FootRead::Found,
            || {
                self.search_foot(q, seed, hold, band, rounding_reach)
                    .map(|at| Answered::with(Found, FoundAt(at)))
            },
            |why| {
                why.undecided()
                    .map_or(AttemptEnd::Unsettled, AttemptEnd::Undecided)
            },
        )
        .map(|Answered { value, .. }| {
            let Some(FoundAt(at)) = value else {
                unreachable!("a foot found carries its place")
            };
            at
        })
    }

    /// **The one foot of `q` on this carrier, as a place to read on from**
    /// ([`super::one_foot`]): [`Self::settle_foot`] for a caller that has
    /// another place where no foot is found, and whose own rows decide
    /// what it reads at either. Nothing is recorded, but the escalation of
    /// a dual's undecided slope
    /// ([`FootRefusal::FlatSlope`](super::one_foot::FootRefusal::FlatSlope)):
    /// a foot is there and has no tangent, which a caller that carries one
    /// refuses on. What comes back is a place and no parameter
    /// ([`Sought`]). An admission left undecided is dropped as any other
    /// refusal is: the caller's other place is read on its own rows, and
    /// nothing says of the point what the admission did not decide.
    ///
    /// The arguments are [`Self::search_foot`]'s.
    ///
    /// # Errors
    ///
    /// Why no foot was found.
    #[expect(
        clippy::disallowed_methods,
        reason = "reader door, dropped (ledger row F55): a place, read on its caller's rows; the one refusal a caller ends on keeps its escalation"
    )]
    pub fn seek_foot(
        &self,
        q: Point3<T>,
        seed: T,
        hold: Option<(T, T)>,
        band: Band,
        rounding_reach: f64,
    ) -> Result<Sought<T>, FootUnsettled>
    where
        T: StoresFoot,
    {
        use super::one_foot::{FootRefusal::FlatSlope, Settled};
        let found = geom_core::k_stats::unlogged_but_escalations(
            "F55",
            || self.search_foot(q, seed, hold, band, rounding_reach),
            |found| matches!(found, Err(FootUnsettled::Refused(FlatSlope(Some(_))))),
        )?;
        Ok(match (found, hold) {
            (Settled::Admitted { t, along }, _) => Sought::at(t, along),
            // The interval's own end, one stated number.
            (Settled::End(HeldEnd::Lo), Some((lo, _))) => Sought::at(lo, None),
            (Settled::End(HeldEnd::Hi), Some((_, hi))) => Sought::at(hi, None),
            (Settled::End(_), None) => {
                unreachable!("an end is found only where an interval is held")
            }
        })
    }

    /// [`Self::settle_foot`] and [`Self::seek_foot`]'s one body: searched at `f64` on the value channel from `seed`'s place, held
    /// to `hold` where there is one, posed against `rounding_reach` (the
    /// run's `R`, read through [`geom_core::Tol::rounding_reach`], or the
    /// session box where the caller holds only a band) and bracketed, and
    /// admitted at `T` through [`StoresFoot`]. The one assembly of the search and the
    /// admission every stored foot on a carrier takes (a carrier's own
    /// foot, a section site's, a re-anchored end's).
    fn search_foot(
        &self,
        q: Point3<T>,
        seed: T,
        hold: Option<(T, T)>,
        band: Band,
        rounding_reach: f64,
    ) -> Result<super::one_foot::Settled<T>, FootUnsettled>
    where
        T: StoresFoot,
    {
        use super::one_foot::{EndJet, FootSearch, HeldEnd, Reads, Settled, search};
        let view = self.value_view();
        let value = |x: T| x.without_tangent();
        let qv = Point3::new(value(q.x), value(q.y), value(q.z));
        let place = |x: T| value(x).middle().unwrap_or(f64::NAN);
        let hold_at = hold.map(|(lo, hi)| (place(lo), place(hi)));
        let at_end = hold.map(|(lo, hi)| {
            let view = &view;
            move |which: HeldEnd| {
                view.ders1(value(match which {
                    HeldEnd::Lo => lo,
                    HeldEnd::Hi => hi,
                }))
            }
        });
        let found = super::one_foot::with_reads(&view, |reads| {
            let reads = &Reads {
                end: at_end.as_ref().map(|f| f as EndJet<'_, _>),
                ..*reads
            };
            search(reads, qv, place(seed), hold_at, band, rounding_reach)
        });
        let found = match found {
            FootSearch::Root(found) => found,
            FootSearch::End(end) => return Ok(Settled::End(end)),
            FootSearch::Unproved { last } => {
                return Err(FootUnsettled::Unproved { last });
            }
            FootSearch::Farthest { last } => {
                return Err(FootUnsettled::Farthest { last });
            }
        };
        let at = |t: T| {
            let (c, d1) = self.ders1(t);
            (c, d1, self.deriv2(t))
        };
        let base = |t: T::Value| {
            let (c, d1) = view.ders1(t);
            (c, d1, view.deriv2(t))
        };
        T::store_foot(&found, q, &at, &base, band)
            .map(|(t, reach)| Settled::Admitted {
                t,
                along: reach.along(),
            })
            .map_err(FootUnsettled::Refused)
    }

    /// The lower bound's attempt: off where it decides positive, by the
    /// closed form or by the walk; on where the walk keeps a piece and the
    /// foot settled from it is on ([`Self::restart`]).
    fn read_bound(&self, q: Point3<T>, band: Band) -> Attempt<T>
    where
        T: StoresFoot,
    {
        let clear = match self.clearance(q) {
            Some(lower) => decide_reported(CarrierRead::Clear, Margin::of(lower), band)
                .map_err(Escalation::erased),
            None => match self.walk_kept(q, self.domain(), Clear::Point, band, |piece| {
                self.restart(q, piece, band)
            }) {
                Ok((Clearance::Clear, _)) => return Ok(Answered::bare(At::Off)),
                Ok((_, Some(Some(on)))) => {
                    return Ok(Answered::with(At::On { restarted: true }, on));
                }
                Ok((Clearance::Near(near), _)) => near,
                Err(refusal) => {
                    return Err(Unread::Unwalked(refusal));
                }
            },
        };
        match clear {
            Ok(Decided {
                sign: Sign::Positive,
                ..
            }) => Ok(Answered::bare(At::Off)),
            _ => Err(Unread::Reading(clear.map_err(CarrierEscalation::InBand))),
        }
    }

    /// **The foot settled again from a piece the Off's walk keeps**
    /// (module docs, "Where the walk keeps a piece"): from the kept piece's
    /// middle, held to the carrier from that piece's start to the end of
    /// the domain, `On` where its gap decides zero (`CarrierRead::Gap`)
    /// and the carrier runs one way from the piece's start to it
    /// ([`Self::one_way`]). A foot that is not on, or that the carrier
    /// turns before, is no answer.
    ///
    /// **Two restarts of one question answer at one place**, whatever
    /// pieces their walks kept, so the record says that a restart answered
    /// and not which piece's. Take a point and a box about it, both read
    /// on by a restart, at `t` and `t'`. The premises: the walk's speed
    /// bound and [`crate::carrier_speed::accel_hi_over`] are bounds, and
    /// the domain is one turn of a closed carrier.
    /// - A walk stops at the first piece it does not clear, so it cleared
    ///   everything in the domain before its own piece.
    /// - Neither foot is on a piece the other walk cleared: a foot that is
    ///   on puts the point within the band's zero of the carrier there,
    ///   and a cleared piece is past its escalation, at every member of
    ///   the box, the point among them.
    /// - Each foot is held at or after its own piece's start, and inside
    ///   the domain. So both stand at or after the later piece's start,
    ///   and each one's stretch, from its own piece's start, reaches that
    ///   start.
    /// - Along a stretch the tangent stays within `asin ¼` of its middle's,
    ///   so along the two, which share a point, within thrice that of
    ///   either's middle's: under 44°, and the carrier runs one way over
    ///   both. The two feet's points are within two zeros of each other,
    ///   so the arc between them is under `2 / cos 44°`, three zeros.
    ///
    /// **What it refuses that is right.** A run that may hold a crease is
    /// not one way: a restart is refused where its stretch crosses a
    /// corner, a double knot (the bound on `C″` reads the knot, so one the
    /// curve is smooth across counts too) or a loop's seam, which is
    /// within a few zeros of one. The point then escalates, as it does
    /// wherever its first foot fails and no restart is taken.
    ///
    /// The hold is what a closed carrier needs: run back past the seam, a
    /// foot would stand on the turn's last pieces, which neither walk had
    /// reached. A point just before the seam is so read on from its own
    /// side alone, on a periodic carrier as on a clamped one that closes.
    fn restart(
        &self,
        q: Point3<T>,
        piece: PieceRead<T>,
        band: Band,
    ) -> Option<(T, MarginDiag, FootReach)>
    where
        T: StoresFoot,
    {
        let (start, mid) = (piece.span.0, piece.mid);
        geom_core::k_stats::step(
            "no foot is taken, and the walk's reading of the piece it kept decides",
            || {
                let hold = Some((start, self.domain().1));
                let foot = self.settle(q, self.foot_at(q, mid), hold, band);
                let gap = foot.gap_reading(band).ok()?;
                (gap.sign == Sign::Zero && self.one_way(start, mid, foot.t.max(mid))).then_some((
                    foot.t,
                    gap.margin,
                    FootReach(foot.reach()),
                ))
            },
            Option::is_none,
        )
    }

    /// **Whether the carrier runs one way over `[a, b]`**, `m` a parameter
    /// of it: `C′` moves over the run by at most a quarter of the speed at
    /// `m` (`CarrierRead::OneWay`, a proof's inequality), so the tangent
    /// stays within `asin ¼`, 14.5°, of the one at `m`. It reads the run
    /// itself, whatever the carrier does elsewhere, and a run that may hold
    /// a crease is not one way. The quarter is one choice: with `k` in its
    /// place, [`Self::restart`]'s angle is thrice `asin k`, which has to be
    /// under a right angle, so any `k` under a half would do.
    fn one_way(&self, a: T, m: T, b: T) -> bool {
        let speed = crate::carrier_speed::speed_at_any(self, m);
        let moves = crate::carrier_speed::accel_hi_over(self, (a, b)) * (b - a);
        let one_way = prove_one_sided(
            CarrierRead::OneWay,
            Margin::sign_of(speed * T::from_f64(0.25) - moves),
            "a proof: a stretch not proved one way takes no foot, and the kept piece's reading refuses",
        );
        one_way.prunes(SizedPass::Positive).is_some()
    }

    /// **Whether `q` lies on the carrier**, read at its foot seeded at
    /// `near` ([`Self::foot`], [`Foot::on_carrier`]), the search for the
    /// foot part of the question.
    ///
    /// # Errors
    ///
    /// [`Foot::on_carrier`]'s.
    pub fn on_carrier(
        &self,
        q: Point3<T>,
        near: T,
        band: Band,
    ) -> Result<OnCarrier<T>, CarrierRefusal>
    where
        T: StoresFoot,
    {
        Foot::placed((self, q), || self.foot(q, near, band), band)
    }

    /// **A lower bound on `q`'s distance from the whole carrier**, in
    /// closed form (module docs); `None` on a spline, whose bound is its
    /// piece walk ([`Self::clear_of`]).
    ///
    /// A line reads [`crate::Line::distance`], whose `dir` must be nonzero, as an
    /// axis's must for the conics' arms. That is the carrier's, decided
    /// nowhere here: at rest `topo`'s tier-3 check 1 refuses a zero
    /// direction, and a section's line is minted along a stored axis or a
    /// cone's ruling, neither of them zero.
    pub fn clearance(&self, q: Point3<T>) -> Option<T> {
        Some(match *self {
            Self::Line(line) => line.distance(q),
            Self::Circle(c) => circle_clearance(&c, q),
            Self::Ellipse(e) => {
                let (a, b) = e.semi_axes();
                let lower = level_clearance(crate::Conic::level_at(&e, q), a.min(b)).abs();
                (lower.powi(2) + crate::Conic::height_of(&e, q).powi(2)).sqrt()
            }
            Self::Spiric {
                frame,
                ring,
                offset,
            } => {
                let major_radius = ring.major_radius();
                let minor_radius = ring.minor_radius();
                let (center, axis, u_ref) = (frame.origin(), frame.axis(), frame.u_ref());
                let w = q - center;
                let plane = (w.dot(u_ref) - offset).abs();
                let (h, rho) = crate::Line {
                    origin: center,
                    dir: frame.axis_unit(),
                }
                .height_and_distance(q);
                let (major, minor) = (major_radius.abs(), minor_radius.abs());
                let torus = ((rho - major).powi(2) + h.powi(2)).sqrt() - minor;
                let side =
                    ((major - minor).powi(2) - offset.powi(2)).sqrt() - w.dot(axis.cross(u_ref));
                plane.max(torus.abs()).max(side)
            }
            Self::Nurbs(_) | Self::Periodic(_) => return None,
        })
    }

    /// **`q`'s distance from the interval `(t0, t1)` of the carrier**, in
    /// closed form on the kinds that have one ([`Self::closed_form`]): a
    /// line's span ([`crate::Line::distance_within`]), and a circle's arc.
    /// `None` on every other kind, whose reading of a point against an
    /// interval is the piece walk ([`Self::point_walk`]).
    ///
    /// On a circle, the arc's nearest point to `q` is `q`'s foot on the
    /// whole circle where that foot lies in the arc, and the nearer end
    /// otherwise; the foot's distance is the whole circle's
    /// [`Self::clearance`]. Where the foot lies is read from the arc's own
    /// ends: with `v` `q`'s offset from the centre and `θ` its angle,
    /// `lo = v·C′(t0)` and `hi = −v·C′(t1)` are the sines of the angles
    /// from `t0` on to `θ` and from `θ` on to `t1`, times the radius and
    /// `|v|`. Each is
    /// of first order in the arc past its own end, whatever the arc's
    /// length, and moving `q` along its radius does not move it there.
    /// - On an arc of half a turn or less the foot is inside where neither
    ///   is negative, and `v` is not turned from the arc's middle: at the
    ///   antipode of a short arc both sines round to nothing.
    /// - On a longer one it is inside where either is not negative, or where
    ///   `v` is turned toward the middle: across from a short gap both
    ///   sines round to nothing. At half a turn the two forms agree.
    /// - An arc of a turn or more holds every foot, by its length: its ends
    ///   say nothing of winding. The form for a longer arc answers so too up
    ///   to two turns, so this one is the case stated, and tells only past
    ///   them.
    ///
    /// The test asks nothing ([`select_le_zero`] is no decision), and a sine
    /// has no cut, so no angle is named a turn away. On the axis `v`'s part
    /// in the plane is zero and it reads the clearance, which is every
    /// point's distance there.
    ///
    /// At `Interval`, a box decided inside reads the clearance, each of its
    /// points' distance, and one decided outside reads the nearer end,
    /// each point's nearest; where the test straddles, the reading hulls
    /// both, its low end the lower. So the reading encloses the distance
    /// of every point of a box, and no comparison is taken.
    ///
    /// [`select_le_zero`]: geom_core::Real::select_le_zero
    #[expect(
        clippy::disallowed_methods,
        reason = "a decision on the circle's stored centre, owed a reading through the position (work/curve/a-circles-centre-is-read-as-a-datum-under-the-conic-gate.md)"
    )]
    pub fn distance_within(&self, q: Point3<T>, (t0, t1): (T, T)) -> Option<T> {
        let (lo, hi) = (t0.min(t1), t0.max(t1));
        Some(match self.closed_form()? {
            ClosedForm::Line(line) => line.distance_within(q, (lo, hi)),
            ClosedForm::Circle(c) => {
                // `C′` lies in the circle's plane, so the height of `q`
                // above it drops out.
                let v = q - c.frame().origin();
                let past_lo = v.dot(self.deriv(lo));
                let past_hi = -v.dot(self.deriv(hi));
                let m = self.eval(crate::mid_param(lo, hi)) - c.frame().origin();
                let toward = v.dot(m);
                let short = past_lo.min(past_hi).min(toward);
                let long = past_lo.max(past_hi).max(toward);
                let inside = (hi - lo - T::pi()).select_le_zero(short, long);
                let ends = (q - self.eval(lo)).norm().min((q - self.eval(hi)).norm());
                let clear = self.clearance(q)?;
                let arc = (-inside).select_le_zero(clear, ends);
                (T::tau() - (hi - lo)).select_le_zero(clear, arc)
            }
        })
    }

    /// The parameter range a whole-carrier walk covers: a spline's
    /// domain, a repeating kind's one period ([`Curve3::period`], which
    /// states which kinds repeat), a line's nothing (a line's clearance is
    /// closed-form).
    pub(crate) fn domain(&self) -> (T, T) {
        match (self, self.period()) {
            (Self::Nurbs(n), _) => n.knot_values().domain(),
            (Self::Periodic(p), _) => p.base_span_in(),
            (_, Some(period)) => (T::zero(), period.length()),
            (_, None) => (T::zero(), T::zero()),
        }
    }

    /// **Whether `q` is clear of the interval `(t0, t1)` of the carrier**
    /// by the certified piece walk (module docs): every piece's middle
    /// point's distance less its reach decides positive
    /// (`CarrierRead::PieceClear`); `Near` at the first piece that does
    /// not, once its reach is within the band (`CarrierRead::Piece`). A
    /// lower bound on `q`'s distance from the interval, past the band,
    /// where it is `Clear`.
    ///
    /// Every reading of a point against a span by pieces whose reach is
    /// the carrier's speed bound is a [`Self::point_walk`] whose visit is
    /// its stop rule, and its callers are that list. A line's or a
    /// circle's distance is closed-form ([`Self::distance_within`]), and
    /// `topo`'s `pieced_arc` reads its own tighter ball cover. This one
    /// decides against the band, logged, and returns the deciding reading,
    /// so it stops on a piece's reach.
    ///
    /// # Errors
    ///
    /// [`PieceWalkRefusal::Exhausted`] past the piece budget;
    /// [`PieceWalkRefusal::Unbounded`] where the carrier's greatest speed is
    /// zero or poison.
    pub fn clear_of(
        &self,
        q: Point3<T>,
        span: (T, T),
        band: Band,
    ) -> Result<Clearance, CarrierRefusal> {
        Ok(self.walk_kept(q, span, Clear::Point, band, |_| ())?.0)
    }

    /// **[`Self::clear_of`], with what `kept` reads at the middle of the
    /// piece the walk keeps**: a parameter of the interval about which the
    /// carrier can come near `q`, a seed for a further search and nothing
    /// more. `None` where every piece clears.
    ///
    /// # Errors
    ///
    /// As [`Self::clear_of`].
    pub fn clear_of_or<R>(
        &self,
        q: Point3<T>,
        span: (T, T),
        band: Band,
        kept: impl FnOnce(T) -> R,
    ) -> Result<(Clearance, Option<R>), CarrierRefusal> {
        self.walk_kept(q, span, Clear::Point, band, |piece| kept(piece.mid))
    }

    /// **Whether the ball of `radius` metres about `q` is clear of the
    /// interval `(t0, t1)` of the carrier**: [`Self::clear_of`]'s walk,
    /// each piece's middle point's distance less its reach less `radius`
    /// deciding positive (`CarrierRead::PieceClearBy`). A lower bound,
    /// past the band, on the distance from the ball to the interval, in
    /// metres, where it is `Clear`. `Near` at the first piece that does
    /// not clear once its reach is within the band, where some point of
    /// the interval may lie within the ball.
    ///
    /// # Errors
    ///
    /// As [`Self::clear_of`].
    pub fn clear_by(
        &self,
        q: Point3<T>,
        span: (T, T),
        radius: T,
        band: Band,
    ) -> Result<Clearance, CarrierRefusal> {
        Ok(self
            .walk_kept(q, span, Clear::Ball(radius), band, |_| ())?
            .0)
    }

    /// **[`Self::clear_by`] over an interval or the whole carrier (`None`),
    /// on every kind, with what `kept` reads at a parameter where it is not
    /// clear**: whether the carrier stands farther from `q` than `radius`.
    /// On a line and a circle, whose distance is in closed form
    /// ([`Self::distance_within`], [`Self::clearance`]), the distance less
    /// `radius` decides; on any other kind the walk does, and `kept` is
    /// handed the middle of the piece it keeps, a seed near which the
    /// carrier can come within the ball, and nothing more.
    ///
    /// # Errors
    ///
    /// As [`Self::clear_of`].
    pub fn clear_by_or<R>(
        &self,
        q: Point3<T>,
        span: Option<(T, T)>,
        radius: T,
        band: Band,
        kept: impl FnOnce(T) -> R,
    ) -> Result<(Clearance, Option<R>), CarrierRefusal> {
        let exact = match span {
            Some(span) => self.distance_within(q, span),
            None => self.closed_form().and_then(|_| self.clearance(q)),
        };
        let Some(distance) = exact else {
            let span = span.unwrap_or_else(|| self.domain());
            return self.walk_kept(q, span, Clear::Ball(radius), band, |piece| kept(piece.mid));
        };
        let read = decide_reported(
            CarrierRead::PieceClearBy,
            Margin::of(distance - radius),
            band,
        )
        .map_err(Escalation::erased);
        Ok(match read {
            Ok(Decided {
                sign: Sign::Positive,
                ..
            }) => (Clearance::Clear, None),
            read => (Clearance::Near(read), None),
        })
    }

    /// [`Self::clear_of`]'s walk, `kept` read once, at the first piece the
    /// walk keeps (its reach within the band and not
    /// decided clear, in parameter order), where the walk stops: no later
    /// piece can make the point off. The piece it keeps is where on the
    /// interval the carrier can come within the band of `q` (module docs,
    /// "Where the walk keeps a piece"); `None` where every piece clears.
    ///
    /// **The record holds the walk's answer and none of its pieces**: the
    /// clearing test's name decided positive where every piece clears, and
    /// where the walk stops the reading of the piece that it stops at,
    /// undecided or not. A piece that is not shown clear, or whose reach is
    /// not shown within the band, is halved, and its halves cover it; where
    /// some members of a box stop at it, its reach goes on the record too. A
    /// walk that runs out leaves what it halved for want of: over a span
    /// whose ends are known to a width, no piece's reach narrows below that
    /// width, and a narrower box may read it.
    ///
    /// # Errors
    ///
    /// As [`Self::clear_of`].
    fn walk_kept<R>(
        &self,
        q: Point3<T>,
        (t0, t1): (T, T),
        clear: Clear<T>,
        band: Band,
        kept: impl FnOnce(PieceRead<T>) -> R,
    ) -> Result<(Clearance, Option<R>), CarrierRefusal> {
        let hi = crate::carrier_speed::speed_sup(self);
        if !geom_core::is_finite_length(hi.get()) {
            return Err(PieceWalkRefusal::Unbounded.into());
        }
        let moves = prove_one_sided(
            CarrierRead::Speed,
            Margin::of(hi.get()),
            "a proof: the walk needs a bound shown positive, and refuses on this reading without one",
        );
        if moves.prunes(SizedPass::Positive).is_none() {
            // A bound that an enclosure leaves undecided is no limit at
            // every member, which the refusal alone would say.
            let _ = moves.rests();
            return Err(PieceWalkRefusal::Unbounded.into());
        }
        let (row, radius) = match clear {
            Clear::Point => (CarrierRead::PieceClear, None),
            Clear::Ball(radius) => (CarrierRead::PieceClearBy, Some(radius)),
        };
        // The reaches that some members stop at and the box does not.
        let mut parted = Wanting::default();
        let near = self
            .point_walk(q, (t0, t1), hi, |p| {
                let floor = p.gap - p.reach;
                let mut want = Wanting::default();
                let read = || {
                    let clear = one_sided(
                        row,
                        Margin::of(radius.map_or(floor, |radius| floor - radius)),
                        band,
                        "a proof: a member's piece past the band has both its halves past it, \
                         and a walk that stops at one not shown so rests on it",
                    );
                    if clear.prunes(SizedPass::Positive).is_some() {
                        return Some(PieceStep::Settled);
                    }
                    let reach = one_sided(
                        CarrierRead::Piece,
                        Margin::of(p.reach),
                        band,
                        "a piece whose reach is not shown within the band is halved",
                    );
                    want.note(&clear);
                    want.note(&reach);
                    // The walk stops on a reach within the band, and one that is not
                    // shown so is halved, which may clear it: a box that straddles
                    // holds members that stop where it goes on.
                    reach
                        .answers_among(SizedPass::NonPositive, &mut parted)
                        .map(|_| PieceStep::Stop((p, clear)))
                };
                // Neither clear nor short enough to stop at, the piece is
                // halved, and neither reading decided anything.
                let step = search_step(row, || search_step(CarrierRead::Piece, read));
                step.unwrap_or(PieceStep::HalveWanting(want))
            })
            .map_err(|_| CarrierRefusal::from(PieceWalkRefusal::Exhausted))?;
        let _ = parted.rests();
        Ok(match near {
            Some((piece, clear)) => (Clearance::Near(clear.rests()), Some(kept(piece))),
            None => {
                answered(row, Sign::Positive);
                (Clearance::Clear, None)
            }
        })
    }
}

/// What [`Curve3::walk_kept`]'s pieces clear: the point itself
/// ([`Curve3::clear_of`]), or the ball of a radius about it
/// ([`Curve3::clear_by`]).
#[derive(Clone, Copy)]
enum Clear<T> {
    Point,
    Ball(T),
}

/// **A lower bound on an in-plane point's distance from an ellipse,
/// signed as the ellipse's level** (module docs): `(x, y)` the point in
/// the ellipse's frame, `(a, b)` its semi-axes, and the bound
/// `2F/(g + √(g² + 4|F|/s²))`, `F = x²/a² + y²/b² − 1`, `g = |∇F|`, `s` the
/// smaller semi-axis. Negative inside the ellipse, positive outside, zero
/// exactly on it; its magnitude is [`Curve3::clearance`]'s in the plane.
pub fn ellipse_level_clearance<T: Decide>((x, y): (T, T), (a, b): (T, T)) -> T {
    let two = T::from_f64(2.0);
    let (u, v) = (x / a, y / b);
    let f = u.powi(2) + v.powi(2) - T::one();
    level_clearance((f, (two * u / a, two * v / b)), a.min(b))
}

/// **[`ellipse_level_clearance`] from a level read by its conic**: `F`
/// and its gradient `(∂F/∂X, ∂F/∂Y)` as [`crate::Conic::level_at`] reads
/// them at the point, and `small` the smaller semi-axis.
pub fn level_clearance<T: Decide>((f, (gx, gy)): (T, (T, T)), small: T) -> T {
    let two = T::from_f64(2.0);
    let g2 = gx.powi(2) + gy.powi(2);
    two * f / (g2.sqrt() + (g2 + T::from_f64(4.0) * f.abs() / small.powi(2)).sqrt())
}

/// **`x` held to the run `(lo, hi)`, its ends in either order**: the
/// run's end itself, bit for bit, where `x`'s bracket reaches it (onto
/// the end's own bracket or past it), and `x` otherwise. At a point
/// scalar this is `x.max(lo).min(hi)`. At an enclosure, `min` against an
/// end returns neither operand, so a reader that asks whether a held
/// parameter is the end itself would not see it held. So an `x` that
/// straddles an end returns the end, which does not enclose what
/// `max`/`min` would have given: sound, since an iterate held this way
/// certifies nothing (a pair polish's, `curve_pair::polish`).
/// An `x` reaching both ends returns the higher one. A value that does not certify falls back to that
/// `max`/`min`, as do two ends whose brackets overlap.
pub fn held_in<T: Decide>(x: T, (lo, hi): (T, T)) -> T {
    let (Some(xb), Some(lb), Some(hb)) = (
        x.structure_ends().map(geom_core::Ends::pair),
        lo.structure_ends().map(geom_core::Ends::pair),
        hi.structure_ends().map(geom_core::Ends::pair),
    ) else {
        return x.max(lo.min(hi)).min(lo.max(hi));
    };
    let ((low, low_b), (high, high_b)) = if lb.1 <= hb.0 {
        ((lo, lb), (hi, hb))
    } else if hb.1 <= lb.0 {
        ((hi, hb), (lo, lb))
    } else {
        return x.max(lo.min(hi)).min(lo.max(hi));
    };
    if xb.1 >= high_b.0 {
        high
    } else if xb.0 <= low_b.1 {
        low
    } else {
        x
    }
}

/// A circle's [`Curve3::clearance`]: `√(h² + (ρ − r)²)` from `q`'s
/// height `h` over its plane and distance `ρ` from its axis.
#[expect(
    clippy::disallowed_methods,
    reason = "a decision on the circle's stored centre, owed a reading through the position (work/curve/a-circles-centre-is-read-as-a-datum-under-the-conic-gate.md)"
)]
fn circle_clearance<T: Decide>(c: &crate::Circle<T>, q: Point3<T>) -> T {
    let (h, rho) = c.frame().axis_line().height_and_distance(q);
    (h.powi(2) + (rho - c.radius()).powi(2)).sqrt()
}

/// **`t` at a point**: its bracket's middle where the scalar holds a
/// wider value, `t` itself where it is one: a circle's parameter where
/// the point's angle is undefined, every parameter of the circle being
/// equally near. It is chosen, not solved, and certifies nothing
/// (`Foot::nearest` is `None` there).
///
/// Whatever is chosen, the gap read there is the point's distance to every
/// parameter, so what is decided on the gap is decided the same. The point
/// reads on the carrier there only where the circle's radius is within
/// the band, and any parameter then names the same point.
///
/// **At a dual the gap's rate is the distance's only where the point moves
/// along the axis.** Across it the distance has no derivative there, and the
/// rate read is that of the chosen parameter, another at another choice
/// (`rows::at_a_dual_a_chosen_parameters_rate_across_the_axis_is_the_choices`).
/// So a reader takes the gap's value and never its rate, as each reader of a
/// foot's gap does: it decides on it.
fn at_a_point<T: Decide>(t: T) -> T {
    match t.middle() {
        Some(middle) if t.point_value().is_none() => T::from_place(middle),
        _ => t,
    }
}

/// Whether `a` is decided under `b`, off the log as [`Foot::least`] is.
fn under<T: Decide>(a: Held<T>, b: Held<T>) -> bool {
    steer(FootRead::Nearer, Margin::held(b - a), "F32") == Pick::Positive
}

/// Whether `x` is zero at every member, off the log.
/// A zero that holds in the expressions is heard, though the box's own numbers
/// give it a width.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped (ledger row F32): two ends are one point by a proof that every member shares, and without one the carrier is taken as open"
)]
fn zero_at_every_member<T: Decide>(x: T) -> bool {
    let read = geom_core::k_stats::unlogged("F32", || {
        geom_core::k_stats::prove(FootRead::Closes, Margin::of(x))
    });
    matches!(read, Ok(Sign::Zero))
}

/// Whether the scalar is a point, a box of one member. The scalar says it and
/// no gap does: two that a rounding tells apart are equal expressions over a
/// box, and a gap that is no number is at no point.
fn one_member<T: Decide>() -> bool {
    matches!(T::WITNESS, geom_core::Witness::Inexact)
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]
mod rows;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod members_rows;

/// Review probe's fixture (d8).
#[cfg(test)]
pub(super) fn d8_spiric() -> Curve3<f64> {
    rows::spiric()
}
