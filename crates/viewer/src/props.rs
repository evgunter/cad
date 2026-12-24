//! The property panel's model: the two things it draws rows for — a
//! node's SLOTS ([`slot_rows`]) and the document's VARIABLES
//! ([`variable_rows`]) — their current values, the notation each is
//! written in, and what an edit to each one is allowed to be.
//!
//! # Canonical inside, written units outside
//!
//! Every value that CROSSES this module is canonical metres and
//! radians — [`SlotValue`], [`slot_edit`], every session operation.
//! What changed from v1 (whose ruling was "canonical units and nothing
//! else, the display layer is not a dependency of the panels") is only
//! the last inch: a row now also carries the display unit its literal
//! REMEMBERS ([`SlotRow::unit`]), and the panel divides by that unit's
//! factor to show a number and multiplies by it to author one.
//!
//! The reason it is a change worth making rather than a convenience:
//! the display unit is already stored per literal and already round-
//! trips through persistence — `Formula::literal_with_unit` exists
//! precisely so that "25 mm" comes back as `25 mm` and not as `0.025`.
//! A panel that showed `0.025` was throwing away information the
//! document was carrying for it. The conversion is the parser's own
//! one-multiply semantics in both directions
//! ([`in_written`]/[`from_written`]), so a value authored through this
//! panel and a value authored through the text door are the same bits.
//!
//! Two rules keep the unit from drifting:
//!
//! * **An edit to a number never changes how the number is written.**
//!   [`slot_edit`] takes the slot's STORED unit and re-attaches it, so
//!   dragging a slider cannot silently re-write a literal into another
//!   unit.
//! * **Changing how it is written is its own operation.** That is
//!   `SessionOp::SetSlotUnit`, which rewrites the display unit and
//!   leaves the canonical bits alone.
//!
//! **A document variable keeps both rules, through its own pair of
//! doors.** [`VariableRow::unit`] is the notation its DECLARATION names
//! ([`FreeVar::Continuous`]'s `display_unit`), the panel divides and
//! multiplies by it exactly as it does for a slot ([`shown_in`] /
//! [`authored_in`], through `crate::forms::FieldWriting`), and the
//! two facts move separately: [`variable_edit`] writes a number into a
//! standing declaration and cannot mention the notation, and
//! [`variable_unit_edit`] rewrites the notation and cannot mention the
//! value. Each is a carry-forward edit — `DocEdit::SetVarValue`
//! and `DocEdit::SetVarUnit` read the declaration off the
//! document and reuse it whole — so neither can drop the dimension or
//! the distribution it never names.
//!
//! The variable pair differs from the slot pair in what it is made
//! of, and only there. A slot's unit change rebuilds a literal
//! ([`slot_unit_edit`]) because a literal's whole state is its value
//! and its unit; a variable's rides on the declaration beside the
//! dimension and the distribution, so the kernel carries it forward
//! rather than the panel rebuilding it. Neither door validates: the
//! notation a variable may be written in is
//! `UnitSym::measures`'s answer, asked at the edit door.
//!
//! **A variable is authored in a notation at both of its doors.**
//! [`doc_variable`] mints a declaration through
//! `FreeVar::written_length`/`written_angle` — total doors, so the
//! unit measures the dimension by construction — and the standing
//! row's field reads `50 mm` through the ONE parser a
//! unit-bearing number has in this workspace, `editor_core::parse`.
//! Nothing here maps a symbol to a factor.
//!
//! # Structural is not continuous
//!
//! The recipe's structural/continuous divide is typed, not emergent:
//! a Count slot is edited by `SetStructuralParam` and everything else
//! by `SetParam`, and [`SlotRow::structural`] carries which. The panel
//! never picks the edit arm by inspecting the value.
//!
//! # The expression-driven refusal
//!
//! Dragging a slot that is DRIVEN — by a document variable or by
//! arithmetic — is refused, with an affordance (G4's micro-decision,
//! which names a drag).
//! A number TYPED there is not refused: it replaces the expression, as
//! the same number typed with its unit as text does. [`SlotDriver`] is
//! how a slot says which it is, using only public expression API: a
//! bare literal is a leaf with no variable references, and anything
//! else is driven.
//!
//! **What the affordance offers, measured against this substrate.**
//! The typed expression API has a text door in BOTH directions —
//! `parse_formula` inward and `unparse` outward (issue #1103, closed) —
//! so the panel neither parses nor renders expression text itself. It
//! shows the slot's own source, and hands edited text straight back
//! through the parser. Beside that it still shows what a user needs in
//! order to act on a refusal: the slot's CURRENT VALUE under the
//! document's variables, and the names of the variables driving it,
//! each of which the panel can navigate to and edit as a document
//! variable.
//!
//! # One field for numbers and expressions
//!
//! **Both panel value fields have this shape**, and one function draws
//! them (`crate::widgets::value_field_ops`): the slot row's and the
//! document variable's. What a user types decides which of the
//! field's two doors the edit takes, and [`field_edit`] is the one
//! reading of the text that decides it:
//!
//! * Bare digits mean a number in the field's WRITTEN unit, through
//!   [`from_written`] — `SessionOp::SetSlot` at a slot,
//!   `SessionOp::SetVariable` at a variable — leaving the stored display
//!   unit alone.
//! * **Anything else is text for the field's other door**, including a
//!   number with a unit on it. That is the unit-authoring rule, and it
//!   is one rule rather than two: `25 in` is read by the one parser a
//!   unit-bearing number has, and the literal it yields REMEMBERS `in`
//!   — so the field and the unit picker agree afterwards without
//!   either being told about the other.
//!
//! **The two doors differ in WHERE that text lands.** A slot's text
//! door is `SessionOp::SetSlotExpression`, and `w * 2` drives the slot.
//! A document variable's is `SessionOp::SetVariableText`: a number and
//! its notation (`50 mm`) are the free variable's value, and any
//! other expression DEFINES the variable (`DocEdit::DefineVar`),
//! keeping its identity.
//!
//! A slot field that evaluated to a literal shows its number, spelled
//! exactly in the unit it is written in ([`FieldNumber::text`]); the
//! unit is the picker's to say, not the field's. Every other slot field
//! shows [`field_text`] in its number's place: a driven slot the value its
//! expression equals, with its keyboard edit opening on the source
//! ([`field_source`]). A free variable's always shows its number; a
//! defined variable's row shows its formula ([`defined_rows`]).
//!
//! **Text the field itself produced is not an edit**, at either field
//! — [`echoed`], one function because it is one rule, asked of the
//! render the field actually made.
//!
//! Module kind: **vocabulary** — it names no driver type and no
//! `app`-only crate (`crates/viewer/README.md`, Module boundaries).

use std::collections::{BTreeMap, BTreeSet};

use pncad::document::Formula;
use pncad::document::{
    Dimension, DimensionError, Doc, DocEdit, EvalError, Expr, ExprTree, FreeValue, FreeVar,
    LeafSet, LowerFault, MemberCountFault, Node, NodeErrorKind, ProfileProgram, Reached,
    RecipeNodeId, SlotId, SpokenVar, UnitSym, VarEnv, VarId, VarName, VectorSlot, eval, eval_count,
    spoken_by,
};
use pncad::quantity::{
    Decimal, LengthUnit, ONE, UnitDef, UnitQuantity, WrittenAngle, WrittenLength,
};

/// **Which way [`one_figure_length`] rounds**: the unit door's own
/// vocabulary.
pub use pncad::quantity::Rounding;

/// **`metres` written in `unit` at one significant figure**, rounded
/// as `rounding` says, so a default a form inserts reads as a round
/// number in the unit the person works in (`1 mm`, `0.04 in`). The one
/// home of that rounding: a blend's size and a pattern row's spacing
/// are written through it.
///
/// The figure is the exact number of the unit that `metres` is, rounded
/// at one figure ([`UnitDef::decimal`]). [`Rounding::Up`]
/// holds exactly: the figure is the least whose length, read back in
/// metres, is at least `metres`, so a measure already round to within
/// float noise stays as it is and none comes out below; [`Rounding::Down`]
/// is its mirror, the greatest at most `metres`.
///
/// # Errors
///
/// A value whose figure is not finite (the literal door's refusal).
pub fn one_figure_length(
    metres: f64,
    unit: LengthUnit,
    rounding: Rounding,
) -> Result<Formula, DimensionError> {
    Formula::written_length(WrittenLength::canonical_in(
        one_figure(metres, unit, rounding),
        unit,
    ))
}

/// The length, in metres, [`one_figure_length`] writes; `metres` itself
/// where that is not finite.
pub fn one_figure(metres: f64, unit: LengthUnit, rounding: Rounding) -> f64 {
    let row = unit.def();
    if !metres.is_finite() {
        return metres;
    }
    let figure = match rounding {
        // The least figure whose length is at least `metres`: the one
        // below the exact number where that already reads back so.
        Rounding::Up => {
            let below = row.decimal(metres, 1, Rounding::Down);
            if row.canonical(&below) >= metres {
                below
            } else {
                row.decimal(metres, 1, Rounding::Up)
            }
        }
        // The greatest figure whose length is at most `metres`: the one
        // above the exact number where that already reads back so.
        Rounding::Down => {
            let above = row.decimal(metres, 1, Rounding::Up);
            if row.canonical(&above) <= metres {
                above
            } else {
                row.decimal(metres, 1, Rounding::Down)
            }
        }
        Rounding::Nearest => row.decimal(metres, 1, rounding),
    };
    row.canonical(&figure)
}

/// What is in a slot right now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SlotValue {
    /// A continuous value, canonical metres/radians (or a bare
    /// scalar).
    Continuous(f64),
    /// An exact integer, from a Count slot.
    Count(i64),
}

impl SlotValue {
    /// **The one rule for which arm a widget's `f64` becomes.**
    ///
    /// The DIMENSION decides, and nothing else: a `Count` dimension
    /// takes the count that the value is, as the kernel says it
    /// ([`Formula::count_of`]), and everything else takes it as-is. Not
    /// the widget, not the arm the value currently has, and not the
    /// slot's structurality read separately: `SlotId::is_structural` is
    /// itself defined as "the dimension is Count".
    ///
    /// # Errors
    ///
    /// Those of [`Formula::count_of`], for a value in a `Count` dimension
    /// that is no count. The continuous arm refuses nothing here: its
    /// value reaches `Formula::literal` intact and is refused there.
    pub fn of(dimension: Dimension, value: f64) -> Result<Self, DimensionError> {
        if dimension == Dimension::Count {
            Formula::count_of(value).map(Self::Count)
        } else {
            Ok(Self::Continuous(value))
        }
    }

    /// The value as an `f64`, for a widget that has only one kind of
    /// number. Lossless for every count a recipe can carry.
    pub fn as_f64(self) -> f64 {
        match self {
            Self::Continuous(v) => v,
            Self::Count(v) => v as f64,
        }
    }
}

/// **How far one arrow key moves a field holding a value of
/// `dimension`**, in CANONICAL units (metres, radians). `None` is a
/// field whose dimension is not chosen yet: a bare number. A drag moves
/// by [`Scrub`], which is scaled to the value.
///
/// A tick per dimension and not one number, because the useful range
/// of a field is its dimension's.
pub const fn arrow_tick(dimension: Option<Dimension>) -> f64 {
    match dimension {
        // Half a millimetre.
        Some(Dimension::Length) => 0.0005,
        // A third of a degree.
        Some(Dimension::Angle) => 0.005,
        // A direction or a normal component, whose useful range is
        // about [-1, 1].
        Some(Dimension::Scalar) | None => 0.01,
        // One. A count holds whole numbers: an arrow key adds one tick
        // and rounds, so an integer field at a tick below a half stays
        // where it was.
        Some(Dimension::Count) => 1.0,
    }
}

/// The share of a value one point of drag moves it by, so that a
/// hundred points double it, or take it to nothing.
const SCRUB_SHARE: f64 = 0.01;

/// **How a drag moves a number field**, fixed when the drag starts, in
/// the field's unit: [`SCRUB_SHARE`] of the value a point, so a 3 mm
/// wall and an 80 mm plate each move at a rate that suits them, landing
/// on round numbers of the unit ([`Self::landed`]).
///
/// Fixed at the start rather than read off the value as it moves: a
/// rate that followed the value would shrink on the way to zero and
/// never pass it, and a drag out and back would not come back.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scrub {
    /// The number the drag began on, in the field's unit.
    began: f64,
    /// What one point of drag adds, in the field's unit.
    pub per_point: f64,
    /// The power of ten of the field's unit a drag lands on.
    step: i32,
    /// Whether the field holds whole numbers, which no finer step lands
    /// between.
    whole: bool,
}

impl Scrub {
    /// The drag of a field holding `value` of `dimension`, written in
    /// `unit`.
    ///
    /// **A value of zero says nothing of its own scale**, so a drag from
    /// it is scaled to what it is about: a length by the size, in
    /// metres, of what the picture shows (`shown`; `None` with no
    /// picture), an angle by a quarter turn, and a bare number by one.
    /// A value that is float noise beside that is a zero.
    ///
    /// A count moves by one in ten points at the least, and lands on
    /// whole numbers.
    pub fn of(value: f64, dimension: Dimension, unit: Option<UnitDef>, shown: Option<f64>) -> Self {
        let whole = dimension == Dimension::Count;
        const NOISE: f64 = 1.0e-12;
        let of_a_zero = match dimension {
            Dimension::Length => {
                shown_in(unit, shown.unwrap_or(crate::sketch::NOTHING_DRAWN)).abs()
            }
            Dimension::Angle => shown_in(unit, core::f64::consts::FRAC_PI_2),
            Dimension::Scalar | Dimension::Count => 1.0,
        };
        let about = Some(value.abs())
            .filter(|&own| own > NOISE * of_a_zero)
            .unwrap_or(of_a_zero);
        let least = if whole { 0.1 } else { f64::MIN_POSITIVE };
        let per_point = (about * SCRUB_SHARE).clamp(least, f64::MAX);
        // The least power of ten that is at least half of what a point
        // adds: a point moves the value two steps at the most.
        let step = libm::log10(per_point * 0.5).ceil() as i32;
        Self {
            began: value,
            per_point,
            step: if whole { 0 } else { step },
            whole,
        }
    }

    /// What `points` of drag add, a tenth as much where the drag is
    /// `fine` (Shift held).
    pub fn travel(self, points: f64, fine: bool) -> f64 {
        points * self.per_point * if fine { 0.1 } else { 1.0 }
    }

    /// **Where a drag that has added `travel` lands**: the nearest round
    /// number of the field's unit, a multiple of the drag's power of ten,
    /// or of a tenth of it where the drag is `fine`. Formed by one whole
    /// number and one power of ten, so it is spelled with no float noise
    /// after it.
    ///
    /// **Short of half a step it is the number the drag began on**, round
    /// or not, so a drag out and back changes nothing.
    pub fn landed(self, travel: f64, fine: bool) -> f64 {
        let power = self.step - i32::from(fine && !self.whole);
        if travel.abs() < 0.5 * 10.0_f64.powi(power) {
            self.began
        } else {
            round_at(self.began + travel, power)
        }
    }
}

