//! **A decided predicate is a variant of a closed enum, not a string**
//! (README, `[tolerance.recourse]` (ii)).
//!
//! - [`Decision`] is implemented by each deciding module's fieldless enum,
//!   declared through [`decisions!`](crate::decisions), one enum per door
//!   family. Its one text key, `<crate>::<Enum>::<Variant>`, is derived
//!   from the type, so no row carries a hand-written name.
//! - [`Predicate`] is the erased decision: what an escalation holds once
//!   it leaves its family. [`Decision::erased`] gives it and
//!   [`Decision::of`] reads it back.
//! - [`Escalation<D>`] is what a decide door returns when it is handed a
//!   `D: Decision`: the [`Indeterminate`] and the decision it was decided
//!   under. Its fields are private and only the decide funnel mints one,
//!   so a site can pass an escalation on but cannot re-key it. It is
//!   erased into an [`Indeterminate`] by [`Escalation::erased`], where it
//!   leaves the family.
//! - [`Names`] is what a decide door takes: a [`Decision`], or a
//!   [`Handed`] one of any family. Nothing else is, so no string reaches
//!   a door.

use core::fmt;

use crate::Indeterminate;

/// **A decided predicate**: a variant of a closed enum its deciding
/// module declares through [`decisions!`](crate::decisions).
pub trait Decision: Copy + Eq + fmt::Debug + 'static {
    /// Every decision of the family, in declaration order.
    const ALL: &'static [Self];

    /// The decision's one text key, `<crate>::<Enum>::<Variant>`, derived
    /// from its type. It is written only where a decision leaves the
    /// process (a probe CSV, a serialized summary, a script); inside the
    /// process a reader compares the variant or the [`Predicate`].
    fn key(self) -> &'static str;

    /// The decision as an escalation holds it once it leaves the family.
    /// What an escalation holds is compared with this and not with
    /// [`Decision::key`], which is text for the edge of the process.
    fn erased(self) -> Predicate;

    /// **The decision `predicate` is, as this family declares it**, `None`
    /// where another family decided it: how a reader that holds an erased
    /// decision asks its question of one family, by an exhaustive match on
    /// the variant.
    #[must_use]
    fn of(predicate: Predicate) -> Option<Self> {
        Self::ALL.iter().copied().find(|d| d.erased() == predicate)
    }
}

/// **The erased decision**: what an escalation holds once it leaves the
/// family that decided it. Two decisions are one token exactly when they
/// are one variant of one enum: it compares by the key and by the module
/// that declares the enum, so two enums of one name in one crate do not
/// alias. It orders by the key first. It is one pointer wide, so an
/// error that holds it stays small.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Predicate(&'static Token);

/// What a [`Predicate`] points at: a variant's key and the module that
/// declares its enum.
#[doc(hidden)]
#[derive(PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Token {
    key: &'static str,
    module: &'static str,
}

impl Token {
    /// The token of a variant with this key, of an enum `module` declares:
    /// [`decisions!`](crate::decisions)'s, which derives both. Public because
    /// the macro expands in other crates; nothing else calls it.
    #[must_use]
    pub const fn of_variant(key: &'static str, module: &'static str) -> Self {
        Self { key, module }
    }
}

impl Predicate {
    /// **What a reading taken outside every decide door is recorded
    /// under**: no decision, so [`Decision::of`] is `None` in every
    /// family.
    pub const UNNAMED: Self = Self(&Token {
        key: "<unnamed>",
        module: "",
    });

    /// The erased decision of a variant's token:
    /// [`decisions!`](crate::decisions)'s, public as [`Token::of_variant`] is.
    #[doc(hidden)]
    #[must_use]
    pub const fn of_token(token: &'static Token) -> Self {
        Self(token)
    }

    /// The decision's text key ([`Decision::key`]), for a reader at the
    /// edge of the process.
    #[must_use]
    pub const fn name(self) -> &'static str {
        self.0.key
    }
}

/// [`Predicate::UNNAMED`]: what a roster that fills a refusal's fields by
/// default (`strum::EnumIter`) holds.
impl Default for Predicate {
    fn default() -> Self {
        Self::UNNAMED
    }
}

impl crate::scalar_map::HoldsNoScalar for Predicate {}

impl fmt::Debug for Predicate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self.name(), f)
    }
}

impl fmt::Display for Predicate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(self.name())
    }
}

/// **An undecided reading, keyed by the decision it was decided under.**
///
/// Only the decide funnel mints one, and its fields are private, so the
/// key an escalation carries is the one its decide call stated: a site
/// can hand the escalation on with `?`, or erase it into an
/// [`Indeterminate`] where it leaves its family
/// ([`Escalation::erased`]), but cannot raise it under another decision.
#[derive(Clone, Copy, PartialEq)]
pub struct Escalation<D> {
    source: Indeterminate,
    decision: D,
}

impl<D: Decision> Escalation<D> {
    /// The decision the reading was decided under.
    #[must_use]
    pub fn decision(&self) -> D {
        self.decision
    }

