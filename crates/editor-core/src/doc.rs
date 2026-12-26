//! `Doc` — the document as a PLAIN VALUE (spec D2, DESIGN.md D8: the
//! recipe is data): the recipe DAG plus document metadata. Cheap-clone
//! plain Rust (`Vec`/`BTreeMap`; no persistent-structure dependency —
//! document scale does not justify one; revisit only with corpus
//! latency data). All mutation goes through the pure
//! [`crate::edit::apply`]; undo/redo is keeping prior values.

use crate::sentence;
use std::collections::{BTreeMap, BTreeSet};

use geom_core::predicate::Decide;

use crate::appearance::{AppearanceMap, AppearanceRecord};
use crate::distribution::{Distribution, DistributionFault, DistributionField};
use crate::expr::{Dimension, Expr, ExprPath, ParamValue, VarEnv};
use crate::ident::DocumentId;
use crate::names::StableName;
use crate::node::{Node, RecipeNodeId, SlotDimension, SlotId};
use crate::var::{Var, VarDef, VarId};
use geom_core::Tol;

/// A document-level parameter name (spec D4's "parameter refs").
///
/// **Admissible by construction.** A parameter exists to be referenced
/// from an expression, so a name is one the expression parser reads
/// back as a reference to that same parameter — exactly one
/// identifier token covering the whole text
/// ([`crate::parse::VarNameFault`] says how a text fails that). The
/// field is private and [`Self::new`] is the one door, so neither an
/// edit nor a file can hold a parameter no expression could name: the
/// edit door never sees an inadmissible name because none can be
/// spelled, and the load door refuses one at the token, through
/// `Deserialize`, which is this same constructor
/// (`try_from = "String"`) — the same shape `UnitSym` refuses an
/// off-table symbol in. That is why the declare door runs no name
/// check and `persist::check` has no name walk: there is one
/// decision, at the type, and no second door can restate it.
#[derive(
    Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[serde(try_from = "String")]
pub struct VarName(String);

impl VarName {
    /// The one door: the text, or why the expression parser does not
    /// read it back as a reference to itself.
    ///
    /// # Errors
    ///
    /// [`crate::parse::VarNameFault`], carrying the offered text and
    /// the lexer's finding.
    pub fn new(name: impl Into<String>) -> Result<Self, crate::parse::VarNameFault> {
        let offered = name.into();
        match crate::parse::var_name_fault(&offered) {
            None => Ok(Self(offered)),
            Some(reason) => Err(crate::parse::VarNameFault { offered, reason }),
        }
    }

    /// A name written in source text — a test fixture, a demo, a
    /// guide example — which is admissible or the program is wrong.
    /// The `&'static str` bound states that intent; it does not keep
    /// runtime text out (a leaked `String` is `'static` too), so the
    /// guard is the panic. A name that arrives at runtime goes through
    /// [`Self::new`] and is refused typed.
    ///
    /// # Panics
    ///
    /// On an inadmissible name, with the fault's own sentence: the
    /// program's text is wrong, and that is a bug to fix rather than a
    /// refusal to carry.
    #[track_caller]
    #[allow(clippy::panic)]
    pub fn from_static(name: &'static str) -> Self {
        match Self::new(name) {
            Ok(name) => name,
            Err(fault) => panic!("{fault}"),
        }
    }

    /// The name's text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for VarName {
    type Error = crate::parse::VarNameFault;

    fn try_from(name: String) -> Result<Self, Self::Error> {
        Self::new(name)
    }
}

/// A name is keyed by its text, so a table of names answers a lookup
/// by the `&str` the lexer produced without a name being minted for
/// the question (`parse::Parser::primary`). Sound because the derived
/// `Hash`, `Eq` and `Ord` over a single `String` field are `str`'s
/// own.
impl core::borrow::Borrow<str> for VarName {
    fn borrow(&self) -> &str {
        &self.0
    }
}

/// The name, bare — one home for the spelling every refusal that FRAMES
/// a parameter name in a sentence of its own uses ("parameter width is
/// declared length").
///
/// A `{:?}` over this newtype renders the name plus `Debug`'s quotes,
/// which is prose carrying a delimiter the sentence did not ask for,
/// and it is `Debug`'s prose only for as long as the payload stays a
/// `String`: the day it grows a field the sentence starts dumping
/// braces with no edit to the wording. Rendering through here is what
/// makes that a compile-time question rather than a wording accident.
///
/// **One door quotes, deliberately.**
/// [`crate::ParseError::UnknownParam`] echoes the bytes an author
/// typed, which may be a typo, so its quotes delimit what was read
/// rather than decorating a name the document holds. Nothing else
/// decides this per call site; the row is
/// `display_contract::a_parameter_name_renders_unquoted_at_every_door_but_parse`.
impl core::fmt::Display for VarName {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(&self.0)
    }
}

/// A document-level named parameter's declared dimension and exact
/// stored value (spec D2/D4: `f64` bit-exact for continuous, `i64`
/// for Count — bit-identical replay is trivial by representation).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub enum FreeVar {
    /// A continuous parameter in canonical kernel units.
    Continuous {
        /// Declared dimension (never `Count`; `apply` refuses).
        dim: Dimension,
        /// The value, exact `f64`.
        value: f64,
        /// The display unit this parameter was AUTHORED in — the same
        /// presentation metadata a literal carries
        /// (`Expr::display_unit`), for the same reason: a parameter
        /// authored in millimetres should read back in millimetres.
        ///
        /// Not optional, for `crate::expr::Lit`'s reason: a
        /// dimensionless parameter names the dimensionless row rather
        /// than declining to name one, so no reader has to invent a
        /// notation and no two readers can invent different ones.
        ///
        /// It rides with the DECLARATION, beside `dim` and
        /// `distribution`, and not with the value — which is exactly
        /// why [`crate::DocEdit::SetVarValue`] leaves it alone
        /// (see [`FreeValue`]): how a parameter is written is a
        /// fact about the parameter, not about the number being typed
        /// into it.
        ///
        /// The unit must MEASURE `dim`. Nothing here can enforce that
        /// — the payload is `pub` and the dimension is data — so the
        /// pairing is a document invariant checked by the shared
        /// save/load validator (`persist::check`), like every other
        /// invariant this `pub` payload can be corrupted past. The
        /// authoring doors ([`FreeVar::written_length`],
        /// [`FreeVar::written_angle`]) cannot produce a mismatched
        /// one at all.
        display_unit: crate::expr::UnitSym,
        /// Optional uncertainty about this parameter (ERROR-DESIGN
        /// E1/E2), as offsets from `value` in the parameter's own
        /// `dim`. Document metadata read ONLY by
        /// [`crate::analysis`]: it enters no evaluation, no content
        /// key and no predicate, and `None` — the default — means the
        /// parameter is FIXED, not that its uncertainty is unknown.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        distribution: Option<Distribution>,
    },
    /// An integer Count parameter (structural material, spec D3).
    ///
    /// Carries NO distribution, and cannot — the argument is
    /// [`Self::with_distribution`]'s rustdoc (E11.3). It comes out
    /// UNREPRESENTABLE here rather than as a refusal: there is no
    /// spelling to refuse.
    Count {
        /// The exact value.
        value: i64,
    },
}

/// The VALUE half of a document parameter, with no declaration
/// attached: what a value-only edit
/// ([`crate::DocEdit::SetVarValue`]) writes.
///
/// A parameter's declaration — its dimension, and its optional
/// [`Distribution`] — belongs to the parameter, not to the number
/// being typed into it. Carrying only the number is what lets the
/// value door leave both alone; a caller that rebuilds a whole
/// [`FreeVar`] from `(dim, value)` for [`crate::DocEdit::DefineVar`]
/// deletes the annotation, silently, because a definition is replaced
/// whole.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum FreeValue {
    /// A continuous parameter's nominal, in its ALREADY-DECLARED
    /// dimension (canonical kernel units).
    Continuous(f64),
    /// A `Count` parameter's exact integer.
    Count(i64),
}

impl FreeValue {
    /// Whether this is the `Count` arm — the kind a value edit must
    /// match against the existing declaration.
    pub fn is_count(&self) -> bool {
        matches!(self, Self::Count(_))
    }
}

impl core::fmt::Display for FreeValue {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Continuous(v) => write!(f, "continuous {v}"),
            Self::Count(v) => write!(f, "count {v}"),
        }
    }
}

/// Why a notation cannot be written onto a declaration
/// ([`FreeVar::with_display_unit`]).
///
/// The two reasons a notation edit is refused, decided in ONE place —
/// the door — so that its callers only route them. The edit vocabulary
/// maps these to [`crate::EditError::VarCountHasNoUnit`] and
/// [`crate::EditError::VarUnitMismatch`]; nothing re-derives which
/// of the two applies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisplayUnitRefusal {
    /// The parameter is a [`FreeVar::Count`]. A count is an exact
    /// integer, not a quantity: it names no notation, and the arm
    /// carries no field to write one into.
    CountHasNoNotation,
    /// The offered unit measures a different quantity than the
    /// parameter was declared with — millimetres for an angle, degrees
    /// for a length.
    Mismatch {
        /// What the offered unit measures.
        unit: Dimension,
        /// What the parameter declares.
        declared: Dimension,
    },
}

// The refusal's own prose, for a caller holding the door's `Err`
// without an `EditError` around it. The edit vocabulary renders its
// two arms in the parameter's own terms and names it; this says the
// fault alone.
impl core::fmt::Display for DisplayUnitRefusal {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::CountHasNoNotation => {
                f.write_str("a count is an integer rather than a quantity, so it has no notation")
            }
            Self::Mismatch { unit, declared } => write!(
                f,
                "the display unit measures {unit} but the parameter is declared {declared}"
            ),
        }
    }
}

impl core::error::Error for DisplayUnitRefusal {}

/// Why an E1/E2 annotation cannot be written onto a declaration
/// ([`FreeVar::with_distribution`]).
///
/// [`DisplayUnitRefusal`]'s shape at the third field, and for its
/// reason: the two ways the annotation door can refuse, decided in ONE
/// place — the door — so that its callers only route them. The edit
/// vocabulary maps these to
/// [`crate::EditError::VarCountHasNoDistribution`] and to the
/// fault's own refusals ([`crate::EditError::NonFiniteVar`],
/// [`crate::EditError::InvalidDistribution`]); nothing re-derives
/// which applies.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DistributionRefusal {
    /// The parameter is a [`FreeVar::Count`], which takes no
    /// annotation and carries no field to write one into — the
    /// argument is [`FreeVar::with_distribution`]'s rustdoc (E11.3).
    CountHasNoAnnotation,
    /// The offered distribution breaks an E2 invariant — the same
    /// [`Distribution::check`] the persistence doors run, so an
    /// annotation a file could not carry cannot be written by an edit
    /// either.
    Invalid {
        /// The invariant that failed.
        fault: DistributionFault,
    },
    /// The formula is not one written value: a formula's uncertainty
    /// is the pushforward of its inputs', so only a written quantity
    /// carries one ([`crate::Formula::with_distribution`]).
    NotAWrittenValue,
}

// The refusal's own prose, for a caller holding the door's `Err`
// without an `EditError` around it — [`DisplayUnitRefusal`]'s
// convention. The fault half defers to `DistributionFault`'s sentence
// rather than minting a second spelling of the same invariant.
impl core::fmt::Display for DistributionRefusal {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::CountHasNoAnnotation => f.write_str(
                "a count is a structural parameter, fixed under any error analysis, so it takes no distribution",
            ),
            Self::Invalid { fault } => write!(f, "{fault}"),
            Self::NotAWrittenValue => f.write_str(
                "only a written value takes a distribution; a formula's uncertainty is its inputs'",
            ),
        }
    }
}

impl core::error::Error for DistributionRefusal {}

/// WHICH float of a continuous document parameter a refusal is about
/// ([`FreeVar::first_non_finite`]).
///
/// One name for the answer at both doors: the nominal, or the
/// distribution offset [`DistributionField`] names. An `Option<
/// DistributionField>` would say the same thing with absence standing
/// for the nominal, and a reader would have to know which absence it
/// was.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocParamField {
    /// The parameter's own value.
    Nominal,
    /// An offset of the E1/E2 annotation beside it.
    Offset(DistributionField),
}

// The field's prose, forwarded by every door that renders it. The
// offset arm defers to `DistributionField`'s own word rather than
// minting a second spelling of it.
impl core::fmt::Display for DocParamField {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Nominal => f.write_str("the nominal"),
            Self::Offset(field) => write!(f, "distribution field {field}"),
        }
    }
}

/// **What is wrong with one leaf of an expression that reads a
/// variable** ([`Doc::var_read_faults`]) — one vocabulary for the edit
/// doors and the load door, which each decide which of these refuse.
///
/// A stored reader names a minted variable and reads it at that
/// variable's kind. The edit door refuses every arm below for a leaf it
/// writes; the load door refuses an unminted id and a kind that
/// disagrees with a live variable, and admits a dead reader, which is a
/// deleted variable's unresolved reader (VR7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum VarReadFault {
    /// A reader of an id this document never minted as a variable's.
    Unminted {
        /// The id.
        var: VarId,
    },
    /// A reader of a variable the document minted and no longer holds.
    Dead {
        /// The id.
        var: VarId,
    },
    /// A reader of a live variable at a dimension its kind does not
    /// read at.
    Kind {
        /// The variable.
        var: VarId,
        /// Its kind.
        declared: crate::VarKind,
        /// The dimension the leaf reads it at.
        referenced: Dimension,
    },
}

impl FreeVar {
    /// **The parameter's first float that is not a number** (the ruled
    /// non-finite policy, D2), or `None` — the nominal first, then the
    /// annotation's offsets in [`Distribution::first_non_finite`]'s
    /// order.
    ///
    /// One predicate with one home, asked by every edit door that
    /// writes a definition ([`crate::DocEdit::DeclareVar`] and its
    /// siblings) and by the
    /// save/load validator's float walk, each naming the answer in
    /// its own vocabulary. It answers WHICH field rather than a bare
    /// yes: the walk has to identify one to decide there is a defect
    /// at all, and a diagnostic that names `sigma` beats one that
    /// names only the parameter.
    ///
    /// A [`FreeVar::Count`] carries no float and no annotation, so it
    /// has nothing this can find.
    pub(crate) fn first_non_finite(&self) -> Option<DocParamField> {
        let Self::Continuous {
            value,
            distribution,
            ..
        } = self
        else {
            return None;
        };
        if !value.is_finite() {
            return Some(DocParamField::Nominal);
        }
        distribution
            .as_ref()?
            .first_non_finite()
            .map(DocParamField::Offset)
    }

    /// **A declaration the document cannot hold, stated once**: the
    /// `Continuous` arm carries a continuous dimension, so declaring it
    /// with `Count` is the structural/continuous divide spelled two
    /// ways at once (spec D3).
    ///
    /// The edit doors that write a definition
    /// ([`crate::DocEdit::DeclareVar`], [`crate::DocEdit::DefineVar`])
    /// are the ones that ask it, and where it can fire: the
    /// `pub` payload is what makes the state reachable at all. The
    /// save/load validator does not, because the same declaration
    /// refuses one walk earlier there — `UnitSym::measures` answers
    /// Length, Angle or Scalar and never Count, so a continuous
    /// parameter declared `Count` fails the notation walk whatever
    /// notation it carries.
    pub(crate) fn is_continuous_count(&self) -> bool {
        matches!(
            self,
            Self::Continuous {
                dim: Dimension::Count,
                ..
            }
        )
    }

    /// The parameter's dimension.
    pub fn dim(&self) -> Dimension {
        match self {
            Self::Continuous { dim, .. } => *dim,
            Self::Count { .. } => Dimension::Count,
        }
    }

    /// A continuous LENGTH parameter that remembers the notation it
    /// was authored in ([`quantity::WrittenLength`]).
    ///
    /// **Total** — there is no dimension for the unit to disagree
    /// with: a `WrittenLength` holds a `LengthUnit`, which is an index
    /// into a Length row of the table (#669), and this door supplies
    /// `Dimension::Length` itself. The mismatch the validator watches
    /// for is unreachable through here, which is the whole reason to
    /// author through it rather than through the `pub` payload.
    ///
    /// No distribution: the E1/E2 annotation belongs to the parameter
    /// and is added through its own door, exactly as
    /// [`FreeVar::continuous`] leaves it alone.
    pub fn written_length(written: quantity::WrittenLength) -> Self {
        Self::Continuous {
            dim: Dimension::Length,
            value: written.meters(),
            display_unit: crate::expr::UnitSym::from_def(&written.unit().def()),
            distribution: None,
        }
    }

    /// A continuous ANGLE parameter that remembers its authored
    /// notation — [`FreeVar::written_length`]'s mirror, total for the
    /// same reason.
    pub fn written_angle(written: quantity::WrittenAngle) -> Self {
        Self::Continuous {
            dim: Dimension::Angle,
            value: written.radians(),
            display_unit: crate::expr::UnitSym::from_def(&written.unit().def()),
            distribution: None,
        }
    }

    /// A continuous parameter with no distribution, written in the
    /// canonical unit for its dimension — the plain authoring
    /// spelling.
    pub fn continuous(dim: Dimension, value: f64) -> Self {
        Self::Continuous {
            dim,
            value,
            display_unit: crate::expr::UnitSym::canonical_for(dim),
            distribution: None,
        }
    }

    /// A continuous parameter carrying `distribution` — the annotated
    /// authoring spelling. Only continuous parameters can be
    /// annotated, so this is a constructor rather than a method: there
    /// is no `Count` case to silently drop the annotation.
    pub fn continuous_with(dim: Dimension, value: f64, distribution: Distribution) -> Self {
        Self::Continuous {
            dim,
            value,
            display_unit: crate::expr::UnitSym::canonical_for(dim),
            distribution: Some(distribution),
        }
    }

    /// This parameter's distribution, if it is continuous and carries
    /// one.
    pub fn distribution(&self) -> Option<&Distribution> {
        match self {
            Self::Continuous { distribution, .. } => distribution.as_ref(),
            Self::Count { .. } => None,
        }
    }

    /// This parameter with `value` written into it, keeping the whole
    /// DECLARATION — the dimension, the authored display unit and the
    /// optional distribution — untouched. **The VALUE carry-forward, in
    /// one place**: every value door goes through here rather than
    /// rebuilding a parameter from parts, so no door can drop an
    /// annotation it never mentioned. The notation has its own, in
    /// [`Self::with_display_unit`].
    ///
    /// `None` when the value's arm does not match the declaration's.
    /// A variable's kind is fixed when it is declared — no door changes
    /// it ([`crate::DocEdit::DefineVar`] refuses `VarKindFixed`), and a
    /// different kind is a new variable, declared afresh — so a value
    /// edit that quietly changed one would be a redeclaration in
    /// disguise.
    pub fn with_value(&self, value: FreeValue) -> Option<Self> {
        match (self, value) {
            (
                Self::Continuous {
                    dim,
                    display_unit,
                    distribution,
                    ..
                },
                FreeValue::Continuous(value),
            ) => Some(Self::Continuous {
                dim: *dim,
                value,
                display_unit: *display_unit,
                distribution: *distribution,
            }),
            (Self::Count { .. }, FreeValue::Count(value)) => Some(Self::Count { value }),
            // EXHAUSTIVE on purpose, both sides spelled: a new
            // `FreeVar` arm or a new value arm must say how a value
            // edit reaches it, or the compile breaks.
            (Self::Continuous { .. }, FreeValue::Count(_))
            | (Self::Count { .. }, FreeValue::Continuous(_)) => None,
        }
    }

    /// This parameter written in `unit`, keeping the whole rest of the
    /// DECLARATION — the dimension, the exact value and the optional
    /// distribution — untouched. [`Self::with_value`]'s mirror over the
    /// other field, and the notation carry-forward in one place: every
    /// door that writes a notation goes through here rather than
    /// rebuilding a parameter from parts, so no door can drop an
    /// annotation it never mentioned.
    ///
    /// # Changing a NOTATION is not a redeclaration
    ///
    /// **This is the home of that argument**; everywhere else that
    /// needs it cites this paragraph rather than restating it.
    ///
    /// Changing a parameter's KIND is a redeclaration — that is
    /// [`Self::with_value`]'s argument, and why a value edit refuses a
    /// kind change rather than performing one. Changing its NOTATION is
    /// a different class of thing, and the document already ruled so:
    /// [`Self::bit_eq`] EXCLUDES `display_unit` as presentation
    /// metadata, the same ruling `Expr::bit_eq` makes about a literal's.
    /// A notation edit therefore changes nothing bit-semantic equality
    /// sees — it enters the history and it persists, and replay
    /// identity and `diff.rs` are blind to it exactly as they are to a
    /// literal's notation. So there is nothing about the parameter for
    /// a caller to restate; the whole-definition door
    /// ([`crate::DocEdit::DefineVar`]) would make them restate it all,
    /// and silently delete whatever they forgot.
    ///
    /// # Errors
    ///
    /// A TYPED reason rather than a bare `None`, because there are two
    /// of them and the edit door reports them as two different
    /// refusals: a caller that had to re-derive which one applied would
    /// be the second home of a rule that lives here.
    /// [`DisplayUnitRefusal::CountHasNoNotation`] for a [`Self::Count`],
    /// [`DisplayUnitRefusal::Mismatch`] for a unit that does not MEASURE
    /// the declared dimension — the pairing the save/load validator
    /// refuses a document for (`persist::check`) and the one
    /// [`Self::written_length`]/[`Self::written_angle`] make unreachable
    /// by construction. The predicate is [`crate::UnitSym::measures`],
    /// asked rather than restated.
    ///
    /// EXHAUSTIVE on both arms as [`Self::with_value`] is: a new
    /// `FreeVar` variant must say how a notation edit reaches it, or
    /// the compile breaks.
    pub fn with_display_unit(
        &self,
        unit: crate::expr::UnitSym,
    ) -> Result<Self, DisplayUnitRefusal> {
        match self {
            Self::Continuous {
                dim,
                value,
                display_unit: _,
                distribution,
            } => {
                let measured = unit.measures();
                if measured != *dim {
                    return Err(DisplayUnitRefusal::Mismatch {
                        unit: measured,
                        declared: *dim,
                    });
                }
                Ok(Self::Continuous {
                    dim: *dim,
                    value: *value,
                    display_unit: unit,
                    distribution: *distribution,
                })
            }
            Self::Count { .. } => Err(DisplayUnitRefusal::CountHasNoNotation),
        }
    }

    /// This parameter carrying `distribution`, keeping the whole rest
    /// of the DECLARATION — the dimension, the exact value and the
    /// authored display unit — untouched. [`Self::with_value`]'s and
    /// [`Self::with_display_unit`]'s mirror over the third field, and
    /// the ANNOTATION carry-forward in one place: every door that
    /// writes an E1/E2 annotation goes through here rather than
    /// rebuilding a parameter from parts, so no door can drop a field
    /// it never mentioned. [`Self::continuous_with`], the authoring
    /// spelling, writes the CANONICAL notation, so annotating through
    /// the whole-definition door ([`crate::DocEdit::DefineVar`])
    /// re-spells a variable authored in millimetres; there is nothing
    /// to restate here.
    ///
    /// # `None` clears, and clearing is this door
    ///
    /// There is ONE annotation door, not a set/clear pair. The field
    /// is an `Option<Distribution>` and "no annotation" is a VALUE of
    /// the declaration — E1/E2's reading that an absent distribution
    /// means no error analysis applies to the parameter — so writing
    /// `None` is the same carry-forward edit as writing `Some`.
    /// [`crate::DocEdit::SetAppearanceMeta`]/`ClearAppearanceMeta` are
    /// two arms because a meta entry is a ROW IN A MAP, where clearing
    /// removes the row rather than writing a value; that is a
    /// different shape, and this is the one sentence that says so.
    ///
    /// # A COUNT takes no annotation (E11.3)
    ///
    /// **This is the home of that argument**; everywhere else that
    /// needs it cites this paragraph rather than restating it, the
    /// convention [`Self::with_display_unit`] follows for its own.
    ///
    /// A count is a STRUCTURAL parameter — it says how many of a
    /// thing there are — and an error analysis prices the spread of a
    /// continuous quantity, so a count is fixed under any of them.
    /// That is why [`Self::Count`] carries no field to hang a
    /// distribution on, which makes the rule UNREPRESENTABLE in the
    /// declaration rather than refused at it; and it is why every door
    /// that can be handed a count and an annotation TOGETHER refuses
    /// instead of ignoring one of them.
    ///
    /// # Errors
    ///
    /// A TYPED reason rather than a bare `None`, for
    /// [`Self::with_display_unit`]'s reason: there are two of them and
    /// the edit door reports them as different refusals.
    /// [`DistributionRefusal::CountHasNoAnnotation`] for a
    /// [`Self::Count`] (the section above) and
    /// [`DistributionRefusal::Invalid`] for an
    /// offered distribution [`Distribution::check`] refuses, the SAME
    /// check the persistence doors run.
    ///
    /// [`crate::DocEdit::DeclareVar`] reaches that same
    /// [`Distribution::check`] without this door, so the shared write
    /// path runs it again rather than trusting this one; neither copy
    /// is the other's fallback, and a door that leaned on the tail
    /// would hand a caller OUTSIDE `apply` a parameter no file could
    /// carry. [`Self::with_display_unit`] and the pairing check are
    /// doubled the same way, for the same reason.
    ///
    /// Clearing a `Count`'s annotation is refused too, rather than
    /// accepted as a no-op: a caller aiming an annotation edit at a
    /// count has the wrong parameter, and a door that answered `Ok`
    /// because the field happened to be absent would hide that.
    ///
    /// EXHAUSTIVE on both arms as its two siblings are: a new
    /// `FreeVar` variant must say how an annotation edit reaches it,
    /// or the compile breaks.
    pub fn with_distribution(
        &self,
        distribution: Option<Distribution>,
    ) -> Result<Self, DistributionRefusal> {
        match self {
            Self::Continuous {
                dim,
                value,
                display_unit,
                distribution: _,
            } => {
                if let Some(d) = &distribution
                    && let Err(fault) = d.check()
                {
                    return Err(DistributionRefusal::Invalid { fault });
                }
                Ok(Self::Continuous {
                    dim: *dim,
                    value: *value,
                    display_unit: *display_unit,
                    distribution,
                })
            }
            Self::Count { .. } => Err(DistributionRefusal::CountHasNoAnnotation),
        }
    }