/// **`value` at the nearest multiple of ten to the `power`**, the float
/// nearest that decimal; `value` itself where the multiple is out of a
/// float's exact whole numbers.
pub fn round_at(value: f64, power: i32) -> f64 {
    // Every power of ten up to here is a float exactly.
    const EXACT: i32 = 22;
    // Past here every float is a whole number.
    const WHOLE: f64 = 9_007_199_254_740_992.0;
    if power.abs() > EXACT {
        return value;
    }
    let ten = 10.0_f64.powi(power.abs());
    let (count, back): (f64, fn(f64, f64) -> f64) = if power < 0 {
        (value * ten, |count, ten| count / ten)
    } else {
        (value / ten, |count, ten| count * ten)
    };
    if !count.is_finite() || count.abs() >= WHOLE {
        return value;
    }
    // A negative that rounds to nothing is nothing, and not `-0`.
    back(count.round(), ten) + 0.0
}

/// **`metres` as the round number of `unit` it was counted in**, less
/// what a float's own multiplying left after it: twelve figures of it,
/// more than a grid's count and its step have between them.
pub fn counted(metres: f64, unit: UnitDef) -> f64 {
    const FIGURES: i32 = 12;
    let shown = unit.quotient(metres);
    if shown == 0.0 || !shown.is_finite() {
        return metres;
    }
    #[allow(clippy::cast_possible_truncation)]
    let first = libm::log10(shown.abs()).floor() as i32;
    from_written(round_at(shown, first + 1 - FIGURES), unit)
}

/// Every unit a value of `dimension` may be written in, read off the
/// closed table (`UnitQuantity::units`) so a unit added to `quantity`
/// appears here the day it lands: none for a count, and the one
/// dimensionless row for a bare scalar.
pub fn unit_options(dimension: Dimension) -> Vec<UnitDef> {
    dimension
        .quantity()
        .into_iter()
        .flat_map(UnitQuantity::units)
        .collect()
}

pub use pncad::quantity::Notation;

/// **The working notation**, as the chrome uses a [`Notation`]: the
/// unit a value nobody wrote is read in, and the literals every
/// creation form writes.
///
/// It is held by the session
/// (`crate::session::DocSession::notation`), persisted through
/// [`crate::prefs::Prefs`] by unit symbol, and never enters the
/// document. The creation forms' unit pickers are its control: a
/// person who authors a profile in millimetres is not then authoring the
/// extrude that consumes it in metres, and reads in millimetres too.
///
/// A literal's own remembered unit always wins over it
/// ([`rendering_unit`]).
pub trait WorkingNotation: Copy {
    /// The unit a value of `dimension` reads in: this notation's for a
    /// length or an angle, the dimensionless row for a bare scalar,
    /// and `None` for a count, which is a number rather than a
    /// quantity.
    fn unit(self, dimension: Dimension) -> Option<UnitDef>;

    /// A `Length` literal from an already-canonical value, remembering
    /// this notation (`WrittenLength::canonical_in`: a form's draft
    /// holds metres whatever its picker shows, so this attaches the
    /// unit without applying it).
    ///
    /// # Errors
    ///
    /// A non-finite value (the literal door's refusal).
    fn length_literal(self, metres: f64) -> Result<Formula, DimensionError>;

    /// An `Angle` literal — [`Self::length_literal`]'s twin.
    ///
    /// # Errors
    ///
    /// A non-finite value.
    fn angle_literal(self, radians: f64) -> Result<Formula, DimensionError>;

    /// Three `Length` literals — a point, a translation.
    ///
    /// # Errors
    ///
    /// A non-finite component.
    fn length_literals(self, v: [f64; 3]) -> Result<[Formula; 3], DimensionError> {
        Ok([
            self.length_literal(v[0])?,
            self.length_literal(v[1])?,
            self.length_literal(v[2])?,
        ])
    }

    /// Two `Length` literals — a point in a sketch frame.
    ///
    /// # Errors
    ///
    /// A non-finite component.
    fn point_literals(self, p: [f64; 2]) -> Result<[Formula; 2], DimensionError> {
        Ok([self.length_literal(p[0])?, self.length_literal(p[1])?])
    }
}

impl WorkingNotation for Notation {
    fn unit(self, dimension: Dimension) -> Option<UnitDef> {
        dimension.quantity().map(|measured| self.unit_of(measured))
    }

    fn length_literal(self, metres: f64) -> Result<Formula, DimensionError> {
        Formula::written_length(WrittenLength::canonical_in(metres, self.length))
    }

    fn angle_literal(self, radians: f64) -> Result<Formula, DimensionError> {
        Formula::written_angle(WrittenAngle::canonical_in(radians, self.angle))
    }
}

/// **The unit a panel row is RENDERED in**: the notation the row's
/// literal remembers, or — for a value nobody wrote — the working
/// `notation`'s.
///
/// The `None` case is not a literal's; a literal always names its unit
/// (`Expr::display_unit` answers `None` only for the kinds that are not
/// literals). It is a COMPUTED value's, which reads in the notation of
/// the person reading it ([`Notation`]). Every reader in this crate
/// chooses through here, so a driven slot, the refusal's affordance, a
/// measure and an assertion cannot read one value two ways.
///
/// `Count` has no units at all — an instance count is a number, not a
/// quantity — and answers `None`.
pub fn rendering_unit(
    dimension: Dimension,
    remembered: Option<UnitDef>,
    notation: Notation,
) -> Option<UnitDef> {
    remembered.or_else(|| notation.unit(dimension))
}

/// A canonical value as it is WRITTEN in `unit`: the float nearest its
/// exact number of the unit ([`UnitDef::quotient`]).
pub fn in_written(canonical: f64, unit: UnitDef) -> f64 {
    unit.quotient(canonical)
}

/// [`in_written`] where that value IS a number, and `None` where the
/// notation cannot name this value at all.
///
/// **A notation is a change of exponent, and an exponent can leave the
/// type.** The divide is by a factor below one for six of the closed
/// table's eight rows, so it is a multiplication UP by up to three
/// decades, and a canonical length above `f64::MAX * MILLI`
/// (`1.7976931348623156e305` m) has no millimetre value — the quotient
/// is `inf`, which a float's own digits spell `inf`. A text reading
/// infinity names no value, and the value it was asked about is one
/// the document holds perfectly well. ([`crate::readout::computed`]
/// is handed the canonical value and tells such a length in the unit,
/// as a decimal no float of the unit holds: `1e309 mm`.)
///
/// **The other end is the same question and is not symmetric.** One
/// row's factor is above one — `pi rad`, at π — so a canonical angle
/// of exactly `5e-324` rad divides to `0.0`, and a text reading zero
/// is a hundred percent away from the value it claims to be, which
/// no told number is (its grid has no floor). It is
/// one value rather than a band because π is barely above one: two
/// subnormals up, the quotient is a subnormal again. Measured, not
/// reasoned: `5e-324 / π == 0.0` and `1e-323 / π == 5e-324`.
///
/// The sweep behind both sentences is `quantity::UNITS` read for its
/// `factor`, every row: `mm` `1e-3`, `cm` `1e-2`, `in` `0.0254` and
/// `deg` `π/180` are below one, `m`, `rad` and the dimensionless row
/// are exactly one, and `pi rad` is π. So the overflow arm is live for
/// four rows and the flush-to-zero arm for one, and a row added to the
/// table is covered the day it lands rather than the day this sentence
/// is updated.
///
/// `None` is a fact about the PAIR and not about either half: the
/// value is a number and the unit is a unit, and the value written in
/// that unit is neither.
pub fn written(canonical: f64, unit: UnitDef) -> Option<f64> {
    // The unit's own question (`UnitDef::number_of`), and this door's
    // addition: a value that is not finite is no number to show in any
    // unit.
    unit.number_of(canonical)
        .filter(|written| written.is_finite())
}

/// What a render says where [`written`] answers `None` — the one
/// spelling of that refusal, so the three renders that can meet it
/// say the same thing.
///
/// It names the unit because the unit is half of what failed: the
/// reader's next move is to write the row in a coarser notation, and
/// a marker that did not say which notation could not name the value
/// would not tell them that.
pub fn no_reading(unit: UnitDef) -> String {
    match unit.symbol() {
        "" => "no reading".to_owned(),
        symbol => format!("no {symbol} reading"),
    }
}

/// A canonical value as text a person reads, written in `unit` and
/// carrying its symbol.
///
/// **The crate's render of a value nobody wrote
/// ([`crate::readout::computed`])**: told on the grid in `unit`, which
/// says every finite value. A value that is not finite names no
/// quantity in any unit and is [`no_reading`], never `inf`.
///
/// A field's text is not this one ([`FieldNumber::text`]): a sentence
/// is not a commit path.
pub fn written_text(canonical: f64, unit: UnitDef) -> String {
    if canonical.is_finite() {
        crate::readout::computed(canonical, unit)
    } else {
        no_reading(unit)
    }
}

/// A written value back to canonical — the number read as its shortest
/// decimal, through the unit's one door ([`UnitDef::canonical_of_float`]),
/// which is the literal semantics `parse_formula` applies to
/// `n <symbol>`. A number typed into a panel field reaches this as the
/// float its text parses to, so it lands on the bits the same text
/// typed into the expression field does where that float's shortest
/// decimal is the text, as it is for every text of at most fifteen
/// significant figures; from sixteen the field's float may have lost a
/// digit the expression field keeps
/// (`work/told/a-float-door-loses-what-the-text-door-keeps.md`).
pub fn from_written(written: f64, unit: UnitDef) -> f64 {
    unit.canonical_of_float(written)
}

/// [`in_written`] over a field that may name NO unit — one canonical
/// value as such a field shows it.
///
/// `None` is not a missing answer here: it is the field that is a
/// number rather than a quantity (a count), whose shown
/// number is its canonical one. Spelled once because both panel fields
/// need it and a hand-written `map_or` at each is the same identity
/// written twice, free to become two.
pub fn shown_in(unit: Option<UnitDef>, canonical: f64) -> f64 {
    unit.map_or(canonical, |unit| in_written(canonical, unit))
}

/// [`written`] over a field that may name NO unit — the number such a
/// field SHOWS, or the unit that cannot name it.
///
/// [`shown_in`]'s total twin, and the question a FIELD has to ask
/// where a sentence asks [`written_text`]: a sentence composes a
/// `String` and can put [`no_reading`] in it, and a field is an
/// `egui::DragValue` handed the `f64` it holds, with no unit in scope
/// and no way to say *this notation cannot name my value* other than
/// not being drawn. So the refusal has to be answered ABOVE the
/// widget, which means the conversion answers it rather than
/// producing `inf` for the formatter to spell.
///
/// `Err` carries the unit rather than nothing, because the caller's
/// next move is [`no_reading`] and the unit is half of what failed —
/// an `Option` here would make every caller reach back for a unit it
/// had just established was the problem, and the arm where it has
/// none is not reachable: a field with no notation cannot fail to
/// name its value in one, which is the `None => Ok` arm below.
pub fn shown_value(unit: Option<UnitDef>, canonical: f64) -> Result<FieldNumber, UnitDef> {
    let shown = match unit {
        None => canonical,
        Some(unit) => written(canonical, unit).ok_or(unit)?,
    };
    Ok(FieldNumber {
        unit,
        canonical,
        shown,
    })
}

/// **The number a slot's value field holds** ([`shown_value`]), in the
/// unit the slot is written in ([`rendering_unit`]); a slot with no one
/// value (it did not evaluate, or it has one per member) holds a zero.
///
/// **A driven slot keeps its field whatever its value reads as.** It
/// shows its reading as text ([`field_text`], which says `no … reading`
/// where the working notation cannot name the value), and the field
/// under that text is its door to the expression. The number the field
/// holds is never written: a drag over a driven slot is refused by the
/// session's driven-slot guard, and a typed number writes what was
/// typed, so a zero held there lands nowhere. The zero is in the
/// field's own unit, which every notation names, so a typed number is
/// read in the unit the field is written in.
pub fn slot_number(row: &SlotRow, notation: Notation) -> Result<FieldNumber, UnitDef> {
    let unit = rendering_unit(row.dimension, row.unit, notation);
    let value = row
        .value
        .as_ref()
        .ok()
        .and_then(Reading::one)
        .map_or(0.0, SlotValue::as_f64);
    match shown_value(unit, value) {
        Err(_) if row.driver.is_driven() => shown_value(unit, 0.0),
        number => number,
    }
}

/// **A field's number: the value it is over, and the float an
/// `egui::DragValue` holds for it** in the unit the field is written
/// in ([`shown_value`]).
///
/// Both, because the field's TEXT is spelled from the value and not
/// from the float: the float is the value's exact number of the unit
/// rounded once, and one float of the unit can stand for two canonical
/// values, so its own digits are not always the value's. What the
/// field shows is [`Self::canonical_of`] spelled exactly in its unit
/// ([`Self::text`]).
///
/// **Made only by [`shown_value`] and [`Self::bare`]**, so the float is
/// always the value's number of the unit, rounded once: the fields are
/// private, and the field's unit is held here alone. A field commits
/// through [`Self::canonical_of`], so what it shows and what it writes
/// are read in one unit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FieldNumber {
    /// The unit the field is written in; `None` is a bare number (a
    /// count), whose shown number is its value.
    unit: Option<UnitDef>,
    /// The value, canonical.
    canonical: f64,
    /// The float of `unit` the widget is bound to.
    shown: f64,
}

impl FieldNumber {
    /// A bare number: no unit, and the number is the value.
    pub const fn bare(value: f64) -> Self {
        Self {
            unit: None,
            canonical: value,
            shown: value,
        }
    }

    /// The unit the field is written in; `None` is a bare number.
    pub const fn unit(self) -> Option<UnitDef> {
        self.unit
    }

    /// The value the field is over, canonical.
    pub const fn canonical(self) -> f64 {
        self.canonical
    }

    /// The float of the field's unit the widget is bound to.
    pub const fn shown(self) -> f64 {
        self.shown
    }

    /// **The text the field shows over its own value**, which a
    /// keyboard edit opens on: [`Self::text`] of the float it holds.
    pub fn seed(self) -> String {
        self.text(self.shown)
    }

    /// **The canonical value the widget's float `value` stands for**:
    /// the field's own value while the widget still holds the float it
    /// was handed, and otherwise what the field's number door makes of
    /// `value` ([`authored_in`]), which is what a drag commits.
    pub fn canonical_of(self, value: f64) -> f64 {
        if value.to_bits() == self.shown.to_bits() {
            self.canonical
        } else {
            authored_in(self.unit, value)
        }
    }