    /// The reading: its margin, its band and whether subdivision is
    /// futile.
    #[must_use]
    pub fn source(&self) -> &Indeterminate {
        &self.source
    }

    /// **The erasure**, where the escalation leaves its family: the
    /// [`Indeterminate`] keeps the decision as its predicate. It is a
    /// method, not a `From`, so that the one conversion an error type
    /// has into `Indeterminate` (itself) stays the only one, and a `?`
    /// whose error type is inferred keeps inferring it.
    #[must_use]
    pub fn erased(self) -> Indeterminate {
        self.source
    }

    /// [`Indeterminate::a_split_may_decide`], under the same decision.
    #[must_use]
    pub fn a_split_may_decide(self) -> Self {
        Self {
            source: self.source.a_split_may_decide(),
            ..self
        }
    }
}

impl<D: Decision> fmt::Debug for Escalation<D> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { source, decision } = self;
        f.debug_struct("Escalation")
            .field("decision", decision)
            .field("source", source)
            .finish()
    }
}

mod sealed {
    /// The mint's token: only this crate can name it, so only the decide
    /// funnel can turn an [`Indeterminate`](crate::Indeterminate) into an
    /// [`Escalation`](super::Escalation).
    #[derive(Clone, Copy)]
    pub struct Mint(pub(crate) ());
}

pub(crate) use sealed::Mint;

/// **A refusal that can be told to be no longer final**: for a door that rests on
/// several readings of one quantity, of which another may turn in a smaller box
/// ([`crate::k_stats::at_both_ends`]).
pub trait Reopened: Sized {
    /// The refusal where a smaller box may decide it
    /// ([`Indeterminate::a_split_may_decide`]).
    #[must_use]
    fn reopened(self) -> Self;
}

impl Reopened for Indeterminate {
    fn reopened(self) -> Self {
        self.a_split_may_decide()
    }
}

impl<D: Decision> Reopened for Escalation<D> {
    fn reopened(self) -> Self {
        self.a_split_may_decide()
    }
}

/// **What a decide door takes**: a [`Decision`], whose undecided reading
/// comes back as its [`Escalation`], or a [`Handed`] one, whose reading
/// comes back as the bare [`Indeterminate`]. Text is neither.
///
/// ```compile_fail,E0277
/// let band = geom_core::Band::linear(geom_core::Tol::witness()).unwrap();
/// let _ = geom_core::k_stats::decide("a_name", geom_core::Margin::of(1.0), band);
/// ```
pub trait Names: Copy {
    /// What the door returns for an undecided reading.
    type Escalation: Copy + Reopened;

    /// The erased decision, for the K stream and the verdict channel.
    fn predicate(self) -> Predicate;

    /// The funnel's mint: the reading, keyed by this decision. Only this
    /// crate can call it.
    #[doc(hidden)]
    fn escalation(self, source: Indeterminate, mint: Mint) -> Self::Escalation;

    /// **The erasure**, for a door generic over what it is handed whose
    /// own error leaves the family ([`Escalation::erased`]).
    fn erase(escalation: Self::Escalation) -> Indeterminate;
}

/// [`Names::erase`] by a value of the door's argument type, for a door
/// that takes `impl Names` (and so names no type to call it on).
pub(crate) fn erased_as<N: Names>(_: N, escalation: N::Escalation) -> Indeterminate {
    N::erase(escalation)
}

/// **A decision its reader was handed**, by an outside caller (a
/// measurement's question) or from the record of an earlier verdict, so
/// it may be of any family: a door decides under it, and its undecided
/// reading comes back as the bare [`Indeterminate`]. A site that knows
/// its decision hands the door the variant instead, whose escalation is
/// typed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Handed(pub Predicate);

impl Names for Handed {
    type Escalation = Indeterminate;

    fn predicate(self) -> Predicate {
        self.0
    }

    fn escalation(self, source: Indeterminate, _: Mint) -> Indeterminate {
        source
    }

    fn erase(escalation: Indeterminate) -> Indeterminate {
        escalation
    }
}

impl<D: Decision> Names for D {
    type Escalation = Escalation<D>;

    fn predicate(self) -> Predicate {
        self.erased()
    }

    fn escalation(self, source: Indeterminate, _: Mint) -> Escalation<D> {
        Escalation {
            source,
            decision: self,
        }
    }

    fn erase(escalation: Escalation<D>) -> Indeterminate {
        escalation.erased()
    }
}