    /// Bit-semantic equality (spec D7): continuous values compare by
    /// BITS (`0.0` ≠ `-0.0` here), everything else structurally.
    ///
    /// **The display unit is EXCLUDED**, exactly as it is from
    /// `Expr::bit_eq` and for the same reason: it is presentation
    /// metadata, so two parameters differing only in how they are
    /// written are the same parameter. The consequence is the one the
    /// literal already has — a change of notation alone is a document
    /// edit that enters the history and persists, and is invisible to
    /// replay identity and to `diff.rs`. Spelled out rather than
    /// omitted, because the field is named in the pattern below and a
    /// reader is owed the reason it is not in the comparison.
    ///
    /// EXHAUSTIVE on purpose, on BOTH sides of the pair: the mismatched
    /// pairs are spelled out rather than swept up, so a future
    /// `FreeVar` variant must say how it compares here or the compile
    /// breaks. A wildcard would have answered `false` for a new variant
    /// against ITSELF — two equal parameters reported as differing,
    /// through [`Doc::bit_eq`] and `diff.rs`, which is D7's replay
    /// identity and the document diff reading the same wrong answer.
    pub fn bit_eq(&self, other: &FreeVar) -> bool {
        match (self, other) {
            (
                Self::Continuous {
                    dim: da,
                    value: va,
                    display_unit: _,
                    distribution: ha,
                },
                Self::Continuous {
                    dim: db,
                    value: vb,
                    display_unit: _,
                    distribution: hb,
                },
            ) => {
                da == db
                    && va.to_bits() == vb.to_bits()
                    // Present-vs-present compares BIT-exact on the
                    // offsets; present-vs-absent differs.
                    && match (ha, hb) {
                        (None, None) => true,
                        (Some(a), Some(b)) => a.bit_eq(b),
                        (None, Some(_)) | (Some(_), None) => false,
                    }
            }
            (Self::Count { value: a }, Self::Count { value: b }) => a == b,
            (Self::Continuous { .. }, Self::Count { .. })
            | (Self::Count { .. }, Self::Continuous { .. }) => false,
        }
    }
}

/// The document: recipe DAG (the node map, in id order, which is the
/// order the nodes were inserted in) + document metadata (spec D2; ratified F2's substrate). `P` is the
/// opaque profile payload (spec D1/D3 — see [`Node`]).
///
/// Id order is topological — every input's id is less than its
/// consumer's — **except where [`crate::DocEdit::SetMembers`] gives a
/// union a member minted after it**: that door checks liveness and
/// acyclicity, not order, so the union then points forward
/// (`work/doors/a-member-set-after-its-union-points-forward-so-save-and-cascade-delete-break.md`).
///
/// **A field added here that holds a [`StableName`] is placed in
/// `Carrier` below**, which is the one enumeration of the document's
/// name carriers: the delete door's DM7 report, the split door's
/// containment check, `inline_part`'s classification and the snapshot
/// validator all read it, so the carrier arrives at one edit rather
/// than at four sites that each spell the list by hand.
///
/// That first step is this sentence and nothing else — no check sees
/// a new field of this struct, so a field added and not placed
/// compiles and walks nowhere. What is compiler-forced begins one
/// step later, at the variant.
///
/// It serializes and does not deserialize: bytes become a document
/// only through [`crate::persist::load`], which runs the shared
/// validator over them first, and that read path is
/// `Doc<ProfileProgram>`'s alone — no other payload has one.
///
/// ```compile_fail,E0277
/// let _: editor_core::ProfileDoc = serde_json::from_str("{}").unwrap();
/// ```
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
// The `with`-routed nodes field hides `P` from serde's bound
// inference; state the bound explicitly.
#[serde(bound(serialize = "P: serde::Serialize"))]
pub struct Doc<P> {
    /// The document's stable identity (ASM-1 D-1): authored data
    /// supplied at construction, never minted from ambient randomness
    /// in this crate. Survives every edit; excluded from the content
    /// pin (the pin answers "which version", the id "which part").
    pub(crate) id: DocumentId,
    /// The mint: the chain a node's [`RecipeNodeId`] and an authored
    /// profile step's [`crate::StepId`] are minted from, and the log of
    /// every id minted (`names/README.md`, N1). A node `DeleteNode`
    /// removes and a step a `SetProgram` drops keep their log entries,
    /// so neither id is minted again.
    pub(crate) mint: crate::mint::Mint,
    /// The nodes, by stable id. Ids order as they were minted, so the
    /// map's order is the order the nodes were inserted in (the
    /// recipe's presentation order; the DAG's edges are the nodes'
    /// input refs, spec D3).
    #[serde(with = "crate::persist::strict::nodes")]
    pub(crate) nodes: crate::kept::Table<RecipeNodeId, Node<P>>,
    /// **The variables** (VARIABLES-DESIGN VR1/VR3), by minted id, so in
    /// declaration order. Every key is logged in the mint as
    /// [`crate::mint::Minted::Var`].
    #[serde(with = "crate::persist::strict::vars")]
    pub(crate) vars: crate::kept::Table<VarId, Var>,
    /// **The variables' names** (VR2), beside the variables as
    /// `labels` is beside the nodes: in neither the id's mint nor any
    /// content key. Unique within the document; every key names a
    /// live variable. Absent from the wire while empty.
    #[serde(
        skip_serializing_if = "BTreeMap::is_empty",
        with = "crate::persist::strict::var_names"
    )]
    pub(crate) var_names: crate::kept::Table<VarId, VarName>,
    /// The recorded modeling tolerance ε (M4 PR 6 spec D4): new
    /// documents record the process's committed ambient ε; loading
    /// reconciles the recorded value against the process (one process
    /// = one ε); `SetTolerance` edits it.
    pub(crate) epsilon: f64,
    /// Per-node witness data (M4 PR 4, SOLVER-DESIGN W1/W4): the
    /// opaque branch-selection datum of each sketch-bearing node,
    /// written ONLY by the recorded `ReWitness` edits (and, at M6, by
    /// committed sketch edits). Document state under GQ3 — undo/redo
    /// and replay need no special cases.
    #[serde(with = "crate::persist::strict::witnesses")]
    pub(crate) witnesses: BTreeMap<RecipeNodeId, crate::witness::WitnessDatum>,
    /// Free-form document metadata (display units etc. — presentation
    /// only, GQ5). Empty in v1 (spec D2).
    #[serde(with = "crate::persist::strict::doc_metadata")]
    pub(crate) metadata: BTreeMap<String, String>,
    /// Appearance attributes keyed by stable name (M4 PR 7;
    /// DESIGN.md's ratified attachment contract). Presentation
    /// metadata: NEVER enters evaluation content keys — see
    /// [`crate::appearance`] for the loss (N3/N5) and wrapper (B11)
    /// semantics.
    #[serde(with = "crate::persist::pairs")]
    pub(crate) appearance: AppearanceMap,
    /// **Node labels** (DESIGN.md Band 1, "Node labels"): the human
    /// text a person gave a node, keyed by the node. Beside the node,
    /// never inside it, so a label is in neither the id's mint nor any
    /// content key and a rename recomputes nothing. Not unique, never
    /// resolved. Written only by `SetLabel`; every key names a live
    /// node. Absent from the wire while empty, so an unlabelled
    /// document costs no bytes and moves no pin.
    #[serde(
        skip_serializing_if = "BTreeMap::is_empty",
        with = "crate::persist::strict::labels"
    )]
    pub(crate) labels: crate::kept::Table<RecipeNodeId, crate::Label>,
    /// **The product** (D10 `[operations]`): the one body the document
    /// delivers, read in the world, or none. Written only by
    /// [`crate::DocEdit::SetProduct`]; what reads the document from
    /// outside (export, an instance of it) reads this body and nothing
    /// else. Absent from the wire while empty.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) product: Option<VarId>,
    /// The tables derived from the nodes, the variables and the names of
    /// both, once asked for ([`crate::kept`]): never written, equal in every document and
    /// empty in a clone.
    #[serde(skip)]
    pub(crate) kept: crate::kept::Kept<P>,
}

/// **Which of the document's own fields hold a [`StableName`]** — one
/// variant per field, iterated by [`Doc::name_carriers`].
///
/// [`Node::payload_names`] is the exhaustive answer to "which
/// PAYLOADS carry a name". This is the wider question — which of
/// [`Doc`]'s fields hold a name at all — and it has one answer here
/// rather than a hand-written list at each walk that needs it.
///
/// **Exhaustive the way `persist::check`'s walk roster is.** A
/// VARIANT added here does not compile: [`Doc::names_in`] maps a
/// carrier to the names behind it with no wildcard arm, and the
/// roster row's `f6_variants!` weld writes a second such match, so
/// the new variant is an E0004 at both until it says which field it
/// reads. [`Carrier::ALL`] is what [`Doc::name_carriers`] iterates,
/// and nothing about the array is compiler-forced, so a variant
/// missing from it never walks —
/// `tests::the_carrier_roster_is_what_the_walk_iterates` is what reds
/// on that.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Carrier {
    /// The nodes' name-carrying payloads, read through
    /// [`Node::payload_names`] — which stays the one list of NODE
    /// carriers (DM7), so this variant names the field and not its
    /// contents.
    Payloads,
    /// The selections' names ([`crate::VarDef::Select`]): the names a
    /// slot reads, each held by the variable that selects it.
    Selections,
    /// The appearance store's keys: a `StableName` under N5's dangling
    /// semantics (`DocEdit::SetAppearance`), held by the document
    /// itself rather than by any node.
    Appearance,
}

impl Carrier {
    /// Every carrier, in the order [`Doc::name_carriers`] walks them
    /// — which it walks them BY, so this is the order rather than a
    /// description of one.
    pub(crate) const ALL: [Carrier; 3] =
        [Carrier::Payloads, Carrier::Selections, Carrier::Appearance];
}

/// **One [`StableName`] the document holds, and what holds it** — the
/// element of [`Doc::name_carriers`].
///
/// The carriers are not the same shape and this does not flatten them:
/// a payload name has a carrying node, which is the node a report names
/// and a containment check tests; a selection's has a carrying
/// variable; a store key has neither, because the store holds the
/// attachment itself. DM7's report has one arm per variant
/// (`Maintenance::Strand`, `Maintenance::StrandedSelection`,
/// `Maintenance::StrandedAppearance`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NameCarrier<'a> {
    /// A name in a live node's payload; that node carries it.
    Payload {
        /// The node whose payload holds the name.
        node: RecipeNodeId,
        /// The name.
        name: &'a StableName,
    },
    /// A name a selection holds; that variable carries it.
    Select {
        /// The selection.
        var: VarId,
        /// The name.
        name: &'a StableName,
    },
    /// A key of the appearance store. No node carries it.
    Store {
        /// The body read the key reads its name in.
        body: VarId,
        /// The name.
        name: &'a StableName,
    },
}

impl<'a> NameCarrier<'a> {
    /// The store key `key` as a carrier.
    pub(crate) fn of_key(key: &'a crate::appearance::AppearanceKey) -> Self {
        Self::Store {
            body: key.at,
            name: &key.name,
        }
    }

    /// The name, for the callers that ask one question of both
    /// carriers — `inline_part`'s classification, the snapshot
    /// validator's id check, DM7's filter on the deleted node.
    ///
    /// Flattening here is the caller's choice, not the walk's: the
    /// variant is still there to match on. The public API flattens
    /// one layer up in the same way — `pncad`'s `Maintenance.name`
    /// answers for both `Strand` and `StrandedAppearance`, and a
    /// caller that needs the carrying node reads the class instead of
    /// the accessor.
    pub fn name(self) -> &'a StableName {
        match self {
            Self::Payload { name, .. } | Self::Select { name, .. } | Self::Store { name, .. } => {
                name
            }
        }
    }
}

/// **Which of the document's seats read a variable** (VR2) — one
/// variant per kind of reader, iterated by [`Doc::read_sites`].
///
/// Exhaustive the way [`Carrier`] is: [`Doc::reads_in`] maps a kind to
/// its seats with no wildcard arm, and the roster row's `f6_variants!`
/// weld writes a second such match, so a variant added here is an
/// E0004 at both until it says what it reads.
/// `tests::the_reader_roster_is_what_the_walk_iterates` reds on a
/// variant missing from [`Readers::ALL`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Readers {
    /// The nodes' slots and operands ([`Node::own_exprs`],
    /// [`Node::operand_rows`]): one site per read, so a node reading a
    /// variable at two seats reads it twice.
    Nodes,
    /// The variables' definitions ([`Doc::definition_reads`]): one site
    /// per variable a definition reads, however often it reads it. A
    /// selection only its source's placements' own `on` sides read is
    /// part of those placements' reading of the source, not a reader
    /// ([`Doc::own_source_selections`]).
    Definitions,
    /// The product slot ([`Doc::product`]): being the product is a use
    /// (D10 `[operations]`), and the slot reads its body as a node's
    /// body seat does.
    Product,
}

impl Readers {
    /// Every kind of reader, in the order [`Doc::read_sites`] walks
    /// them.
    pub(crate) const ALL: [Readers; 3] = [Readers::Nodes, Readers::Definitions, Readers::Product];
}

/// **One read of a variable, and the seat reading it** — the element of
/// [`Doc::read_sites`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ReadSite {
    /// A slot or an operand of a live node.
    Node {
        /// The node.
        node: RecipeNodeId,
        /// The operand seat reading it, `None` for a scalar slot.
        seat: Option<crate::OperandSlot>,
        /// The variable it reads.
        read: VarId,
    },
    /// A variable's definition.
    Definition {
        /// The variable defined.
        var: VarId,
        /// The variable its definition reads.
        read: VarId,
    },
    /// The product slot.
    Product {
        /// The body it reads.
        read: VarId,
    },
}

impl ReadSite {
    /// The variable read.
    pub(crate) fn read(self) -> VarId {
        match self {
            Self::Node { read, .. } | Self::Definition { read, .. } | Self::Product { read } => {
                read
            }
        }
    }
}

/// **One operand row of a node and what it reaches**
/// ([`Doc::operand_reads`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OperandRead {
    /// The seat.
    pub seat: crate::OperandSlot,
    /// The variable read there.
    pub read: VarId,
    /// The nodes the read reaches, each once; empty for a read this
    /// document does not resolve, or an instance's read of its own copy.
    pub reaches: Vec<RecipeNodeId>,
    /// Whether this is an instance's constraint reading its own copy,
    /// which reaches no other node.
    pub own_copy: bool,
}

/// **Who reads each node** ([`Doc::read_index`]): the inverse of every
/// node's [`Doc::operand_reads`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReadIndex {
    by_read: BTreeMap<RecipeNodeId, Vec<(RecipeNodeId, crate::OperandSlot)>>,
    copies: BTreeMap<RecipeNodeId, Vec<RecipeNodeId>>,
}

impl ReadIndex {
    /// **What reads `node`**: each node with an operand seat reaching it,
    /// with that seat, readers in id order and each reader's seats in
    /// field order. A body's placements are its readers at
    /// [`crate::OperandSlot::Source`], and the placements standing in a
    /// construction's own space its readers at
    /// [`crate::OperandSlot::Space`].
    #[must_use]
    pub fn read_by(&self, node: RecipeNodeId) -> &[(RecipeNodeId, crate::OperandSlot)] {
        self.by_read.get(&node).map_or(&[], Vec::as_slice)
    }

    /// **The placements copying a body of `node`**
    /// ([`Doc::placements_of`]), in document order. A copy reads the body
    /// at its source seat, so each is among [`Self::read_by`]'s source
    /// readers; a copy of one piece of a placement (a pick) reads it
    /// there too and copies no body of it.
    #[must_use]
    pub fn placements_of(&self, node: RecipeNodeId) -> &[RecipeNodeId] {
        self.copies.get(&node).map_or(&[], Vec::as_slice)
    }
}

/// **Whose names a node passes on** ([`Doc::passed_on`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PassedOn {
    /// The nodes of this document on the way down, the node asked first:
    /// each may spell a name read there.
    own: Vec<RecipeNodeId>,
    /// The instance the way ends at, whose part spells every other.
    instance: Option<RecipeNodeId>,
}

impl PassedOn {
    /// Whether these are where a name spelled at `minter` came from.
    fn reaches(&self, minter: RecipeNodeId) -> bool {
        self.instance.is_some() || self.own.contains(&minter)
    }

    /// The instance a name spelled at `minter` and read here came in
    /// through, asked of nothing else: `None` where a node of this document
    /// on the way may spell it.
    pub fn entered(&self, minter: RecipeNodeId) -> Option<RecipeNodeId> {
        self.instance.filter(|_| !self.own.contains(&minter))
    }

    /// **Whose ids a name spelled at `minter` and read here is in**;
    /// `None` where these reach no such name, or where it can be either's:
    /// an id this document minted before the instance can be the part's
    /// too, and one it minted after cannot, since the mint chains over the
    /// instance's own insert, which no part holds of itself.
    #[must_use]
    pub fn spelled(&self, minter: RecipeNodeId) -> Option<crate::names::Spelled> {
        use crate::names::Spelled;
        if !self.own.contains(&minter) {
            return self.instance.map(Spelled::Part);
        }
        let either = self
            .instance
            .is_some_and(|instance| minter.0.ordinal() < instance.0.ordinal());
        (!either).then_some(Spelled::Here)
    }
}

/// **Where a name is read**, and so whose ids it is in: this document's,
/// or those of a part whose copy carries its names verbatim
/// (`work/refs/a-part-name-in-the-host-is-spelled-in-the-parts-ids.md`).
///
/// **The one question** every door asks before it reads a name's node,
/// read or step as this document's, of the name and of each level it
/// carries: an operation over an instance's copy carries the part's
/// names inside its own. It is answered from the read
/// ([`Doc::spelled_at`]). Where the read does not say, a node this
/// document minted is its own, deleted since or not, and stays held to
/// its rules; any other is a part's, whose copy can be gone or no longer
/// be what is read here.
pub struct ReadIn<'d, P> {
    doc: &'d Doc<P>,
    /// The node the name is read at.
    site: Option<RecipeNodeId>,
}

impl<P> Clone for ReadIn<'_, P> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<P> Copy for ReadIn<'_, P> {}

impl<P: crate::program::ProfilePayload> ReadIn<'_, P> {
    /// **Whose `name` is.** Every other question here is asked of this.
    #[must_use]
    pub fn whose(&self, name: &StableName) -> crate::names::Whose {
        self.whose_at(name.node)
    }

    /// Whose a name spelled at `minter` is.
    pub(crate) fn whose_at(&self, minter: RecipeNodeId) -> crate::names::Whose {
        use crate::names::{Spelled, Whose};
        match self.site.map(|site| self.doc.spelled_at(site, minter)) {
            Some(Some(Spelled::Here)) => Whose::Here,
            Some(Some(Spelled::Part(instance))) => Whose::Part(Some(instance)),
            Some(None) | None if !self.doc.has_minted(minter) => Whose::Part(None),
            Some(None) => Whose::Unknown,
            // Read at no node, a name is the mint log's to place.
            None => Whose::Here,
        }
    }

    /// **Whether `name` is of something `reach` holds**: the node that
    /// minted it, or for a part's the instance it came in through, any
    /// where the read does not say which.
    pub(crate) fn reached(&self, name: &StableName, reach: &BTreeSet<RecipeNodeId>) -> bool {
        use crate::names::Whose;
        match self.whose(name) {
            Whose::Here | Whose::Unknown => reach.contains(&name.node),
            Whose::Part(Some(instance)) => reach.contains(&instance),
            Whose::Part(None) => reach
                .iter()
                .any(|&id| matches!(self.doc.node(id), Some(Node::InstantiatePart { .. }))),
        }
    }

    /// **`name` without the mark of the placed part it is of**, where the
    /// body it is read in holds that part's names bare once the operations
    /// `gone` are ([`Doc::placed_part`]). `None` where it stays as it is.
    pub(crate) fn unmarked_without(
        &self,
        gone: &dyn Fn(RecipeNodeId) -> bool,
        name: &StableName,
    ) -> Option<StableName> {
        let (part, marked) = self.placed(gone)?;
        (!marked).then(|| part.unmarked(name)).flatten()
    }

    /// The placed part whose names are read here, and whether marked
    /// ([`Doc::placed_part`]).
    pub(crate) fn placed(
        &self,
        gone: &dyn Fn(RecipeNodeId) -> bool,
    ) -> Option<(crate::names::PlacedPart, bool)> {
        self.doc.placed_part(self.doc.output(self.site?, 0)?, gone)
    }

    /// The document's mint log.
    pub(crate) fn mint(&self) -> &crate::mint::Mint {
        &self.doc.mint
    }

    /// Whether `name` is a part's.
    #[must_use]
    pub fn parts(&self, name: &StableName) -> bool {
        matches!(self.whose(name), crate::names::Whose::Part(_))
    }

    /// **Whether an instance's copy brings `name` in here as the document
    /// stands**: what a door asks of a name an edit writes, since a part's
    /// that is gone is no name to write. With no site, any instance can.
    pub(crate) fn brings_in(&self, name: &StableName) -> bool {
        let instance =
            |id: RecipeNodeId| matches!(self.doc.node(id), Some(Node::InstantiatePart { .. }));
        match self.whose(name) {
            crate::names::Whose::Part(Some(_)) => true,
            crate::names::Whose::Part(None) => match self.site {
                Some(site) => {
                    instance(site) || strict_ancestors(self.doc, site).into_iter().any(instance)
                }
                None => self.doc.holds_instance(),
            },
            crate::names::Whose::Here | crate::names::Whose::Unknown => false,
        }
    }

    /// **The node of this document `name` came in at**: the one that
    /// minted it, or for a part's the instance whose copy brought it in,
    /// else the node it is read at.
    pub(crate) fn came_in(&self, name: &StableName) -> RecipeNodeId {
        match self.whose(name) {
            crate::names::Whose::Part(instance) => instance.or(self.site).unwrap_or(name.node),
            crate::names::Whose::Here | crate::names::Whose::Unknown => name.node,
        }
    }

    /// **`level`, read where the name carrying it says**: at the
    /// operation a `From` reads, else at the node that spelled the name,
    /// which cites what it reads. A piece's qualifier on an instance's
    /// marked name was put there by an operation of this document, above
    /// the instance, and cites names that are this document's: it is read
    /// at no node.
    #[must_use]
    pub fn within(&self, level: crate::names::Level<'_>) -> Self {
        let instance = || matches!(self.doc.node(level.at), Some(Node::InstantiatePart { .. }));
        let site = match level.read.and_then(|read| self.doc.read_operation(read)) {
            Some(read) => Some(read),
            None if level.piece && instance() => None,
            None => Some(level.at),
        };
        Self {
            doc: self.doc,
            site,
        }
    }

    /// **The nearest operation, from here down, that continues a body and
    /// so decided whether `name` goes on**; `None` where none stands above
    /// the name's maker.
    pub(crate) fn last_passed_by(&self, name: &StableName) -> Option<RecipeNodeId> {
        let way = self.doc.passed_on(self.site?).own;
        way.into_iter()
            .take_while(|&op| op != name.node)
            .find(|&op| self.doc.continues(op))
    }

    /// Whether the carried `level` is a part's.
    pub(crate) fn parts_level(&self, level: crate::names::Level<'_>) -> bool {
        self.within(level).parts(level.name)
    }

    /// **What `name` spells of this document**
    /// ([`StableName::spelled_outside`]): nothing, where it is a part's.
    pub(crate) fn spells(&self, name: &StableName) -> crate::names::SpelledIds {
        if self.parts(name) {
            return crate::names::SpelledIds::default();
        }
        name.spelled_outside(&|level| self.parts_level(level))
    }
}

/// **A key that names no member of what it reads** ([`Doc::node_unfit_key`]).
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct UnfitKey {
    /// Where the key stands, or the operand that it is read by way of.
    pub seat: crate::KeySeat,
    /// The family read.
    pub read: VarId,
    /// The key.
    pub key: Vec<crate::KeyCount<VarId>>,
    /// What keys the family, none for one body.
    pub over: Vec<VarId>,
}

