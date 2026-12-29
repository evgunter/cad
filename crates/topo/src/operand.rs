//! **Which operand of a two-body operation a thing is of.** Both the
//! Boolean's rows and the split's name one, so it is the crate root's.

/// Which operand a key belongs to (keys are body-lineage-scoped;
/// cross-body records must say which arena they index — F9).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Operand {
    /// The first operand (left of the op).
    A,
    /// The second operand.
    B,
}

impl Operand {
    /// Both operands, A then B: the order every per-operand pair
    /// (`[_; 2]`) holds them in, so `Operand::BOTH[i]` is the operand at
    /// place `i`.
    pub const BOTH: [Self; 2] = [Self::A, Self::B];

    /// This operand's place in a per-operand pair ([`Self::BOTH`]).
    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Self::A => 0,
            Self::B => 1,
        }
    }

    /// This operand's side of a pair given A then B ([`Self::BOTH`]).
    pub(crate) const fn of_pair(self) -> geom_brep::PairSide {
        match self {
            Self::A => geom_brep::PairSide::First,
            Self::B => geom_brep::PairSide::Second,
        }
    }

    /// The operand on `side` of a pair given A then B ([`Self::of_pair`]'s
    /// inverse).
    pub(crate) const fn of_side(side: geom_brep::PairSide) -> Self {
        match side {
            geom_brep::PairSide::First => Self::A,
            geom_brep::PairSide::Second => Self::B,
        }
    }

    /// This operand's position among a boolean's inputs, as a row's
    /// [`crate::Backing::Carried`] cites it: [`Self::index`] as a `u32`.
    #[must_use]
    pub const fn input(self) -> u32 {
        match self {
            Self::A => 0,
            Self::B => 1,
        }
    }

    /// The operand at position `input` among a boolean's inputs
    /// ([`Self::input`]'s inverse), where a boolean has one there.
    #[must_use]
    pub fn of_input(input: u32) -> Option<Self> {
        Self::BOTH.into_iter().find(|o| o.input() == input)
    }

    /// The other operand.
    pub fn other(self) -> Self {
        match self {
            Self::A => Self::B,
            Self::B => Self::A,
        }
    }
}