    /// **The text the field shows while the widget holds `value`, and
    /// so the text its keyboard edit opens on**: the value `value`
    /// stands for ([`Self::canonical_of`]) spelled exactly in the
    /// field's unit, positionally and never in exponent form
    /// (`crates/geom-core/README.md`, "A number told to a person"). A
    /// field is edited one character at a time, so a digit typed at the
    /// end of its text lands in the number, not in an exponent.
    ///
    /// The digits are the shortest that type back to the value in the
    /// unit through the TEXT door ([`UnitDef::canonical`] of the decimal
    /// as written; [`UnitDef::shortest`]), so `25 mm` reads `25`, `4e-5 mm`
    /// reads `0.00004`, and a value no short decimal names reads in as
    /// many figures as it takes, up to seventeen. From sixteen figures
    /// the field's own number door (the text read as an `f64` of the
    /// unit, then multiplied out) can land a float away from the value
    /// the text names (`work/told/a-float-door-loses-what-the-text-door-keeps.md`):
    /// what saves an unedited text is the echo veto
    /// ([`echoed`]), and a retyped one that reads as the float the
    /// field holds commits the field's own value ([`Self::canonical_of`]).
    /// A count is a bare
    /// number whose value is an integer, so it reads as its digits.
    /// Nothing bounds the text: a length of `1e300 m` in millimetres
    /// is 304 characters. An `egui::DragValue` is as wide as its text,
    /// so a long one widens its field
    /// (`work/vgeom/a-numeric-field-widens-its-pane-with-its-text.md`).
    ///
    /// A `value` that is not finite reads as std spells it (`inf`,
    /// `NaN`). A finite `value` whose canonical value is not (one past
    /// the format once multiplied out of `pi rad`) reads as its own
    /// digits, the number the field holds and would hand the number
    /// door.
    pub fn text(self, value: f64) -> String {
        let canonical = self.canonical_of(value);
        let exact = |decimal: Decimal| decimal.positional().to_string();
        if canonical.is_finite() {
            exact(self.unit.unwrap_or(ONE.def()).shortest(canonical))
        } else {
            Decimal::of_float(value).map_or_else(|| value.to_string(), exact)
        }
    }
}

/// [`written_text`] over a field that may name NO unit — one canonical
/// value as text a person reads, in the notation such a field shows.
///
/// `None` means what it means in [`shown_in`]: the field is a number
/// rather than a quantity (a count), so there is no conversion to make
/// and no symbol to carry, and it is spelled exactly
/// (`geom_core::Readable`): every count is a different value. A value
/// cannot fail to be nameable in no notation, which is why this
/// answers a `String` where [`written`] answers an `Option`.
///
/// Spelled here rather than as a `map_or` at each caller for
/// [`shown_in`]'s own reason: a hand-written `map_or` is the same
/// identity written twice, free to become two.
pub fn shown_text(unit: Option<UnitDef>, canonical: f64) -> String {
    unit.map_or_else(
        || pncad::geom_core::Readable(canonical).to_string(),
        |unit| written_text(canonical, unit),
    )
}

/// **[`shown_text`], its number rounded TOWARD `toward`**: the text
/// names a value between `canonical` and `toward`, never one past
/// `canonical` on the far side. A proven end is shown toward the
/// current value, so the text never claims more than was proven, and a
/// point proven different is shown away from it (`toward` infinite),
/// so the text never lands inside the proof.
///
/// The grid is [`shown_text`]'s: a number the grid rounded the wrong
/// way is moved one rounding further, until the text reads back on the
/// right side. A value the grid cannot place there is shown as
/// `toward`, which is on the right side by construction.
pub fn shown_text_toward(unit: Option<UnitDef>, canonical: f64, toward: f64) -> String {
    // A count or a bare scalar is told by `Readable`, whose text reads
    // back to the same bits: nothing to round.
    let Some(unit) = unit else {
        return shown_text(None, canonical);
    };
    if !canonical.is_finite() || canonical == toward {
        return written_text(canonical, unit);
    }
    let up = toward > canonical;
    // What the shown number types back as: its decimal through the
    // unit's door (a number of the unit past the float format, `1e309`
    // in millimetres, reads back too).
    let reads_back = |value: f64| {
        pncad::quantity::Decimal::parse(&crate::readout::computed_number(value, unit))
            .map(|number| unit.canonical(&number))
            .filter(|back| back.is_finite())
    };
    let on_side = |back: f64| (up && back >= canonical) || (!up && back <= canonical);
    let Some(back) = reads_back(canonical) else {
        return written_text(toward, unit);
    };
    if on_side(back) {
        return written_text(canonical, unit);
    }
    // The text rounded past `canonical`: move toward `toward` by a step
    // that doubles until the grid rounds the other way. The first step
    // is the miss itself, which is not zero, since the text read back
    // on the wrong side; so the answer is within two grid steps.
    let direction = if up { 1.0 } else { -1.0 };
    let mut step = (canonical - back).abs();
    for _ in 0..128 {
        let candidate = canonical + direction * step;
        if (up && candidate > toward) || (!up && candidate < toward) {
            break;
        }
        if reads_back(candidate).is_some_and(on_side) {
            return written_text(candidate, unit);
        }
        step *= 2.0;
    }
    written_text(toward, unit)
}

/// [`from_written`] over a field that may name no unit — one number
/// read out of such a field, canonical. [`shown_in`]'s inverse, and
/// `None` means what it means there.
pub fn authored_in(unit: Option<UnitDef>, written: f64) -> f64 {
    unit.map_or(written, |unit| from_written(written, unit))
}

/// What decides a slot's value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SlotDriver {
    /// A bare literal: editable in place.
    Literal,
    /// An expression. A drag is refused, and a typed number replaces
    /// it; `variables` are the document variables it references, in
    /// first-seen order and deduplicated — the affordance's navigation
    /// targets.
    Expression {
        /// The variables this expression reads, first-read order, each
        /// as the document speaks it.
        variables: Vec<SpokenVar>,
    },
}

impl SlotDriver {
    /// Classify an expression using public expression API only.
    ///
    /// A bare literal is a LEAF (no child at index 0) that references
    /// no variable. Everything else — a variable reference, or any
    /// arithmetic, however constant — is driven, which is the
    /// conservative direction: a drag that leaves a computed slot alone
    /// is recoverable, one that silently flattens it to a number is not.
    pub fn of(doc: &Doc<ProfileProgram>, expr: &ExprTree<impl LeafSet>) -> Self {
        let mut refs = Vec::new();
        expr.var_reads(&mut refs);
        if refs.is_empty() && expr.child(0).is_none() {
            return Self::Literal;
        }
        let mut read: Vec<VarId> = Vec::new();
        for (var, _) in refs {
            if !read.contains(&var) {
                read.push(var);
            }
        }
        Self::Expression {
            variables: read.into_iter().map(|var| doc.spoken_var(var)).collect(),
        }
    }

    /// Whether an expression drives this slot, so a drag over it is
    /// refused.
    pub fn is_driven(&self) -> bool {
        matches!(self, Self::Expression { .. })
    }
}

/// Why a slot reads nothing.
#[derive(Clone, Debug, PartialEq)]
pub enum SlotFault {
    /// The expression did not evaluate — the kernel's own typed reason
    /// (an unbound variable, a non-finite result).
    Eval(EvalError),
    /// The node LISTED this slot and then carried no expression for it.
    /// A broken `Node::slots`/`Node::expr` postcondition, reported
    /// rather than skipped; see [`slot_row`].
    NoExpression,
    /// The expression reaches indices whose members cannot be listed,
    /// carried as the kernel refuses a family over them and said in the
    /// kernel's own words ([`MemberFault::node_error`]).
    Members {
        /// Why the members cannot be listed.
        fault: Box<MemberFault>,
        /// The kernel's refusal, as the document speaks it.
        said: String,
    },
    /// The expression reads a name the document does not resolve — one
    /// typed into a draft, read before it commits.
    Unresolved(LowerFault),
}

/// **Why the members of the indices an expression reaches cannot be
/// listed** ([`SlotFault::Members`]).
#[derive(Clone, Debug, PartialEq)]
pub enum MemberFault {
    /// It reads the indices of two binders, which no member binds
    /// together.
    Unrelated(VarId, VarId),
    /// An index's count did not evaluate, or is no count an index admits.
    Count(MemberCountFault),
}

impl MemberFault {
    /// The evaluation's refusal of a family reaching these indices, the
    /// one place the kernel words it.
    #[must_use]
    // failure-read: admitted — `MemberFault::node_error` is a slot fault's own method of the same
    // name, speaking the refusal a family over unlistable indices gets; its slot row saying the
    // node's words a second time is
    // `work/chrome/a-family-slots-member-fault-repeats-the-nodes-failure-words-in-properties.md`
    pub fn node_error(self) -> NodeErrorKind {
        match self {
            Self::Unrelated(a, b) => NodeErrorKind::TwoBinders { a, b },
            // failure-read: admitted — `MemberFault::node_error` is a slot fault's own method of
            // the same name, speaking the refusal a family over unlistable indices gets; its slot
            // row saying the node's words a second time is
            // `work/chrome/a-family-slots-member-fault-repeats-the-nodes-failure-words-in-properties.md`
            Self::Count(fault) => fault.node_error(),
        }
    }

    fn slot_fault(self, doc: &Doc<ProfileProgram>) -> SlotFault {
        // failure-read: admitted — `MemberFault::node_error` is a slot fault's own method of the
        // same name, speaking the refusal a family over unlistable indices gets; its slot row
        // saying the node's words a second time is
        // `work/chrome/a-family-slots-member-fault-repeats-the-nodes-failure-words-in-properties.md`
        let said = crate::nodes::said_in(doc, &spoken_by(&self.clone().node_error(), doc));
        SlotFault::Members {
            fault: Box::new(self),
            said,
        }
    }
}

/// Its sentence: the kernel's refusal said by `by`, its variables
/// mentions.
impl pncad::document::Say for SlotFault {
    fn say(
        &self,
        f: &mut pncad::document::Sentence,
        by: pncad::document::Speaker<'_>,
    ) -> core::fmt::Result {
        match self {
            Self::Eval(error) => {
                f.append(pncad::document::Said(error, by).sentence());
                Ok(())
            }
            Self::NoExpression => {
                f.append("the node lists this slot but carries no expression for it".into());
                Ok(())
            }
            Self::Members { said, .. } => {
                f.append(said.as_str().into());
                Ok(())
            }
            Self::Unresolved(fault) => {
                f.append(fault.to_string().into());
                Ok(())
            }
        }
    }
}

impl core::fmt::Display for SlotFault {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        // docless-speaker: admitted — a type's `Display` (`display_said(self, Speaker::TAG, f)`):
        // its spelling with no document, which no pane paints; a painted surface says the value by
        // its document (`Said`), and the painted-run check reads what it paints
        crate::nodes::display_said(self, pncad::document::Speaker::TAG, f)
    }
}

/// **What a slot reads**: one value, or one per member where its
/// expression reaches an index, which outside a member has none.
#[derive(Clone, Debug, PartialEq)]
pub enum Reading {
    /// The expression reaches no index.
    One(SlotValue),
    /// The expression reaches an index.
    PerMember(MemberValues),
}

impl Reading {
    /// The one value; `None` for a reading per member, which has none.
    #[must_use]
    pub fn one(&self) -> Option<SlotValue> {
        match self {
            Self::One(value) => Some(*value),
            Self::PerMember(_) => None,
        }
    }
}

/// **A slot's value at each member** of the indices its expression
/// reaches ([`Reading::PerMember`]).
#[derive(Clone, Debug, PartialEq)]
pub struct MemberValues {
    over: Vec<SpokenVar>,
    members: Vec<(Vec<i64>, Result<SlotValue, EvalError>)>,
}

impl MemberValues {
    /// The values `members` hold over the indices `over`, outermost
    /// first: each member's index values, one per index of `over`, and
    /// the value there or why it has none.
    #[must_use]
    pub fn new(
        over: Vec<SpokenVar>,
        members: Vec<(Vec<i64>, Result<SlotValue, EvalError>)>,
    ) -> Self {
        Self { over, members }
    }

    /// How many members [`Self::spelled`] names before it counts the
    /// rest.
    const SPELLED: usize = 6;

    /// The indices, outermost first.
    #[must_use]
    pub fn over(&self) -> &[SpokenVar] {
        &self.over
    }

    /// Each member in index order: its index values, one per index of
    /// [`Self::over`], and the slot's value there or why it has none.
    pub fn members(&self) -> &[(Vec<i64>, Result<SlotValue, EvalError>)] {
        &self.members
    }

    /// The indices, as a sentence names them.
    fn indices(&self) -> String {
        let names: Vec<String> = self.over.iter().map(crate::nodes::spelled_var).collect();
        names.join(", ")
    }

    /// A member, as a sentence names it: `k = 2`.
    fn member(&self, at: &[i64]) -> String {
        let at: Vec<String> = self
            .over
            .iter()
            .zip(at)
            .map(|(index, value)| {
                format!(
                    "{index} = {value}",
                    index = crate::nodes::spelled_var(index)
                )
            })
            .collect();
        at.join(", ")
    }

    fn refused(&self) -> impl Iterator<Item = (&Vec<i64>, &EvalError)> {
        self.members
            .iter()
            .filter_map(|(at, value)| value.as_ref().err().map(|error| (at, error)))
    }

    /// **The least member's value and the greatest's**, in the working
    /// `notation`: what a driven field shows in its number's place. One
    /// value where every member has it; [`NO_VALUE`] and how many
    /// refused where any did, so a refused member is never read past.
    #[must_use]
    pub fn span(&self, dimension: Dimension, notation: Notation) -> String {
        let refused = self.refused().count();
        if refused > 0 {
            return format!(
                "{NO_VALUE} ({refused} of {} members refused)",
                self.members.len()
            );
        }
        let values = self
            .members
            .iter()
            .filter_map(|(_, value)| value.as_ref().ok().map(|value| value.as_f64()));
        let Some((least, greatest)) = values.fold(None, |held: Option<(f64, f64)>, value| {
            Some(held.map_or((value, value), |(lo, hi)| (lo.min(value), hi.max(value))))
        }) else {
            return format!("{} has no members", self.indices());
        };
        let text = |value| computed_text(dimension, value, notation);
        if least == greatest {
            text(least)
        } else {
            format!("{} … {}", text(least), text(greatest))
        }
    }

    /// **Each member and its value**, the first [`Self::SPELLED`] of
    /// them, then how many more: `k = 0: 0 mm; k = 1: 70 mm`. A member
    /// that refused reads [`NO_VALUE`]; [`Self::refusals`] says why.
    #[must_use]
    pub fn spelled(&self, dimension: Dimension, notation: Notation) -> String {
        let mut parts: Vec<String> = self
            .members
            .iter()
            .take(Self::SPELLED)
            .map(|(at, value)| {
                let value = value.as_ref().map_or_else(
                    |_| NO_VALUE.to_owned(),
                    |value| computed_text(dimension, value.as_f64(), notation),
                );
                format!("{}: {value}", self.member(at))
            })
            .collect();
        let more = self.members.len().saturating_sub(Self::SPELLED);
        if more > 0 {
            parts.push(format!("and {more} more"));
        }
        if parts.is_empty() {
            return format!("{} has no members", self.indices());
        }
        parts.join("; ")
    }