impl<P> Doc<P> {
    /// The empty document under the given identity: no nodes, no
    /// params, recorded ε = the process's ambient tolerance (M4 PR 6
    /// spec D4: a new document adopts the process ε, so in-process
    /// documents NEVER disagree with the committed tolerance; the
    /// OnceLock bootstrap commits here on first touch if nothing
    /// committed earlier) — replay's origin (spec D7). The id is
    /// authored data (ASM-1 D-1): there is no id-less document and no
    /// ambient-randomness default.
    pub fn empty(id: DocumentId, tol: Tol) -> Self {
        Self {
            id,
            mint: crate::mint::Mint::empty(),
            nodes: BTreeMap::from([(RecipeNodeId::WORLD, Node::World)]).into(),
            vars: BTreeMap::from([(VarId::WORLD, Var::world())]).into(),
            var_names: BTreeMap::new().into(),
            epsilon: tol.eps(),
            witnesses: BTreeMap::new(),
            metadata: BTreeMap::new(),
            appearance: AppearanceMap::new(),
            labels: BTreeMap::new().into(),
            product: None,
            kept: crate::kept::Kept::default(),
        }
    }

    /// **The product slot** ([`Self::product`]): the body the document
    /// delivers, `None` for an empty product.
    #[must_use]
    pub fn product(&self) -> Option<VarId> {
        self.product
    }

    /// The empty document under a seed-derived identity —
    /// [`Self::empty`] ∘ [`DocumentId::derive`], the deterministic
    /// spelling corpus/demos/tests use.
    pub fn empty_derived(seed: &str, tol: Tol) -> Self {
        Self::empty(DocumentId::derive(seed), tol)
    }

    /// The document's stable identity.
    pub fn id(&self) -> DocumentId {
        self.id
    }

    /// The document's mint: its chain, and the log of every node and
    /// step id it has minted.
    #[must_use]
    pub fn mint(&self) -> &crate::mint::Mint {
        &self.mint
    }

    /// The same document under a different identity: `id` replaces
    /// this one's and NOTHING else moves.
    ///
    /// This is the fork constructor (A4). Identity answers "which
    /// part", so a document that is to become a SECOND part gets a
    /// second id, and every reference pinning the first keeps naming
    /// the first. Content is untouched, so the content pin is
    /// unchanged — the pin's preimage is the document's serde form
    /// with the `id` key removed
    /// ([`crate::persist::canonical_bytes`]), which is what makes a
    /// copy under a fresh id detectably the same content.
    ///
    /// Minting the fresh id is the CALLER's: this crate is
    /// deterministic by construction and touches no ambient
    /// randomness.
    pub fn under_identity(mut self, id: DocumentId) -> Self {
        self.id = id;
        self
    }

    /// The node with the given id, if live.
    pub fn node(&self, id: RecipeNodeId) -> Option<&Node<P>> {
        self.nodes.get(&id)
    }

    /// **Could this document have minted `id`** — the one reading of
    /// the mint log that DI1's minting-entry walk asks of a history
    /// entry (`crates/editor-core/IDENTITY.md`).
    ///
    /// True exactly when the mint log holds `id` as a node's. The log
    /// only grows — deletion does not free ids (spec D3) — so along any
    /// forward path of [`Doc::apply`]s this answer goes false to true
    /// and never back. That is what makes DI1's walk — up the history
    /// until the document no longer holds the id — land on the entry
    /// that minted it: the predicate is false above the mint and true
    /// from the mint on.
    ///
    /// **What a `true` does NOT mean**: not that the node is there.
    /// A minted id may since have been deleted, and its id is not
    /// reused, so the predicate keeps answering true for it forever.
    /// Liveness is [`Doc::node`]'s question, and DI1's rule asks both
    /// — descent first, then liveness.
    pub fn has_minted(&self, id: RecipeNodeId) -> bool {
        self.mint.has_node(id)
    }

    /// **The live node ids, in id order**: the order the nodes were
    /// inserted in, which is what every tie between nodes breaks by.
    /// Topological except where `SetMembers` points a union forward
    /// (see [`Doc`]). The world aside, as [`Doc::len`] counts: every
    /// document holds it and no edit inserts it.
    pub fn ids(&self) -> Vec<RecipeNodeId> {
        self.nodes
            .keys()
            .copied()
            .filter(|&id| id != RecipeNodeId::WORLD)
            .collect()
    }

    /// **The placements** (D10 `[placement.datums]`: a placement's
    /// source is a body or nothing), in document order: every node that
    /// holds a bundle ([`Node::bundle`]) — each `Place`, each instance
    /// and each datum. [`Self::copies`] is the subset that copies, and
    /// the read index's [`Self::placements_of`] asks among those.
    pub fn placements(&self) -> Vec<RecipeNodeId> {
        self.nodes
            .iter()
            .filter(|(_, node)| node.bundle().is_some())
            .map(|(&id, _)| id)
            .collect()
    }

    /// **The placements that make a copy** ([`Node::makes_a_copy`]), in
    /// document order: every `Place` and every instance, the nodes whose
    /// copies the product is made of wherever their space reaches the
    /// world. A datum places a bare frame and is none of them.
    pub fn copies(&self) -> Vec<RecipeNodeId> {
        self.nodes
            .iter()
            .filter(|(_, node)| node.makes_a_copy())
            .map(|(&id, _)| id)
            .collect()
    }

    /// **The space `var` is in** (D10 `[placement.spaces]`), derived
    /// from the recipe alone: a construction's body is in its own space,
    /// a placed copy in its placement's target, an operator's result in
    /// its operands' space (the first operand's, where they disagree:
    /// [`Self::space_faults`] names that), a one-input operation's in
    /// its input's; a selection in its body's, and a pose in the space
    /// of what it reads. `None` for a profile, a scalar, a space itself,
    /// or a read this document does not resolve. Nothing is evaluated.
    pub fn space_of(&self, var: VarId) -> Option<VarId>
    where
        P: crate::program::SlotPayload<VarId>,
    {
        SpaceWalk::new(self).var(var)
    }

    /// **The space a read as authored is in** ([`Self::space_of`]): a
    /// node read through its body, an output, a variable by id or by
    /// name, or a selection's body. `None` for a read this document
    /// does not resolve, or one in no space.
    pub fn operand_space(&self, read: &crate::Operand) -> Option<VarId>
    where
        P: crate::program::SlotPayload<VarId>,
    {
        match read {
            crate::Operand::Node(id) => self.node_space(*id),
            crate::Operand::Output { node, port } => self.space_of(self.output(*node, *port)?),
            crate::Operand::Var(var) => self.space_of(*var),
            crate::Operand::Name(name) => self.space_of(self.var_named(name.as_str())?),
            crate::Operand::Select { body, .. } => self.operand_space(&body.read),
            crate::Operand::Source(body) => self.operand_space(&body.read),
            crate::Operand::Pick { placement, .. } => self.operand_space(placement),
            crate::Operand::Pose(def) => def
                .reads()
                .into_iter()
                .find_map(|(_, read, _, _)| self.operand_space(read)),
            // A line of a profile is in the profile's coordinates.
            crate::Operand::Pose2(_) => None,
        }
    }

    /// **A name read in the body `body`** ([`ReadIn`]): a selection's,
    /// an appearance key's, a `Rebind`'s.
    #[must_use]
    pub fn read_in(&self, body: VarId) -> ReadIn<'_, P>
    where
        P: crate::program::ProfilePayload,
    {
        self.read_where(self.read_operation(body))
    }

    /// A name read in a body whose operation is `site`: `None` for a body
    /// no operation defines, which no instance's copy is.
    fn read_where(&self, site: Option<RecipeNodeId>) -> ReadIn<'_, P>
    where
        P: crate::program::ProfilePayload,
    {
        ReadIn { doc: self, site }
    }

    /// **A name read in the body `body` reads as authored**
    /// ([`Self::read_in`]), whether or not the document holds a variable
    /// for it yet: a pick's, a source's and a selection's operation is the
    /// one their own body's is.
    pub(crate) fn read_authored(&self, body: &crate::Operand) -> ReadIn<'_, P>
    where
        P: crate::program::ProfilePayload,
    {
        self.read_where(self.authored_operation(body))
    }

    /// The operation `read` reaches, as [`Self::read_operation`] says it
    /// of the variable the edit door makes of it.
    fn authored_operation(&self, read: &crate::Operand) -> Option<RecipeNodeId> {
        match read {
            crate::Operand::Var(var) => self.read_operation(*var),
            crate::Operand::Name(name) => self.read_operation(self.var_named(name.as_str())?),
            crate::Operand::Node(node) | crate::Operand::Output { node, .. } => Some(*node),
            crate::Operand::Select { body, .. } | crate::Operand::Source(body) => {
                self.authored_operation(&body.read)
            }
            crate::Operand::Pick { placement, .. } => self.authored_operation(placement),
            crate::Operand::Pose(_) | crate::Operand::Pose2(_) => None,
        }
    }

    /// **A name read at the node `site`** ([`ReadIn`]).
    #[must_use]
    pub fn read_at(&self, site: RecipeNodeId) -> ReadIn<'_, P>
    where
        P: crate::program::ProfilePayload,
    {
        ReadIn {
            doc: self,
            site: Some(site),
        }
    }