/// **Declares a closed decision enum** and implements [`Decision`] for
/// it: each variant's key is `<crate>::<Enum>::<Variant>`, derived from
/// the declaration, so no variant carries a hand-written name.
///
/// ```
/// geom_core::decisions! {
///     /// What the arc gate decides.
///     pub enum Gate {
///         /// Whether the arc lands on its target.
///         ArcLanding,
///     }
/// }
/// use geom_core::decision::Decision;
/// assert!(Gate::ArcLanding.key().ends_with("::Gate::ArcLanding"));
/// ```
#[macro_export]
macro_rules! decisions {
    ($(#[$meta:meta])* $vis:vis enum $enum:ident {
        $($(#[$vmeta:meta])* $variant:ident),* $(,)?
    }) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        $vis enum $enum {
            $($(#[$vmeta])* $variant,)*
        }

        impl $enum {
            /// Every decision of the family, in declaration order
            /// (`geom_core::decision::Decision::ALL`).
            #[allow(dead_code)]
            $vis const ALL: &'static [Self] = &[$(Self::$variant,)*];

            /// The decision's one text key, `<crate>::<Enum>::<Variant>`
            /// (`geom_core::decision::Decision::key`), callable in a
            /// `const`.
            #[must_use]
            #[allow(dead_code)]
            $vis const fn key(self) -> &'static str {
                match self {
                    $(Self::$variant => concat!(
                        env!("CARGO_CRATE_NAME"),
                        "::",
                        stringify!($enum),
                        "::",
                        stringify!($variant)
                    ),)*
                }
            }

            /// The decision as an escalation holds it
            /// (`geom_core::decision::Decision::erased`), callable in a
            /// `const`.
            #[must_use]
            #[allow(dead_code)]
            $vis const fn erased(self) -> $crate::decision::Predicate {
                match self {
                    $(Self::$variant => $crate::decision::Predicate::of_token(const {
                        &$crate::decision::Token::of_variant(
                            <$enum>::key(<$enum>::$variant),
                            module_path!(),
                        )
                    }),)*
                }
            }
        }

        impl $crate::decision::Decision for $enum {
            const ALL: &'static [Self] = <$enum>::ALL;

            fn key(self) -> &'static str {
                // The inherent `const fn`, which a path names before the
                // trait's.
                <$enum>::key(self)
            }

            fn erased(self) -> $crate::decision::Predicate {
                <$enum>::erased(self)
            }
        }
    };
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::{Band, Margin, Sign, Tol, k_stats};

    crate::decisions! {
        /// A family for these rows.
        enum Row {
            /// One question.
            Coincide,
            /// Another.
            Order,
        }
    }

    /// A handed decision is decided under itself, and its undecided
    /// reading is the bare one.
    #[test]
    fn a_handed_decision_is_recorded_as_itself() {
        let band = Band::linear(Tol::witness()).unwrap();
        let mid = (band.zero() + band.escalate()) / 2.0;
        let got = k_stats::decide(Handed(Row::Order.erased()), Margin::of(mid), band);
        assert_eq!(Row::of(got.unwrap_err().predicate), Some(Row::Order));
    }

    #[test]
    fn a_key_is_the_crate_the_enum_and_the_variant() {
        assert_eq!(Row::Coincide.key(), "geom_core::Row::Coincide");
        assert_eq!(Row::Order.key(), "geom_core::Row::Order");
    }

    #[test]
    fn a_predicate_compares_by_its_decision() {
        assert_eq!(Row::Coincide.erased(), Row::Coincide.erased());
        assert_ne!(Row::Coincide.erased(), Row::Order.erased());
    }

    #[test]
    fn a_predicate_is_read_back_by_the_family_that_decided_it_alone() {
        crate::decisions! {
            /// Another family.
            enum Other {
                /// One spelling, two enums.
                Order,
            }
        }
        assert_eq!(Row::of(Row::Order.erased()), Some(Row::Order));
        assert_eq!(Other::of(Row::Order.erased()), None);
        assert_eq!(Row::of(crate::UNNAMED_PREDICATE), None);
    }

    #[test]
    fn two_enums_of_one_name_are_two_decisions() {
        let shadow = elsewhere::Row::Order.erased();
        assert_eq!(shadow.name(), Row::Order.key());
        assert_ne!(shadow, Row::Order.erased());
        assert_eq!(Row::of(shadow), None);
    }

    /// Declares the name it is handed, in a module of its own, which is how
    /// one crate comes to hold two of one name:
    /// `scripts/gates/decision-enums-named-once.sh` refuses two that are
    /// spelled out.
    macro_rules! declared_elsewhere {
        ($name:ident) => {
            mod elsewhere {
                crate::decisions! {
                    /// Another module's family.
                    pub(super) enum $name {
                        /// `Row`'s variant's name again.
                        Order,
                    }
                }
            }
        };
    }
    declared_elsewhere!(Row);

    #[test]
    fn a_door_handed_a_decision_returns_its_escalation() {
        let band = Band::linear(Tol::witness()).expect("the band");
        let in_band = (band.zero() + band.escalate()) / 2.0;
        let escalation = k_stats::decide(Row::Order, Margin::of(in_band), band)
            .expect_err("a margin between the band's edges is undecided");
        assert_eq!(escalation.decision(), Row::Order);
        let erased = escalation.erased();
        assert_eq!(erased.predicate, Row::Order.erased());
        assert_eq!(
            k_stats::decide(Row::Order, Margin::of(1.0), band),
            Ok(Sign::Positive)
        );
    }
}