    /// **Every refusal, once, with the members it refused at** — one
    /// line each, so a refusal's own punctuation never runs into the
    /// next: `refused at k = 3, 7, 9: <refusal>`. A refusal names its first
    /// [`Self::SPELLED`] members, then how many more; past
    /// [`Self::SPELLED`] distinct refusals, a last line counts the
    /// refusals and members left. Empty where no member refused.
    ///
    /// Bounded by [`Self::SPELLED`]² members' names whatever the
    /// family's size, and every refused member is in a count when not
    /// in a name, so no refusal goes unsaid.
    #[must_use]
    pub fn refusals(&self, doc: &Doc<ProfileProgram>) -> Vec<String> {
        // Distinct refusals in the order their first member stands,
        // each with its members, each spoken by `doc` (G4).
        let mut groups: Vec<(String, Vec<&[i64]>)> = Vec::new();
        for (at, error) in self.refused() {
            let said = crate::nodes::said_in(
                doc,
                &pncad::document::Said(error, pncad::document::Speaker::of(doc)).sentence(),
            );
            match groups.iter_mut().find(|(held, _)| *held == said) {
                Some((_, members)) => members.push(at),
                None => groups.push((said, vec![at])),
            }
        }
        let mut lines: Vec<String> = groups
            .iter()
            .take(Self::SPELLED)
            .map(|(said, members)| format!("refused at {}: {said}", self.members_named(members)))
            .collect();
        let rest = &groups[groups.len().min(Self::SPELLED)..];
        if !rest.is_empty() {
            let members: usize = rest.iter().map(|(_, members)| members.len()).sum();
            lines.push(format!(
                "and {} more refusals, at {members} more members",
                rest.len()
            ));
        }
        lines
    }

    /// Members, as a sentence names them: `k = 3, 7, 9` over one index,
    /// `(k, j) = (0, 1), (2, 0)` over more; the first [`Self::SPELLED`],
    /// then how many more.
    fn members_named(&self, members: &[&[i64]]) -> String {
        let one = |at: &[i64]| {
            let values: Vec<String> = at.iter().map(i64::to_string).collect();
            if self.over.len() == 1 {
                values.join(", ")
            } else {
                format!("({})", values.join(", "))
            }
        };
        let mut named: Vec<String> = members
            .iter()
            .take(Self::SPELLED)
            .map(|at| one(at))
            .collect();
        let more = members.len().saturating_sub(Self::SPELLED);
        if more > 0 {
            named.push(format!("and {more} more"));
        }
        let indices = if self.over.len() == 1 {
            self.indices()
        } else {
            format!("({})", self.indices())
        };
        format!("{indices} = {}", named.join(", "))
    }
}

impl core::error::Error for SlotFault {}

/// One editable row of the property panel.
#[derive(Clone, Debug, PartialEq)]
pub struct SlotRow {
    /// The named slot (never an index).
    pub slot: SlotId,
    /// What the row is called ([`Node::slot_label`]).
    pub label: String,
    /// The dimension the slot's expression must have.
    pub dimension: Dimension,
    /// Whether the slot is structural — the `SetStructuralParam`
    /// half of the edit vocabulary.
    pub structural: bool,
    /// Literal, or driven by an expression.
    pub driver: SlotDriver,
    /// What the slot reads under the document's variables — one value,
    /// or one per member where its expression reaches an index — or the
    /// typed reason it reads nothing.
    pub value: Result<Reading, SlotFault>,
    /// The display unit the slot's expression REMEMBERS — `None` only
    /// where there is no literal to remember one, i.e. a slot driven by
    /// an expression. This is the STORED fact, not the shown one: put
    /// it through [`rendering_unit`] for the unit to display in, and
    /// hand it back to [`slot_edit`] unchanged so that editing the
    /// number does not rewrite how the number is written.
    pub unit: Option<UnitDef>,
    /// The slot expression's own SOURCE TEXT (`unparse`), `None` only
    /// where the node lists a slot it carries no expression for.
    ///
    /// It is the text an edit to this slot revises, so it is carried
    /// even for a slot whose value did not evaluate — a slot driven by
    /// an unbound variable is exactly the one a user has to be able
    /// to retype.
    pub source: Option<String>,
}

/// The rows for one node, in the node vocabulary's own slot order.
///
/// Empty for a node that carries no expressions (a boolean, a
/// placement whose constraints carry no rigid offset step) — which is a
/// true statement about that node, not a failure. A placement lists its
/// constraints' frame offsets' rigid-step components, and an edit to
/// one is admitted as adding the constraint would be.
pub fn slot_rows(doc: &Doc<ProfileProgram>, id: RecipeNodeId) -> Vec<SlotRow> {
    let Some(node) = doc.node(id) else {
        return Vec::new();
    };
    node.slots()
        .into_iter()
        .map(|slot| slot_row(doc, id, node, slot))
        .collect()
}

/// One row for a slot the node lists.
///
/// **`Node::slots()` is authoritative**: it is documented as "the
/// domain of `Node::expr`", so a slot it lists and `expr` denies is a
/// broken postcondition in the node vocabulary, not a slot this panel
/// should quietly skip. Dropping it silently is what a `filter_map`
/// here used to do — a fail-loud codebase's panel showing a node with
/// one fewer row than it has and no way to notice.
///
/// The row is still a value, not a panic: the panel says the slot is
/// there and that its value could not be read, which is the same shape
/// every other unreadable value takes here.
fn slot_row(
    doc: &Doc<ProfileProgram>,
    id: RecipeNodeId,
    node: &Node<ProfileProgram>,
    slot: SlotId,
) -> SlotRow {
    let Some(expr) = node.expr(slot).and(doc.slot_expansion(id, slot)) else {
        return SlotRow {
            slot,
            label: node.slot_label(slot),
            dimension: slot_dimension(doc, id, slot),
            structural: slot.is_structural(),
            // No expression to classify. Reported as driven, which is
            // the refusing direction: nothing here should be
            // overwritten with a number on the strength of an
            // invariant that just failed.
            driver: SlotDriver::Expression {
                variables: Vec::new(),
            },
            value: Err(SlotFault::NoExpression),
            unit: None,
            source: None,
        };
    };
    formula_row(
        doc,
        (slot, slot_dimension(doc, id, slot)),
        node.slot_label(slot),
        &expr,
    )
}

/// **The dimension of a value written at `slot` on `node`**: the
/// document's answer ([`Doc::slot_dimension`]), which for a
/// requirement's bound is that of the value it bounds. Where the document
/// fixes none ([`SlotDimension::Unfixed`]) a bare number is a plain
/// number, and one typed with a unit is what the unit says. An address
/// the document does not hold has none but its own: the edit door
/// refuses the address, whatever is offered there.
///
/// [`SlotDimension::Unfixed`]: pncad::document::SlotDimension::Unfixed
#[must_use]
pub fn slot_dimension(doc: &Doc<ProfileProgram>, node: RecipeNodeId, slot: SlotId) -> Dimension {
    doc.slot_dimension(node, slot)
        .dimension()
        .or_else(|| slot.dimension())
        .unwrap_or(Dimension::Scalar)
}

/// **The row of `slot`, of `dimension`, were it written as `expr`**,
/// read under `doc`'s variables: what a slot's row is of the expression
/// it holds, and what a profile editor's field is of an argument its
/// draft holds.
pub(crate) fn formula_row(
    doc: &Doc<ProfileProgram>,
    (slot, dimension): (SlotId, Dimension),
    label: String,
    expr: &Formula,
) -> SlotRow {
    SlotRow {
        slot,
        label,
        dimension,
        structural: slot.is_structural(),
        driver: SlotDriver::of(doc, expr),
        value: reading(doc, expr, dimension),
        unit: expr.display_unit(),
        // As shown and as an edit opens on it: a variable the document
        // no longer declares reads `?`, never its id (G4).
        source: Some(shown_formula(doc, expr)),
    }
}

/// **What `expr` reads under the document's variables**: its one
/// value, or — where it reaches an index, which has a value in one
/// member alone — its value at each member.
///
/// A reading per member evaluates `expr` once per member, and the
/// panel asks for its rows every frame the node is selected: linear in
/// the members (≈4 ms for ten in a debug build, ≈140 ms for a thousand).
/// **Unguarded, deliberately**: a guard is a member count past which
/// the panel reads less, and the reading it would skip is the one that
/// names every refused member ([`MemberValues::refusals`]) and the span
/// over every member ([`MemberValues::span`]) — both wrong when read
/// over some members. The cost is the evaluator's own per member, paid
/// only while such a node is selected; a frame that cannot afford it is
/// a cache over the evaluation, not a cap here.
fn reading(
    doc: &Doc<ProfileProgram>,
    expr: &ExprTree<impl LeafSet>,
    dimension: Dimension,
) -> Result<Reading, SlotFault> {
    let at = |env: &VarEnv<f64>| evaluated(expr, dimension, env);
    let chain = match doc.expr_reach(expr) {
        Reached::Chain(chain) if chain.is_empty() => {
            return at(doc.nominal_env())
                .map(Reading::One)
                .map_err(SlotFault::Eval);
        }
        Reached::Chain(chain) => chain,
        Reached::TwoBinders(a, b) => return Err(MemberFault::Unrelated(a, b).slot_fault(doc)),
    };
    let members = doc
        .member_envs::<f64>(&chain)
        .map(|member| member.map(|member| (member.at, at(&member.env))))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|fault| MemberFault::Count(fault).slot_fault(doc))?;
    Ok(Reading::PerMember(MemberValues::new(
        chain.iter().map(|&index| doc.spoken_var(index)).collect(),
        members,
    )))
}

/// **What `formula` reads now**, its names read as `doc`'s variables;
/// `None` where it names one `doc` does not hold.
pub(crate) fn formula_reading(
    doc: &Doc<ProfileProgram>,
    formula: &Formula,
    dimension: Dimension,
) -> Option<Result<Reading, SlotFault>> {
    Some(reading(doc, &doc.resolve(formula).ok()?, dimension))
}

/// **What a reading nobody wrote shows**: its one value
/// ([`computed_text`], in the working `notation`), the least and the
/// greatest of its values per member ([`MemberValues::span`]), or
/// [`NO_VALUE`] where it reads nothing. The one answer a driven slot's
/// field ([`field_text`]) and a defined variable's field
/// (`crate::pane::properties::defined_showing`) both say.
pub fn reading_text(
    value: &Result<Reading, SlotFault>,
    dimension: Dimension,
    notation: Notation,
) -> String {
    match value {
        Ok(Reading::One(value)) => computed_text(dimension, value.as_f64(), notation),
        Ok(Reading::PerMember(members)) => members.span(dimension, notation),
        Err(_) => NO_VALUE.to_owned(),
    }
}

/// **A value said with what drives it** — the one shape every surface
/// that shows a value an expression may drive says it in:
/// `<name> = <expression> = <value>` where an expression drives it,
/// `<name> = <value>` where it is literal, and without the name where
/// the row says the name beside it (`= <expression> = <value>`, or the
/// value alone).
///
/// A value field says it in two parts: [`Self::head`] ahead of the
/// number, as the field's prefix, and the value in the number's place.
/// A line says it whole (`Display`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Equation<'a> {
    /// What the value is of; `None` where the row names it beside.
    pub name: Option<&'a str>,
    /// The expression driving it, as written; `None` for a literal.
    pub expression: Option<&'a str>,
    /// The value, spelled.
    pub value: String,
}

/// What one word of an [`Equation`] is ([`Equation::words`]).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Part {
    Name,
    Mark,
    Expression,
    Value,
}

impl<'a> Equation<'a> {
    /// **The equation's words, in order** — the one place its marks are
    /// placed: the name, [`DRIVEN`] after a name or ahead of an
    /// expression, the expression and [`DRIVEN`] after it, then the
    /// value. Every spelling of the shape is a run of these words.
    fn words(&self) -> Vec<(Part, &str)> {
        let mut words = Vec::new();
        if let Some(name) = self.name {
            words.push((Part::Name, name));
        }
        if self.name.is_some() || self.expression.is_some() {
            words.push((Part::Mark, DRIVEN));
        }
        if let Some(expression) = self.expression {
            words.push((Part::Expression, expression));
            words.push((Part::Mark, DRIVEN));
        }
        words.push((Part::Value, self.value.as_str()));
        words
    }

    /// `words` said one after another; `None` for none.
    fn said<'w>(words: impl IntoIterator<Item = &'w (Part, &'w str)>) -> Option<String> {
        let words: Vec<&str> = words.into_iter().map(|&(_, word)| word).collect();
        (!words.is_empty()).then(|| words.join(" "))
    }

    /// **What is said ahead of the value**: `<name> = <expression> =`,
    /// `<name> =`, `= <expression> =`, or nothing.
    #[must_use]
    pub fn head(&self) -> Option<String> {
        Self::said(self.words().iter().filter(|(part, _)| *part != Part::Value))
    }

    /// **The longest [`Self::head`] that `fits`**, and whether it had to
    /// cut the expression short: the whole head where it fits, else the
    /// expression's longest beginning that fits followed by `…`, else
    /// `…` alone in the expression's place. The name is never cut: it is
    /// what the field is.
    ///
    /// `fits` is asked of a handful of heads, not one per character: a
    /// longer beginning is never narrower, so the cut point is found by
    /// halving.
    #[must_use]
    pub fn head_fitting(&self, fits: impl Fn(&str) -> bool) -> (Option<String>, bool) {
        let whole = self.head();
        let Some(expression) = self.expression else {
            return (whole, false);
        };
        if whole.as_deref().is_none_or(&fits) {
            return (whole, false);
        }
        let chars: Vec<char> = expression.chars().collect();
        let cut = |kept: usize| {
            let head: String = chars[..kept].iter().collect();
            let cut = format!("{}…", head.trim_end());
            Equation {
                name: self.name,
                expression: Some(&cut),
                value: String::new(),
            }
            .head()
        };
        // The longest kept beginning in `0..len` whose head fits; 0
        // (`…` alone) where none does.
        let (mut fitting, mut over) = (0, chars.len());
        while over - fitting > 1 {
            let mid = fitting + (over - fitting) / 2;
            if cut(mid).as_deref().is_none_or(&fits) {
                fitting = mid;
            } else {
                over = mid;
            }
        }
        (cut(fitting), true)
    }
}

impl core::fmt::Display for Equation<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(&Self::said(&self.words()).unwrap_or_default())
    }
}

/// **What the document says a variable is**: its name where it has
/// one, and the expression that defines it where one does — the parts
/// of its [`Equation`] that are written, carried so the value is spelled
/// when the row is drawn ([`Self::said`]).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Written {
    /// The variable's name, spelled; `None` for an anonymous one.
    pub name: Option<String>,
    /// Its definition where an expression defines it; `None` for a
    /// value.
    pub expression: Option<String>,
}

impl Written {
    /// `var` as `doc` writes it.
    #[must_use]
    pub fn of(doc: &Doc<ProfileProgram>, var: VarId) -> Self {
        let defined = doc
            .var(var)
            .and_then(|held| held.def().defined())
            .map(|expr| Definition::of(doc, expr));
        Self {
            name: doc
                .var_name(var)
                .map(|_| crate::nodes::spelled_var(&doc.spoken_var(var))),
            expression: defined
                .as_ref()
                .and_then(Definition::driving)
                .map(str::to_owned),
        }
    }

    /// **The variable said with `value`** ([`Equation`]): `gap = 2 mm`,
    /// `gap = 2 * t = 2 mm`, or the value alone for an anonymous value.
    /// An anonymous definition has no name to stand ahead of its
    /// expression, and nothing beside it says one, so its expression
    /// stands in the name's place: `2 * t = 2 mm`.
    #[must_use]
    pub fn said(&self, value: String) -> String {
        let (name, expression) = match (&self.name, &self.expression) {
            (None, Some(expression)) => (Some(expression.as_str()), None),
            (name, expression) => (name.as_deref(), expression.as_deref()),
        };
        Equation {
            name,
            expression,
            value,
        }
        .to_string()
    }
}