    /// **A name read in no body** ([`ReadIn`]): a payload's, and one an
    /// unsited `Rebind` writes.
    #[must_use]
    pub fn read_nowhere(&self) -> ReadIn<'_, P> {
        ReadIn {
            doc: self,
            site: None,
        }
    }

    /// **Where `carrier`'s name is read** ([`ReadIn`]).
    pub(crate) fn read_of(&self, carrier: NameCarrier<'_>) -> ReadIn<'_, P>
    where
        P: crate::program::ProfilePayload,
    {
        match carrier {
            NameCarrier::Store { body, .. } => self.read_in(body),
            NameCarrier::Select { var, .. } => {
                self.read_in(self.selection(var).map_or(var, |select| select.body.read))
            }
            NameCarrier::Payload { .. } => self.read_nowhere(),
        }
    }

    /// **Whose ids a name spelled at `minter` is in, read at `site`**.
    /// `site` is followed through the nodes that pass their input's names
    /// on ([`Self::passed_on`]): it reaches `minter`, and the name is this
    /// document's, or an instance first, and the name is that part's. A
    /// site that mints names of its own cites those of what it reads, so
    /// there each body it reads is followed.
    ///
    /// It asks where the name was read and never whether `minter` is held
    /// here: a mint chain starts empty in every document, so a part and
    /// this document whose first edits are alike mint the same ids.
    /// `None` where nothing says: `site` reaches neither, what it reads
    /// answers two ways, or the name can be either's
    /// ([`PassedOn::spelled`]).
    #[must_use]
    pub fn spelled_at(
        &self,
        site: RecipeNodeId,
        minter: RecipeNodeId,
    ) -> Option<crate::names::Spelled>
    where
        P: crate::program::ProfilePayload,
    {
        let passed = self.passed_on(site);
        // A node this document minted after the instance is no part's
        // ([`PassedOn::spelled`]), wherever its name is read. No door
        // refuses a part that holds an older version of itself, and this
        // is wrong of one case of that: the part went on from the insert
        // of this very instance by this document's own edits, and the
        // instance's pin was then moved to it.
        if let Some(instance) = passed.entered(minter)
            && self.has_minted(minter)
            && minter.0.ordinal() > instance.0.ordinal()
        {
            return Some(crate::names::Spelled::Here);
        }
        if passed.reaches(minter) {
            return passed.spelled(minter);
        }
        let mut read = self
            .upstream(site)
            .into_iter()
            .map(|input| self.passed_on(input))
            .filter(|passed| passed.reaches(minter))
            .map(|passed| passed.spelled(minter));
        let first = read.next()?;
        read.all(|other| other == first).then_some(first)?
    }

    /// **The operations whose names `site` can hold as they spell them**:
    /// `site`, then down through the body it reads
    /// ([`Self::passing_reads`]) wherever that body's names pass on
    /// ([`verbatim_edge`](crate::names::verbatim_edge)): through a copy, a
    /// split, a mirror and a draft, which mint no name of what they keep,
    /// and through a cut, a blend and a shell, which mint those of what
    /// they make. The way ends at the first node that takes no name over,
    /// or that instances a part.
    #[must_use]
    pub fn passed_on(&self, site: RecipeNodeId) -> PassedOn {
        let own: Vec<RecipeNodeId> = self
            .node(site)
            .map(|node| {
                let below = crate::names::verbatim_edge(self, node)
                    .and_then(|edge| edge.carried_read())
                    .map(|read| self.passing_reads(read));
                core::iter::once(site)
                    .chain(below.into_iter().flatten().map(|(_, op)| op))
                    .collect()
            })
            .unwrap_or_default();
        PassedOn {
            // Past an operation that continues the body, a part's names hold
            // its instance's mark, and are this document's.
            instance: self
                .part_at_the_end(own.iter().copied(), &|_| false)
                .filter(|&(_, marked)| !marked)
                .map(|(part, _)| part.instance),
            own,
        }
    }

    /// **The body that `op` continues** ([`crate::names::VerbatimEdge::Continued`]):
    /// `None` where it continues none, and `Some(None)` where the selection
    /// that says which is no more.
    pub(crate) fn continued_body(&self, op: RecipeNodeId) -> Option<Option<VarId>> {
        match crate::names::verbatim_edge(self, self.node(op)?)? {
            crate::names::VerbatimEdge::Continued { body } => Some(body),
            _ => None,
        }
    }

    /// Whether `op` continues a body, and so decides which of its names go
    /// on.
    pub(crate) fn continues(&self, op: RecipeNodeId) -> bool {
        self.continued_body(op).is_some()
    }

    /// The placed part at the end of the way `ops`, and whether one of them
    /// continued the body. `gone` are read as if they were not there.
    fn part_at_the_end(
        &self,
        ops: impl DoubleEndedIterator<Item = RecipeNodeId>,
        gone: &dyn Fn(RecipeNodeId) -> bool,
    ) -> Option<(crate::names::PlacedPart, bool)> {
        let mut up = ops.rev();
        let instance = up.next()?;
        matches!(self.node(instance), Some(Node::InstantiatePart { .. })).then(|| {
            let marked = up.any(|op| !gone(op) && self.continues(op));
            (crate::names::PlacedPart { instance }, marked)
        })
    }

    /// **The reads whose tables a name read at `site` can have come up
    /// through**, `site` first, each with the operation that defines it:
    /// the one walk down the bodies whose names pass on.
    pub(crate) fn passing_reads(&self, site: VarId) -> Vec<(VarId, RecipeNodeId)> {
        let mut out: Vec<(VarId, RecipeNodeId)> = Vec::new();
        let mut at = Some(site);
        while let Some(read) = at.map(|read| self.through_sources(read).read)
            && let Some(op) = self.operation_of(read)
            && !out.iter().any(|&(_, seen)| seen == op)
        {
            out.push((read, op));
            at = self
                .node(op)
                .and_then(|node| crate::names::verbatim_edge(self, node))
                .and_then(|edge| edge.carried_read());
        }
        out
    }

    /// **The placed part whose names a body holds**, at the end of
    /// [`Self::passing_reads`]' way down from `site`, and whether an
    /// operation on the way continued the body, so that they hold the
    /// instance's mark ([`crate::names::PlacedPart`]). `gone` are
    /// operations read as if they were not there.
    pub(crate) fn placed_part(
        &self,
        site: VarId,
        gone: &dyn Fn(RecipeNodeId) -> bool,
    ) -> Option<(crate::names::PlacedPart, bool)> {
        let way = self.passing_reads(site);
        self.part_at_the_end(way.iter().map(|&(_, op)| op), gone)
    }

    /// **Whether `minter`'s names can come up to `site`** on the way
    /// [`Self::passing_reads`] takes, as a recipe can say it: not past a
    /// split that is read straight, since which half holds an entity is the
    /// geometry's answer. Under an operation that continues the half, the
    /// way is that operation's own.
    pub(crate) fn brings_up(&self, site: VarId, minter: RecipeNodeId) -> bool {
        let mut continued = false;
        for (_, op) in self.passing_reads(site) {
            if op == minter {
                return true;
            }
            continued |= self.continues(op);
            if !continued && matches!(self.node(op), Some(Node::Split { .. })) {
                return false;
            }
        }
        false
    }

    /// **`name`, read above the body `below`, as that body's own table
    /// spells it**: without the mark of a placed part whose names `below`
    /// holds bare.
    pub(crate) fn spelled_below<'n>(
        &self,
        below: VarId,
        name: &'n crate::names::StableName,
    ) -> std::borrow::Cow<'n, crate::names::StableName> {
        use std::borrow::Cow;
        self.placed_part(below, &|_| false)
            .filter(|&(_, marked)| !marked)
            .and_then(|(part, _)| part.unmarked(name))
            .map_or(Cow::Borrowed(name), Cow::Owned)
    }

    /// **Whether this document holds an instance**: where a payload name
    /// may be a part's ([`ReadIn`]).
    pub fn holds_instance(&self) -> bool {
        self.nodes
            .values()
            .any(|n| matches!(n, Node::InstantiatePart { .. }))
    }

    /// **The read the placement `node` copies**: its source's read, or
    /// `None` where `node` is no `Place` (only a placement copies, and
    /// only it carries a source slot; an instance copies its part's
    /// product, no body of this document). The one spelling of "what
    /// does this copy copy" — the takeover door, the viewer's world
    /// reads and its stranded-pick walk ask it. A member read of a
    /// family (`source.is_member()`) answers the family's read: which
    /// member is the read's index's to say, not this.
    pub fn copied_read(&self, node: RecipeNodeId) -> Option<VarId> {
        match self.node(node)? {
            Node::Place { source, .. } => Some(source.read),
            _ => None,
        }
    }

    /// **The space `node`'s body is in** ([`Self::space_of`] of its
    /// body), `None` for a node that builds no body.
    pub fn node_space(&self, id: RecipeNodeId) -> Option<VarId>
    where
        P: crate::program::SlotPayload<VarId>,
    {
        self.kept_spaces().get(&id).copied()
    }

    /// Every node's space, kept ([`crate::kept`]).
    fn kept_spaces(&self) -> &BTreeMap<RecipeNodeId, VarId>
    where
        P: crate::program::SlotPayload<VarId>,
    {
        self.kept.spaces.get_or_init(|| {
            crate::kept::derived();
            let mut walk = SpaceWalk::first(self);
            self.nodes
                .keys()
                .filter_map(|&id| Some((id, walk.node(id)?)))
                .collect()
        })
    }

    /// **Every node's space** ([`Self::node_space`]), in one walk: what
    /// an evaluation holds of the recipe's derivation.
    pub fn spaces(&self) -> BTreeMap<RecipeNodeId, VarId>
    where
        P: crate::program::SlotPayload<VarId>,
    {
        self.kept_spaces().clone()
    }

    /// **Whether two nodes' bodies are in different spaces** — the
    /// predicate a door comparing two nodes' geometry asks, from the
    /// recipe: `Some` naming the two spaces, `None` when both are in one
    /// or either builds no body.
    pub fn across_spaces(&self, a: RecipeNodeId, b: RecipeNodeId) -> Option<(VarId, VarId)>
    where
        P: crate::program::SlotPayload<VarId>,
    {
        two_spaces(self.node_space(a), self.node_space(b))
    }

    /// **The two spaces `id`'s reads lie in, if they lie in two** (D10
    /// `[placement.spaces]`): an operator's operands, a measure's two
    /// sites, a placement's shapes, or any operation's reads; and a
    /// mate's `to`, which reads the placement's target (the world, for
    /// a world read). Decided from the recipe, nothing evaluated: the
    /// edit door refuses a node it would write with one
    /// ([`crate::EditError::SpaceMismatch`]), and evaluation refuses a
    /// node a re-target or a load left with one
    /// ([`crate::NodeErrorKind::SpaceMismatch`]).
    pub fn space_fault(&self, id: RecipeNodeId) -> Option<(VarId, VarId)>
    where
        P: crate::program::ProfilePayload,
    {
        SpaceWalk::new(self).fault(self.nodes.get(&id)?)
    }

    /// [`Self::space_fault`] of `node` as it would stand in this
    /// document: what the edit door asks of a node before it writes it.
    pub(crate) fn space_fault_of(&self, node: &Node<P>) -> Option<(VarId, VarId)>
    where
        P: crate::program::ProfilePayload,
    {
        SpaceWalk::new(self).fault(node)
    }

    /// **Every node whose reads lie in two spaces**, in id order, with
    /// the two ([`Self::space_fault`]).
    pub fn space_faults(&self) -> Vec<(RecipeNodeId, VarId, VarId)>
    where
        P: crate::program::ProfilePayload,
    {
        let mut walk = SpaceWalk::new(self);
        self.nodes
            .iter()
            .filter_map(|(&id, node)| walk.fault(node).map(|(a, b)| (id, a, b)))
            .collect()
    }

    /// Number of live nodes, the world aside: every document holds it.
    pub fn len(&self) -> usize {
        self.nodes
            .keys()
            .filter(|&&id| id != RecipeNodeId::WORLD)
            .count()
    }

    /// Whether the document has no live nodes but its world.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// **Every faulty variable leaf of one expression**, in pre-order:
    /// its readers the table cannot answer ([`VarReadFault`]). Both
    /// doors ask it, each of the slot and the payload expressions it
    /// walks, and each decides which arms refuse.
    pub(crate) fn var_read_faults(&self, expr: &Expr) -> Vec<VarReadFault> {
        let mut reads = Vec::new();
        expr.var_reads(&mut reads);
        self.var_read_faults_of(reads)
    }

    /// [`Self::var_read_faults`] of the reads `reads`, each a variable
    /// and the dimension it is read at, in order.
    pub(crate) fn var_read_faults_of(&self, reads: Vec<(VarId, Dimension)>) -> Vec<VarReadFault> {
        reads
            .into_iter()
            .filter_map(|(var, referenced)| match self.vars.get(&var) {
                None if self.mint.has_var(var) => Some(VarReadFault::Dead { var }),
                None => Some(VarReadFault::Unminted { var }),
                Some(held) if held.kind().dimension() != Some(referenced) => {
                    Some(VarReadFault::Kind {
                        var,
                        declared: held.kind(),
                        referenced,
                    })
                }
                Some(_) => None,
            })
            .collect()
    }

    /// **The scope the edit door lowers a name in**: the variable the
    /// document names `name`, and its kind.
    pub(crate) fn lowering_scope(&self, name: &VarName) -> Option<(VarId, crate::VarKind)> {
        let id = self.var_named(name.as_str())?;
        Some((id, self.vars.get(&id)?.kind()))
    }

    /// **The nodes that read `var`**, in document order: one walk over
    /// every node's slot expressions (a profile's program arguments
    /// among them), the numbers of the line a revolve turns about and
    /// its payload expressions ([`Self::node_exprs`]), a reader of a
    /// defined variable reading what its definition reads.
    /// A node's expressions alone: what can move a node's result, its
    /// operand rows and the operations it reads included, is
    /// [`Self::free_reads`].
    pub fn var_readers(&self, var: VarId) -> Vec<RecipeNodeId>
    where
        P: crate::program::ProfilePayload,
    {
        let through = self.reached_through_definitions(var);
        self.nodes
            .iter()
            .filter(|(_, node)| {
                self.node_exprs(node)
                    .iter()
                    .any(|&read| through.contains(read))
            })
            .map(|(&id, _)| id)
            .collect()
    }

    /// **The first slot that reads `var`**, in document order, and its
    /// node: what an unnamed variable is said by. It looks where
    /// [`Self::slots`] does, so at no operand's slot.
    pub fn first_reader(&self, var: VarId) -> Option<(RecipeNodeId, crate::SlotId)>
    where
        P: crate::program::ProfilePayload,
    {
        let readers = self.kept.first_readers.get_or_init(|| {
            crate::kept::derived();
            let mut first = BTreeMap::new();
            for (&id, node) in self.nodes.iter() {
                for (slot, &read) in self.slot_rows(node) {
                    first.entry(read).or_insert((id, slot));
                }
            }
            first
        });
        readers.get(&var).copied()
    }

    /// **The variables whose definition reads `var`**, directly, in
    /// declaration order.
    pub fn var_definers(&self, var: VarId) -> Vec<VarId> {
        let edges = self.definition_edges();
        edges
            .position
            .get(&var)
            .map(|&at| edges.definers[at].iter().map(|&d| edges.ids[d]).collect())
            .unwrap_or_default()
    }

    /// `var` and every variable whose definition reads it, directly or
    /// through other definitions.
    fn reached_through_definitions(&self, var: VarId) -> BTreeSet<VarId> {
        let edges = self.definition_edges();
        let mut reached = BTreeSet::from([var]);
        let mut frontier: Vec<usize> = edges.position.get(&var).copied().into_iter().collect();
        while let Some(at) = frontier.pop() {
            for &definer in &edges.definers[at] {
                if reached.insert(edges.ids[definer]) {
                    frontier.push(definer);
                }
            }
        }
        reached
    }

    /// The variables `var`'s definition reads, directly; none for a
    /// free variable.
    pub fn definition_reads(&self, var: VarId) -> Vec<VarId> {
        let mut reads = Vec::new();
        match self.vars.get(&var).map(Var::def) {
            Some(VarDef::Defined(expr)) => expr.var_reads(&mut reads),
            Some(VarDef::Index(index)) => {
                index.count.var_reads(&mut reads);
                reads.extend(index.after().map(|before| (before, Dimension::Count)));
            }
            Some(VarDef::Select(select)) => {
                return core::iter::once(select.body.read)
                    .chain(select.body.at.iter().map(|at| at.count))
                    .collect();
            }
            Some(VarDef::Pick(pick)) => return vec![pick.placement],
            Some(VarDef::Source(body)) => {
                return core::iter::once(body.read)
                    .chain(body.at.iter().map(|at| at.count))
                    .collect();
            }
            Some(VarDef::Pose(def)) => {
                let mut out: Vec<VarId> = def.reads().into_iter().map(|(_, &r, _, _)| r).collect();
                out.extend(def.scalars().into_iter().map(|(_, &s)| s));
                return out;
            }
            // A line along a piece reads the piece, which is no variable.
            Some(VarDef::Pose2(def)) => {
                return def.scalars().into_iter().map(|(_, &s)| s).collect();
            }
            Some(VarDef::Free(_) | VarDef::Output { .. }) | None => {}
        }
        reads.into_iter().map(|(read, _)| read).collect()
    }

    /// **The graph of definitions**, built in one pass over the
    /// variables and indexed by declaration position: every walk over
    /// definitions reads it, so each is linear in the variables and
    /// their reads.
    fn definition_edges(&self) -> DefinitionEdges {
        let ids = self.var_ids();
        let position: BTreeMap<VarId, usize> =
            ids.iter().enumerate().map(|(at, &id)| (id, at)).collect();
        let mut reads = vec![Vec::new(); ids.len()];
        let mut definers = vec![Vec::new(); ids.len()];
        let mut any = false;
        for (at, read_by) in reads.iter_mut().enumerate() {
            // A pose definition is ordered by what it reads as a defined
            // variable is: its reads and its scalars, so a walk in
            // definition order (`observed`, the bindings) meets each
            // after everything it reads.
            // A source is ordered by the body it reads, so a source cycle
            // is a definition cycle (VR3).
            if !matches!(
                self.vars.get(&ids[at]).map(Var::def),
                Some(
                    VarDef::Defined(_)
                        | VarDef::Pose(_)
                        | VarDef::Pose2(_)
                        | VarDef::Index(_)
                        | VarDef::Source(_)
                )
            ) {
                continue;
            }
            let mut held: Vec<usize> = self
                .definition_reads(ids[at])
                .into_iter()
                .filter_map(|read| position.get(&read).copied())
                .collect();
            held.sort_unstable();
            held.dedup();
            for &read in &held {
                definers[read].push(at);
            }
            any |= !held.is_empty();
            *read_by = held;
        }
        DefinitionEdges {
            ids,
            position,
            reads,
            definers,
            any,
        }
    }

    /// **Whether `var` is a typed value**: an anonymous free variable,
    /// what a value written at a slot lowers to. A value gesture or a
    /// re-notation on a slot reading one moves it in place, keeping its
    /// identity and its distribution (INTENT-LITERALS Q6).
    #[must_use]
    pub fn is_typed_value(&self, var: VarId) -> bool {
        !self.var_names.contains_key(&var) && self.free(var).is_some()
    }

    /// **How many readers each variable has** (VR2): one per read site
    /// reading it — each slot holding it (a measure's value
    /// leaves and an assertion's bound among them, VR4), each operand
    /// reading it, each definition reading it, however often that one
    /// definition reads it, and the product slot. The one census of
    /// readers: the VR7 sweep ([`Self::unread_anonymous_vars`]), the
    /// share check ([`Self::shared_unnamed_vars`]) and [`Self::unused`]
    /// all ask it.
    pub fn reader_counts(&self) -> BTreeMap<VarId, usize>
    where
        P: crate::program::ProfilePayload,
    {
        self.count_readers(|_| {})
    }

    /// [`Self::reader_counts`], each read site handed to `seen` as it is
    /// counted.
    fn count_readers(&self, mut seen: impl FnMut(&ReadSite)) -> BTreeMap<VarId, usize>
    where
        P: crate::program::ProfilePayload,
    {
        let mut readers: BTreeMap<VarId, usize> = BTreeMap::new();
        for site in self.read_sites() {
            *readers.entry(site.read()).or_default() += 1;
            seen(&site);
        }
        readers
    }

    /// **Whether anything reads `var`** ([`Self::reader_counts`]).
    #[must_use]
    pub fn is_read(&self, var: VarId) -> bool
    where
        P: crate::program::ProfilePayload,
    {
        self.read_sites().any(|site| site.read() == var)
    }

    /// **Whether nothing but the product slot reads `var`**: what a door
    /// that replaces the product, or moves the body it reads, may delete
    /// or move without stranding another reader.
    #[must_use]
    pub fn read_by_nothing_but_the_product(&self, var: VarId) -> bool
    where
        P: crate::program::ProfilePayload,
    {
        self.read_sites()
            .all(|site| site.read() != var || matches!(site, ReadSite::Product { .. }))
    }

    /// **The one slot reading `var`**: the node and the slot whose
    /// expression reads it, where nothing else of the document does.
    /// A number of a line of a profile is a slot of the one node reading
    /// the line ([`Self::slots`]). `None` where two seats read it, or its
    /// one reader is an operand row, another definition or the product.
    #[must_use]
    pub fn the_slot_reading(&self, var: VarId) -> Option<(RecipeNodeId, crate::SlotId)>
    where
        P: crate::program::ProfilePayload,
    {
        let only = |var: VarId| {
            let mut sites = self.read_sites().filter(|site| site.read() == var);
            sites.next().filter(|_| sites.next().is_none())
        };
        let node = match only(var)? {
            ReadSite::Node {
                node, seat: None, ..
            } => node,
            ReadSite::Definition { var: line, .. }
                if self.vars.get(&line)?.def().pose2().is_some() =>
            {
                match only(line)? {
                    ReadSite::Node { node, .. } => node,
                    ReadSite::Definition { .. } | ReadSite::Product { .. } => return None,
                }
            }
            ReadSite::Node { .. } | ReadSite::Definition { .. } | ReadSite::Product { .. } => {
                return None;
            }
        };
        let slot = self
            .slots(node)
            .into_iter()
            .find(|&slot| self.slot(node, slot) == Some(var))?;
        Some((node, slot))
    }

    /// **Every read of a variable the document holds, and the seat
    /// reading it**: the one enumeration of readers, in [`Readers::ALL`]'s
    /// order — the nodes in id order, then the definitions in
    /// declaration order, then the product slot.
    pub(crate) fn read_sites(&self) -> impl Iterator<Item = ReadSite> + '_
    where
        P: crate::program::ProfilePayload,
    {
        Readers::ALL
            .into_iter()
            .flat_map(move |readers| self.reads_in(readers))
    }

    /// The reads ONE kind of reader holds. Exhaustive with no wildcard
    /// arm, which is what makes [`Readers`] the enumeration.
    fn reads_in(&self, readers: Readers) -> Box<dyn Iterator<Item = ReadSite> + '_>
    where
        P: crate::program::ProfilePayload,
    {
        match readers {
            Readers::Nodes => Box::new(self.nodes.iter().flat_map(|(&node, held)| {
                let slots = held.own_exprs().into_iter().map(|&read| (None, read));
                let operands = held
                    .operand_rows()
                    .into_iter()
                    .map(|(seat, read)| (Some(seat), read));
                slots
                    .chain(operands)
                    .map(move |(seat, read)| ReadSite::Node { node, seat, read })
                    .collect::<Vec<_>>()
            })),
            Readers::Definitions => {
                let own = self.own_source_selections();
                Box::new(
                    self.vars
                        .keys()
                        .copied()
                        .filter(move |var| !own.contains(var))
                        .flat_map(|var| {
                            self.definition_reads(var)
                                .into_iter()
                                .collect::<BTreeSet<_>>()
                                .into_iter()
                                .map(move |read| ReadSite::Definition { var, read })
                        }),
                )
            }
            Readers::Product => Box::new(
                self.product
                    .into_iter()
                    .map(|read| ReadSite::Product { read }),
            ),
        }
    }

    /// **The selections in a source that only that source's placements'
    /// own `on` sides read** — a copy's mate side selecting its source
    /// (`bracket.top`, VARIABLES VR2 and VR4). Each is part of the
    /// placement's reading of its source, not a reader of its own, so an
    /// anonymous source stays its one placement's own. Read at any other
    /// seat — another node, the placement's own `to` side — it is a
    /// reader. One pass over every seat, each selection it reaches given
    /// its verdict there: a selection is exempt where every seat reaching
    /// it is an own `on` side, and at least one does.
    fn own_source_selections(&self) -> BTreeSet<VarId>
    where
        P: crate::program::ProfilePayload,
    {
        let mut verdict: BTreeMap<VarId, bool> = BTreeMap::new();
        for (&id, node) in self.nodes.iter() {
            let copied = self.copied_read(id);
            for (seat, read) in node.operand_rows() {
                let on_side = matches!(
                    seat,
                    crate::OperandSlot::Side {
                        side: crate::mate::MateSide::On,
                        ..
                    }
                );
                for var in crate::edit::seat_selections(self, read) {
                    let Some(select) = self.selection(var) else {
                        continue;
                    };
                    let own = on_side
                        && self.source(select.body.read).is_some()
                        && copied == Some(select.body.read);
                    let held = verdict.entry(var).or_insert(true);
                    *held = *held && own;
                }
            }
        }
        verdict
            .into_iter()
            .filter_map(|(var, own)| own.then_some(var))
            .collect()
    }

    /// **The unnamed variables more than one reader reads**, in id
    /// order: what no door admits (VR2, VR7) and the load door refuses
    /// (VR9). An output is not among them: it is read by its readers
    /// and named by its operation and port.
    pub fn shared_unnamed_vars(&self) -> Vec<VarId>
    where
        P: crate::program::ProfilePayload,
    {
        let readers = self.reader_counts();
        self.vars
            .iter()
            .filter(|(id, var)| {
                !self.var_names.contains_key(id)
                    && var.def().output().is_none()
                    && readers.get(id).is_some_and(|&n| n > 1)
            })
            .map(|(&id, _)| id)
            .collect()
    }

    /// **What the person made and nothing uses** (D10 `[operations]`
    /// "The product"), read off the recipe alone. A use is a read (a
    /// slot, an operand, a definition or the product slot reading it,
    /// [`Self::reader_counts`]), and being what an assertion states is
    /// a read of its slot.
    /// Reported are the tips: each operation with outputs none of which
    /// is used, in id order, and then each named variable nothing uses
    /// and no reported operation defines, in id order. What a tip reads
    /// is used by it, so deleting a tip surfaces the next. An unnamed
    /// variable is a byproduct and never reported, and so is the world.
    pub fn unused(&self) -> Unused
    where
        P: crate::program::ProfilePayload,
    {
        let readers = self.reader_counts();
        // The world is exempt, named or not: one rule both passes read.
        let used = |var: &VarId| *var == VarId::WORLD || readers.contains_key(var);
        let mut defines: BTreeMap<RecipeNodeId, Vec<VarId>> = BTreeMap::new();
        for (&var, held) in self.vars.iter() {
            if let Some((node, _)) = held.def().output() {
                defines.entry(node).or_default().push(var);
            }
        }
        let operations: Vec<RecipeNodeId> = defines
            .iter()
            .filter(|(_, outputs)| !outputs.iter().any(used))
            .map(|(&node, _)| node)
            .collect();
        let vars = self
            .var_names
            .keys()
            .filter(|var| !used(var))
            .filter(|var| {
                self.defined_by(**var)
                    .is_none_or(|(node, _)| operations.binary_search(&node).is_err())
            })
            .copied()
            .collect();
        Unused { operations, vars }
    }

    /// **The anonymous variables [`Node::written`] would not reproduce**:
    /// one its one reader's formula reads more than once, which a
    /// written re-insert splits into one per read, and a count read by
    /// a definition, which written there reads back as the integer
    /// constant.
    /// Rebuilding a document by re-inserting its nodes as written is
    /// the document only where this is empty and no anonymous variable
    /// was value-edited after its insert (whose mint read the old
    /// value); the last is the caller's to check, by the ids.
    ///
    /// [`Node::written`]: crate::Node::written
    pub fn written_would_not_reproduce(&self) -> Vec<VarId>
    where
        P: crate::program::ProfilePayload,
    {
        let mut reads: BTreeMap<VarId, usize> = BTreeMap::new();
        for node in self.nodes.values() {
            for &var in node.own_exprs() {
                *reads.entry(var).or_default() += 1;
            }
        }
        let mut defining = std::collections::BTreeSet::new();
        for held in self.vars.values() {
            match held.def() {
                crate::VarDef::Defined(defined) => {
                    let mut read = Vec::new();
                    defined.var_reads(&mut read);
                    for (var, _) in read {
                        *reads.entry(var).or_default() += 1;
                        defining.insert(var);
                    }
                }
                // A pose's and a line's numbers are written in place as a
                // slot's are.
                crate::VarDef::Pose(def) => {
                    for (_, &var) in def.scalars() {
                        *reads.entry(var).or_default() += 1;
                    }
                }
                crate::VarDef::Pose2(def) => {
                    for (_, &var) in def.scalars() {
                        *reads.entry(var).or_default() += 1;
                    }
                }
                _ => {}
            }
        }
        self.vars
            .keys()
            .copied()
            .filter(|var| !self.var_names.contains_key(var))
            .filter(|var| {
                reads.get(var).copied().unwrap_or(0) > 1
                    || (defining.contains(var)
                        && matches!(self.free(*var), Some(FreeVar::Count { .. })))
            })
            .collect()
    }

    /// **The anonymous variables nothing live reads** (VR7), in the
    /// order a cascading removal reports them: an unnamed variable with
    /// no reader ([`Self::reader_counts`]) goes, and so, round by round,
    /// does one whose only readers were definitions of variables that
    /// went. An output is not among them: it lives exactly as long as
    /// its node. Each round is in declaration order, so a defined
    /// variable comes before the variables only its definition read.
    pub(crate) fn unread_anonymous_vars(&self) -> Vec<VarId>
    where
        P: crate::program::ProfilePayload,
    {
        // One census gives the counts and what each definition holds, so
        // a definition that goes releases exactly the reads it counted.
        let mut held: BTreeMap<VarId, Vec<VarId>> = BTreeMap::new();
        let mut readers = self.count_readers(|site| {
            if let ReadSite::Definition { var, read } = *site {
                held.entry(var).or_default().push(read);
            }
        });
        let unheld = |id: &VarId| {
            !self.var_names.contains_key(id)
                && self
                    .vars
                    .get(id)
                    .is_some_and(|var| var.def().output().is_none())
        };
        let ids = self.var_ids();
        let position: BTreeMap<VarId, usize> =
            ids.iter().enumerate().map(|(at, &id)| (id, at)).collect();
        let mut round: Vec<VarId> = ids
            .into_iter()
            .filter(|id| !readers.contains_key(id) && unheld(id))
            .collect();
        let mut removed = Vec::new();
        while !round.is_empty() {
            let mut next = Vec::new();
            for &read in round.iter().filter_map(|id| held.get(id)).flatten() {
                if let Some(count) = readers.get_mut(&read) {
                    *count -= 1;
                    if *count == 0 && unheld(&read) {
                        next.push(read);
                    }
                }
            }
            next.sort_unstable_by_key(|id| position.get(id).copied());
            removed.append(&mut round);
            round = next;
        }
        removed
    }

    /// **The order definitions evaluate in**: every variable, each
    /// after the variables its definition reads, ties broken by
    /// declaration order — so a document with no definition lists
    /// [`Self::var_ids`]. A variable on a definition cycle, or
    /// reading one, which no door admits, comes last, in declaration
    /// order. Kahn's algorithm over [`Self::definition_edges`], the
    /// earliest-declared ready variable first.
    pub fn definition_order(&self) -> Vec<VarId> {
        self.ordered().0
    }

    /// **The observed variables** (D10): every [`Node::Measure`]'s
    /// output — a function of the built geometry — and every definition
    /// reading one, directly or through another definition, a pose
    /// definition's included. Only an
    /// assertion reads one ([`crate::EditError::ConstructionReadsObserved`]).
    pub fn observed(&self) -> std::collections::BTreeSet<VarId> {
        let mut observed: std::collections::BTreeSet<VarId> = self
            .vars
            .keys()
            .copied()
            .filter(|&id| self.measured_output(id))
            .collect();
        if observed.is_empty() {
            return observed;
        }
        for id in self.definition_order() {
            // A pose definition is a definition too: a standoff by a
            // measured length is as observed as the length.
            if !matches!(
                self.vars.get(&id).map(Var::def),
                Some(VarDef::Defined(_) | VarDef::Pose(_) | VarDef::Pose2(_))
            ) {
                continue;
            }
            if self
                .definition_reads(id)
                .iter()
                .any(|read| observed.contains(read))
            {
                observed.insert(id);
            }
        }
        observed
    }

    /// **The first slot of `node` reading an observed variable**
    /// (`observed`, [`Self::observed`]), with the variable, when `node`
    /// is a construction: every node but an assertion, which is the one
    /// reader of a measured value (D10). `None` otherwise.
    pub(crate) fn observed_read(
        &self,
        observed: &std::collections::BTreeSet<VarId>,
        node: &Node<P>,
    ) -> Option<(crate::SlotId, VarId)>
    where
        P: crate::program::ProfilePayload,
    {
        if observed.is_empty() || matches!(node, Node::Assertion(_)) {
            return None;
        }
        self.slot_rows(node)
            .into_iter()
            .find(|(_, var)| observed.contains(var))
            .map(|(slot, &var)| (slot, var))
            .or_else(|| {
                // An operand reads an observed variable through a pose
                // definition that reads one.
                node.operand_rows()
                    .into_iter()
                    .find(|(_, var)| observed.contains(var))
                    .map(|(slot, var)| (crate::SlotId::Operand(slot), var))
            })
    }

    /// **The first construction in this document reading an observed
    /// variable** ([`Self::observed_read`]), in node order: the node,
    /// the slot and the variable. `None` for a document in which only
    /// assertions read measured values.
    pub(crate) fn observed_read_fault(&self) -> Option<(RecipeNodeId, crate::SlotId, VarId)>
    where
        P: crate::program::ProfilePayload,
    {
        let observed = self.observed();
        if observed.is_empty() {
            return None;
        }
        self.nodes.iter().find_map(|(&id, node)| {
            self.observed_read(&observed, node)
                .map(|(slot, var)| (id, slot, var))
        })
    }

    /// **The measures' outputs `var` reads**, through definitions: `var`
    /// itself when it is one, else every one its definition's closure
    /// reads, each once, in first-read order. Empty for a variable that
    /// is not observed ([`Self::observed`]).
    pub fn observed_outputs(&self, var: VarId) -> Vec<VarId> {
        let mut out = Vec::new();
        let mut seen = std::collections::BTreeSet::new();
        let mut stack = vec![var];
        while let Some(at) = stack.pop() {
            if !seen.insert(at) {
                continue;
            }
            let Some(held) = self.vars.get(&at) else {
                continue;
            };
            if held.def().output().is_some() {
                if self.measured_output(at) {
                    out.push(at);
                }
                continue;
            }
            if let Some(expr) = held.def().defined() {
                let mut reads = Vec::new();
                expr.var_reads(&mut reads);
                stack.extend(reads.into_iter().rev().map(|(read, _)| read));
            }
        }
        out
    }

    /// Whether `var` is a [`Node::Measure`]'s output: the one kind of
    /// output that is observed.
    fn measured_output(&self, var: VarId) -> bool {
        self.operation_of(var)
            .is_some_and(|node| matches!(self.nodes.get(&node), Some(Node::Measure { .. })))
    }

    /// [`Self::definition_order`], and how many of its variables
    /// Kahn's algorithm placed: the rest are on a cycle or read one.
    fn ordered(&self) -> (Vec<VarId>, usize) {
        crate::kept::derived();
        let edges = self.definition_edges();
        if !edges.any {
            let placed = edges.ids.len();
            return (edges.ids, placed);
        }
        let mut waiting: Vec<usize> = edges.reads.iter().map(Vec::len).collect();
        let mut ready: std::collections::BinaryHeap<std::cmp::Reverse<usize>> = (0..waiting.len())
            .filter(|&at| waiting[at] == 0)
            .map(std::cmp::Reverse)
            .collect();
        let mut placed = vec![false; waiting.len()];
        let mut order = Vec::with_capacity(waiting.len());
        while let Some(std::cmp::Reverse(at)) = ready.pop() {
            order.push(edges.ids[at]);
            placed[at] = true;
            for &definer in &edges.definers[at] {
                waiting[definer] -= 1;
                if waiting[definer] == 0 {
                    ready.push(std::cmp::Reverse(definer));
                }
            }
        }
        let ordered = order.len();
        order.extend(
            edges
                .ids
                .iter()
                .zip(&placed)
                .filter(|(_, placed)| !**placed)
                .map(|(&id, _)| id),
        );
        (order, ordered)
    }

    /// **The definition cycle through `var`**, if its definition reads
    /// it back: the variables from `var` on, each one's definition
    /// reading the next and the last one's reading `var`. The first in
    /// depth-first read order.
    pub(crate) fn definition_cycle(&self, var: VarId) -> Option<Vec<VarId>> {
        // Depth-first over definitions, with the path held: a variable
        // seen before on any branch reaches no cycle through `var` it
        // did not reach the first time.
        fn walk<P>(
            doc: &Doc<P>,
            at: VarId,
            target: VarId,
            path: &mut Vec<VarId>,
            seen: &mut BTreeSet<VarId>,
        ) -> bool {
            for read in doc.definition_reads(at) {
                if read == target {
                    return true;
                }
                if seen.insert(read) {
                    path.push(read);
                    if walk(doc, read, target, path, seen) {
                        return true;
                    }
                    path.pop();
                }
            }
            false
        }
        let mut path = vec![var];
        let mut seen = BTreeSet::from([var]);
        walk(self, var, var, &mut path, &mut seen).then_some(path)
    }

    /// **Each variable's expansion size**, over `order`, the document's
    /// [`Self::definition_order`]: the expression nodes a coincidence
    /// token writes for a reader of it, its definition expanded through
    /// the definitions it reads. A free variable is one leaf.
    /// Saturating at one past [`crate::edit::DEFINITION_NODE_BOUND`].
    fn expansion_nodes(&self, order: &[VarId]) -> BTreeMap<VarId, usize> {
        let cap = crate::edit::DEFINITION_NODE_BOUND + 1;
        let mut sizes: BTreeMap<VarId, usize> = BTreeMap::new();
        for &id in order {
            let size = match self.vars.get(&id).and_then(|v| v.def().defined()) {
                None => 1,
                Some(expr) => expanded_size(expr, &sizes, cap),
            };
            sizes.insert(id, size);
        }
        sizes
    }

    /// **The first expansion fault, in declaration order**: a variable
    /// on a definition cycle, else a variable whose expansion outgrows
    /// [`crate::edit::DEFINITION_NODE_BOUND`]. The ONE search the edit
    /// door and the load walk ask, so one document names one variable
    /// at both.
    pub(crate) fn expansion_fault(&self) -> Option<ExpansionFault> {
        let (order, placed) = self.ordered();
        // Kahn's remainder holds every variable on a cycle (and those
        // reading one); the first of it, in declaration order, that
        // reads itself back is the one named.
        let cyclic = order[placed..]
            .iter()
            .find_map(|&id| Some((id, self.definition_cycle(id)?)));
        if let Some((var, through)) = cyclic {
            return Some(ExpansionFault::Cycle { var, through });
        }
        let sizes = self.expansion_nodes(&order);
        self.vars.keys().find_map(|id| {
            let nodes = *sizes.get(id)?;
            (nodes > crate::edit::DEFINITION_NODE_BOUND)
                .then_some(ExpansionFault::TooLarge { var: *id, nodes })
        })
    }

    /// **The stored expression `formula` lowers to** against this
    /// document's names ([`crate::Formula::lower`]) — what the edit door
    /// writes, for a caller that evaluates an authored formula against
    /// this document without storing it.
    ///
    /// # Errors
    ///
    /// The first name the document does not hold at the kind it is
    /// read at ([`crate::NameFault`]).
    pub fn lowered(&self, formula: &crate::Formula) -> Result<Expr, crate::LowerFault> {
        formula.lower(&|name| self.lowering_scope(name))
    }

    /// **Whether `a` and `b` lower alike** (VR8): expanded through
    /// definitions to free ids and constants, the two read the same
    /// variables the same way, so they are already the same and sharing
    /// one would change nothing.
    #[must_use]
    pub fn lower_alike(&self, a: VarId, b: VarId) -> bool {
        let defs = crate::param_source::definitions_of(self);
        crate::param_source::var_spelling(&defs, a) == crate::param_source::var_spelling(&defs, b)
    }

    /// **Whether `var` lowers to a constant** (VR8): expanded through
    /// definitions it reads no free variable, as a lone `0` or `turn/4`
    /// does. A constant is not a value anyone offers or is offered.
    #[must_use]
    pub fn lowers_to_constant(&self, var: VarId) -> bool {
        crate::param_source::lowers_to_constant(&crate::param_source::definitions_of(self), var)
    }

    /// **`formula` with its names read by id**: every name replaced by
    /// a reader of the variable this document names so, its written
    /// quantities kept — the formula a slot's [`Self::slot_expansion`]
    /// is compared against, and the one a caller evaluates against this
    /// document without storing it.
    ///
    /// # Errors
    ///
    /// The first name, in pre-order, the document does not hold at the
    /// kind it is read at, or fresh-table read ([`crate::LowerFault`]).
    pub fn resolve(&self, formula: &crate::Formula) -> Result<crate::Formula, crate::LowerFault> {
        let scope = |name: &VarName| self.lowering_scope(name);
        match formula.unresolved(&scope, &[]) {
            Some(fault) => Err(fault),
            None => Ok(formula.lower_held(&scope)),
        }
    }

    /// **The text of `expr`**, as written: its readers of a named
    /// variable written by the names this document holds, each reader
    /// of an anonymous one by what it holds ([`Self::written`]) — a
    /// written value in its unit (`5 mm`), a definition expanded — and
    /// a reader of a variable the document does not hold by its full id
    /// ([`crate::unparse`]). An anonymous variable has one reader
    /// (VR2), so the text set back where it was read re-mints it for
    /// that reader alone: no share is split, and a shared variable is
    /// written by its name.
    pub fn unparse<L: crate::expr::LeafSet>(&self, expr: &crate::expr::ExprTree<L>) -> String {
        crate::expr::unparse(&self.written_formula(&expr.to_formula()), &|id| {
            self.var_names.get(&id)
        })
    }

    /// The variables, by id.
    pub fn vars(&self) -> &BTreeMap<VarId, Var> {
        &self.vars
    }

    /// The variable `id`, if live.
    pub fn var(&self, id: VarId) -> Option<&Var> {
        self.vars.get(&id)
    }

    /// **The operation `var` is an output of**, and its port: `None`
    /// for a variable this document does not hold, or one no operation
    /// defines.
    pub fn defined_by(&self, var: VarId) -> Option<(RecipeNodeId, u8)> {
        self.vars.get(&var)?.def().output()
    }

    /// **The operation `var` is an output of** ([`Self::defined_by`]
    /// without the port).
    /// A pick ([`VarDef::Pick`]) is its placement's piece, so the
    /// operation it depends on is the placement's; a source
    /// ([`VarDef::Source`]) reads its body, so it depends on the body's.
    pub fn operation_of(&self, var: VarId) -> Option<RecipeNodeId> {
        let mut at = var;
        let mut seen = BTreeSet::new();
        while seen.insert(at) {
            if let Some((copy, _)) = self.pick_path(at) {
                at = copy;
            } else if self.source(at).is_some() {
                at = self.source_root(at)?;
            } else {
                return self.defined_by(at).map(|(node, _)| node);
            }
        }
        None
    }

    /// **The body read the source `var` is defined by**, if it is one
    /// ([`VarDef::Source`]).
    pub fn source(&self, var: VarId) -> Option<&crate::BodyRead<VarId>> {
        self.vars.get(&var)?.def().source()
    }

    /// **The sources a read passes through**, each with its definition, in
    /// read order: `var` where it is a source, then each source its
    /// definition reads, down to the first read that is no source (`spare
    /// = bracket`, `bracket = B` gives `[spare, bracket]`). The one walk
    /// down sources; every other answers from it. A source cycle is a
    /// definition cycle (VR3), which the edit door and the load refuse;
    /// the walk still ends where a source would repeat.
    pub fn source_steps(&self, var: VarId) -> Vec<(VarId, &crate::BodyRead<VarId>)> {
        let mut steps: Vec<(VarId, &crate::BodyRead<VarId>)> = Vec::new();
        let mut at = var;
        while let Some(body) = self.source(at) {
            if steps.iter().any(|&(seen, _)| seen == at) {
                break;
            }
            steps.push((at, body));
            at = body.read;
        }
        steps
    }

    /// **The first read below `var`'s sources that is no source**: `var`
    /// itself where it is none. `None` only where the walk repeats
    /// ([`Self::source_steps`]).
    pub fn source_root(&self, var: VarId) -> Option<VarId> {
        match self.source_steps(var).last() {
            None => Some(var),
            Some(&(_, body)) => (self.source(body.read).is_none()).then_some(body.read),
        }
    }

    /// **What a read reaches through sources**: `var` itself where it is
    /// no source, else the body read the source reads, down every plain
    /// read of a further source (`spare = bracket`, `bracket = B` reaches
    /// `B`). A member read of a source stops there: it is that family's
    /// member ([`Self::source_steps`]).
    pub fn through_sources(&self, var: VarId) -> crate::BodyRead<VarId> {
        self.source_holder(var)
            .map_or_else(|| crate::BodyRead::plain(var), Clone::clone)
    }

    /// **The definition that holds what the source `var` reads**: the
    /// first member read down its sources, or the last source's definition,
    /// which reads a body that is no source ([`Self::source_steps`]). `None`
    /// where `var` is no source.
    pub fn source_holder(&self, var: VarId) -> Option<&crate::BodyRead<VarId>> {
        let steps = self.source_steps(var);
        steps
            .iter()
            .find(|(_, body)| body.is_indexed())
            .or_else(|| steps.last())
            .map(|&(_, body)| body)
    }

    /// **The body a selection's names are read in, through sources**: a
    /// member read as written, a plain read as [`Self::through_sources`]
    /// answers, so a mate's side selecting a source (`bracket.top`) reads
    /// the body the source reads.
    pub fn selected_body(&self, select: &crate::var::Select) -> crate::BodyRead<VarId> {
        match select.body.is_indexed() {
            true => select.body.clone(),
            false => self.through_sources(select.body.read),
        }
    }

    /// **The sources whose definitions read `var` directly**, in id
    /// order: what re-pointing the placements of `var`'s body redefines.
    pub fn sources_of(&self, var: VarId) -> Vec<VarId> {
        self.vars
            .iter()
            .filter(|(_, held)| held.def().source().is_some_and(|body| body.read == var))
            .map(|(&id, _)| id)
            .collect()
    }

    /// **The pick `var` is defined by**, if it is one.
    pub fn pick(&self, var: VarId) -> Option<&crate::var::Pick> {
        self.vars.get(&var)?.def().pick()
    }

    /// **The copy a pick reaches into, and the path it reaches by**: a
    /// pick of a pick reads the inner piece's piece, so its path is the
    /// inner pick's then its own, down to the copy no pick defines. The
    /// one composition every reader of a pick walks, what a pick reads
    /// ([`Self::read_ports`]) among them. `None` where `var` is no pick;
    /// a chain of picks that repeats
    /// (which no door writes) ends at the repeat.
    #[must_use]
    pub fn pick_path(&self, var: VarId) -> Option<(VarId, Vec<VarId>)> {
        self.pick(var)?;
        let mut path = Vec::new();
        let mut at = var;
        let mut seen = BTreeSet::new();
        while seen.insert(at)
            && let Some(pick) = self.pick(at)
        {
            path.splice(0..0, pick.of.iter().copied());
            at = pick.placement;
        }
        Some((at, path))
    }

    /// **The selection `var` is defined by**, if it is one.
    pub fn selection(&self, var: VarId) -> Option<&crate::var::Select> {
        self.vars.get(&var)?.def().select()
    }

    /// **Rewrites the names of the selections of `body` through `map`**,
    /// all at once, returning how many it rewrote: `map` answers the
    /// name a selection now holds, or `None` to leave it. Each selection
    /// rewritten returns to its kind's stored form
    /// ([`crate::var::Select::canonical`]), so a rewrite onto an
    /// already-selected entity shrinks the set by one; a singleton keeps
    /// its one name. `Rebind`'s reach into the selections (N5's one
    /// repair, addressed by body and name).
    pub(crate) fn rewrite_selection_names(
        &mut self,
        body: VarId,
        map: &mut dyn FnMut(&StableName) -> Option<StableName>,
    ) -> usize {
        let mut hits = 0usize;
        for var in self.vars_mut().values_mut() {
            let kind = var.kind();
            let Some(select) = var.select_mut() else {
                continue;
            };
            if select.body.read != body {
                continue;
            }
            let mut here = 0usize;
            for name in &mut select.names {
                if let Some(next) = map(name) {
                    *name = next;
                    here += 1;
                }
            }
            if here > 0 {
                select.names =
                    crate::var::Select::canonical(kind, core::mem::take(&mut select.names));
                hits += here;
            }
        }
        hits
    }

    /// **The operation an operand reading `var` depends on**: the one
    /// `var` is an output of, or for a selection the one its body is.
    /// `None` for a read this document does not resolve.
    pub fn read_operation(&self, var: VarId) -> Option<RecipeNodeId> {
        match self.selection(var) {
            Some(select) => self.operation_of(select.body.read),
            None => self.operation_of(var),
        }
    }

    /// **A selection's body read as it was written, over `read`**: a
    /// member read's counts each the formula it was written as
    /// ([`Self::written`]), of the index that it was of, so a selection
    /// authored afresh over another read of its body reads the same
    /// member.
    pub(crate) fn written_body(
        &self,
        body: &crate::BodyRead<VarId>,
        read: crate::Operand,
    ) -> crate::BodyRead<crate::Formula> {
        crate::BodyRead::keyed(
            read,
            body.at
                .iter()
                .map(|at| crate::KeyCount {
                    of: Some(at.of),
                    count: self.written(&crate::Expr::var(at.count, Dimension::Count)),
                })
                .collect(),
        )
    }

    /// **A read as it was written**: an anonymous selection as the
    /// selection it is, an anonymous pose as its definition, an anonymous
    /// source as the read it is, each read within written the same way
    /// and each scalar as the formula it was written as; any other read
    /// by id.
    pub fn written_operand(&self, var: VarId) -> crate::Operand {
        if self.var_names.contains_key(&var) {
            return crate::Operand::Var(var);
        }
        match self.vars.get(&var).map(Var::def) {
            Some(VarDef::Select(select)) => crate::Operand::select(
                self.written_body(&select.body, crate::Operand::Var(select.body.read)),
                select.names.clone(),
            ),
            Some(VarDef::Pose(def)) => {
                let written = def.try_map(
                    &mut |_, &read| Ok::<_, core::convert::Infallible>(self.written_operand(read)),
                    &mut |slot, &scalar| {
                        Ok(crate::Formula::from(
                            self.written(&crate::Expr::var(scalar, slot.dimension())),
                        ))
                    },
                );
                let Ok(written) = written;
                crate::Operand::Pose(Box::new(written))
            }
            Some(VarDef::Pose2(def)) => {
                let written = def.try_map(&mut |at, &scalar| {
                    Ok::<_, core::convert::Infallible>(crate::Formula::from(
                        self.written(&crate::Expr::var(scalar, at.dimension())),
                    ))
                });
                let Ok(written) = written;
                crate::Operand::Pose2(Box::new(written))
            }
            // An anonymous source is its placement's own, written in place
            // as a selection is: its read as written, a further source in
            // place too where it is anonymous. A chain that repeats (which
            // no door writes) is written by id, so the walk ends.
            Some(VarDef::Source(body)) if self.source_root(var).is_some() => {
                crate::Operand::source(self.written_body(body, self.written_operand(body.read)))
            }
            _ => crate::Operand::Var(var),
        }
    }

    /// **The spaces `node` reads**, each as the slot reading it and the
    /// node defining the space: a `new_space()`, the construction whose
    /// own space it is, or the world ([`RecipeNodeId::WORLD`]). A space
    /// read reaches no operation ([`Self::read_ports`]), yet it is an
    /// edge for what goes with a node: a cascade, a cut.
    pub fn spaces_read(&self, node: &Node<P>) -> Vec<(crate::OperandSlot, RecipeNodeId)>
    where
        P: crate::program::ProfilePayload,
    {
        node.operand_rows()
            .into_iter()
            .filter_map(|(slot, var)| Some((slot, space_definer(self.vars.get(&var)?)?)))
            .collect()
    }

    /// **The operations and ports a read reaches** (D10: reading is the
    /// only dependency): an output's own, a selection's body's, and for
    /// a pose definition every one its reads reach, through nested
    /// definitions, in read order, each once. Its scalars reach no
    /// operation: a construction reads what was written. Empty for a
    /// read this document does not resolve.
    pub fn read_ports(&self, var: VarId) -> Vec<(RecipeNodeId, u8)>
    where
        P: crate::program::ProfilePayload,
    {
        let mut out = Vec::new();
        self.push_read_ports(var, &mut out, &mut BTreeSet::new());
        out
    }

    fn push_read_ports(
        &self,
        var: VarId,
        out: &mut Vec<(RecipeNodeId, u8)>,
        seen: &mut BTreeSet<VarId>,
    ) where
        P: crate::program::ProfilePayload,
    {
        if !seen.insert(var) {
            return;
        }
        let Some(held) = self.vars.get(&var) else {
            return;
        };
        let at = match held.def() {
            // A space holds nothing, so reading one reaches no
            // operation: a placement depends on its target by name
            // alone ([`Self::spaces_read`]).
            _ if space_definer(held).is_some() => None,
            VarDef::Output { node, port } => Some((*node, *port)),
            // A selection reaches what its body read reaches, as a read
            // of that body does: `shell(bracket.top)` of a source depends
            // on `bracket`'s body, so redefining `bracket` downstream of
            // the shell is a cycle and the shell evaluates after the body;
            // a selection of a pick, on the copy the pick reads.
            VarDef::Select(select) => {
                self.push_read_ports(select.body.read, out, seen);
                None
            }
            // A pick reaches what the copy it reads into reaches: through
            // a pick of a pick, the outermost copy ([`Self::pick_path`]).
            VarDef::Pick(_) => {
                if let Some((copy, _)) = self.pick_path(var) {
                    self.push_read_ports(copy, out, seen);
                }
                None
            }
            // A source reaches what it reads: through another source, to
            // the operation defining the body.
            VarDef::Source(body) => {
                self.push_read_ports(body.read, out, seen);
                None
            }
            VarDef::Pose(def) => {
                for (_, &read, _, _) in def.reads() {
                    self.push_read_ports(read, out, seen);
                }
                None
            }
            // A line along a piece reaches the profile that draws it.
            VarDef::Pose2(def) => def
                .piece()
                .and_then(|piece| self.profile_of_step(piece.step))
                .map(|profile| (profile, 0)),
            VarDef::Free(_) | VarDef::Defined(_) | VarDef::Index(_) => None,
        };
        if let Some(at) = at
            && !out.contains(&at)
        {
            out.push(at);
        }
    }

    /// **The first variable a read reaches that the document does not
    /// hold, or that names a body no live operation defines**: a
    /// deleted operation leaves its readers unresolved (D10), and a
    /// selection's or a pose definition's readers with them. `None`
    /// when the read resolves.
    pub fn unresolved_read(&self, var: VarId) -> Option<VarId>
    where
        P: crate::program::ProfilePayload,
    {
        let Some(held) = self.vars.get(&var) else {
            return Some(var);
        };
        match held.def() {
            VarDef::Output { .. } => self.operation_of(var).is_none().then_some(var),
            VarDef::Select(select) => self
                .operation_of(select.body.read)
                .is_none()
                .then_some(select.body.read),
            VarDef::Pick(pick) => self.unresolved_read(pick.placement),
            VarDef::Source(_) => match self.source_root(var) {
                Some(root) => self.unresolved_read(root),
                None => Some(var),
            },
            VarDef::Pose(def) => def
                .reads()
                .into_iter()
                .find_map(|(_, &read, _, _)| self.unresolved_read(read)),
            // A line along a piece no profile holds any longer.
            VarDef::Pose2(def) => def
                .piece()
                .is_some_and(|piece| self.profile_of_step(piece.step).is_none())
                .then_some(var),
            VarDef::Free(_) | VarDef::Defined(_) | VarDef::Index(_) => Some(var),
        }
    }

    /// **The node at which the recipe reads itself, counting a space read
    /// by name** (D10 `[placement.spaces]`), or `None`: [`Self::read_loop`]
    /// over [`Self::upstream`] and, besides, each space a node reads by
    /// name ([`Self::spaces_read`]: a placement's or a datum's target).
    /// The schedule does not see such a read, since a target is no input
    /// to its evaluation, but a delete does: it takes the node placed
    /// into a space with the node defining it
    /// ([`crate::edit::cascade_delete_order`]). The graph draws no arrow
    /// for it (a seat reading a space draws none), yet a frame read off a
    /// datum placed into the space of what is drawn on it reads that
    /// drawing back. The edit doors refuse an edit that leaves one
    /// (`EditError::ReadsItsReader`), and the load door a file that holds
    /// one.
    pub fn reader_cycle(&self) -> Option<RecipeNodeId>
    where
        P: crate::program::ProfilePayload,
    {
        self.read_loop(None, None, true).map(ReadLoop::at)
    }

    /// **Every node that reads `node`, directly or through another
    /// reader**, `node` left out: the closure of [`Self::inputs_of`] in
    /// the reader direction, walked once over the reverse of those
    /// edges. It changes only when the document does: a reader drawn
    /// every frame holds it per revision.
    pub fn readers(&self, node: RecipeNodeId, spaces: bool) -> BTreeSet<RecipeNodeId>
    where
        P: crate::program::ProfilePayload,
    {
        let mut read_by: BTreeMap<RecipeNodeId, Vec<RecipeNodeId>> = BTreeMap::new();
        for reader in self.ids() {
            for input in self.inputs_of(reader, spaces) {
                read_by.entry(input).or_default().push(reader);
            }
        }
        let mut reached = BTreeSet::new();
        let mut stack = vec![node];
        while let Some(at) = stack.pop() {
            for &reader in read_by.get(&at).into_iter().flatten() {
                if reader != node && reached.insert(reader) {
                    stack.push(reader);
                }
            }
        }
        reached
    }

    /// **What `id` reads, as edges of the recipe**: [`Self::upstream`],
    /// then, where `spaces`, each operation defining a space it reads by
    /// name ([`Self::spaces_read`]) not already among them. The one
    /// spelling of the edge set every walk over readers takes: the loop
    /// checks ([`Self::read_loop`]), [`Self::readers`], and a delete's
    /// walk (`edit::walk_readers`). Empty for a node this document does
    /// not hold.
    pub(crate) fn inputs_of(&self, id: RecipeNodeId, spaces: bool) -> Vec<RecipeNodeId>
    where
        P: crate::program::ProfilePayload,
    {
        let mut inputs = self.upstream(id);
        if spaces && let Some(node) = self.nodes.get(&id) {
            for (_, at) in self.spaces_read(node) {
                if !inputs.contains(&at) {
                    inputs.push(at);
                }
            }
        }
        inputs
    }

    /// **The loop of reads the recipe holds, classified**, or `None`:
    /// first a loop of [`Self::upstream`] alone ([`ReadLoop::Reads`]),
    /// then one closed only by a space read by name ([`ReadLoop::Space`]).
    /// Asked of the document as it stands, or, with `also`, as it would
    /// be were `also.0` to read `also.1` besides what it reads: the
    /// question a pick asks before the write that answers it exists.
    /// Without `spaces` only the first is asked.
    ///
    /// The node named is the edit's, not the walk's: a loop of reads
    /// names `edited` where it is on the loop, else the node the walk
    /// met again; a loop through a space names the node placed into
    /// that space — one whose space read closes a loop — `edited` where
    /// it is one, else the lowest id.
    pub(crate) fn read_loop(
        &self,
        edited: Option<RecipeNodeId>,
        also: Option<(RecipeNodeId, RecipeNodeId)>,
        spaces: bool,
    ) -> Option<ReadLoop>
    where
        P: crate::program::ProfilePayload,
    {
        let inputs = |id: RecipeNodeId, spaces: bool| {
            let mut inputs = self.inputs_of(id, spaces);
            if let Some((reader, read)) = also
                && reader == id
                && !inputs.contains(&read)
            {
                inputs.push(read);
            }
            inputs
        };
        if let Some(cycle) = self.cycle_over(|id| inputs(id, false)) {
            let at = edited
                .filter(|edited| cycle.contains(edited))
                .unwrap_or(cycle[0]);
            return Some(ReadLoop::Reads(at));
        }
        if !spaces {
            return None;
        }
        self.cycle_over(|id| inputs(id, true))?;
        // A loop through a space and none through reads alone: every
        // such loop crosses a space read that is no read, and its reader
        // is the node placed. One whose space read closes a loop is one
        // whose space's definer is reached back from it.
        let placed: Vec<RecipeNodeId> = self
            .ids()
            .into_iter()
            .filter(|&id| {
                let reads = inputs(id, false);
                let closing: Vec<RecipeNodeId> = inputs(id, true)
                    .into_iter()
                    .filter(|at| !reads.contains(at))
                    .collect();
                !closing.is_empty() && self.reaches(id, &closing, |n| inputs(n, true))
            })
            .collect();
        let at = edited
            .filter(|edited| placed.contains(edited))
            .or_else(|| placed.first().copied())?;
        Some(ReadLoop::Space(at))
    }

    /// Whether a walk of `inputs` from any of `from` reaches `to`.
    fn reaches(
        &self,
        to: RecipeNodeId,
        from: &[RecipeNodeId],
        inputs: impl Fn(RecipeNodeId) -> Vec<RecipeNodeId>,
    ) -> bool {
        let mut seen = BTreeSet::new();
        let mut stack = from.to_vec();
        while let Some(at) = stack.pop() {
            if at == to {
                return true;
            }
            if seen.insert(at) {
                stack.extend(inputs(at));
            }
        }
        false
    }

    /// **A loop of `inputs`**, `None` where there is none: an iterative
    /// three-colour walk in id order of roots, answering the open walk
    /// from the node met again, each node reading the next and the last
    /// the first. A node's inputs are asked once, when the walk enters
    /// it, so no table of every node's inputs is built first.
    fn cycle_over(
        &self,
        inputs: impl Fn(RecipeNodeId) -> Vec<RecipeNodeId>,
    ) -> Option<Vec<RecipeNodeId>> {
        #[derive(Clone, Copy, PartialEq)]
        enum Color {
            White,
            Grey,
            Black,
        }
        let mut color: BTreeMap<RecipeNodeId, Color> =
            self.ids().iter().map(|&id| (id, Color::White)).collect();
        for root in self.ids() {
            if color.get(&root) != Some(&Color::White) {
                continue;
            }
            // Stack of (node, its inputs, next-input-index) frames.
            let mut stack = vec![(root, inputs(root), 0usize)];
            color.insert(root, Color::Grey);
            while let Some((id, ins, next)) = stack.last_mut() {
                let Some(&input) = ins.get(*next) else {
                    color.insert(*id, Color::Black);
                    stack.pop();
                    continue;
                };
                *next += 1;
                match color.get(&input) {
                    Some(Color::Grey) => {
                        let from = stack
                            .iter()
                            .position(|(at, _, _)| *at == input)
                            .unwrap_or(0);
                        return Some(stack[from..].iter().map(|(at, _, _)| *at).collect());
                    }
                    Some(Color::White) => {
                        color.insert(input, Color::Grey);
                        stack.push((input, inputs(input), 0));
                    }
                    // Black (done) or a ref outside the map (dangling —
                    // reported by ref checks, not the cycle walk).
                    _ => {}
                }
            }
        }
        None
    }

    /// **The operations `node` depends on** (D10: reading is the only
    /// dependency): the operations defining the variables its operands
    /// read ([`Node::operand_rows`]), then those defining the measured
    /// values its expressions read through definitions
    /// ([`Self::observed_outputs`]: an assertion's value); a selection
    /// read is its body's operation, and a pose definition's every one
    /// its reads reach ([`Self::read_ports`]). In read
    /// order, each once; a read this document does not resolve
    /// contributes nothing (an unresolved read is the reader's refusal at
    /// evaluation, not an edge). Empty for a node this document does not
    /// hold.
    ///
    /// A slot reads free and defined variables, which no operation
    /// defines; a slot reading an operation's output refuses at
    /// evaluation ([`crate::EvalError::OutputRead`]), so it adds no
    /// edge.
    pub fn upstream(&self, node: RecipeNodeId) -> Vec<RecipeNodeId>
    where
        P: crate::program::ProfilePayload,
    {
        self.nodes
            .get(&node)
            .map_or_else(Vec::new, |n| self.upstream_of(node, n))
    }

    /// **The free variables each node reads**, directly, through
    /// definitions, or through the operations it reads (D10: reading is
    /// the only dependency), for every node of the document: what can
    /// move the node's result. [`Self::var_readers`] is the narrower
    /// question an edit asks, which nodes' own expressions read one
    /// variable, and follows neither operand rows nor operations.
    ///
    /// A node's own reads are `Doc::read_sites`'s node arm, its
    /// expressions and its operand rows, each followed through its
    /// definition ([`Self::definition_reads`]) down to free variables.
    /// The operations it reads are [`Self::upstream`]'s, the edges it is
    /// scheduled by, and it reads what each of them reads.
    pub fn free_reads(&self) -> BTreeMap<RecipeNodeId, BTreeSet<VarId>>
    where
        P: crate::program::ProfilePayload,
    {
        let mut sets: BTreeMap<RecipeNodeId, BTreeSet<VarId>> = BTreeMap::new();
        let mut operations: BTreeMap<RecipeNodeId, Vec<RecipeNodeId>> = BTreeMap::new();
        for (&id, node) in self.nodes.iter() {
            let mut free = BTreeSet::new();
            let mut seen = BTreeSet::new();
            let mut stack: Vec<VarId> = node
                .own_exprs()
                .into_iter()
                .copied()
                .chain(node.operand_rows().into_iter().map(|(_, var)| var))
                .collect();
            while let Some(var) = stack.pop() {
                if !seen.insert(var) {
                    continue;
                }
                match self.vars.get(&var).map(Var::def) {
                    Some(VarDef::Free(_)) => {
                        free.insert(var);
                    }
                    Some(_) => stack.extend(self.definition_reads(var)),
                    None => {}
                }
            }
            sets.insert(id, free);
            operations.insert(id, self.upstream_of(id, node));
        }
        // To a fixed point rather than in an evaluation's order: the set
        // is the document's, whether or not it schedules.
        loop {
            let mut grew = false;
            for (id, read) in &operations {
                let theirs: BTreeSet<VarId> = read
                    .iter()
                    .filter_map(|operation| sets.get(operation))
                    .flatten()
                    .copied()
                    .collect();
                let mine = sets.entry(*id).or_default();
                let before = mine.len();
                mine.extend(theirs);
                grew |= mine.len() != before;
            }
            if !grew {
                return sets;
            }
        }
    }

    /// [`Self::upstream`] of a node read in this document at `id`, live
    /// or not.
    ///
    /// **One read is no input**: an instance's constraint reading its
    /// copy side through its own output (`mate::solve::reads_own_copy`).
    /// What the solve reads through it is the copied shape in the part's
    /// own coordinates, off the part, never the copy the instance
    /// defines, so it is no dependency on the instance's own value.
    pub(crate) fn upstream_of(&self, id: RecipeNodeId, node: &Node<P>) -> Vec<RecipeNodeId>
    where
        P: crate::program::ProfilePayload,
    {
        let mut out: Vec<RecipeNodeId> = Vec::new();
        let observed = self
            .node_exprs(node)
            .into_iter()
            .flat_map(|&var| self.observed_outputs(var))
            .filter_map(|var| self.operation_of(var));
        let at = node
            .operand_rows()
            .into_iter()
            .filter(|&(seat, var)| !crate::mate::solve::own_copy_side(self, id, seat, var))
            .flat_map(|(_, var)| self.port_reaches(var))
            .chain(observed);
        for id in at {
            if !out.contains(&id) {
                out.push(id);
            }
        }
        out
    }

    /// **What `node` reads, seat by seat**: each operand row
    /// ([`Node::operand_rows`], in field order) with the nodes its read
    /// reaches ([`Self::port_reaches`], then a space's definer). Empty
    /// for a node this document does not hold.
    pub fn operand_reads(&self, node: RecipeNodeId) -> Vec<OperandRead>
    where
        P: crate::program::ProfilePayload,
    {
        let Some(held) = self.nodes.get(&node) else {
            return Vec::new();
        };
        held.operand_rows()
            .into_iter()
            .map(|(seat, read)| {
                let own_copy = crate::mate::solve::own_copy_side(self, node, seat, read);
                let mut reaches = match own_copy {
                    true => Vec::new(),
                    false => self.port_reaches(read),
                };
                // A space holds nothing, so no port reaches it; it is read
                // by name, and its definer is what reads it
                // ([`Self::spaces_read`]).
                let space = self.vars.get(&read).and_then(space_definer);
                reaches.extend(space.filter(|at| !reaches.contains(at)));
                OperandRead {
                    seat,
                    read,
                    reaches,
                    own_copy,
                }
            })
            .collect()
    }

    /// **The operations a read of `var` reaches through its ports**
    /// ([`Self::read_ports`]), each once, in read order: the dependency
    /// half of what a read reaches, which [`Self::upstream_of`] and
    /// [`Self::operand_reads`] both read.
    pub(crate) fn port_reaches(&self, var: VarId) -> Vec<RecipeNodeId>
    where
        P: crate::program::ProfilePayload,
    {
        let mut out: Vec<RecipeNodeId> = Vec::new();
        for (at, _) in self.read_ports(var) {
            if !out.contains(&at) {
                out.push(at);
            }
        }
        out
    }

    /// **Who reads what, over the whole document, built once**: every
    /// node's [`Self::operand_reads`] inverted, and every placement under
    /// the node whose body it copies ([`Self::copied_node`]). One walk of
    /// the nodes, which the document keeps; a caller asking of many nodes
    /// asks the index.
    pub fn read_index(&self) -> &ReadIndex
    where
        P: crate::program::ProfilePayload,
    {
        self.kept.reads.get_or_init(|| self.read_index_walked())
    }

    /// [`Self::read_index`]'s walk.
    fn read_index_walked(&self) -> ReadIndex
    where
        P: crate::program::ProfilePayload,
    {
        crate::kept::derived();
        let mut index = ReadIndex::default();
        for &reader in self.nodes.keys() {
            for OperandRead { seat, reaches, .. } in self.operand_reads(reader) {
                for at in reaches {
                    index.by_read.entry(at).or_default().push((reader, seat));
                }
            }
            if let Some(copied) = self.copied_node(reader) {
                index.copies.entry(copied).or_default().push(reader);
            }
        }
        index
    }

    /// **What reads `node`**, for one question: each node with an operand
    /// seat whose read reaches it ([`Self::operand_reads`]), with that
    /// seat — what [`ReadIndex::read_by`] answers for every node at once.
    /// It walks the document, so a caller asking of many nodes asks that.
    pub fn read_by(&self, node: RecipeNodeId) -> Vec<(RecipeNodeId, crate::OperandSlot)>
    where
        P: crate::program::ProfilePayload,
    {
        crate::kept::derived();
        self.nodes
            .keys()
            .flat_map(|&reader| {
                self.operand_reads(reader)
                    .into_iter()
                    .filter(|read| read.reaches.contains(&node))
                    .map(move |read| (reader, read.seat))
            })
            .collect()
    }

    /// **The placements copying a body of `node`**, in document order,
    /// for one question: each of [`Self::copies`] whose
    /// [`Self::copied_node`] is `node` — what [`ReadIndex::placements_of`]
    /// answers for every node at once. Every `placements_of` question
    /// asks among the copies: a datum is a placement ([`Self::placements`])
    /// that copies nothing, so it is the placement of no body.
    pub fn placements_of(&self, node: RecipeNodeId) -> Vec<RecipeNodeId> {
        self.copies()
            .into_iter()
            .filter(|&placement| self.copied_node(placement) == Some(node))
            .collect()
    }

    /// **The node whose body the placement `placement` copies**: the
    /// operation defining the body its source reads at the end of its
    /// sources ([`Self::copy_chain`]). `None` for a node that copies
    /// nothing, and for a pick's copy: a copy of one piece of another
    /// placement reads that placement ([`Self::read_by`]) and copies no
    /// body of it.
    fn copied_node(&self, placement: RecipeNodeId) -> Option<RecipeNodeId> {
        self.copied_output(placement).map(|(node, _)| node)
    }

    /// [`Self::copied_node`], with the port of the body copied.
    pub(crate) fn copied_output(&self, placement: RecipeNodeId) -> Option<(RecipeNodeId, u8)> {
        let root = *self.copy_chain(self.copied_read(placement)?).last()?;
        self.vars.get(&root)?.def().output()
    }

    /// **The placements copying `var`**, in document order: each whose
    /// source's read passes through `var` ([`Self::copy_chain`]). A
    /// member read of a family copies the family, so a copy of `xs[k]`
    /// is a copy of `xs` and of the body `xs` reads; a copy of one piece
    /// of a placement (a pick) is no copy of it. The takeover's
    /// narrower question is [`Self::plain_copies_of`].
    pub fn placements_of_var(&self, var: VarId) -> Vec<RecipeNodeId> {
        let copied = self.kept.copied.get_or_init(|| {
            crate::kept::derived();
            let mut copied: BTreeMap<VarId, Vec<RecipeNodeId>> = BTreeMap::new();
            for placement in self.copies() {
                let read = self.copied_read(placement);
                let chain = read.map(|read| self.copy_chain(read)).unwrap_or_default();
                for var in chain {
                    copied.entry(var).or_default().push(placement);
                }
            }
            copied
        });
        copied.get(&var).cloned().unwrap_or_default()
    }

    /// **The placements whose source reaches the source `source` down
    /// plain reads** (`take_over::sources_reading`), in document order:
    /// what follows a redefinition of `source`. A member source (`m =
    /// xs[k]`) is redefined with its family rather than handed on, so
    /// the walk stops at one.
    pub fn plain_copies_of(&self, source: VarId) -> Vec<RecipeNodeId> {
        let plain = crate::take_over::sources_reading(self, source);
        self.copies()
            .into_iter()
            .filter(|&placement| {
                self.copied_read(placement)
                    .is_some_and(|read| plain.contains_key(&read))
            })
            .collect()
    }

    /// **The variables a copy's source read passes through**, in read
    /// order: each source down its definitions ([`Self::source_steps`],
    /// `m`, `xs` for `m = xs[1]`, `xs = Row`), then the first read below
    /// them that is no source (Row's body), the body copied.
    fn copy_chain(&self, read: VarId) -> Vec<VarId> {
        self.source_steps(read)
            .iter()
            .map(|&(at, _)| at)
            .chain(self.source_root(read))
            .collect()
    }

    /// **What is wrong with reading `held` at a seat admitting
    /// `expected`** (D10), if anything: a kind the seat does not admit
    /// ([`crate::SlotKind::admits`]). Asked of a live read by every door
    /// that writes or loads one — the edit doors' lowering and the load
    /// door's operand walk — so the rule is stated once; liveness is
    /// each door's own question, asked before. The world defines no
    /// variable, so no read reaches it (D10).
    ///
    /// A `Body` a binder yields is a family of bodies to every reader
    /// (D10 `[repetition]`): a seat admitting `Bodies` admits it, and a
    /// seat admitting one `Body` refuses it by kind, found `Bodies`.
    pub(crate) fn read_fault(
        &self,
        var: VarId,
        held: &crate::Var,
        expected: crate::SlotKind,
        _reader: Reader,
    ) -> Option<ReadFault>
    where
        P: crate::program::ProfilePayload,
    {
        // A source read where a family is read is one when what it reads
        // reaches an index; a source whose body is gone is its readers'
        // strand (VR7), which refuses at evaluation and is asked no kind at
        // rest: a delete leaves it, and the load keeps what the delete left.
        let yielded = || {
            let read = self.through_sources(var);
            !read.is_indexed() && self.yielding(read.read).is_some()
        };
        // A mate side's selection reads a pattern whole, its names
        // saying which member (`selection_body_kind`).
        if held.kind() == crate::VarKind::Body
            && expected != crate::SlotKind::Placeable
            && expected.admits(held)
            && yielded()
        {
            return Some(ReadFault::Kind {
                found: crate::VarKind::Bodies,
            });
        }
        let family = || {
            held.kind() == crate::VarKind::Body
                && expected == crate::SlotKind::Is(crate::VarKind::Bodies)
                && (yielded()
                    || (held.def().source().is_some() && self.unresolved_read(var).is_some()))
        };
        (!expected.admits(held) && !family()).then_some(ReadFault::Kind { found: held.kind() })
    }

    /// **The rank a member read of `read` at `found` indices misses**:
    /// the family's rank of indices where `found` is not it, `None` where
    /// it is, where the read is whole, or where its body is gone (a strand,
    /// VR7, asked no rank at rest). One rule for a node seat's member read
    /// ([`crate::Node::input_fault`]) and a source's (`u = grid[0]`), at
    /// both doors.
    pub(crate) fn member_rank_fault(&self, read: VarId, found: usize) -> Option<usize>
    where
        P: crate::program::ProfilePayload,
    {
        (found != 0)
            .then(|| self.member_rank(read))?
            .filter(|&rank| found != rank)
    }

    /// **How many indices key a member of what `read` reads**: its
    /// binder's, none for a body that is no family; `None` where its body
    /// is gone.
    pub(crate) fn member_rank(&self, read: VarId) -> Option<usize>
    where
        P: crate::program::ProfilePayload,
    {
        self.family_indices(read).map(|over| over.len())
    }

    /// **The indices that key what `read` reads**, outermost first: its
    /// binder's, or none for one body. `None` where its body is gone, so
    /// that nothing says what a key of it counts.
    pub fn family_indices(&self, read: VarId) -> Option<Vec<VarId>>
    where
        P: crate::program::ProfilePayload,
    {
        if self.unresolved_read(read).is_some() {
            return None;
        }
        let body = self.through_sources(read);
        let binder = (!body.is_indexed())
            .then(|| self.yielding(body.read))
            .flatten();
        Some(binder.map_or_else(Vec::new, |binder| self.binder_indices(binder)))
    }

    /// **The first key that names no member of what it reads**, of those
    /// that `node` reads by (DESIGN `[repetition.keys]`), wherever it is
    /// written: at the node's own seats, or in a selection, a source or a
    /// pose that one of them reads.
    pub(crate) fn node_unfit_key(&self, node: &Node<P>) -> Option<UnfitKey>
    where
        P: crate::program::ProfilePayload,
    {
        let unfit = |seat, left_out, read, key: &[crate::KeyCount<VarId>], row| {
            self.unfit_key(read, key, row).map(|over| UnfitKey {
                seat: crate::KeySeat { seat, left_out },
                read,
                key: key.to_vec(),
                over,
            })
        };
        let own = node.body_reads().into_iter().find_map(|(seat, read)| {
            let less = node.family_read(seat);
            let mut left_out = less.into_iter().flatten().enumerate();
            unfit(seat, None, read.read, &read.at, less.is_some()).or_else(|| {
                left_out.find_map(|(k, key)| unfit(seat, Some(k), read.read, key, true))
            })
        });
        own.or_else(|| {
            let mut front: Vec<(crate::OperandSlot, VarId)> =
                node.operand_rows().into_iter().rev().collect();
            let mut seen = BTreeSet::new();
            while let Some((seat, var)) = front.pop() {
                if !seen.insert(var) {
                    continue;
                }
                let body = match self.vars.get(&var).map(Var::def) {
                    Some(VarDef::Select(select)) => &select.body,
                    Some(VarDef::Source(body)) => body,
                    Some(VarDef::Pose(def)) => {
                        let reads = def.reads().into_iter();
                        front.extend(reads.map(|(_, &read, _, _)| (seat, read)));
                        continue;
                    }
                    Some(VarDef::Pick(pick)) => {
                        front.push((seat, pick.placement));
                        continue;
                    }
                    _ => continue,
                };
                let key = unfit(seat, None, body.read, &body.at, false);
                if key.is_some() {
                    return key;
                }
                front.push((seat, body.read));
            }
            None
        })
    }

    /// **Whether `key` is a key of what `read` reads** ([`crate::is_key_of`]),
    /// so that its counts name a member there, or where a `row` may be read a
    /// row. A key of a body that is gone is not judged, and passes.
    #[must_use]
    pub fn key_fits<S: crate::Slot>(
        &self,
        read: VarId,
        key: &[crate::KeyCount<S>],
        row: bool,
    ) -> bool
    where
        P: crate::program::ProfilePayload,
    {
        self.unfit_key(read, key, row).is_none()
    }

    /// **The indices of what `read` reads, where `key` is no key of it**;
    /// `None` where [`Self::key_fits`]. A read of a body that is gone
    /// answers for itself, and so does a read by no key.
    fn unfit_key<S: crate::Slot>(
        &self,
        read: VarId,
        key: &[crate::KeyCount<S>],
        row: bool,
    ) -> Option<Vec<VarId>>
    where
        P: crate::program::ProfilePayload,
    {
        if key.is_empty() {
            return None;
        }
        self.family_indices(read)
            .filter(|over| !crate::is_key_of(key.iter().map(crate::KeyCount::index), over, row))
    }

    /// **The index that each count of `key` is of**, for a read of `read`
    /// about to be written: the one that the key says, and where a person
    /// wrote the count by its place, the family's index at that place.
    /// `None` where the family is gone and a count says no index, or says
    /// one that this document never had. A count past the family's last
    /// index is given the read itself, which is no index: that there are
    /// too many is the rank rule's to say ([`Node::input_fault`]).
    pub(crate) fn key_indices<S: crate::Slot<Index = Option<VarId>>>(
        &self,
        read: VarId,
        key: &[crate::KeyCount<S>],
    ) -> Option<Vec<VarId>>
    where
        P: crate::program::ProfilePayload,
    {
        let over = self.family_indices(read);
        key.iter()
            .enumerate()
            .map(|(k, at)| match at.of {
                Some(of) => self.has_minted_var(of).then_some(of),
                None => Some(over.as_ref()?.get(k).copied().unwrap_or(read)),
            })
            .collect()
    }

    /// **The variable `node`'s first port defines** ([`Self::output`]
    /// at port `0`), if `node` is live and has a port.
    #[must_use]
    pub fn first_output(&self, node: RecipeNodeId) -> Option<VarId> {
        self.output(node, 0)
    }

    /// **The variable port `port` of `node` defines**
    /// ([`crate::VarDef::Output`]), if `node` is live and has that port.
    pub fn output(&self, node: RecipeNodeId, port: u8) -> Option<VarId> {
        self.ports_of(node)
            .iter()
            .find(|&&(at, _)| at == port)
            .map(|&(_, id)| id)
    }

    /// **The output reads each read feeds**: for every live operation,
    /// each read it takes as an operand — a selection's body read for a
    /// selection of it — feeds that operation's outputs, but for the body
    /// that an operation continues. What appearance resolution walks
    /// downstream from an entry's body read: paint stays on that body and
    /// its copies, and an operation that continues it makes a new one
    /// (names README, N1), though the names go on.
    pub(crate) fn feeds(&self) -> BTreeMap<VarId, Vec<VarId>>
    where
        P: crate::program::ProfilePayload,
    {
        let mut out: BTreeMap<VarId, Vec<VarId>> = BTreeMap::new();
        for (&id, node) in self.nodes.iter() {
            if self.continues(id) {
                continue;
            }
            let outputs = self.outputs(id);
            for (_, var) in node.operand_rows() {
                let read = self
                    .var(var)
                    .and_then(|held| held.def().select())
                    .map_or(var, |select| select.body.read);
                let fed = out.entry(read).or_default();
                for &output in &outputs {
                    if !fed.contains(&output) {
                        fed.push(output);
                    }
                }
            }
        }
        out
    }

    /// **Every output variable and the port that defines it**, the map
    /// an evaluation answers [`crate::Evaluation::table`] through.
    pub(crate) fn output_ports(&self) -> BTreeMap<VarId, (RecipeNodeId, u8)> {
        self.vars
            .iter()
            .filter_map(|(&id, var)| Some((id, var.def().output()?)))
            .collect()
    }

    /// **Every source reading an output whole and that output's port**
    /// (VARIABLES VR4): a source adds no name segment, so an evaluation
    /// answers its table as the body's ([`crate::Evaluation::read_port`]).
    pub(crate) fn source_ports(&self) -> BTreeMap<VarId, (RecipeNodeId, u8)> {
        self.vars
            .iter()
            .filter(|(_, var)| var.def().source().is_some())
            .filter_map(|(&id, _)| {
                let body = self.through_sources(id);
                (!body.is_indexed())
                    .then(|| self.defined_by(body.read))
                    .flatten()
                    .map(|port| (id, port))
            })
            .collect()
    }

    /// **The variable that `read` names**, as authored: one by its id or
    /// its name, an output, or a node's one output. `None` for what a read
    /// defines in place (a selection, a source, a pose, a pick), and where
    /// this document does not define it.
    #[must_use]
    pub fn authored_var(&self, read: &crate::Operand) -> Option<VarId> {
        match read {
            crate::Operand::Node(node) => self.read_of_node(*node),
            crate::Operand::Output { node, port } => self.output(*node, *port),
            crate::Operand::Var(var) => Some(*var),
            crate::Operand::Name(name) => self.var_named(name.as_str()),
            crate::Operand::Select { .. }
            | crate::Operand::Pose(_)
            | crate::Operand::Pose2(_)
            | crate::Operand::Pick { .. }
            | crate::Operand::Source(_) => None,
        }
    }

    /// **What an operand naming `node` alone reads**
    /// ([`crate::Operand::Node`], spec Q5): its one output. `None` for a
    /// node that is not live, defines nothing, or defines several
    /// outputs (a revolve's body and axis, a split's two halves), whose
    /// read names its port; the edit door refuses each typed.
    /// A construction's space, its last port, is no part of what it
    /// holds: the read is its one other output.
    pub fn read_of_node(&self, node: RecipeNodeId) -> Option<VarId> {
        let space_seat = self.nodes.get(&node).is_some_and(Node::is_space);
        match self.seat_outputs(node, space_seat).as_slice() {
            [one] => Some(*one),
            _ => None,
        }
    }

    /// **The outputs a read of `node` whole may name at a seat**: at a
    /// space seat, its space (the world's, a `new_space()`'s or a
    /// construction's own); at any other, every output but a space, so
    /// a construction read whole is its body.
    pub(crate) fn seat_outputs(&self, node: RecipeNodeId, space_seat: bool) -> Vec<VarId> {
        self.outputs(node)
            .into_iter()
            .filter(|&var| {
                (self.var(var).map(Var::kind) == Some(crate::VarKind::Space)) == space_seat
            })
            .collect()
    }

    /// **Whether `var` is a live output holding a body** — a body, a
    /// family of them, or a profile's sheet: an output whose table names
    /// what it holds, read where an appearance entry is (NAMES N1).
    pub fn holds_body(&self, var: VarId) -> bool {
        let Some((node, port)) = self.var(var).and_then(|held| held.def().output()) else {
            return false;
        };
        self.signature(node)
            .and_then(|kinds| kinds.get(usize::from(port)).map(|(_, kind)| *kind))
            .is_some_and(|kind| {
                matches!(
                    kind,
                    crate::VarKind::Body | crate::VarKind::Bodies | crate::VarKind::Profile
                )
            })
    }

    /// **The read holding output body `body` of `node`'s value**: its one
    /// output, which holds every body of it (a family's members at their
    /// places), or, for an operation with several outputs, the port
    /// `body`, a split's the port of the half `body` is, whichever
    /// member's ([`crate::SplitHalf::of_member_body`]). `None` for a node
    /// that is not live or defines no such port. What a pick — a node and
    /// the body the ray met — resolves its name in
    /// ([`crate::resolve::resolve`]).
    pub fn read_of_body(&self, node: RecipeNodeId, body: u32) -> Option<VarId> {
        match self.outputs(node).as_slice() {
            [one] => Some(*one),
            several => {
                let port = match self.node(node)? {
                    Node::Split { .. } => crate::SplitHalf::of_member_body(body).1.output_body(),
                    _ => body,
                };
                several.get(usize::try_from(port).ok()?).copied()
            }
        }
    }

    /// **The variables `node` defines**, in port order: one per port of
    /// its signature ([`Node::outputs`]) while it is live, none once it
    /// is gone.
    ///
    /// One pass over the variable table, as [`Self::output`] is: an
    /// edit already copies the document, so a door asking it per node
    /// it removes stays linear in the table.
    pub fn outputs(&self, node: RecipeNodeId) -> Vec<VarId> {
        self.ports_of(node).iter().map(|&(_, id)| id).collect()
    }

    /// **`node`'s signature resolved**: each port's name and kind, a
    /// placer's read off the variable it reads ([`crate::PortKind::Placed`]).
    /// `None` when `node`, or the variable a placer reads, is not live.
    pub fn signature(&self, node: RecipeNodeId) -> Option<Vec<(&'static str, crate::VarKind)>> {
        self.signature_of(self.nodes.get(&node)?)
    }

    /// [`Self::signature`] of `node`, read in this document.
    pub(crate) fn signature_of(
        &self,
        node: &Node<P>,
    ) -> Option<Vec<(&'static str, crate::VarKind)>> {
        node.outputs()
            .into_iter()
            .map(|port| {
                let kind = match port.kind {
                    crate::PortKind::Of(kind) => kind,
                    // A placer has the shape of what it reads: `Bodies`
                    // over a `Bodies`, `Body` otherwise.
                    crate::PortKind::Placed => match node {
                        // One shape's shape: a member read is a body.
                        Node::Place { source, .. } if !source.is_member() => {
                            match self
                                .vars
                                .get(&self.through_sources(source.read).read)?
                                .kind()
                            {
                                crate::VarKind::Bodies => crate::VarKind::Bodies,
                                _ => crate::VarKind::Body,
                            }
                        }
                        Node::Place { .. } => crate::VarKind::Body,
                        _ => unreachable!("only a placer's port is placed"),
                    },
                };
                Some((port.name, kind))
            })
            .collect()
    }

    /// The free variable `id`, if live and free.
    pub fn free(&self, id: VarId) -> Option<&FreeVar> {
        self.vars.get(&id).and_then(Var::free)
    }

    /// **The document's free variables, in DECLARATION order** — the
    /// ONE iteration base every lane's AXES are read from (the analysis
    /// box and the order its axes are listed, drawn and tie-broken in,
    /// the interval and seed doors, the drive, the stackup), so no two
    /// lanes can disagree on which variables vary or in what order. The
    /// evaluation environment binds these, then the defined variables
    /// in [`Self::definition_order`] ([`Self::bind_definitions`]). A
    /// name is read off it with [`Self::var_name`] where a lane needs
    /// one.
    pub fn free_vars(&self) -> impl Iterator<Item = (VarId, &FreeVar)> + '_ {
        self.vars
            .iter()
            .filter_map(|(&id, var)| Some((id, var.free()?)))
    }

    /// **The variable ids, in id order**: the order they were declared
    /// in ([`Self::free_vars`]'s base). The world's space aside, as
    /// [`Self::ids`] leaves the world: every document holds it.
    pub fn var_ids(&self) -> Vec<VarId> {
        self.vars
            .keys()
            .copied()
            .filter(|&id| id != VarId::WORLD)
            .collect()
    }

    /// The name the document holds for `id`, if any.
    pub fn var_name(&self, id: VarId) -> Option<&VarName> {
        self.var_names.get(&id)
    }

    /// The names, by id.
    pub fn var_names(&self) -> &BTreeMap<VarId, VarName> {
        &self.var_names
    }

    /// The variable named `name`, if any. A linear scan: documents are
    /// small, and a name is unique, so the first match is the only one.
    pub fn var_named(&self, name: &str) -> Option<VarId> {
        self.var_names
            .iter()
            .find_map(|(&id, held)| (held.as_str() == name).then_some(id))
    }

    /// The free variable named `name`, if any.
    pub fn free_named(&self, name: &str) -> Option<&FreeVar> {
        self.var_named(name).and_then(|id| self.free(id))
    }

    /// **The parser's scope**: every named scalar variable, by name, at
    /// the dimension a reader reads it at. A named output of a
    /// reference kind is no parameter of a formula.
    pub fn var_scope(&self) -> BTreeMap<VarName, Dimension> {
        self.var_names
            .iter()
            .filter_map(|(id, name)| Some((name.clone(), self.vars.get(id)?.kind().dimension()?)))
            .collect()
    }

    /// `id` as a sentence names it: its name, or `variable <tag>`.
    pub fn spoken_var(&self, id: VarId) -> crate::spoken::SpokenVar {
        crate::spoken::SpokenVar::new(id, self.var_names.get(&id).cloned())
    }

    /// **A value as a report speaks it**: a named variable by its name,
    /// an operation's output as the value of its operation, and an
    /// unnamed definition as the value its one reader reads (VR7: it is
    /// spoken by its reader).
    pub fn spoken_value(&self, id: VarId) -> crate::Sentence
    where
        P: crate::program::ProfilePayload,
    {
        let by = crate::Speaker::of(self);
        if let Some(node) = self.operation_of(id)
            && !self.var_names.contains_key(&id)
        {
            return sentence!("the value of ", by.node(node));
        }
        match self
            .nodes
            .iter()
            .find(|(_, node)| self.node_exprs(node).contains(&&id))
        {
            Some((&reader, _)) if !self.var_names.contains_key(&id) => {
                sentence!("the value ", by.node(reader), " reads")
            }
            _ => sentence!(by.var(&self.spoken_var(id))),
        }
    }

    /// **How a declare of `def` under `name` speaks its variable**:
    /// under the id that declare would mint here, which is what a
    /// refused declare's refusal carries. Read without declaring.
    #[cfg(any(test, feature = "test-support"))]
    pub fn spoken_declare(
        &self,
        name: &VarName,
        def: &crate::var::VarDecl,
    ) -> crate::spoken::SpokenVar {
        // The door's order: a definition is checked against the id the
        // declare WOULD mint, before anything is minted.
        let id = self.mint.would_declare(def.kind());
        crate::spoken::SpokenVar::new(id, Some(name.clone()))
    }

    /// The live variable `var` addresses, if any.
    pub fn resolve_var(&self, var: &crate::var::VarRef) -> Option<VarId> {
        match var {
            crate::var::VarRef::Id(id) => self.vars.contains_key(id).then_some(*id),
            crate::var::VarRef::Name(name) => self.var_named(name.as_str()),
        }
    }

    /// Whether this document minted `id` as a variable's. The world's
    /// space is every document's without a mint.
    #[must_use]
    pub fn has_minted_var(&self, id: VarId) -> bool {
        id == VarId::WORLD || self.mint.has_var(id)
    }

    /// The recorded modeling tolerance ε (spec D2; edited by PR 6's
    /// `SetTolerance`).
    pub fn epsilon(&self) -> f64 {
        self.epsilon
    }

    /// The document metadata map (empty in v1, spec D2).
    pub fn metadata(&self) -> &BTreeMap<String, String> {
        &self.metadata
    }

    /// The recorded witness datum of a sketch-bearing node, if any
    /// (SOLVER-DESIGN W1; written only by `ReWitness` edits).
    pub fn witness(&self, id: RecipeNodeId) -> Option<&crate::witness::WitnessDatum> {
        self.witnesses.get(&id)
    }

    /// Every recorded witness, by node.
    pub fn witnesses(&self) -> &BTreeMap<RecipeNodeId, crate::witness::WitnessDatum> {
        &self.witnesses
    }

    /// The label a person gave node `id`, if any (written only by
    /// `SetLabel`).
    #[must_use]
    pub fn label(&self, id: RecipeNodeId) -> Option<&crate::Label> {
        self.labels.get(&id)
    }

    /// Every node label, by node.
    #[must_use]
    pub fn labels(&self) -> &BTreeMap<RecipeNodeId, crate::Label> {
        &self.labels
    }

    /// The appearance store: attributes by stable name (M4 PR 7;
    /// edited through `SetAppearance`/`ClearAppearance`; `Rebind`
    /// rewrites keys — the attribute rides the name).
    pub fn appearance(&self) -> &AppearanceMap {
        &self.appearance
    }

    /// One name's appearance record (attrs + D7 metadata) read in the
    /// body `body` (NAMES N1), if any.
    pub fn appearance_of(&self, body: VarId, name: &StableName) -> Option<&AppearanceRecord> {
        self.appearance
            .get(&crate::appearance::AppearanceKey::new(body, name.clone()))
    }

    /// **Every [`StableName`] this document holds, with what holds
    /// it** — the one answer to "which carriers hold a name",
    /// enumerated rather than spelled out again at each walk that
    /// needs it.
    ///
    /// Four walks used to spell this list by hand, each in its own
    /// order: DM7's delete report, the split door's containment
    /// check, `inline_part`'s foreign-name classification and the
    /// snapshot validator. A field of this struct that began holding
    /// a name reached none of them.
    ///
    /// **The order is a CONTRACT**, and it is [`Carrier::ALL`]'s:
    /// every payload name first, in document order and within one
    /// node in [`Node::payload_names`]' order, then every appearance
    /// key, in the store's own `BTreeMap` order — which is
    /// [`StableName`]'s, so nothing is sorted here. DM7's report is
    /// this walk filtered, so the clause's payload-strands-then-store
    /// -strands order is this order.
    ///
    /// Three rows hold that order, and they are the three that red
    /// when [`Carrier::ALL`] is reversed — measured, nothing else
    /// does: `tests::name_carriers_reads_the_payloads_then_the_store`
    /// here, and at the delete door
    /// `dm7_delete_strands::an_appearance_strand_follows_the_payload_strands_of_the_same_delete`
    /// and
    /// `dm7_delete_strands::a_delete_reports_its_strands_alone_and_only_a_mate_insert_clears_an_offset`.
    ///
    /// **Cost.** Lazy: the carriers are yielded as they are found, so
    /// a reader that refuses at the first bad name stops there
    /// instead of paying for the rest of the document. What is
    /// allocated is one boxed iterator per carrier and the `Vec` of
    /// borrows [`Node::payload_names`] returns per node REACHED —
    /// that per-node vector is the node's own and is unchanged by
    /// this walk; the walk adds no vector of its own.
    pub(crate) fn name_carriers(&self) -> impl Iterator<Item = NameCarrier<'_>> {
        Carrier::ALL
            .into_iter()
            .flat_map(move |carrier| self.names_in(carrier))
    }

    /// The names ONE carrier holds — the map from a [`Carrier`] to
    /// the field it reads.
    ///
    /// Exhaustive with no wildcard arm, which is what makes
    /// [`Carrier`] the enumeration rather than a comment beside one:
    /// a variant added there does not compile until it says what it
    /// reads here. (A FIELD added to [`Doc`] is not compile-forced —
    /// becoming a variant in the first place is the struct doc's
    /// convention, and it is the one step of this that a person has
    /// to take.)
    ///
    /// Boxed because the arms are different iterators and the caller
    /// is one `flat_map` over [`Carrier::ALL`]: two allocations per
    /// walk, against the whole enumeration's worth of names a
    /// collecting version built eagerly.
    fn names_in(&self, carrier: Carrier) -> Box<dyn Iterator<Item = NameCarrier<'_>> + '_> {
        match carrier {
            Carrier::Payloads => Box::new(self.nodes.iter().flat_map(|(&id, node)| {
                node.payload_names()
                    .into_iter()
                    .map(move |name| NameCarrier::Payload { node: id, name })
            })),
            Carrier::Selections => Box::new(self.vars.iter().flat_map(|(&var, held)| {
                held.def()
                    .select()
                    .into_iter()
                    .flat_map(|select| select.names.iter())
                    .map(move |name| NameCarrier::Select { var, name })
            })),
            Carrier::Appearance => Box::new(self.appearance.keys().map(|key| NameCarrier::Store {
                body: key.at,
                name: &key.name,
            })),
        }
    }

    /// **Every slot of `node` a number is written at**, in the order a
    /// reader lists them: the numbers of the line it turns about, where
    /// that is one of its profile's axes moved
    /// ([`SlotId::AxisLine`]), then its own ([`Node::own_slots`]). A line two
    /// nodes read is one variable, so writing its number at either moves
    /// both. None for a node the document does not hold.
    pub fn slots(&self, node: RecipeNodeId) -> Vec<SlotId>
    where
        P: crate::program::ProfilePayload,
    {
        self.nodes.get(&node).map_or_else(Vec::new, |held| {
            self.slot_rows(held)
                .into_iter()
                .map(|(slot, _)| slot)
                .collect()
        })
    }

    /// **[`Self::slots`] of `node`, each with the variable it reads**: a
    /// reader of all of them asks this, and not [`Self::slot`] of each,
    /// which walks the node again.
    pub fn slot_reads(&self, node: RecipeNodeId) -> Vec<(SlotId, VarId)>
    where
        P: crate::program::ProfilePayload,
    {
        self.nodes.get(&node).map_or_else(Vec::new, |held| {
            self.slot_rows(held)
                .into_iter()
                .map(|(slot, &var)| (slot, var))
                .collect()
        })
    }

    /// [`Self::slots`] of `node`, each with the variable it reads.
    pub(crate) fn slot_rows<'d>(&'d self, node: &'d Node<P>) -> Vec<(SlotId, &'d VarId)>
    where
        P: crate::program::ProfilePayload,
    {
        let line = self.axis_line(node);
        line.into_iter()
            .flat_map(|(_, def)| def.scalars())
            .map(|(at, var)| (SlotId::AxisLine(at), var))
            .chain(node.own_rows())
            .collect()
    }

    /// **The variable each expression of `node` reads**, as this document
    /// holds it: its own ([`Node::own_exprs`]) and the numbers of the line
    /// it turns about, which are slots of it ([`Self::slots`]).
    pub(crate) fn node_exprs<'d>(&'d self, node: &'d Node<P>) -> Vec<&'d VarId>
    where
        P: crate::program::ProfilePayload,
    {
        let line = self.axis_line(node);
        line.into_iter()
            .flat_map(|(_, def)| def.scalars())
            .map(|(_, var)| var)
            .chain(node.own_exprs())
            .collect()
    }

    /// **The line `node` turns its profile about**: the variable, and the
    /// line it defines. `None` for a node that reads no line, or a line
    /// the document does not hold.
    pub fn axis_line(&self, node: &Node<P>) -> Option<(VarId, &crate::pose2::Pose2Def)> {
        let Node::Revolve { axis, .. } = node else {
            return None;
        };
        Some((*axis, self.vars.get(axis)?.def().pose2()?))
    }

    /// **The variable a node's slot reads** (VARIABLES-DESIGN VR4): an
    /// expression slot's variable, an operand's read, or the number of
    /// the line it turns about ([`Self::slots`]); `None` if the
    /// node is gone or does not carry the slot.
    pub fn slot(&self, node: RecipeNodeId, slot: SlotId) -> Option<VarId>
    where
        P: crate::program::ProfilePayload,
    {
        let node = self.nodes.get(&node)?;
        match slot {
            SlotId::Operand(at) => node
                .operand_rows()
                .into_iter()
                .find_map(|(there, read)| (there == at).then_some(read)),
            SlotId::AxisLine(at) => {
                let (_, line) = self.axis_line(node)?;
                line.scalars()
                    .into_iter()
                    .find_map(|(there, &var)| (there == at).then_some(var))
            }
            slot => node.expr(slot).copied(),
        }
    }

    /// **What dimension a node's slot takes**, in every case:
    ///
    /// - a slot whose address fixes one ([`SlotId::dimension`]): that one;
    /// - an assertion's bound ([`SlotId::Bound`]): that of the value it
    ///   bounds, or its own where the value is no longer held, or
    ///   [`SlotDimension::Unfixed`] where neither is;
    /// - an operand: [`SlotDimension::Operand`], which takes no number;
    /// - a node the document does not hold, or a slot the node does not
    ///   carry: [`SlotDimension::Absent`].
    pub fn slot_dimension(&self, node: RecipeNodeId, slot: SlotId) -> SlotDimension
    where
        P: crate::program::ProfilePayload,
    {
        let (Some(_), Some(held)) = (self.slot(node, slot), self.nodes.get(&node)) else {
            return SlotDimension::Absent;
        };
        match (slot, held) {
            (SlotId::Operand(_), _) => SlotDimension::Operand,
            (SlotId::Bound, Node::Assertion(crate::Claim::Value { value, bound, .. })) => {
                crate::node::bound_dimension(self, *value, *bound)
            }
            _ => slot
                .dimension()
                .map_or(SlotDimension::Unfixed, SlotDimension::Is),
        }
    }

    /// **The free variable a node's slot reads**, or `None` where the
    /// slot reads a defined variable, a variable the document no longer
    /// holds, or no slot is there.
    pub fn slot_free(&self, node: RecipeNodeId, slot: SlotId) -> Option<&FreeVar>
    where
        P: crate::program::ProfilePayload,
    {
        self.free(self.slot(node, slot)?)
    }

    /// **A continuous slot's written value**: the value its free
    /// variable holds, in canonical units, and the unit it was written
    /// in. `None` where [`Self::slot_free`] is, and for a count.
    pub fn slot_value(&self, node: RecipeNodeId, slot: SlotId) -> Option<(f64, quantity::UnitDef)>
    where
        P: crate::program::ProfilePayload,
    {
        match *self.slot_free(node, slot)? {
            FreeVar::Continuous {
                value,
                display_unit,
                ..
            } => Some((value, display_unit.def())),
            FreeVar::Count { .. } => None,
        }
    }

    /// **What a node's slot reads, as written**: a reader of its
    /// variable, each anonymous variable it reaches replaced by what it
    /// holds — a free one by the quantity it holds, in the unit it was
    /// written in and with its distribution, a defined one by its
    /// definition, expanded the same way — so the formula the slot was
    /// written as, every name read by id. `None` if the node is gone or
    /// the slot absent; a reader of the slot's variable where the
    /// expansion would nest past the bound every expression is held to.
    pub fn slot_expansion(&self, node: RecipeNodeId, slot: SlotId) -> Option<crate::Formula>
    where
        P: crate::program::ProfilePayload,
    {
        let var = self.slot(node, slot)?;
        let dim = self
            .vars
            .get(&var)
            .and_then(|v| v.kind().dimension())
            .or_else(|| self.slot_dimension(node, slot).read_at())?;
        Some(self.written(&Expr::var(var, dim)))
    }

    /// **`expr` as written**: each anonymous variable it reaches
    /// replaced by what it holds ([`Self::slot_expansion`]); `expr`
    /// itself where that would nest past the bound.
    ///
    /// A free variable is written as the quantity it holds, its
    /// correctly-rounded double, so a constant typed alone at a slot
    /// reads back as that value and not as its spelling: `1/3` typed
    /// at a `Scalar` slot mints a free variable holding
    /// `0.3333333333333333` (Q1), and that is what it reads back as.
    pub fn written(&self, expr: &Expr) -> crate::Formula {
        self.written_formula(&crate::Formula::from(expr))
    }

    /// [`Self::written`] of a formula: each reader of an anonymous
    /// variable replaced by what it holds, the rest as written.
    fn written_formula(&self, formula: &crate::Formula) -> crate::Formula {
        self.anonymous_expansion(formula)
            .unwrap_or_else(|_| formula.clone())
    }

    /// **`expr` expanded only along `path`**: each anonymous definition
    /// the path enters replaced by what it holds, every leaf off the
    /// path kept as the variable it reads. `path` addresses this as it
    /// addresses [`Self::written`] (an anonymous definition's reader is
    /// its definition, a free one's a leaf), so an edit at `path`
    /// rebuilt from it re-lowers nothing off the path from a value —
    /// a shared read, or a distribution, survives (`SetExpression`).
    /// `None` where `path` leaves the tree.
    pub(crate) fn expansion_along(&self, expr: &Expr, path: &[u8]) -> Option<Expr> {
        let Some((&i, rest)) = path.split_first() else {
            return Some(expr.clone());
        };
        if let Some(var) = expr.as_var() {
            return match self.vars.get(&var).map(Var::def) {
                Some(crate::VarDef::Defined(defined)) if !self.var_names.contains_key(&var) => {
                    self.expansion_along(defined, path)
                }
                // A free variable, or a named one, is a leaf as written.
                _ => None,
            };
        }
        let expanded = self.expansion_along(expr.descend(&[i])?, rest)?;
        expr.with_replaced(&[i], expanded)?.ok()
    }

    /// `expr` with every reader of an anonymous variable replaced by
    /// what it holds ([`Self::slot_expansion`]).
    fn anonymous_expansion(
        &self,
        formula: &crate::Formula,
    ) -> Result<crate::Formula, crate::DimensionError> {
        formula.substitute_vars(&mut |var| {
            if self.var_names.contains_key(&var) {
                return None;
            }
            match self.vars.get(&var)?.def() {
                crate::VarDef::Free(FreeVar::Continuous {
                    dim,
                    value,
                    display_unit,
                    distribution,
                }) => Some(crate::Formula::own_leaf(
                    crate::expr::AuthoredLeaf::Quantity(Box::new(crate::expr::Quantity {
                        value: *value,
                        unit: *display_unit,
                        distribution: *distribution,
                    })),
                    *dim,
                )),
                crate::VarDef::Free(FreeVar::Count { value }) => {
                    Some(crate::Formula::count(*value))
                }
                crate::VarDef::Defined(defined) => self
                    .anonymous_expansion(&crate::Formula::from(defined))
                    .ok(),
                crate::VarDef::Output { .. }
                | crate::VarDef::Select(_)
                | crate::VarDef::Pose(_)
                | crate::VarDef::Pose2(_)
                | crate::VarDef::Pick(_)
                | crate::VarDef::Source(_)
                | crate::VarDef::Index(_) => None,
            }
        })
    }

    /// The expression subtree an [`ExprPath`] addresses in its slot's
    /// expansion ([`Self::slot_expansion`]), or `None` if the node is
    /// gone, the slot absent, or the path off the tree (spec D5).
    pub fn expr_at(&self, path: &ExprPath) -> Option<crate::Formula>
    where
        P: crate::program::ProfilePayload,
    {
        self.slot_expansion(path.node, path.slot)?
            .descend(&path.path)
            .cloned()
    }

    /// The evaluation environment for this document's variables,
    /// embedding stored exact values into any [`Decide`] `T` (spec D4:
    /// the evaluator is scalar-generic; units erase here, GQ5): the
    /// free variables, then the defined ones evaluated in
    /// [`Self::definition_order`] ([`Self::bind_definitions`]).
    ///
    /// One bound at `f64` for reading is [`Self::nominal_env`].
    pub fn var_env<T: Decide>(&self) -> VarEnv<T> {
        let bindings = self
            .free_vars()
            .map(|(id, free)| {
                // The nominal alone crosses into evaluation: a
                // distribution is document metadata the scalar channel
                // never sees (E1).
                let v = match *free {
                    FreeVar::Continuous { dim, value, .. } => ParamValue::Continuous {
                        dim,
                        value: crate::expr::authored(value),
                    },
                    FreeVar::Count { value } => ParamValue::Count(value),
                };
                (id, v)
            })
            .collect();
        let mut env = VarEnv {
            bindings,
            ..VarEnv::default()
        };
        self.bind_definitions(&mut env);
        env
    }

    /// **The environment every nominal reading of the document is taken
    /// in**: [`Self::var_env`] at `f64`, bound once and kept, so a reader
    /// that evaluates many expressions binds each definition once.
    pub fn nominal_env(&self) -> &VarEnv<f64> {
        self.kept.env.get_or_init(|| self.var_env())
    }

    /// **Bind every defined variable** in `env` from its definition,
    /// evaluated over `env` in [`Self::definition_order`] at `env`'s
    /// scalar — so a defined variable carries its inputs' enclosure,
    /// tangent or symbol. Every environment door ends here, and so does
    /// the seed door after it seeds a free variable. A definition that
    /// refuses binds nothing and records its refusal, which each
    /// reader then refuses with ([`crate::EvalError::DefinitionRefused`]).
    pub fn bind_definitions<T: Decide>(&self, env: &mut VarEnv<T>) {
        crate::kept::derived();
        // An output has no value outside its operation's evaluation: its
        // reader refuses saying so, in its own words.
        for (&id, var) in self.vars.iter() {
            if var.def().output().is_some() {
                env.bindings.remove(&id);
                env.refused
                    .insert(id, crate::EvalError::OutputRead { var: id });
                env.written.insert(id, ());
            }
            // An index has a value in one member's evaluation alone
            // ([`Self::bind_member`]).
            if var.def().index().is_some() {
                env.bindings.remove(&id);
                env.refused
                    .insert(id, crate::EvalError::IndexOutsideMember { var: id });
            }
        }
        for id in self.definition_order() {
            self.bind_definition(id, env);
        }
    }

    /// **`env` at one member** (D10 `[repetition]`): each index of `at`
    /// bound to its value, and every definition reaching one of them
    /// bound again over those values, in definition order.
    pub(crate) fn bind_member<T: Decide>(&self, env: &mut VarEnv<T>, at: &[(VarId, i64)])
    where
        P: crate::program::ProfilePayload,
    {
        for &(index, value) in at {
            env.refused.remove(&index);
            env.bindings.insert(index, ParamValue::Count(value));
        }
        // A definition reaching two of the indices is bound once, and
        // the places put those of every index in one definition order.
        let reaching: BTreeMap<usize, VarId> = at
            .iter()
            .flat_map(|&(index, _)| self.definitions_reaching(index))
            .copied()
            .collect();
        for id in reaching.into_values() {
            self.bind_definition(id, env);
        }
    }

    /// **Bind the one defined variable `id`** in `env` from its
    /// definition, evaluated over `env` at `env`'s scalar, or record its
    /// refusal ([`Self::bind_definitions`]' step). Nothing for a
    /// variable that is not defined.
    pub(crate) fn bind_definition<T: Decide>(&self, id: VarId, env: &mut VarEnv<T>) {
        let Some(expr) = self.vars.get(&id).and_then(|v| v.def().defined()) else {
            return;
        };
        env.bindings.remove(&id);
        env.refused.remove(&id);
        env.turns.remove(&id);
        if self.var_names.contains_key(&id) {
            env.written.remove(&id);
        } else {
            env.written.insert(id, ());
        }
        let bound = if expr.dim() == Dimension::Count {
            crate::expr::eval_count(expr, env).map(ParamValue::Count)
        } else {
            crate::expr::eval(expr, env).map(|value| ParamValue::Continuous {
                dim: expr.dim(),
                value,
            })
        };
        match bound {
            Ok(bound) => {
                env.bindings.insert(id, bound);
                // The form rides beside the value: a rotation by this
                // variable reads its sine and cosine from it.
                let counts = |v| match env.bindings.get(&v) {
                    Some(ParamValue::Count(n)) => Some(*n),
                    _ => None,
                };
                if let Some(turns) = expr.constant_turns(|v| env.turns.get(&v).copied(), counts) {
                    env.turns.insert(id, turns);
                }
            }
            Err(refusal) => {
                env.refused.insert(id, refusal);
            }
        }
    }
}

/// The node count of `expr` with every reader of a variable in `sizes`
/// counted as that variable's expansion, saturating at `cap`.
fn expanded_size(expr: &Expr, sizes: &BTreeMap<VarId, usize>, cap: usize) -> usize {
    let mut total = 0usize;
    let mut stack = vec![expr];
    while let Some(at) = stack.pop() {
        total = total.saturating_add(match at.kind() {
            crate::expr::ExprKind::Var(var) => sizes.get(var).copied().unwrap_or(1),
            _ => 1,
        });
        if total >= cap {
            return cap;
        }
        stack.extend((0..2).filter_map(|i| at.child(i)));
    }
    total
}

/// **The tips of a document's dead chains** ([`Doc::unused`]): what
/// the `unused` check reports.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Unused {
    /// The operations none of whose outputs is used, in id order.
    pub operations: Vec<RecipeNodeId>,
    /// The named variables nothing uses, in id order, but for those a
    /// listed operation defines.
    pub vars: Vec<VarId>,
}

/// **The adjacency of a document's definitions** ([`Doc::definition_edges`]),
/// by declaration position: each defined variable's live reads, and
/// each variable's definers in declaration order.
struct DefinitionEdges {
    /// The variable ids, in declaration order: what a position indexes.
    ids: Vec<VarId>,
    position: BTreeMap<VarId, usize>,
    reads: Vec<Vec<usize>>,
    definers: Vec<Vec<usize>>,
    /// Whether any definition reads a live variable.
    any: bool,
}