/// **A slot's value said with what drives it** ([`Equation`]), named
/// `name` where the field or line carries its name: its source and its
/// reading ([`reading_text`]) where an expression drives it or it reads
/// one value per member; a literal's value as it is written, its source,
/// with no expression.
#[must_use]
pub fn slot_equation<'a>(
    row: &'a SlotRow,
    name: Option<&'a str>,
    notation: Notation,
) -> Equation<'a> {
    value_equation(
        name,
        (&row.driver, &row.value, row.dimension),
        row.source.as_deref(),
        notation,
    )
}

/// **A value said with what drives it**, the one split every
/// [`Equation`] of a written value is built by: where an expression
/// drives it or it reads one value per member ([`is_computed`]), its
/// `source` and its reading ([`reading_text`]); a literal, its source
/// as its value, or its reading where it has none.
fn value_equation<'a>(
    name: Option<&'a str>,
    (driver, value, dimension): (&SlotDriver, &Result<Reading, SlotFault>, Dimension),
    source: Option<&'a str>,
    notation: Notation,
) -> Equation<'a> {
    if computed(driver, value) {
        Equation {
            name,
            expression: source,
            value: reading_text(value, dimension, notation),
        }
    } else {
        Equation {
            name,
            expression: None,
            value: source.map_or_else(|| reading_text(value, dimension, notation), str::to_owned),
        }
    }
}

/// Whether a slot's value is one nobody wrote: an expression drives it,
/// or it reads one value per member.
fn is_computed(row: &SlotRow) -> bool {
    computed(&row.driver, &row.value)
}

/// Whether a value `driver` writes and that reads `value` is one nobody
/// wrote.
fn computed(driver: &SlotDriver, value: &Result<Reading, SlotFault>) -> bool {
    driver.is_driven() || matches!(value, Ok(Reading::PerMember(_)))
}

/// **A formula said with what it reads under `doc`** ([`Equation`]),
/// `written` as the person reads it and named `name`
/// ([`value_equation`], `written` its source).
///
/// The formula is read with its names resolved under `doc`
/// (`Doc::resolve`; a name it does not hold reads nothing), and
/// classified as `doc` writes it (`Doc::written`): a read of an
/// anonymous value — what a number typed into a bundle lowers to — is
/// the literal it holds, as a slot's is.
#[must_use]
pub fn formula_equation<'a>(
    doc: &Doc<ProfileProgram>,
    formula: &Formula,
    name: Option<&'a str>,
    written: &'a str,
    notation: Notation,
) -> Equation<'a> {
    let formula = doc.resolve(formula).unwrap_or_else(|_| formula.clone());
    let formula = Expr::try_from(&formula).map_or(formula, |expr| doc.written(&expr));
    value_equation(
        name,
        (
            &SlotDriver::of(doc, &formula),
            &reading(doc, &formula, formula.dim()),
            formula.dim(),
        ),
        Some(written),
        notation,
    )
}

/// **A defined variable's value said with its definition**
/// ([`Equation`]), named `name` where the line carries its name: its
/// formula where that is an expression, and what it reads
/// ([`reading_text`]).
#[must_use]
pub fn defined_equation<'a>(
    row: &'a DefinedRow,
    name: Option<&'a str>,
    notation: Notation,
) -> Equation<'a> {
    Equation {
        name,
        expression: row.definition.driving(),
        value: reading_text(&row.value, row.dimension, notation),
    }
}

/// **A definition as the document writes it** — read once, here, for
/// every row that says a variable's definition ([`DefinedRow`],
/// [`Written`]).
#[derive(Clone, Debug, PartialEq)]
pub struct Definition {
    /// The definition, unparsed (`Doc::unparse`).
    pub formula: String,
    /// Whether it is an expression or a bare literal ([`SlotDriver::of`])
    /// — a count may be either.
    pub driver: SlotDriver,
}

impl Definition {
    /// `expr` as `doc` writes it.
    #[must_use]
    pub fn of(doc: &Doc<ProfileProgram>, expr: &ExprTree<impl LeafSet>) -> Self {
        let formula = shown_formula(doc, expr);
        Self {
            formula,
            driver: SlotDriver::of(doc, expr),
        }
    }

    /// **The expression said ahead of the value** ([`Equation`]): the
    /// formula where it is an expression; nothing for a literal, whose
    /// formula is the value.
    #[must_use]
    pub fn driving(&self) -> Option<&str> {
        self.driver.is_driven().then_some(self.formula.as_str())
    }
}

/// **A formula as the viewer shows it** (G4): `doc`'s text for it, a
/// variable it reads with no name to write it by — the text door's
/// spelling is its id, never shown — read as its value where `doc`
/// holds one (VR2), and as [`NO_VALUE`] where `doc` holds none.
pub fn shown_formula(doc: &Doc<ProfileProgram>, expr: &ExprTree<impl LeafSet>) -> String {
    let mut formula = doc.unparse(expr);
    let mut refs = Vec::new();
    expr.var_reads(&mut refs);
    for (var, _) in refs {
        if doc.var_name(var).is_some() {
            continue;
        }
        let value = match doc.var(var).and_then(|held| held.def().free()) {
            Some(pncad::document::FreeVar::Continuous {
                value,
                display_unit,
                ..
            }) => shown_text(Some(display_unit.def()), *value),
            _ => NO_VALUE.to_owned(),
        };
        formula = formula.replace(&var.to_string(), &value);
    }
    formula
}

/// **What a slot's value field shows INSTEAD of its number**, and
/// `None` where it shows its number.
///
/// **A driven slot shows the value its expression equals** — its
/// [`slot_equation`]'s value, with the expression said ahead of it as
/// the field's prefix ([`Equation::head`]), and the source opening the
/// field's keyboard edit ([`field_source`]). A literal whose value did
/// not evaluate shows its source, which is a literal's and so a number
/// and its unit.
///
/// A literal that evaluated shows its number, and no text over it: the
/// widget spells the number it is dragging ([`FieldNumber::text`]),
/// and a pinned text would freeze the field mid-gesture.
pub fn field_text(row: &SlotRow, notation: Notation) -> Option<String> {
    match (is_computed(row), &row.value) {
        (true, _) => Some(slot_equation(row, None, notation).value),
        (false, Err(_)) => Some(row.source.clone().unwrap_or_default()),
        (false, Ok(_)) => None,
    }
}

/// **A value nobody wrote, as a quantity**: a canonical number and
/// its dimension, spelled only when it is drawn ([`Self::spelled`]).
///
/// Carried unspelled so a row built before the working notation is
/// known — a measure's node row, an assertion's verdict — reads in the
/// notation in force when it is DRAWN, and re-spells the frame that
/// notation changes. Equality is BITWISE over the value: two
/// readings are the same row when they hold the same bits, which is
/// what lets a row that carries one stay `Eq`.
#[derive(Clone, Copy, Debug)]
pub struct Computed {
    /// The value, canonical metres or radians (or a bare number).
    pub canonical: f64,
    /// Its dimension, which picks its unit out of a notation.
    pub dimension: Dimension,
}

impl PartialEq for Computed {
    fn eq(&self, other: &Self) -> bool {
        let Self {
            canonical,
            dimension,
        } = self;
        canonical.to_bits() == other.canonical.to_bits() && *dimension == other.dimension
    }
}

impl Eq for Computed {}

impl Computed {
    /// This value as [`computed_text`] says it in `notation`.
    pub fn spelled(self, notation: Notation) -> String {
        computed_text(self.dimension, self.canonical, notation)
    }
}

/// **A COMPUTED value as the chrome says it**: in the working
/// `notation` ([`rendering_unit`] for a value that remembers no unit)
/// and carrying that unit's symbol, through [`shown_text`] — so
/// bounded by [`crate::readout::MAX_CHARS`] and a symbol.
///
/// One spelling for every computed value the chrome says: a driven
/// slot's field ([`field_text`]), the refusal's affordance
/// (`crate::session::Refusal::affordance_said`), a measure's node row
/// ([`crate::nodes::Readout::Value`]) and an assertion's numbers
/// ([`crate::nodes::Asserted`]) — so one quantity never reads two ways.
/// The symbol is carried because nothing else says the unit: a
/// computed slot's picker says `computed`, and a measure has no picker
/// at all.
pub fn computed_text(dimension: Dimension, canonical: f64, notation: Notation) -> String {
    shown_text(rendering_unit(dimension, None, notation), canonical)
}

/// The mark between a name, the expression driving its value and the
/// value ([`Equation`]): the value is what the expression EQUALS.
pub const DRIVEN: &str = "=";

/// What a driven slot's field shows after [`DRIVEN`] when its
/// expression did not evaluate.
pub const NO_VALUE: &str = "?";

/// **The text a keyboard edit to a slot's field starts from, where
/// that is not the text the field shows**: a driven slot's source.
///
/// [`field_text`] shows a driven slot's value, bounded, and an edit to
/// it revises the expression — so the edit is seeded with the source
/// (`crate::widgets::value_field_ops`), and handing that source back
/// unchanged is an echo like handing back the render. `None` for a
/// literal, whose field's edit starts from what it shows.
pub fn field_source(row: &SlotRow) -> Option<String> {
    row.driver.is_driven().then(|| row.source.clone()).flatten()
}

/// What text typed into a value field MEANS.
#[derive(Clone, Debug, PartialEq)]
pub enum FieldEdit {
    /// A bare number, in the unit the field is written in — the
    /// numeric door, `SessionOp::SetSlot` at a slot and
    /// `SessionOp::SetVariable` at a document variable. Both leave the
    /// notation alone: one re-attaches the slot's stored display unit
    /// and the other carries the declaration forward.
    Number(f64),
    /// Anything else: the text door's, which is `SessionOp::
    /// SetSlotExpression` at a slot and `SessionOp::SetVariableText` at a
    /// document variable. A number carrying a UNIT is this variant at
    /// both — see the module docs' authoring rule — and so is every
    /// expression, which is an edit at one field and a refusal by name
    /// at the other.
    ///
    /// Named for the slot's reading of it because that is the wider
    /// one: a variable's door accepts a strict subset.
    Expression(String),
    /// Nothing was typed. Not an edit, and not a refusal either.
    Empty,
}

/// Read a value field's text (module docs: one field, two doors).
///
/// The test for "a bare number" is `f64`'s own: what Rust reads as a
/// float is a number and everything else is source. That draws the
/// line exactly where the user sees it — `25` is a number, `25 in` is
/// not, `w * 2` is not — and it inherits `1e-3` and `-4` for free.
/// A non-finite spelling (`inf`, `NaN`) reads as a Number here on
/// purpose: `Formula::literal`'s refusal names the problem ("a literal
/// value must be finite"), where the parser would only say the word
/// is not a variable.
pub fn field_edit(text: &str) -> FieldEdit {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return FieldEdit::Empty;
    }
    match trimmed.parse::<f64>() {
        Ok(number) => FieldEdit::Number(number),
        Err(_) => FieldEdit::Expression(trimmed.to_owned()),
    }
}

/// **What refuses `text`, where it is a number alone, as a value of
/// `dimension`**: every value is finite, and a count is a count
/// ([`SlotValue::of`]). `None` for a number it takes, and for any other
/// text, which is the expression door's to answer.
pub(crate) fn number_fault(
    dimension: Dimension,
    text: &str,
) -> Option<pncad::document::DimensionError> {
    match field_edit(text) {
        FieldEdit::Number(number) if !number.is_finite() => {
            Some(pncad::document::DimensionError::NonFiniteLiteral)
        }
        FieldEdit::Number(number) => SlotValue::of(dimension, number).err(),
        FieldEdit::Expression(_) | FieldEdit::Empty => None,
    }
}

/// **Text the field itself produced is not an edit** — the one home
/// of that rule, for both of the panel's value fields.
///
/// `typed` is what the field's parser was handed; `rendered` is what
/// the field's own formatter returned for the value it holds, on the
/// frame the parse ran. The answer is whether the one is the other.
///
/// # Why a field commits anything it was not typed into
///
/// An `egui::DragValue` seeds its keyboard edit with the text it last
/// rendered and writes the parse back when focus leaves, so clicking
/// into a field and clicking away again hands the chrome's own render
/// straight back at it. That text is the value's exact spelling
/// ([`FieldNumber::text`]), and writing it back still costs an undo
/// step for a click nobody meant as one, through the number door's
/// float, which from sixteen figures can land a float away from the
/// value the text names. The number a value moves to on purpose is one
/// a user types, never one the chrome echoed at them.
///
/// # Judged as TEXT, which is what the question is about
///
/// An echo is a text the field produced and a re-type is a text the
/// user produced, and the render is the thing that tells them apart —
/// exactly, with no tolerance to choose and no band for a real edit to
/// fall into. A numeric comparison would have to choose one, and every
/// edit inside it would be discarded.
///
/// It also asks one question of both of a field's doors. A row showing
/// SOURCE rather than a number (a slot driven by an expression, a slot
/// whose value did not evaluate) echoes that source, and the same
/// comparison answers for it; a number typed over it is no echo of
/// anything and takes its door, which is what lets a number replace a
/// driven slot's expression.
///
/// Whitespace is not part of what a field says: the parser trims
/// before reading ([`field_edit`]), so this does too.
pub fn echoed(typed: &str, rendered: &str) -> bool {
    typed.trim() == rendered.trim()
}

/// The display unit a slot's expression currently REMEMBERS — the
/// value [`slot_edit`] must be handed so that writing a number leaves
/// the notation alone.
///
/// One function rather than a field read at each call site because
/// three of them wanted it (the direct write, and both ends of a
/// gesture) and each would otherwise have spelled "the node's
/// expression's display unit, or None if the node or the expression is
/// gone" for itself.
pub fn slot_unit(doc: &Doc<ProfileProgram>, node: RecipeNodeId, slot: SlotId) -> Option<UnitDef> {
    doc.slot_expansion(node, slot)?.display_unit()
}

/// **The variable the document holds under `name`, at its kind's
/// dimension** — free or defined alike, since the declare door refuses
/// a name either holds (`EditError::VarNameTaken`).
pub fn named_variable(doc: &Doc<ProfileProgram>, name: &VarName) -> Option<(VarId, Dimension)> {
    let var = doc.var_named(name.as_str())?;
    Some((var, doc.var(var)?.kind().dimension()?))
}

/// One document-level variable, as the panel shows it.
#[derive(Clone, Debug, PartialEq)]
pub struct VariableRow {
    /// The variable — the row's identity, which a rename does not
    /// move.
    pub var: VarId,
    /// The variable as the panel labels it: its name, or its tag when
    /// it has none.
    pub label: SpokenVar,
    /// Its declared dimension.
    pub dimension: Dimension,
    /// Its exact stored value, canonical.
    pub value: SlotValue,
    /// The display unit the variable was AUTHORED in — `None` only for
    /// a `Count`, which is a number rather than a quantity and has no
    /// notation to name.
    ///
    /// Unlike [`SlotRow::unit`] there is no computed case: a
    /// variable's notation rides with its DECLARATION, beside the
    /// dimension, so a continuous variable always names one. It is
    /// also why no value edit has to carry it — `SetVarValue`
    /// leaves the declaration alone ([`variable_edit`]) where a slot's
    /// literal has to be rebuilt around its unit.
    pub unit: Option<UnitDef>,
}