/// **A definition fault no door admits**, as [`Doc::expansion_fault`]
/// finds it: the edit door and the load walk each speak it as their
/// own refusal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ExpansionFault {
    /// `var`'s definition reads it back, through `through` (from `var` on).
    Cycle { var: VarId, through: Vec<VarId> },
    /// `var`'s expansion holds `nodes` expression nodes, past the bound.
    TooLarge { var: VarId, nodes: usize },
}

impl<P: PartialEq + crate::program::ProfilePayload> Doc<P> {
    /// Bit-semantic document equality (spec D7's replay-identity
    /// comparator; M4 PR 1 review non-blocker): every float field —
    /// expression literals, continuous doc params, recorded ε —
    /// compares by BITS; ids, order, structure, metadata compare
    /// structurally. `PartialEq` on `Doc` remains IEEE-semantic
    /// (conflates `±0.0`); use THIS for replay pins and audits.
    pub fn bit_eq(&self, other: &Doc<P>) -> bool {
        // Destructured, so a field added to `Doc` has to say here how
        // it compares.
        let Self {
            id,
            mint,
            nodes,
            vars,
            var_names,
            epsilon,
            witnesses,
            metadata,
            appearance,
            labels,
            product,
            // Derived from the fields above, and equal in every document.
            kept: _,
        } = self;
        *id == other.id
            && *mint == other.mint
            && epsilon.to_bits() == other.epsilon.to_bits()
            // Witness bytes are exact data (no float semantics to
            // conflate) — structural equality IS bit equality here.
            && *witnesses == other.witnesses
            && *metadata == other.metadata
            // Appearance attrs are float-free by construction
            // (integers/bools/strings), and D7 metadata floats compare
            // BY BITS through `MetaValue`'s own `PartialEq` — so
            // structural equality IS bit equality here.
            && *appearance == other.appearance
            && *labels == other.labels
            && *product == other.product
            && nodes.len() == other.nodes.len()
            && nodes.iter().all(|(id, node)| {
                other
                    .nodes
                    .get(id)
                    .is_some_and(|theirs| node.bit_eq(theirs))
            })
            && *var_names == other.var_names
            && vars.len() == other.vars.len()
            && vars.iter().all(|(id, var)| {
                other
                    .vars
                    .get(id)
                    .is_some_and(|theirs| var.bit_eq(theirs))
            })
    }
}

// ---------------------------------------------------------------
// What a node id held in the document may name.
//
// A witness names a sketch. The rule is asked twice, by the edit door
// that writes the witness and by the save/load validator that re-reads
// it, so it lives here, where a `Doc` is in scope. A predicate that
// needs only the node is a `Node` method instead (`Node::input_fault`
// and its siblings); this one needs the document to resolve the id at
// all.
// ---------------------------------------------------------------

/// What makes a witness row's KEY inadmissible ([`witness_site_fault`])
/// — one vocabulary for the witness edit doors and the load door's
/// re-check of the store.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum WitnessSiteFault {
    /// The key names no live node at all.
    NoSuchNode,
    /// The key names a live node that bears no sketch, so there is no
    /// branch for a witness to record a choice about.
    NotSketchBearing,
}

/// **The witness store's key rule, stated once**: a witness is
/// attached to a live node that bears a sketch ([`Node::Profile`] —
/// the v1 sketch node kind; mates extend this at their milestone).
///
/// One predicate with one home, asked by every door that writes a row
/// — [`crate::DocEdit::ReWitness`] and
/// [`crate::DocEdit::ReWitnessBulk`] — and by the load door's walk over
/// the store, each naming the answer in its own vocabulary: an id held
/// in the document names a node of a required kind, and the two doors
/// must agree on which ids are admitted.
pub(crate) fn witness_site_fault<P>(doc: &Doc<P>, node: RecipeNodeId) -> Option<WitnessSiteFault> {
    match doc.nodes.get(&node) {
        None => Some(WitnessSiteFault::NoSuchNode),
        Some(Node::Profile(_)) => None,
        Some(_) => Some(WitnessSiteFault::NotSketchBearing),
    }
}