/// **Whether the variables list draws `var`'s row**: it is declared, a
/// value — free, defined, or an index — and either named or an index.
///
/// An anonymous free or defined variable is written at the slot that
/// reads it (`Doc::written` replaces it by what it holds), so no door
/// names it and a row for it would repeat every literal in the
/// document. An anonymous index is not written away — a placement
/// reads it as itself — so it has a row, spelled by its tag, for its
/// doors to land on (`pane::properties::edit_doors`).
pub fn listed(doc: &Doc<ProfileProgram>, var: VarId) -> bool {
    let Some(held) = doc.var(var) else {
        return false;
    };
    let def = held.def();
    def.index().is_some()
        || (doc.var_name(var).is_some() && (def.free().is_some() || def.defined().is_some()))
}

/// Every free variable the list draws ([`listed`]), declaration order —
/// the order a rename leaves alone, so a row keeps its place when its
/// label changes.
pub fn variable_rows(doc: &Doc<ProfileProgram>) -> Vec<VariableRow> {
    doc.free_vars()
        .filter(|(var, _)| listed(doc, *var))
        .map(|(var, held)| VariableRow {
            var,
            label: doc.spoken_var(var),
            dimension: held.dim(),
            value: match held {
                FreeVar::Continuous { value, .. } => SlotValue::Continuous(*value),
                FreeVar::Count { value } => SlotValue::Count(*value),
            },
            unit: match held {
                FreeVar::Continuous { display_unit, .. } => Some(display_unit.def()),
                FreeVar::Count { .. } => None,
            },
        })
        .collect()
}

/// One defined variable, as the panel shows it: its formula as the
/// document's names write it, in a field that takes a new formula or a
/// value ([`crate::session::SessionOp::SetVariableText`]).
#[derive(Clone, Debug, PartialEq)]
pub struct DefinedRow {
    /// The variable.
    pub var: VarId,
    /// The variable as the panel labels it.
    pub label: SpokenVar,
    /// Its dimension.
    pub dimension: Dimension,
    /// Its definition, as the document writes it.
    pub definition: Definition,
    /// What the definition reads — one value, or one per member where
    /// it reaches an index ([`Reading`]) — or the typed reason it reads
    /// nothing.
    pub value: Result<Reading, SlotFault>,
}

/// **One named source**, as the variables pane lists it (VARIABLES VR4):
/// `bracket = B`, the body it reads, and how many placements read it.
#[derive(Clone, Debug, PartialEq)]
pub struct SourceRow {
    /// The source.
    pub var: VarId,
    /// Its name.
    pub label: SpokenVar,
    /// The body it reads, as a person reads it, or
    /// [`crate::relations::DELETED`] where that body is gone: a delete
    /// leaves a named source to be re-pointed.
    pub body: String,
    /// The placements reading it.
    pub copies: usize,
}

/// Every NAMED source, declaration order: an anonymous one is its
/// placement's own, edited from that placement's "copy of" row.
pub fn source_rows(doc: &Doc<ProfileProgram>) -> Vec<SourceRow> {
    doc.var_ids()
        .iter()
        .filter_map(|&var| {
            doc.var_name(var)?;
            let body = doc.source(var)?.read;
            Some(SourceRow {
                var,
                label: doc.spoken_var(var),
                // A read with a name is live and says itself what it reads:
                // the words are for the body this source reads directly.
                body: if doc.var_name(body).is_some() || doc.unresolved_read(body).is_none() {
                    variable_label(doc, body)
                } else {
                    crate::relations::DELETED.to_owned()
                },
                copies: doc.placements_of_var(var).len(),
            })
        })
        .collect()
}

/// Every defined variable the list draws ([`listed`]), declaration
/// order.
pub fn defined_rows(doc: &Doc<ProfileProgram>) -> Vec<DefinedRow> {
    doc.var_ids()
        .iter()
        .filter_map(|&var| {
            if !listed(doc, var) {
                return None;
            }
            let expr = doc.var(var)?.def().defined()?;
            Some(DefinedRow {
                var,
                label: doc.spoken_var(var),
                dimension: expr.dim(),
                definition: Definition::of(doc, expr),
                value: reading(doc, expr, expr.dim()),
            })
        })
        .collect()
}

/// **An index's count, as its row reads it** (D10 `[repetition]`): the
/// index, its count's formula and what that reads — `None` where `doc`
/// holds no index `var`. A [`DefinedRow`], since a count is edited as a
/// defined variable's formula is, through the variable's doors, which
/// write it by [`index_count_edit`].
pub fn index_count_row(doc: &Doc<ProfileProgram>, var: VarId) -> Option<DefinedRow> {
    let count = &doc.var(var)?.def().index()?.count;
    Some(DefinedRow {
        var,
        label: doc.spoken_var(var),
        dimension: Dimension::Count,
        definition: Definition::of(doc, count),
        value: reading(doc, count, Dimension::Count),
    })
}

/// **Every index**, named or not, declaration order: each has its
/// count row in the variables list ([`index_count_row`], [`listed`]).
pub fn index_vars(doc: &Doc<ProfileProgram>) -> Vec<VarId> {
    doc.var_ids()
        .iter()
        .copied()
        .filter(|&var| {
            doc.var(var)
                .is_some_and(|held| held.def().index().is_some())
        })
        .collect()
}

/// **The indices `node`'s own rows read**, outermost first: a pattern's
/// placement reads its index through its values. Empty where it reads
/// none, or two unrelated ones, which the edit door refuses.
pub fn indices_read(doc: &Doc<ProfileProgram>, node: RecipeNodeId) -> Vec<VarId> {
    doc.node_reach(node)
        .chain()
        .map(<[VarId]>::to_vec)
        .unwrap_or_default()
}

/// **The edit a value GESTURE writes into `slot` on `node`**: a slot
/// reading a typed value moves that value (VARIABLES-DESIGN,
/// INTENT-LITERALS Q6), so the variable keeps its identity, its
/// notation and its distribution, and every other slot takes
/// [`slot_typed_edit`]'s new variable. A value TYPED into the field
/// is [`slot_typed_edit`] whatever the slot reads.
///
/// # Errors
///
/// [`slot_typed_edit`]'s.
pub fn slot_edit(
    doc: &Doc<ProfileProgram>,
    node: RecipeNodeId,
    slot: SlotId,
    value: SlotValue,
    unit: Option<UnitDef>,
) -> Result<DocEdit<ProfileProgram>, pncad::document::DimensionError> {
    if let Some(var) = doc.slot(node, slot)
        && doc.is_typed_value(var)
    {
        return Ok(variable_edit(var, value));
    }
    slot_typed_edit(doc, node, slot, value, unit)
}

/// **The edit a value TYPED at `slot` on `node` writes**: the slot
/// reads a new anonymous free variable holding `value` (VR6; D10's
/// "typing a value in the GUI mints a free variable"), and whatever it
/// read before is no longer read from here. Two slots that read one
/// variable are therefore made two by a value typed at either.
///
/// The structural/continuous divide is decided by the SLOT, which is
/// the only thing that knows: a Count slot takes
/// `SetStructuralParam`, everything else `SetParam`. Returning the
/// edit rather than applying it keeps this a pure function of the
/// request, which is what lets a test assert on the emitted edit.
///
/// `unit` is the display unit the new variable REMEMBERS. A typed
/// number's caller passes the unit its field showed it in (the slot's
/// own, else the working notation's, [`rendering_unit`]) and a gesture
/// the slot's own, which is what makes an edit to the number leave the
/// way it is written alone; the door that changes the unit is
/// `SessionOp::SetSlotUnit`. A `Count` slot has no
/// unit to carry and the argument is ignored for it, which is not a
/// silent drop: `Dimension::Count` has no row in the unit table at all,
/// so there is nothing a caller could legitimately have passed.
///
/// # Errors
///
/// The dimension refusal `Formula::literal` raises for a value that is
/// not finite, and `Formula::literal_with_unit`'s
/// `DisplayUnitMismatch` for a unit that does not measure the slot's
/// dimension — reported rather than silently dropped, because a
/// mismatched unit means the caller's idea of the slot disagrees with
/// the slot's own.
pub fn slot_typed_edit(
    doc: &Doc<ProfileProgram>,
    node: RecipeNodeId,
    slot: SlotId,
    value: SlotValue,
    unit: Option<UnitDef>,
) -> Result<DocEdit<ProfileProgram>, pncad::document::DimensionError> {
    Ok(slot_formula_edit(
        node,
        slot,
        typed_literal(slot_dimension(doc, node, slot), value, unit)?,
    ))
}

/// **A bare number typed at a field is the lone `0`** — the rule is the
/// kernel's own (`Formula::is_zero`, "the lone constant `0`, at any
/// dimension"; DESIGN `[variables.literals]`, GUI-DESIGN G4): every
/// spelling of a zero with no unit (`0`, `0.0`, `-0`, `0e0`) parses to
/// it, and a bare number is one of those exactly when its value is zero.
/// The number door's reading of that rule, for a value that reaches it
/// with no text: a count's `0` too, which reads the integer constant. A
/// zero with a unit (`0 mm`) never reaches the number door.
#[must_use]
pub fn is_lone_zero(value: SlotValue) -> bool {
    matches!(value, SlotValue::Continuous(0.0) | SlotValue::Count(0))
}

/// **The literal a number typed at `dimension` writes**, remembering
/// `unit`: what [`slot_typed_edit`] puts in a slot the document holds,
/// and a field over a draft (a profile editor's, a placement's value, a
/// mate's offset) in its draft, so a typed number means one formula at
/// every field.
///
/// # Errors
///
/// `Formula::literal`'s: a number that is not finite, or a unit of
/// another dimension.
pub fn typed_literal(
    dimension: Dimension,
    value: SlotValue,
    unit: Option<UnitDef>,
) -> Result<Formula, pncad::document::DimensionError> {
    Ok(match (value, unit) {
        (SlotValue::Count(count), _) => Formula::count(count),
        (SlotValue::Continuous(v), None) => Formula::literal(v, dimension)?,
        (SlotValue::Continuous(v), Some(unit)) => Formula::literal_with_unit(v, dimension, unit)?,
    })
}

/// **The edit that makes `slot` on `node` read `var`** — the slot-write
/// gesture an accepted offer emits ([`equal_variables`]). The kind is
/// the door's to check (`EditError::SlotVarKind`).
pub fn slot_read_edit(
    doc: &Doc<ProfileProgram>,
    node: RecipeNodeId,
    slot: SlotId,
    var: VarId,
) -> DocEdit<ProfileProgram> {
    let dimension = slot_dimension(doc, node, slot);
    slot_formula_edit(node, slot, Formula::var(var, dimension))
}

/// `expr` at `slot`, through the edit the slot's side of the
/// structural divide takes.
pub fn slot_formula_edit(
    node: RecipeNodeId,
    slot: SlotId,
    expr: Formula,
) -> DocEdit<ProfileProgram> {
    if slot.is_structural() {
        DocEdit::SetStructuralParam {
            node,
            slot,
            expr,
            fresh: Vec::new(),
        }
    } else {
        DocEdit::SetParam {
            node,
            slot,
            value: expr.into(),
            fresh: Vec::new(),
        }
    }
}

/// One variable a slot's typed value is OFFERED — an existing variable
/// of the same kind holding the same value (D10).
#[derive(Clone, Debug, PartialEq)]
pub struct Offered {
    /// The variable accepting the offer makes the slot read.
    pub var: VarId,
    /// How the offer names it: its name, or for an anonymous variable
    /// the slot that reads it (`the depth of "base" (3fa9c1d2a0b1)`), as VR2
    /// says an unnamed variable reads; its tag where no slot reads it.
    pub label: String,
}

/// **The variables `slot` on `node` is offered**: [`offered_for`] the
/// variable the slot reads. Empty where the slot reads nothing the
/// document holds.
pub fn equal_variables(
    doc: &Doc<ProfileProgram>,
    node: RecipeNodeId,
    slot: SlotId,
) -> Vec<Offered> {
    doc.slot(node, slot)
        .map_or_else(Vec::new, |own| offered_for(doc, own))
}

/// **The variables `own` is offered**: every other variable of its kind
/// whose value equals its own and that it is not already the same as,
/// in declaration order — free variables by their value, defined ones
/// by what their definition evaluates to (D10). Equal is equal at the
/// bits of the canonical value: `5 mm` typed twice is offered, `0.5 cm`
/// against `5 mm` only where the two scale to the same number.
///
/// "Already the same" is VR8's lowering: a variable whose expansion
/// through definitions reads what `own`'s reads is not offered, and a
/// constant (a lone `0`, `turn/4`) lowers to no free variable, so it is
/// neither offered nor draws an offer.
///
/// A default `0` is the constant, so it is never the one offered
/// (GUI-DESIGN G4); a typed `0 mm` is a value like any other, and is
/// offered an existing free `0 mm`.
///
/// Empty where the document holds no `own`, `own` is a constant, or
/// nothing else equals its value.
pub fn offered_for(doc: &Doc<ProfileProgram>, own: VarId) -> Vec<Offered> {
    let Some(kind) = doc.var(own).map(|held| held.kind()) else {
        return Vec::new();
    };
    if doc.lowers_to_constant(own) {
        return Vec::new();
    }
    let value_of = |var: VarId| value_in(doc, doc.nominal_env(), var);
    let Some(value) = value_of(own) else {
        return Vec::new();
    };
    let equal: Vec<VarId> = doc
        .var_ids()
        .iter()
        .copied()
        .filter(|&var| var != own)
        .filter(|&var| doc.var(var).is_some_and(|held| held.kind() == kind))
        // The value first: a pane asks on every frame, and the definitions
        // are walked for the few that are equal.
        .filter(|&var| value_of(var).is_some_and(|other| bit_equal(other, value)))
        .filter(|&var| !doc.lowers_to_constant(var) && !doc.lower_alike(var, own))
        .collect();
    let readers = first_readers(doc, &equal);
    equal
        .into_iter()
        .map(|var| Offered {
            var,
            label: label_among(doc, var, &readers),
        })
        .collect()
}

/// **What `var` holds now**: a free variable its value, a defined one
/// what its definition evaluates to; `None` where the document holds no
/// such variable or it does not evaluate.
pub fn variable_value(doc: &Doc<ProfileProgram>, var: VarId) -> Option<SlotValue> {
    value_in(doc, doc.nominal_env(), var)
}

/// [`variable_value`] in the environment `env`.
fn value_in(doc: &Doc<ProfileProgram>, env: &VarEnv<f64>, var: VarId) -> Option<SlotValue> {
    let dimension = doc.var(var)?.kind().dimension()?;
    let expr = Expr::var(var, dimension);
    evaluated(&expr, dimension, env).ok()
}

/// **What `expr`, of `dimension`, holds in `env`**: a count is evaluated
/// exactly, as an integer, and anything else as a continuous value.
pub(crate) fn evaluated(
    expr: &ExprTree<impl LeafSet>,
    dimension: Dimension,
    env: &VarEnv<f64>,
) -> Result<SlotValue, EvalError> {
    if dimension == Dimension::Count {
        eval_count(expr, env).map(SlotValue::Count)
    } else {
        eval(expr, env).map(SlotValue::Continuous)
    }
}