/// **The recorded ε's admission rule**: the run's own, at the K the ε
/// would run at, whose home is [`geom_core::tolerance::eps_admissible`].
/// Asked by the edit door that records an ε
/// ([`crate::DocEdit::SetTolerance`]) and by the save/load validator's
/// snapshot walk, so the two doors and the run's commitment cannot
/// disagree.
pub(crate) fn epsilon_admissible(eps: f64) -> bool {
    geom_core::tolerance::eps_admissible(eps)
}

/// The strict ancestors of `from` in ONE document, visited depth-first
/// over [`Doc::upstream`] in deterministic order; `visit` sees each
/// reached node once. The crate's one transitive walk over reads —
/// [`strict_ancestors`] is it with nothing to refuse.
pub(crate) fn walk_strict_ancestors<P: crate::program::ProfilePayload, E>(
    doc: &Doc<P>,
    from: RecipeNodeId,
    seen: &mut std::collections::BTreeSet<RecipeNodeId>,
    mut visit: impl FnMut(RecipeNodeId) -> Result<(), E>,
) -> Result<(), E> {
    let mut stack: Vec<RecipeNodeId> = doc.upstream(from);
    while let Some(id) = stack.pop() {
        if !seen.insert(id) {
            continue;
        }
        visit(id)?;
        stack.extend(doc.upstream(id));
    }
    Ok(())
}

/// Every node any of `nodes` depends on through its reads in `doc`: one
/// [`walk_strict_ancestors`] over them all, collected.
fn ancestors_of<P: crate::program::ProfilePayload>(
    doc: &Doc<P>,
    nodes: &[RecipeNodeId],
) -> std::collections::BTreeSet<RecipeNodeId> {
    let mut seen = std::collections::BTreeSet::new();
    for &node in nodes {
        let walked: Result<(), core::convert::Infallible> =
            walk_strict_ancestors(doc, node, &mut seen, |_| Ok(()));
        match walked {
            Ok(()) => {}
        }
    }
    seen
}

/// Every node `from` depends on through its reads in `doc`, itself
/// excluded.
pub(crate) fn strict_ancestors<P: crate::program::ProfilePayload>(
    doc: &Doc<P>,
    from: RecipeNodeId,
) -> std::collections::BTreeSet<RecipeNodeId> {
    ancestors_of(doc, &[from])
}

/// `nodes`, and every node any of them depends on through its reads in
/// `doc`.
pub(crate) fn with_ancestors<P: crate::program::ProfilePayload>(
    doc: &Doc<P>,
    nodes: &[RecipeNodeId],
) -> std::collections::BTreeSet<RecipeNodeId> {
    let mut seen = ancestors_of(doc, nodes);
    seen.extend(nodes);
    seen
}

/// **A loop of reads, as its refusal names it** ([`Doc::read_loop`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ReadLoop {
    /// A loop of [`Doc::upstream`] alone, named by a node on it.
    Reads(RecipeNodeId),
    /// A loop only a space read by name closes, named by the node
    /// placed into that space.
    Space(RecipeNodeId),
}

impl ReadLoop {
    /// The node the refusal names.
    pub(crate) fn at(self) -> RecipeNodeId {
        match self {
            Self::Reads(at) | Self::Space(at) => at,
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::panic, clippy::expect_used)]

    use super::{Carrier, Doc, NameCarrier, Readers};
    use crate::appearance::AppearanceRecord;
    use crate::ident::{ContentPin, DocRef, DocumentId};
    use crate::names::{EntityKind, FaceName, StableName};
    use crate::node::{InterfaceCrossing, InterfaceRecord, Node, RecipeNodeId};
    use crate::program::ProfileDoc;
    use geom_core::Tol;

    test_utils::f6_variants! {
        /// **The document's name carriers**, welded to [`Carrier`] by
        /// the match the macro writes: a carrier added to the enum
        /// leaves it non-exhaustive, and the census below compares
        /// this roster against [`Carrier::ALL`] in both directions.
        const CARRIER: Carrier = [Payloads, Selections, Appearance];
    }

    test_utils::f6_variants! {
        /// **The document's kinds of reader**, welded to [`Readers`] as
        /// [`CARRIER`] is to [`Carrier`].
        const READERS: Readers = [Nodes, Definitions, Product];
    }

    fn name(node: u64, kind: EntityKind) -> StableName {
        StableName {
            kind,
            node: RecipeNodeId::new(0, node),
            path: Vec::new(),
        }
    }

    /// **A carrier [`Carrier::ALL`] does not name never walks**:
    /// [`Doc::name_carriers`] is driven by the array.
    ///
    /// One half of the weld is the compiler's: a variant added to
    /// [`Carrier`] does not compile until `Doc::names_in` places it.
    /// The compiler does NOT say the new variant reached the array —
    /// adding one leaves the array's length alone, so a carrier can
    /// be placed, be readable, and be walked by nobody. That is the
    /// case this row holds, and it is the likely one: the author who
    /// adds a field to [`Doc`] is pushed to the match by a broken
    /// build and to the array by nothing.
    ///
    /// A carrier REMOVED from the array is the compiler's again, but
    /// only halfway: dropping an entry alone is a type error, since
    /// the array's length is its type; dropping the length with it
    /// leaves a variant nothing constructs, which is a `dead_code`
    /// warning and an error under the gate's `-D warnings` — for as
    /// long as nothing else constructs it. This row is the answer
    /// that does not depend on that.
    ///
    /// **What it does NOT say.** It says every carrier is WALKED, not
    /// that the arm walking it reads its own field: an arm that read
    /// the wrong field, or yielded nothing, passes this row. Held
    /// elsewhere, and measured rather than assumed — an `Appearance`
    /// arm that yields nothing reds thirteen rows across the crate's
    /// two test binaries, the order row below among them, because
    /// every reader of the enumeration is a reader of that arm. A
    /// per-carrier non-empty row would say nothing those thirteen do
    /// not, so there is none.
    ///
    /// Nor does it say a third carrier gets a `NameCarrier` shape
    /// that suits it. `Payload`/`Store` is a ruled design decision
    /// about the two that exist — a carrying node or none — and a
    /// third that is neither is a design question this row cannot
    /// pose, only the build it breaks can.
    /// **A kind of reader [`Readers::ALL`] does not name never walks**:
    /// [`Doc::read_sites`] is driven by the array, as
    /// [`Doc::name_carriers`] is by [`Carrier::ALL`] (the row below says
    /// why the compiler does not hold this half).
    #[test]
    fn the_reader_roster_is_what_the_walk_iterates() {
        let walked: Vec<String> = Readers::ALL
            .iter()
            .map(test_utils::f6::variant_identifier)
            .collect();
        let walked: Vec<&str> = walked.iter().map(String::as_str).collect();
        if let Some(report) = test_utils::census::set_difference(
            READERS.identifiers(),
            &walked,
            "the `Readers` roster and `Readers::ALL` disagree",
            "in `Readers::ALL` and absent from the roster",
            "in the roster and absent from `Readers::ALL`, which is what `Doc::read_sites` \
             iterates — so this reader is never counted",
        ) {
            panic!("{report}");
        }
    }

    #[test]
    fn the_carrier_roster_is_what_the_walk_iterates() {
        let walked: Vec<String> = Carrier::ALL
            .iter()
            .map(test_utils::f6::variant_identifier)
            .collect();
        let walked: Vec<&str> = walked.iter().map(String::as_str).collect();
        if let Some(report) = test_utils::census::set_difference(
            CARRIER.identifiers(),
            &walked,
            "the `Carrier` roster and `Carrier::ALL` disagree",
            "in `Carrier::ALL` and absent from the roster",
            "in the roster and absent from `Carrier::ALL`, which is what `Doc::name_carriers` \
             iterates — so this carrier is never walked",
        ) {
            panic!("{report}");
        }
    }

    /// **Both carriers, in the contracted order**: every payload name
    /// in id order, then every store key in the store's own order.
    ///
    /// The fixture makes the second half falsifiable: both store keys
    /// are minted by a node that sorts BEFORE either payload name, so
    /// a walk that merged the two carriers into one sorted list — or
    /// ran the store first — puts them at the front instead of the
    /// back.
    ///
    /// DM7's report is this walk filtered on the deleted node, so
    /// this order is the clause's payload-strands-before-store-strands
    /// order; `dm7_delete_strands` holds that end of it at the door.
    /// The fixture is built by poking `Doc`'s fields, not through
    /// the edit doors: in-crate reach spells that state in a few lines
    /// and keeps the row's subject the walk rather than the door.
    #[test]
    fn name_carriers_reads_the_payloads_then_the_store() {
        let mut doc: ProfileDoc = Doc::empty_derived("carriers", Tol::witness());
        let painted_a = name(0, EntityKind::Face);
        let painted_b = name(1, EntityKind::Face);

        // The payload shape this walk reaches: an instance's interface
        // record. Its crossing's `outer` is a name in THIS
        // document and is carried by the INSTANCE — which is what a
        // DM7 strand over it names — while its `inner` is no name of
        // this document at all (`Node::payload_names`' arm says why),
        // so its absence below is asserted by the same equality.
        let crossed = name(11, EntityKind::Face);
        doc.nodes_mut().insert(
            RecipeNodeId::new(0, 2),
            Node::InstantiatePart {
                doc_ref: DocRef {
                    id: DocumentId::derive("carriers-part"),
                    pin: ContentPin([7u8; 32]),
                },
                interface: InterfaceRecord {
                    crossings: vec![InterfaceCrossing::Mate {
                        outer: FaceName::new(crossed.clone()).expect("the fixture spells a face"),
                        inner: FaceName::new(name(12, EntityKind::Face))
                            .expect("the fixture spells a face"),
                    }],
                },
                target: crate::VarId::WORLD,
                constraints: Vec::new(),
            },
        );
        let body = crate::VarId::new(0, 9);
        for key in [&painted_b, &painted_a] {
            doc.appearance.insert(
                crate::appearance::AppearanceKey::new(body, key.clone()),
                AppearanceRecord::default(),
            );
        }

        assert_eq!(
            doc.name_carriers().collect::<Vec<_>>(),
            vec![
                NameCarrier::Payload {
                    node: RecipeNodeId::new(0, 2),
                    name: &crossed,
                },
                NameCarrier::Store {
                    body,
                    name: &painted_a,
                },
                NameCarrier::Store {
                    body,
                    name: &painted_b,
                },
            ],
            "the walk is `Carrier::ALL`'s order: id order over the payloads, then the \
             store's own key order"
        );
    }

    /// A document holding `a := b + c` and `b := a`, written past
    /// the doors (which refuse it, as the load walk does), both named
    /// (an unnamed definition is a slot's formula, whose refusal is the
    /// slot's own — `VarEnv::written`): the shape
    /// [`Doc::definition_order`] and [`Doc::bind_definitions`] still
    /// answer for.
    fn cyclic() -> (ProfileDoc, crate::var::VarId, crate::var::VarId) {
        use crate::expr::{Dimension, Expr};
        use crate::var::{Var, VarId};
        let mut doc = ProfileDoc::empty_derived("doc-cyclic", Tol::witness());
        let (a, b) = (VarId::new(0, 1), VarId::new(0, 2));
        let read = |var| Expr::var(var, Dimension::Length);
        let one = read(VarId::new(0, 3));
        doc.vars_mut().insert(
            a,
            Var::written(crate::WrittenDef::Defined(
                Expr::add(read(b), one).expect("lengths add"),
            )),
        );
        doc.vars_mut()
            .insert(b, Var::written(crate::WrittenDef::Defined(read(a))));
        doc.var_names_mut()
            .insert(a, super::VarName::from_static("a"));
        doc.var_names_mut()
            .insert(b, super::VarName::from_static("b"));
        (doc, a, b)
    }

    /// A cycle no door admits still orders every variable — the cycle
    /// last, in declaration order — and binds none of it: each refuses
    /// with the read it could not answer, `a` first.
    #[test]
    fn a_cycle_orders_every_variable_and_binds_none() {
        use crate::expr::EvalError;
        let (doc, a, b) = cyclic();
        assert_eq!(doc.definition_order(), vec![a, b]);
        assert_eq!(doc.definition_cycle(a), Some(vec![a, b]));
        let env = doc.var_env::<f64>();
        assert_eq!(env.values().next(), None, "{:?}", env.bindings);
        assert_eq!(
            env.refused.get(&a),
            Some(&EvalError::UnresolvedVar { var: b })
        );
        assert_eq!(
            env.refused.get(&b),
            Some(&EvalError::DefinitionRefused {
                var: a,
                source: Box::new(EvalError::UnresolvedVar { var: b }),
            })
        );
    }

    /// The expansion count saturates one past the bound instead of
    /// counting an exponential tree out.
    #[test]
    fn an_expansion_count_saturates_past_the_bound() {
        use crate::expr::{Dimension, Expr};
        use crate::var::{Var, VarId};
        let mut doc = ProfileDoc::empty_derived("doc-saturate", Tol::witness());
        let w = VarId::new(0, 1);
        doc.vars_mut().insert(
            w,
            Var::written(crate::WrittenDef::Free(super::FreeVar::continuous(
                Dimension::Length,
                1.0,
            ))),
        );
        let mut prev = w;
        for k in 2..40 {
            let id = VarId::new(0, k);
            let read = Expr::var(prev, Dimension::Length);
            doc.vars_mut().insert(
                id,
                Var::written(crate::WrittenDef::Defined(
                    Expr::add(read.clone(), read).expect("adds"),
                )),
            );
            prev = id;
        }
        let sizes = doc.expansion_nodes(&doc.definition_order());
        assert_eq!(sizes[&VarId::new(0, 2)], 3);
        assert_eq!(sizes[&prev], crate::edit::DEFINITION_NODE_BOUND + 1);
    }
}

/// **How a seat reads its variable** ([`Doc::read_fault`]): a
/// construction builds from it, a measure's selection observes it, and
/// only an observer may read a world copy (D10).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Reader {
    /// A construction seat.
    Constructs,
    /// A measure's reference seat, a clearance's seat, or a
    /// selection's own body read: a
    /// selection names faces and builds nothing, so what reads it
    /// decides.
    Observes,
}

impl Reader {
    /// How a seat of `kind` reads: a measure's and a clearance's
    /// observe, every other constructs.
    pub(crate) fn of(kind: crate::SlotKind) -> Self {
        match kind {
            crate::SlotKind::Measured(_) | crate::SlotKind::Cleared => Self::Observes,
            _ => Self::Constructs,
        }
    }
}

/// [`Doc::read_fault`]'s answer, rendered by each door in its own
/// vocabulary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ReadFault {
    /// The variable's kind is not one the seat admits.
    Kind {
        /// The variable's kind.
        found: crate::VarKind,
    },
}

/// **The node defining the space `held` is**, if it is one: its
/// `Space` output's node.
fn space_definer(held: &Var) -> Option<RecipeNodeId> {
    match held.def() {
        VarDef::Output { node, .. } if held.kind() == crate::VarKind::Space => Some(*node),
        _ => None,
    }
}

/// **The space derivation's walk** ([`Doc::space_of`]): a node's space
/// is read off the document's kept table, or, in the one walk that
/// builds it, derived and memoized.
struct SpaceWalk<'d, P> {
    doc: &'d Doc<P>,
    nodes: Spaces<'d>,
}

/// Where a [`SpaceWalk`] reads a node's space.
enum Spaces<'d> {
    /// The document's own table ([`Doc::kept_spaces`]).
    Kept(&'d BTreeMap<RecipeNodeId, VarId>),
    /// The walk building it: what it has derived so far.
    Memo(BTreeMap<RecipeNodeId, Option<VarId>>),
}

impl<'d, P: crate::program::SlotPayload<VarId>> SpaceWalk<'d, P> {
    fn new(doc: &'d Doc<P>) -> Self {
        Self {
            doc,
            nodes: Spaces::Kept(doc.kept_spaces()),
        }
    }

    /// The walk that builds the kept table.
    fn first(doc: &'d Doc<P>) -> Self {
        Self {
            doc,
            nodes: Spaces::Memo(BTreeMap::new()),
        }
    }

    /// The space the construction `id` defines, its own.
    fn own(&self, id: RecipeNodeId) -> Option<VarId> {
        let defined = self.doc.ports_of(id).iter().map(|&(_, var)| var);
        defined
            .filter(|var| self.doc.vars.get(var).and_then(space_definer).is_some())
            .last()
    }

    fn var(&mut self, var: VarId) -> Option<VarId> {
        let held = self.doc.vars.get(&var)?;
        match held.def() {
            _ if space_definer(held).is_some() => None,
            VarDef::Output { node, .. } => self.node(*node),
            VarDef::Select(select) => self.var(select.body.read),
            // A piece of a copy is where the copy is, and a source where
            // the body it reads is.
            VarDef::Pick(pick) => self.var(pick.placement),
            VarDef::Source(_) => self.var(self.doc.source_root(var)?),
            // A pose is in the first space it reaches.
            VarDef::Pose(_) => self.reached_all([var]).first().copied(),
            // A line stands in its profile's coordinates, in no space.
            VarDef::Free(_) | VarDef::Defined(_) | VarDef::Pose2(_) | VarDef::Index(_) => None,
        }
    }

    fn node(&mut self, id: RecipeNodeId) -> Option<VarId> {
        let memo = match &mut self.nodes {
            Spaces::Kept(kept) => return kept.get(&id).copied(),
            Spaces::Memo(memo) => memo,
        };
        if let Some(&held) = memo.get(&id) {
            return held;
        }
        // A read cycle, which no door admits, answers no space rather
        // than recursing.
        memo.insert(id, None);
        let space = match self.doc.nodes.get(&id)? {
            // A copy, or a datum's frame, is in its placement's target.
            node if let Some(&target) = node.placement_target() => Some(target),
            // A `new_space()` defines a space and builds no body.
            Node::Space => None,
            Node::Union { members } | Node::Intersect { members } | Node::Assemble { members } => {
                let first = members.reads().next().map(|read| read.read);
                first.and_then(|read| self.var(read))
            }
            Node::Subtract { from, .. } => self.var(from.read),
            Node::Split { target, .. } => self.var(target.read),
            Node::Mirror { body, .. } => self.var(body.read),
            Node::Fillet { selection, .. } | Node::Chamfer { selection, .. } => {
                self.var(*selection)
            }
            Node::Shell { open: faces, .. } | Node::Draft { walls: faces, .. } => self.var(*faces),
            // A profile drawn on a frame is in the frame's space; a free
            // profile is in none.
            Node::Profile(_) => {
                let Node::Profile(p) = self.doc.nodes.get(&id)? else {
                    unreachable!("matched a profile")
                };
                let reads: Vec<VarId> = p.read_rows().into_iter().map(|(_, &v)| v).collect();
                self.reached_all(reads).first().copied()
            }
            // A sweep of a profile drawn on a frame is in the frame's
            // space; of a free one, in the space it defines.
            Node::Extrude { profile, .. }
            | Node::Revolve { profile, .. }
            | Node::Sweep { profile, .. }
            | Node::Loft { first: profile, .. } => {
                let profile = *profile;
                self.var(profile).or_else(|| self.own(id))
            }
            // A construction is in the space it defines; nothing else
            // reads a body or defines a space.
            _ => self.own(id),
        };
        if let Spaces::Memo(memo) = &mut self.nodes {
            memo.insert(id, space);
        }
        space
    }

    /// Every space `var` reaches, into `out`, each once: a pose read
    /// off two bodies reaches both of theirs.
    fn reached(&mut self, var: VarId, out: &mut Vec<VarId>, seen: &mut BTreeSet<VarId>) {
        if !seen.insert(var) {
            return;
        }
        let Some(held) = self.doc.vars.get(&var) else {
            return;
        };
        let space = match held.def() {
            // A carried pose is in its copy's space, whatever it was
            // read off.
            VarDef::Pose(crate::pose::PoseDef::Carried { copy, .. }) => self.var(*copy),
            VarDef::Pose(def) => {
                let reads: Vec<VarId> = def.reads().into_iter().map(|(_, &r, _, _)| r).collect();
                for read in reads {
                    self.reached(read, out, seen);
                }
                return;
            }
            _ => self.var(var),
        };
        if let Some(space) = space
            && !out.contains(&space)
        {
            out.push(space);
        }
    }

    fn reached_all(&mut self, vars: impl IntoIterator<Item = VarId>) -> Vec<VarId> {
        let mut out = Vec::new();
        for var in vars {
            self.reached(var, &mut out, &mut BTreeSet::new());
        }
        out
    }

    /// [`Doc::space_fault`] of `node`.
    fn fault(&mut self, node: &Node<P>) -> Option<(VarId, VarId)>
    where
        P: crate::program::ProfilePayload,
    {
        let two = |spaces: &[VarId]| match spaces {
            [a, b, ..] => Some((*a, *b)),
            _ => None,
        };
        match (node.placement_target(), node.bundle()) {
            (Some(&target), Some(constraints)) => self.targets_fault(target, constraints),
            _ => {
                let reads = self.reached_all(node.operand_rows().into_iter().map(|(_, var)| var));
                two(&reads)
            }
        }
    }

    /// The first read of `bundle` in the target space, a mate's `to`
    /// or a value's direction or axis, that reads outside `target`, as
    /// the two spaces.
    fn targets_fault(
        &mut self,
        target: VarId,
        bundle: &[crate::mate::Constraint],
    ) -> Option<(VarId, VarId)> {
        let reads = bundle
            .iter()
            .flat_map(|c| c.target_reads().into_iter().copied().collect::<Vec<_>>());
        for read in reads {
            let spaces = self.reached_all([read]);
            if let Some(space) = spaces.into_iter().find(|&space| space != target) {
                return Some((target, space));
            }
        }
        None
    }
}

/// **The one cross-space predicate** under [`Doc::across_spaces`] and
/// [`crate::Evaluation::across_spaces`], over two bodies' derived
/// spaces: `Some` naming the two when they differ, `None` when both
/// are in one or either builds no body.
pub(crate) fn two_spaces(a: Option<VarId>, b: Option<VarId>) -> Option<(VarId, VarId)> {
    let (a, b) = (a?, b?);
    (a != b).then_some((a, b))
}