/// Equal at the bits: `-0.0` is not `0`, where `==` would say it is.
pub fn bit_equal(a: SlotValue, b: SlotValue) -> bool {
    match (a, b) {
        (SlotValue::Continuous(a), SlotValue::Continuous(b)) => a.to_bits() == b.to_bits(),
        (SlotValue::Count(a), SlotValue::Count(b)) => a == b,
        (SlotValue::Continuous(_), SlotValue::Count(_))
        | (SlotValue::Count(_), SlotValue::Continuous(_)) => false,
    }
}

/// **A variable as a person reads it**: its name, or, unnamed, the first
/// slot in document order that reads it (VR2: "the depth of Extrude
/// "base plate""), or, where no slot does, the operation defining it,
/// else [`crate::nodes::UNNAMED_VARIABLE`] — never its id.
pub fn variable_label(doc: &Doc<ProfileProgram>, var: VarId) -> String {
    label_among(doc, var, &first_readers(doc, &[var]))
}

/// [`variable_label`], `readers` holding `var`'s where it has one.
fn label_among(doc: &Doc<ProfileProgram>, var: VarId, readers: &BTreeMap<VarId, String>) -> String {
    doc.var_name(var)
        .map(ToString::to_string)
        .or_else(|| readers.get(&var).cloned())
        .unwrap_or_else(|| crate::nodes::said(&pncad::document::Speaker::of(doc).read(var)))
}

/// **The first slot that reads each unnamed one of `vars`**, as a person
/// reads it, in one walk of the document: a pane that offers many
/// variables asks on every frame, and a walk for each of them costs the
/// square of the document's size.
fn first_readers(doc: &Doc<ProfileProgram>, vars: &[VarId]) -> BTreeMap<VarId, String> {
    let mut unread: BTreeSet<VarId> = vars
        .iter()
        .copied()
        .filter(|&var| doc.var_name(var).is_none())
        .collect();
    let mut readers = BTreeMap::new();
    for id in doc.ids() {
        if unread.is_empty() {
            break;
        }
        let Some(node) = doc.node(id) else { continue };
        for slot in node.slots() {
            if let Some(var) = doc.slot(id, slot).filter(|var| unread.remove(var)) {
                let (of, name) = (node.slot_label(slot), crate::nodes::name_of(doc, id));
                readers.insert(var, format!("the {of} of {name}"));
            }
        }
    }
    readers
}

/// The `FreeVar` a dimension, a value and a NOTATION mint — the
/// add-variable form's declaration, where a declaration really is
/// being authored from parts. Moving an existing variable's value is
/// [`variable_edit`]'s door and re-noting it is [`variable_unit_edit`]'s;
/// neither mints a declaration at all.
///
/// `value` is canonical, as everything crossing this module is, and
/// `unit` is the notation the declaration will REMEMBER — the shape
/// [`slot_edit`] already has, for its reason: the two are independent
/// facts about the thing being authored, and deriving one from the
/// other is how a form comes to author a value it did not mean.
/// `None` is the field that names no notation (a `Count`), and the
/// canonical declaration is right for it.
///
/// **A unit that does not measure `dimension` is a caller's mistake
/// and says so.** The pairing is judged by the declaration's own
/// notation door (`FreeVar::with_display_unit`), and its refusal here
/// is not a fact about the document: quietly minting the canonical
/// declaration would store a notation nobody asked for and report
/// success, and the pairing has no run-time recourse at this seat, so
/// it is `unreachable!` rather than a `Result` nobody could act on. The
/// form hands over the working notation's unit for the dimension
/// (`crate::forms::FieldWriting::of`), which is read off the same
/// dimension.
///
/// **No multiply.** The declaration attaches the notation to an
/// already-canonical value: `value` is canonical whatever `unit` says,
/// so applying the factor here would apply it twice.
pub fn doc_variable(dimension: Dimension, value: SlotValue, unit: Option<UnitDef>) -> FreeVar {
    let value = match value {
        SlotValue::Count(value) => return FreeVar::Count { value },
        SlotValue::Continuous(value) => value,
    };
    let canonical = FreeVar::continuous(dimension, value);
    let Some(unit) = unit else {
        return canonical;
    };
    canonical
        .with_display_unit(UnitSym::from_def(&unit))
        .unwrap_or_else(|refusal| {
            unreachable!(
                "a {dimension} variable was offered {}: {refusal}",
                unit.symbol()
            )
        })
}

/// The edit that changes how a standing variable's value is WRITTEN,
/// leaving its exact value alone — [`variable_edit`]'s mirror over the
/// other field of the declaration, and [`slot_unit_edit`]'s
/// counterpart for a variable.
///
/// Unlike a slot's, this rebuilds nothing: `DocEdit::SetVarUnit`
/// carries the declaration forward, so the dimension, the value and
/// any distribution ride through without this function naming them.
/// The refusals (a variable the document does not hold, a `Count`, a unit that does not
/// measure the declared dimension) belong to the edit door; this is
/// the spelling, not a second validator.
pub fn variable_unit_edit(var: VarId, unit: UnitDef) -> DocEdit<ProfileProgram> {
    DocEdit::SetVarUnit {
        var: var.into(),
        unit: UnitSym::from_def(&unit),
    }
}

/// The edit that writes a new VALUE into an already-declared document
/// variable.
///
/// The panel authors a number and nothing else, so it spells the edit
/// that carries a number and nothing else: `SetVarValue` reads
/// the declaration off the document and keeps it — the dimension and
/// any distribution alike. The panel is therefore structurally unable
/// to delete an annotation it never mentions, rather than remembering
/// to copy one across.
///
/// The refusals (a variable the document does not hold, a kind mismatch) belong to the
/// edit door; this is the spelling, not a second validator.
pub fn variable_edit(var: VarId, value: SlotValue) -> DocEdit<ProfileProgram> {
    DocEdit::SetVarValue {
        var: var.into(),
        value: match value {
            SlotValue::Count(value) => FreeValue::Count(value),
            SlotValue::Continuous(value) => FreeValue::Continuous(value),
        },
    }
}

/// **The edit that gives the index `var` the count `count`** (D10
/// `[repetition]`), keeping what it is declared within — `None` where
/// `doc` holds no index `var`. An index is not a free variable, so its
/// count is redefined (`DocEdit::DefineVar`) where a free variable's
/// value is written.
pub fn index_count_edit(
    doc: &pncad::document::Doc<ProfileProgram>,
    var: VarId,
    count: Formula,
) -> Option<DocEdit<ProfileProgram>> {
    let index = doc.var(var)?.def().index()?;
    Some(DocEdit::DefineVar {
        var: var.into(),
        def: pncad::document::VarDecl::Index {
            count,
            after: index
                .after()
                .map(|w| Formula::var(w, pncad::document::Dimension::Count)),
        },
        fresh: Vec::new(),
    })
}

/// One ROW OF THE PANEL: either a slot on its own, or the three
/// components of a 3-vector shown together.
///
/// # Why the panel groups at all
///
/// A linear pattern's direction is three `SlotId`s and one idea. Shown
/// as three stacked rows it reads as three unrelated numbers that
/// happen to sort adjacently; shown as `direction  [x] [y] [z]` it reads
/// as the vector it is.
/// The grouping is presentation and nothing else — the underlying
/// edits are still per-slot `SetParam`s, one per component, and a
/// gesture on the y field is a gesture on `Origin(Y)`.
///
/// # The grouping is the vocabulary's, not this module's
///
/// Which slots form a vector is `SlotId::component` (see
/// `VectorSlot`), so a vector-valued slot added to the node vocabulary
/// is grouped here without an edit, and one added WITHOUT answering
/// there fails to compile there. This module decides only the layout.
///
/// # A partial family degrades rather than lying
///
/// A group is emitted only when all three components are present. A
/// node listing two of them is a `Node::slots` postcondition break, and
/// the honest rendering of it is the components it actually has, as
/// scalars — not a vector with a hole in it, and not a silently dropped
/// row. This is the same posture `slot_row` takes for a listed slot
/// with no expression.
#[derive(Clone, Debug, PartialEq)]
pub enum SlotGroup {
    /// A slot that is not a vector component, or one whose family is
    /// incomplete.
    Scalar(SlotRow),
    /// One 3-vector, x/y/z in [`pncad::document::Axis3::ALL`] order.
    ///
    /// The rows are BOXED: three of them are three times the size of a
    /// scalar arm, and a `Vec<SlotGroup>` sized for the widest variant
    /// would pay that for every scalar slot in the panel. The indirection
    /// costs one allocation per vector row drawn, which is a per-selection
    /// cost of at most a handful.
    Vector {
        /// Which vector this is.
        family: VectorSlot,
        /// The three component rows, x/y/z.
        rows: Box<[SlotRow; 3]>,
    },
}

impl SlotGroup {
    /// Every row this group shows, in display order — the flattening
    /// that makes "the groups cover exactly the rows" checkable.
    pub fn rows(&self) -> Vec<&SlotRow> {
        match self {
            Self::Scalar(row) => vec![row],
            Self::Vector { rows, .. } => rows.iter().collect(),
        }
    }
}

/// Fold a node's slot rows into panel rows.
///
/// **Order is the vocabulary's.** A group lands where its FIRST
/// component appeared in `rows`, and everything else keeps its
/// position, so the panel's reading order is still `Node::slots`'
/// deterministic order and grouping never reshuffles a node's
/// properties. A family whose components are not adjacent in that
/// order is still grouped — the fact that they are one vector does not
/// depend on the vocabulary having listed them together.
///
/// **Every input row appears in exactly one output group** (the
/// property the suite pins): the walk consumes each row once, by
/// position.
pub fn group_rows(rows: Vec<SlotRow>) -> Vec<SlotGroup> {
    // Which positions hold each family's components, indexed by
    // `Axis3::index` — the recipe's own component order, so the row a
    // panel draws first is the row the document stores first.
    let mut families: Vec<(VectorSlot, [Option<usize>; 3])> = Vec::new();
    for (index, row) in rows.iter().enumerate() {
        let Some((family, axis)) = row.slot.component() else {
            continue;
        };
        let at = match families.iter().position(|(seen, _)| *seen == family) {
            Some(at) => at,
            None => {
                families.push((family, [None; 3]));
                families.len() - 1
            }
        };
        // `at` is a position just read from (or just pushed onto) this
        // very vector, so the miss arm is unreachable; written as a
        // `if let` rather than an index so that no panicking door
        // exists here at all.
        if let Some((_, slots)) = families.get_mut(at) {
            let slot = &mut slots[axis.index()];
            // First component wins a repeated axis; a repeat is a
            // `Node::slots` break, and the extra row falls through to
            // the scalar arm below rather than displacing the one
            // already held.
            if slot.is_none() {
                *slot = Some(index);
            }
        }
    }
    // Only COMPLETE families group; the rest of their rows stay
    // scalars (the degradation rule on `SlotGroup`).
    let complete: Vec<(VectorSlot, [usize; 3])> = families
        .into_iter()
        .filter_map(|(family, slots)| {
            let [x, y, z] = slots;
            Some((family, [x?, y?, z?]))
        })
        .collect();
    let mut taken = vec![false; rows.len()];
    let mut out: Vec<SlotGroup> = Vec::new();
    for (index, row) in rows.iter().enumerate() {
        if taken[index] {
            continue;
        }
        match complete
            .iter()
            .find(|(_, positions)| positions.contains(&index))
        {
            Some(&(family, positions)) => {
                for position in positions {
                    taken[position] = true;
                }
                out.push(SlotGroup::Vector {
                    family,
                    rows: Box::new(positions.map(|position| rows[position].clone())),
                });
            }
            None => {
                taken[index] = true;
                out.push(SlotGroup::Scalar(row.clone()));
            }
        }
    }
    out
}

/// The panel rows for one node: [`slot_rows`] folded by [`group_rows`].
pub fn slot_groups(doc: &Doc<ProfileProgram>, id: RecipeNodeId) -> Vec<SlotGroup> {
    group_rows(slot_rows(doc, id))
}

/// The edit that changes how a slot's literal is WRITTEN, leaving its
/// canonical value bit-identical.
///
/// This is the "here's how I want this number written" door, and it is
/// separate from [`slot_edit`] on purpose: the value and its notation
/// are independent facts about a literal (D7 excludes the unit from
/// expression identity entirely), so an operation that changed both
/// would make it impossible to change either alone.
///
/// # Errors
///
/// [`SlotUnitFault`], per arm — a slot with no expression, one whose
/// expression is not a bare literal, or a unit that does not measure
/// the slot's dimension.
pub fn slot_unit_edit(
    doc: &Doc<ProfileProgram>,
    node: RecipeNodeId,
    slot: SlotId,
    unit: UnitDef,
) -> Result<DocEdit<ProfileProgram>, SlotUnitFault> {
    let value = slot_literal(doc, node, slot)?;
    let expr = Formula::literal_with_unit(value, slot_dimension(doc, node, slot), unit).map_err(
        |source| SlotUnitFault::Dimension {
            called: slot_called(doc, node, slot),
            source,
        },
    )?;
    // The slot's own written value is re-noted in place, keeping the
    // variable (Q6); the check above has refused anything else.
    if let Some(var) = doc.slot(node, slot)
        && doc.is_typed_value(var)
    {
        return Ok(variable_unit_edit(var, unit));
    }
    Ok(DocEdit::SetParam {
        node,
        slot,
        value: expr.into(),
        fresh: Vec::new(),
    })
}

/// **The half of [`slot_unit_edit`] that does not read the unit**: the
/// slot's bare literal value, or the refusal for a slot that has no
/// written notation to change at all.
///
/// A control asks this ahead of the pick. The other half, whether the
/// picked unit measures the slot, is answered at the pick by
/// `slot_unit_edit` itself.
///
/// # Errors
///
/// [`SlotUnitFault::NoExpression`] or [`SlotUnitFault::NotALiteral`].
pub fn slot_literal(
    doc: &Doc<ProfileProgram>,
    node: RecipeNodeId,
    slot: SlotId,
) -> Result<f64, SlotUnitFault> {
    let expr = doc
        .slot_expansion(node, slot)
        .ok_or_else(|| SlotUnitFault::NoExpression {
            node: crate::nodes::Named::of(doc, node),
            slot,
        })?;
    // A display unit belongs to a LITERAL. An expression's value is
    // computed, so there is no authored notation to change — refused
    // rather than silently flattened to the computed number, the same
    // direction `SlotDriver` refuses a drag in. The constant zero a
    // gesture writes (a datum's values) is a literal written in no unit
    // yet.
    expr.literal_or_zero()
        .ok_or_else(|| SlotUnitFault::NotALiteral {
            node: crate::nodes::Named::of(doc, node),
            called: slot_called(doc, node, slot),
        })
}

/// What `node`'s row of `slot` is called ([`Node::slot_label`]).
fn slot_called(doc: &Doc<ProfileProgram>, node: RecipeNodeId, slot: SlotId) -> String {
    doc.node(node)
        .map_or_else(|| slot.label(), |held| held.slot_label(slot))
}

/// Why a display-unit change was refused.
#[derive(Clone, Debug, PartialEq)]
pub enum SlotUnitFault {
    /// The node carries no expression in that slot.
    NoExpression {
        /// The node named, as the document held it.
        node: crate::nodes::Named,
        /// The slot named.
        slot: SlotId,
    },
    /// The slot's expression is computed, so it has no authored
    /// notation to rewrite.
    NotALiteral {
        /// The node, as the document held it.
        node: crate::nodes::Named,
        /// What its row calls the slot.
        called: String,
    },
    /// The unit does not measure the slot's dimension.
    Dimension {
        /// What its row calls the slot.
        called: String,
        /// The expression layer's own refusal, unaltered.
        source: pncad::document::DimensionError,
    },
}

impl core::fmt::Display for SlotUnitFault {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NoExpression { node, slot } => {
                write!(
                    f,
                    "{node} carries no expression in its {} slot",
                    slot.label()
                )
            }
            Self::NotALiteral { node, called } => write!(
                f,
                "the {called} slot on {node} is computed, so it has no written unit to change — \
                 set an expression to change what it says"
            ),
            Self::Dimension { called, source } => {
                write!(
                    f,
                    "the {called} slot cannot be written in that unit: {source}"
                )
            }
        }
    }
}

impl core::error::Error for SlotUnitFault {}

impl SlotUnitFault {
    /// This fault with its node spoken from `doc`, a later version of
    /// the document it was raised in
    /// ([`crate::session::Refusal::respoken`]).
    #[must_use]
    pub fn respoken(self, doc: &Doc<ProfileProgram>) -> Self {
        match self {
            Self::NoExpression { node, slot } => Self::NoExpression {
                node: node.respoken(doc),
                slot,
            },
            Self::NotALiteral { node, called } => Self::NotALiteral {
                node: node.respoken(doc),
                called,
            },
            unspoken @ Self::Dimension { .. } => unspoken,
        }
    }
}

#[cfg(test)]
mod scrub_tests {
    use super::{Scrub, round_at, shown_in};
    use pncad::document::Dimension;
    use pncad::prelude::{DEG, MM};

    /// **What a hundred points of drag add**, by what the field holds: a
    /// value its own size; a zero what it is about, a length what the
    /// picture shows, an angle a quarter turn, a bare number one; and a count at
    /// least ten.
    #[test]
    fn a_hundred_points_add_the_value_or_what_a_zero_is_about() {
        let (mm, deg) = (Some(MM.def()), Some(DEG.def()));
        for (value, dimension, unit, want) in [
            (3.0, Dimension::Length, mm, 3.0),
            (-80.0, Dimension::Length, mm, 80.0),
            (0.0, Dimension::Length, mm, 50.0),
            (3.5e-15, Dimension::Length, mm, 50.0),
            (1.0e-6, Dimension::Length, mm, 1.0e-6),
            (90.0, Dimension::Angle, deg, 90.0),
            (0.0, Dimension::Angle, deg, 90.0),
            (0.0, Dimension::Scalar, None, 1.0),
            (3.0, Dimension::Count, None, 10.0),
            (4000.0, Dimension::Count, None, 4000.0),
        ] {
            let scrub = Scrub::of(value, dimension, unit, Some(0.05));
            let got = 100.0 * scrub.per_point;
            assert!(
                (got - want).abs() < 1e-9,
                "{value} of {dimension:?} adds {got}, not {want}"
            );
        }
    }

    /// A drag lands on the unit's round numbers, a slow one ten times
    /// finer, and a count on whole numbers either way.
    #[test]
    fn a_drag_lands_on_round_numbers() {
        let of = |value, dimension| Scrub::of(value, dimension, None, None);
        let length = of(80.0, Dimension::Length);
        assert_eq!(length.landed(3.4567, false), 83.0);
        assert_eq!(length.landed(3.4567, true), 83.5);
        let count = of(3.0, Dimension::Count);
        assert_eq!(count.landed(1.4, true), 4.0);
    }

    /// **A travel short of half a step is no change**, from a number on
    /// no round figure too, and past it the drag lands on one.
    #[test]
    fn a_drag_short_of_half_a_step_leaves_the_number_it_began_on() {
        let drag = Scrub::of(12.34, Dimension::Length, None, None);
        for travel in [0.0, 1.0e-15, 0.049, -0.049] {
            assert_eq!(drag.landed(travel, false), 12.34, "{travel}");
        }
        assert_eq!(drag.landed(0.07, false), 12.4);
        assert_eq!(drag.landed(0.049, true), 12.39);
    }

    /// Rounding leaves the float nearest the decimal, however the number
    /// came to be, and a number no step divides exactly stands.
    #[test]
    fn a_rounded_number_carries_no_noise() {
        assert_eq!(
            round_at(shown_in(Some(MM.def()), 0.006_000_000_000_000_001), -1),
            6.0
        );
        assert_eq!(round_at(0.1 + 0.2, -1), 0.3);
        assert_eq!(round_at(-0.04, -1).to_bits(), 0.0_f64.to_bits());
        assert_eq!(round_at(1.0e300, -1), 1.0e300);
    }
}

#[cfg(test)]
mod written_tests {
    // Panicking is a test's failure mechanism (workspace lint note).
    #![allow(clippy::expect_used)]
    #![allow(clippy::panic)]

    use super::{computed_text, in_written, no_reading, written, written_text};
    use pncad::document::Dimension;
    use pncad::prelude::{M, MM, PI, RAD};

    /// **A notation is a change of exponent, and an exponent can leave
    /// the type** — in both directions, and [`written`] is the one
    /// place that is asked.
    ///
    /// **The pair, because neither half says anything alone.** A door
    /// answering `None` for everything would satisfy the first two
    /// assertions; the values below them are the ones the chrome shows
    /// and they have to come back. Both edges are named as the
    /// PRODUCTS they are rather than as magnitudes somebody typed —
    /// `f64::MAX * MILLI` is the coarsest length with a millimetre
    /// value, two subnormals is the smallest angle `pi rad` does not
    /// divide to zero — so a bound drawn at a round number fails the
    /// second half of each pair.
    #[test]
    fn a_value_the_notation_cannot_name_has_no_written_value() {
        let (mm, pi_rad) = (MM.def(), PI.def());

        assert_eq!(
            written(1.0e306, mm),
            None,
            "1e306 m has no millimetre value: the quotient is inf"
        );
        let coarsest = f64::MAX * 1.0e-3;
        assert_eq!(
            written(coarsest, mm),
            Some(in_written(coarsest, mm)),
            "the coarsest length whose millimetre value is a number is written in millimetres"
        );

        assert_eq!(
            written(5.0e-324, pi_rad),
            None,
            "the smallest subnormal over π is 0.0, which is not this angle"
        );
        let two_subnormals = 1.0e-323;
        assert_eq!(
            written(two_subnormals, pi_rad),
            Some(in_written(two_subnormals, pi_rad)),
            "one step up the quotient is a subnormal again, and a subnormal is a value"
        );

        // The values the chrome actually shows, on both dimensions and
        // on the canonical rows, which divide by one.
        assert_eq!(written(0.025, mm), Some(25.0));
        assert_eq!(written(1.5, M.def()), Some(1.5));
        assert_eq!(written(1.0, RAD.def()), Some(1.0));
        assert_eq!(
            written(0.0, mm),
            Some(0.0),
            "a value that IS zero is a zero in every notation"
        );
    }

    /// **A value whose number of the unit no float holds reads in the
    /// unit, and never spells `inf`**: `inf` is a text that reads back
    /// as no value at all, offered for a value the document holds
    /// perfectly well.
    #[test]
    fn a_render_of_an_unnameable_value_is_not_an_infinity() {
        let mm = MM.def();
        assert_eq!(no_reading(mm), "no mm reading");
        assert_eq!(written_text(1.0e306, mm), "1e309 mm");
        assert_eq!(
            written_text(5.0e-324, PI.def()),
            "2e-324 pi rad",
            "and the other end is told the same way, not as a zero"
        );
        // The ordinary case is a number and its symbol.
        assert_eq!(written_text(0.025, mm), "25 mm");
        assert_eq!(written_text(1.5, M.def()), "1.5 m");
    }

    /// **A dimensionless value carries no symbol, so it carries no
    /// separator either** — the unit row's symbol is empty, and a
    /// sentence quoting the value would otherwise hold a double space.
    #[test]
    fn a_dimensionless_value_reads_with_no_trailing_space() {
        let notation = super::Notation::DEFAULT;
        assert_eq!(computed_text(Dimension::Scalar, 0.25, notation), "0.25");
        assert_eq!(computed_text(Dimension::Count, 3.0, notation), "3");
        assert_eq!(
            no_reading(quantity::ONE.def()),
            "no reading",
            "the refusal names no unit when the unit has no symbol"
        );
    }

    /// **A FIELD's conversion answers the same question, and its
    /// no-notation arm cannot fail.**
    ///
    /// [`super::shown_value`] is the door a panel field's number comes
    /// through, and the two arms are different in kind: a field
    /// written in a unit can meet a value that unit cannot name, and a
    /// field written in no unit at all shows its canonical number and
    /// has nothing to fail at. Held over the value the class is about
    /// and over the count/scalar arm, because collapsing the second
    /// into the first is how a count acquires a refusal it can never
    /// reach.
    #[test]
    fn a_fields_conversion_refuses_what_its_notation_cannot_name() {
        let mm = MM.def();
        assert_eq!(
            super::shown_value(Some(mm), 0.025).map(|number| number.shown),
            Ok(25.0)
        );
        assert_eq!(
            super::shown_value(Some(mm), 1.0e306),
            Err(mm),
            "and it hands back the unit, which is what the marker names"
        );
        for canonical in [0.0, 1.0e306, -3.5, f64::MIN_POSITIVE] {
            assert_eq!(
                super::shown_value(None, canonical),
                Ok(super::FieldNumber::bare(canonical)),
                "a field that names no notation shows its number"
            );
        }
    }

    /// **A field over a written value shows that value's exact
    /// spelling in the unit it was written in, and never in exponent
    /// form** — in every unit of the table, so every field kind (a
    /// length, an angle, a scalar; a count is the bare row), at
    /// magnitudes below `1e-4` and past `1e16` of the unit, where a
    /// told number turns scientific.
    ///
    /// Each value is written as a person writes it, through the unit's
    /// text door, and the field's text must be that spelling, read back
    /// as the same value by the text door and by the field's own number
    /// door ([`super::from_written`] over the float the text parses
    /// to). A drag's float moved off the held one is spelled as what
    /// the drag commits.
    #[test]
    fn a_fields_text_is_its_written_value_positionally_in_every_unit() {
        use pncad::quantity::{Decimal, UNITS};
        for unit in UNITS {
            for written in [
                "4e-5", "-4e-5", "1.5e-9", "7e-13", "2.5e17", "-3e20", "1e22", "12.5", "0",
            ] {
                let decimal = Decimal::parse(written).expect("a decimal");
                let canonical = unit.canonical(&decimal);
                let number = super::shown_value(Some(unit), canonical)
                    .unwrap_or_else(|_| panic!("{written} {} has a number", unit.symbol()));
                let text = number.seed();
                let said = format!("{written} {}: {text}", unit.symbol());
                assert!(!text.contains(['e', 'E']), "exponent form: {said}");
                assert_eq!(
                    Decimal::parse(&text),
                    Some(decimal),
                    "not the spelling written: {said}"
                );
                let typed: f64 = text.parse().expect("a field's text is a number");
                assert_eq!(
                    super::from_written(typed, unit).to_bits(),
                    canonical.to_bits(),
                    "does not type back through the field's door: {said}"
                );
                let dragged = number.shown * 2.0;
                let moved = number.text(dragged);
                assert_eq!(
                    unit.canonical(&Decimal::parse(&moved).expect("a decimal"))
                        .to_bits(),
                    super::from_written(dragged, unit).to_bits(),
                    "a dragged {dragged} reads {moved}, not what the drag commits"
                );
            }
        }
        for (count, text) in [(3.0, "3"), (1.0e17, "100000000000000000")] {
            let number = super::FieldNumber::bare(count);
            assert_eq!(number.text(count), text, "a count field");
        }
    }

    /// **The text names the value, not the float it is held as**:
    /// 0.10000000000000002 m is held in a millimetre field as the float
    /// 100.00000000000001, whose own digits type back as 0.1 m, a
    /// float below the value. The text is the value's.
    #[test]
    fn a_fields_text_is_the_values_where_its_float_is_another_values() {
        let mm = MM.def();
        let canonical = 0.100_000_000_000_000_02_f64;
        let number = super::shown_value(Some(mm), canonical).expect("a number");
        assert_eq!(
            super::from_written(number.shown, mm),
            0.1,
            "the fixture's float of the unit types back as another value"
        );
        assert_eq!(number.seed(), "100.00000000000002");
    }
}

#[cfg(test)]
mod equation_shape {
    use super::Equation;

    fn said<'a>(name: Option<&'a str>, expression: Option<&'a str>) -> Equation<'a> {
        Equation {
            name,
            expression,
            value: "0.05 m".to_owned(),
        }
    }

    /// **The one shape, arm by arm**: driven and literal, named and
    /// named beside — the head a field draws ahead of its number, the
    /// whole a line says.
    #[test]
    fn each_arm_says_the_one_shape() {
        for (equation, head, whole) in [
            (
                said(Some("x"), Some("w/2")),
                Some("x = w/2 ="),
                "x = w/2 = 0.05 m",
            ),
            (said(Some("x"), None), Some("x ="), "x = 0.05 m"),
            (said(None, Some("w/2")), Some("= w/2 ="), "= w/2 = 0.05 m"),
            (said(None, None), None, "0.05 m"),
        ] {
            assert_eq!(equation.head().as_deref(), head, "{equation:?}");
            assert_eq!(equation.to_string(), whole, "{equation:?}");
        }
    }

    /// **A head that does not fit cuts its expression, never its
    /// name**: the longest beginning that fits and `…`, down to `…`
    /// alone; a head that fits is whole and not marked cut.
    #[test]
    fn a_head_cuts_its_expression_to_fit() {
        let equation = said(Some("x"), Some("w/4 + w/4"));
        assert_eq!(
            equation.head_fitting(|_| true),
            (Some("x = w/4 + w/4 =".to_owned()), false)
        );
        assert_eq!(
            equation.head_fitting(|head| head.chars().count() <= 11),
            (Some("x = w/4… =".to_owned()), true),
            "a trailing space is not kept before the mark"
        );
        assert_eq!(
            equation.head_fitting(|_| false),
            (Some("x = … =".to_owned()), true)
        );
        assert_eq!(
            said(Some("x"), None).head_fitting(|_| false),
            (Some("x =".to_owned()), false),
            "a literal has nothing to cut"
        );
        let long = "w".repeat(1024);
        let asked = core::cell::Cell::new(0);
        let _ = said(Some("x"), Some(&long)).head_fitting(|head| {
            asked.set(asked.get() + 1);
            head.chars().count() <= 40
        });
        assert!(
            asked.get() <= 12,
            "a 1024-character expression asks `fits` {} times, not one per character",
            asked.get()
        );
    }
}
