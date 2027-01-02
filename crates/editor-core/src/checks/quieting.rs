//! **What a finding's assertion recourse determines, as data**
//! (DESIGN `[one-way.places]`, "A refusal's recourse"): the assertion
//! that would quiet an unproven coincidence or a body in more pieces than
//! the document states ([`Quieting`]), the new number of one that already
//! counts that body and fails ([`Recount`]), and the two faces a `Gap`
//! that would quiet an interference is written over ([`OpposedPair`]).
//! Each is minted by the quieting rule that later reads the authored
//! assertion: a coincidence's by `at_rest::quieting`, which keeps only
//! what `at_rest::quiet_row` takes, a count's by the connectedness
//! check's walk (`checks::pieces`), the pair by `at_rest::could_quiet`,
//! which asks `at_rest::gap_assertions` and `at_rest::quiet_verdicts`.
//! The finding's recourse is worded from it.

use crate::Formula;
use crate::doc::Doc;
use crate::edit::{DocEdit, EditError, Recorded, Recording};
use crate::measure::{AssertionRelation, Claim, MeasurePrimitive, MeasureReads, MeasureVerb};
use crate::names::StableName;
use crate::node::Node;
use crate::operand::{BodyRead, Operand};
use crate::var::{VarId, VarKind};

use super::at_rest::FaceSite;

/// **One reference of a [`Quieting`]'s measure, as the measure reads
/// it** — a value only the kernel mints, by the rule that reads it back
/// as the row's cell. Its reading is opaque: the parts are read through
/// [`Self::read`], [`Self::name`] and [`Self::pose`], and an author's
/// seat is [`Self::operand`]. So a reference cannot be built, or
/// rewritten, from a finding's raw cell names, which are keyed by the
/// `⊔` that gathered them and would be admitted and then fail to
/// resolve.
///
/// ```compile_fail,E0599
/// // No constructor is public: a variable cannot be written as one.
/// let _ = editor_core::QuietingRef::Read(editor_core::VarId::WORLD);
/// ```
///
/// ```compile_fail,E0616
/// // Nor can a minted reference's reading be rewritten.
/// fn rewrite(r: &mut editor_core::QuietingRef) {
///     let _ = &mut r.0;
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct QuietingRef(pub(crate) Reference);

/// **What a [`QuietingRef`] reads**, crate-internal so the mint is its
/// one writer.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum Reference {
    /// The entity `name` names in `read`'s table, read as that cell, or
    /// as the pose read directly off it: one read directly off a cell,
    /// an axis, a point or a plane.
    Entity {
        /// The body read.
        read: VarId,
        /// The entity's name in that read's table.
        name: StableName,
        /// The kind of the pose read off the cell, `None` for the cell
        /// itself.
        pose: Option<VarKind>,
    },
    /// A variable read as it is: the plane, or the frame read as its xy
    /// plane, a split cuts with.
    Read(VarId),
    /// The body a variable holds, or a member of the family it holds.
    Body(CountedBody),
}

/// **What a count is of**: the body a variable holds, or a member of the
/// family it holds.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct CountedBody {
    /// The variable read.
    pub(crate) read: VarId,
    /// The one member counted, by its index values. Empty for the body
    /// `read` holds whole: every member alike, where that is a family.
    pub(crate) member: Vec<u32>,
}

impl CountedBody {
    /// Whether a count of this body counts `other`: the same one, or a
    /// member of the family this is the whole of.
    pub(crate) fn covers(&self, other: &Self) -> bool {
        self.read == other.read && (self.member.is_empty() || self.member == other.member)
    }
}

impl QuietingRef {
    /// The entity `name` names in `read`'s table, as itself or as the
    /// pose `pose` read directly off it.
    pub(crate) fn entity(read: VarId, name: StableName, pose: Option<VarKind>) -> Self {
        Self(Reference::Entity { read, name, pose })
    }

    /// The variable `var`, read as it is.
    pub(crate) fn variable(var: VarId) -> Self {
        Self(Reference::Read(var))
    }

    /// The body counted.
    pub(crate) fn body(of: CountedBody) -> Self {
        Self(Reference::Body(of))
    }

    /// The body counted, `None` for a reference that counts none.
    pub(crate) fn counted(&self) -> Option<&CountedBody> {
        match &self.0 {
            Reference::Body(of) => Some(of),
            Reference::Entity { .. } | Reference::Read(_) => None,
        }
    }

    /// **The variable the reference reads**: the body read its cell is
    /// named in, the body counted, or the variable read as it is.
    #[must_use]
    pub fn read(&self) -> VarId {
        match &self.0 {
            Reference::Entity { read, .. }
            | Reference::Read(read)
            | Reference::Body(CountedBody { read, .. }) => *read,
        }
    }

    /// The cell's name in [`Self::read`]'s table, `None` for a variable
    /// read as it is and for a body.
    #[must_use]
    pub fn name(&self) -> Option<&StableName> {
        match &self.0 {
            Reference::Entity { name, .. } => Some(name),
            Reference::Read(_) | Reference::Body(_) => None,
        }
    }

    /// The kind of the pose read off the cell, `None` for the cell
    /// itself, for a variable read as it is and for a body.
    #[must_use]
    pub fn pose(&self) -> Option<VarKind> {
        match &self.0 {
            Reference::Entity { pose, .. } => *pose,
            Reference::Read(_) | Reference::Body(_) => None,
        }
    }

    /// The one member of [`Self::read`]'s family a count is of, by its
    /// index values; empty for a body read whole and for any other
    /// reference.
    #[must_use]
    pub fn member(&self) -> &[u32] {
        self.counted().map_or(&[], |of| &of.member)
    }

    /// The reference as an author writes it at a measure's seat in
    /// `doc`: a selection of the one name in the body read, a pose
    /// defined off that selection, the body, or the variable. One member
    /// of a family is read at its index values, `xs[1]`. A body a binder
    /// yields, read whole, is read at the binder's own key, `xs[k]`: the
    /// measure stands in the binder and reads its member (D10
    /// `[repetition]`); any other body is read plainly.
    #[must_use]
    pub fn operand<P: crate::program::ProfilePayload>(&self, doc: &Doc<P>) -> Operand {
        use crate::pose::PoseDef;
        let body = |read: VarId| BodyRead {
            read: Operand::Var(read),
            at: doc
                .yielding(read)
                .map(|binder| {
                    doc.binder_indices(binder)
                        .into_iter()
                        .map(|index| Formula::var(index, crate::Dimension::Count))
                        .collect()
                })
                .unwrap_or_default(),
        };
        match &self.0 {
            Reference::Read(var) => Operand::Var(*var),
            Reference::Body(CountedBody { read, member }) => {
                let of = if member.is_empty() {
                    body(*read)
                } else {
                    BodyRead {
                        read: Operand::Var(*read),
                        at: (member.iter())
                            .map(|&index| Formula::count(i64::from(index)))
                            .collect(),
                    }
                };
                if of.is_indexed() {
                    Operand::source(of)
                } else {
                    of.read
                }
            }
            Reference::Entity { read, name, pose } => {
                let of = Operand::Select {
                    body: Box::new(body(*read)),
                    names: vec![name.clone()],
                };
                let pose = match pose {
                    None => return of,
                    Some(VarKind::Axis) => PoseDef::Axis { of },
                    Some(VarKind::Point) => PoseDef::Point { of },
                    Some(VarKind::Plane) => PoseDef::Plane { face: of },
                    // Only this crate builds an entity reference: the mint
                    // and the rule's decode, over `eval::read_directly_off`,
                    // which reads no other kind off a cell.
                    Some(kind) => unreachable!("a pose read directly off a cell: {kind:?}"),
                };
                Operand::Pose(Box::new(pose))
            }
        }
    }
}

/// **The assertion that would quiet a finding** (D10
/// `[assertions.quiet]`), a measure related to its bound:
/// `measure(references) = 0` for an unproven coincidence, and
/// `solids(x) = n` for a body in more pieces than the document states.
/// The kernel mints it only where the rule that decides which holding
/// assertion quiets the finding (`at_rest::quiet_row`; the connectedness
/// check's walk) reads it as the row's cells, or as the body, so
/// authoring [`Self::edits`] quiets the finding it was minted for.
///
/// Its parts are read, never written: no other crate can build one, so
/// a value of it is the one the rule minted.
///
/// ```compile_fail,E0451
/// fn forge(r: editor_core::QuietingRef) -> editor_core::Quieting {
///     editor_core::Quieting {
///         measured: editor_core::MeasurePrimitive::Solids { of: r },
///         bound: 2,
///     }
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Quieting {
    measured: MeasurePrimitive<QuietingRef>,
    /// The bound, in the measure's dimension: a count of pieces, else
    /// zero.
    bound: u32,
}

impl Quieting {
    /// The assertion `measured = 0`, as the mint writes it.
    pub(crate) fn minted(measured: MeasurePrimitive<QuietingRef>) -> Self {
        Self { measured, bound: 0 }
    }

    /// The assertion that the body `of` is `pieces` solids.
    pub(crate) fn pieces(of: CountedBody, pieces: u32) -> Self {
        Self {
            measured: MeasurePrimitive::Solids {
                of: QuietingRef::body(of),
            },
            bound: pieces,
        }
    }

    /// The measure related to its bound: a `Gap`, its references outer
    /// then inner, a `Distance`, an offset, a least distance, or a count of
    /// solids.
    #[must_use]
    pub fn measure(&self) -> MeasureVerb {
        self.measured.kind()
    }

    /// Its references, in the measure's order
    /// ([`MeasurePrimitive::refs`]): the one body for a count.
    #[must_use]
    pub fn references(&self) -> Vec<&QuietingRef> {
        self.measured.refs()
    }

    /// What the measure is held to: the pieces a count of solids says, and
    /// zero for any other measure.
    #[must_use]
    pub fn bound(&self) -> u32 {
        self.bound
    }

    /// The relation the claim holds its measure to its bound by.
    pub const RELATION: AssertionRelation = AssertionRelation::Equal;

    /// **The assertion in `doc` that already says this claim**, its
    /// verdict aside: the measure of this verb over the references, in
    /// order, held to this bound. `None` where no assertion does, which
    /// is when authoring [`Self::edits`] adds one.
    #[must_use]
    pub fn held_in<P: crate::program::ProfilePayload>(
        &self,
        doc: &Doc<P>,
    ) -> Option<crate::RecipeNodeId> {
        super::at_rest::asserted(doc, self)
    }

    /// The measure over its references, each as an author writes it in
    /// `doc` ([`QuietingRef::operand`]).
    #[must_use]
    pub fn primitive<P: crate::program::ProfilePayload>(
        &self,
        doc: &Doc<P>,
    ) -> MeasurePrimitive<Operand> {
        self.measured.map(|r| r.operand(doc))
    }

    /// The claim over the measure's output `value`: `value` equals the
    /// bound, at the measure's dimension.
    #[must_use]
    pub fn claim(&self, value: VarId) -> Claim<Formula> {
        let dimension = self.measured.dim();
        Claim::Value {
            value: Formula::var(value, dimension),
            bound: match self.measure() {
                MeasureVerb::Solids => Formula::count(i64::from(self.bound)),
                MeasureVerb::Gap
                | MeasureVerb::Distance
                | MeasureVerb::Offset
                | MeasureVerb::OffsetOfProjection
                | MeasureVerb::MinDistance
                | MeasureVerb::Angle
                | MeasureVerb::Diameter => Formula::zero(dimension),
            },
            relation: Self::RELATION,
        }
    }

    /// **The edits that author it in `doc`, recorded as one action**: a
    /// [`Node::Measure`] over [`Self::primitive`], whose insert mints each
    /// reference's selection and pose, then a [`Node::Assertion`] of
    /// [`Self::claim`] over its output, the last node minted. A variable
    /// the measure reads as it is (a reference [`QuietingRef::name`]
    /// answers `None` for) gains a reader, and an unnamed variable has one
    /// (VARIABLES VR2), so an unnamed one is named first
    /// ([`DocEdit::RenameVar`]) by [`tool_name`], which the recourse says
    /// it by. **No edit at all where `doc` already holds an assertion that
    /// says it** ([`Self::held_in`]).
    ///
    /// # Errors
    ///
    /// [`Self::record`]'s; `doc` is untouched.
    pub fn edits<P: Clone + crate::program::ProfilePayload>(
        &self,
        doc: &Doc<P>,
        tol: geom_core::Tol,
    ) -> Result<Recorded<P>, EditError> {
        let mut action = Recording::start(doc, tol);
        self.record(&mut action)?;
        action.finish()
    }

    /// **[`Self::edits`], recorded into `action`**, which the caller
    /// finishes: the same edits, each name read off the document
    /// `action` holds as it is reached. Answers the assertion: the last
    /// node it mints, or the one already there that says the claim, over
    /// which it writes nothing.
    ///
    /// # Errors
    ///
    /// [`EditError::CountOutdated`] where another count of the same body
    /// was written since the claim was minted, since one body has one
    /// count, and the insert door's refusals; `action` answers either from
    /// then on.
    pub fn record<P: Clone + crate::program::ProfilePayload>(
        &self,
        action: &mut Recording<'_, P>,
    ) -> Result<crate::RecipeNodeId, EditError> {
        if let Some(held) = self.held_in(action.doc()) {
            return Ok(held);
        }
        if let Some(since) = super::at_rest::counted_since(action.doc(), self) {
            let assertion = action.doc().spoken(since);
            return Err(action.end(EditError::CountOutdated { assertion }));
        }
        for reference in self.references() {
            let Reference::Read(var) = &reference.0 else {
                continue;
            };
            // Each name is read off the document as the action holds it
            // so far. The mint reads at most one variable as it is (a
            // split's one tool), and that is the name `said` gives it; a
            // variable read at both references is named once, at the
            // first.
            if let Some(name) = tool_name(action.doc(), *var) {
                action.apply(DocEdit::RenameVar {
                    var: (*var).into(),
                    name: Some(name),
                })?;
            }
        }
        let primitive = self.primitive(action.doc());
        let measured = action.measure(&[primitive])?;
        action.insert(Node::Assertion(self.claim(measured.outputs[0])))
    }

    /// The claim in words, each reference as `by` speaks it, a cell by
    /// its name and a split's unnamed tool by the name [`Self::edits`]
    /// gives it: `Gap(the end cap of …, the start cap of …) = 0`,
    /// `solids(Subtract 1) = 2`.
    #[must_use]
    pub fn said(&self, by: crate::spoken::Speaker<'_>) -> crate::Sentence {
        let reference = |r: &QuietingRef| match &r.0 {
            Reference::Read(var) => by.tool_name(*var).map_or_else(
                || by.read(*var),
                |name| crate::Sentence::from(name.as_str()),
            ),
            Reference::Body(CountedBody { read, member }) => by.body(*read, member),
            Reference::Entity { read, name, pose } => {
                let pose = match pose {
                    None => "",
                    Some(VarKind::Axis) => "the axis of ",
                    Some(VarKind::Point) => "the centre of ",
                    Some(_) => "the plane of ",
                };
                crate::sentence!(pose, by.through(*read).name(name))
            }
        };
        // The measure as a claim spells it: a gap's and a distance's verb
        // capitalized.
        let measure = match self.measure() {
            MeasureVerb::Gap => "Gap",
            MeasureVerb::Distance => "Distance",
            MeasureVerb::Angle => "Angle",
            verb => verb.verb(),
        };
        let over = match self.measured.reads() {
            MeasureReads::Stretch { of, onto, from } => crate::sentence!(
                "project(",
                reference(of),
                ", onto ",
                reference(onto),
                "), from ",
                reference(from)
            ),
            MeasureReads::Pair {
                refs: [of, from], ..
            } if self.measure() == MeasureVerb::Offset => {
                crate::sentence!(reference(of), ", from ", reference(from))
            }
            _ => crate::Sentence::joined(self.references().into_iter().map(reference), ", "),
        };
        crate::sentence!(measure, "(", over, format_args!(") = {}", self.bound))
    }
}

/// **The new number of an assertion that counts a body and fails**: one
/// body has one count, so where the document already says
/// `solids(x) = 2` of a body that comes out in three pieces, saying that
/// three are meant is writing 3 there, never a second assertion beside
/// it.
///
/// The connectedness check's walk mints it only where the one failing
/// count over the body is an equality with a plain number, and every body
/// that assertion counts comes out in the new one, so writing it makes the
/// assertion hold and quiets the finding.
///
/// Its parts are read, never written, as a [`Quieting`]'s are.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Recount {
    pub(crate) assertion: crate::RecipeNodeId,
    /// The unnamed variable its bound lowered to, which nothing else
    /// reads (VARIABLES VR2).
    pub(crate) bound: VarId,
    pub(crate) of: CountedBody,
    pub(crate) was: i64,
    pub(crate) now: u32,
}

impl Recount {
    /// The assertion whose number it changes.
    #[must_use]
    pub fn assertion(&self) -> crate::RecipeNodeId {
        self.assertion
    }

    /// The number the assertion says, which fails.
    #[must_use]
    pub fn was(&self) -> i64 {
        self.was
    }

    /// The number of pieces found, which it is to say.
    #[must_use]
    pub fn now(&self) -> u32 {
        self.now
    }

    /// The number a count written in the document holds at `bound`: the
    /// integer of an unnamed variable. `None` for a bound that is an
    /// expression, or that a name says.
    pub(crate) fn written<P>(doc: &Doc<P>, bound: VarId) -> Option<i64> {
        doc.var_name(bound)
            .is_none()
            .then(|| crate::edit::written_count(doc, bound))
            .flatten()
    }

    /// The assertion, where it says the new number as `doc` stands: the
    /// change is written.
    #[must_use]
    pub fn held_in<P>(&self, doc: &Doc<P>) -> Option<crate::RecipeNodeId> {
        (Self::written(doc, self.bound) == Some(i64::from(self.now))).then_some(self.assertion)
    }

    /// **The one edit that writes the number**: the bound's variable,
    /// defined as [`Self::now`].
    ///
    /// # Errors
    ///
    /// [`EditError::CountOutdated`] where the assertion does not say
    /// [`Self::was`] in `doc`: it was changed since, and what is written
    /// now is not this change's to write over.
    pub fn edit<P: crate::program::ProfilePayload>(
        &self,
        doc: &Doc<P>,
    ) -> Result<DocEdit<P>, EditError> {
        if Self::written(doc, self.bound) != Some(self.was) {
            return Err(EditError::CountOutdated {
                assertion: doc.spoken(self.assertion),
            });
        }
        Ok(DocEdit::DefineVar {
            var: self.bound.into(),
            def: crate::VarDecl::defined(Formula::count(i64::from(self.now))),
            fresh: Vec::new(),
        })
    }

    /// The change in words, the body as `by` speaks it:
    /// `solids(Subtract 1) = 2 to 3`.
    #[must_use]
    pub fn said(&self, by: crate::spoken::Speaker<'_>) -> crate::Sentence {
        crate::sentence!(
            "solids(",
            by.body(self.of.read, &self.of.member),
            format_args!(") = {} to {}", self.was, self.now)
        )
    }
}

/// **The name a split's tool is given when a measure reads it too**,
/// where `doc` holds `var` unnamed and as no output: `tool`, else the
/// first of `tool_2`, `tool_3`, … `doc` does not hold. `None` for a
/// variable that needs none.
pub(crate) fn tool_name<P: crate::program::ProfilePayload>(
    doc: &Doc<P>,
    var: VarId,
) -> Option<crate::VarName> {
    let unnamed = doc.var_name(var).is_none() && doc.var(var)?.def().output().is_none();
    if !unnamed {
        return None;
    }
    let free = |name: &str| doc.var_named(name).is_none();
    let text = std::iter::once("tool".to_owned())
        .chain((2u32..).map(|n| format!("tool_{n}")))
        .find(|name| free(name))?;
    crate::VarName::new(text).ok()
}

/// **The two faces a `Gap` that would quiet an interference is written
/// over** (D10 `[assertions.quiet]`): one face of each copy, opposed,
/// their gap decided negative, the overlap lying between their
/// carriers, and the two references an author writes the `Gap` over.
/// The bound is the author's: any `Gap(references) ≤ −δ` that holds at
/// every member of the assertion quiets the finding.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct OpposedPair {
    /// The `Gap`'s outer face, as the finding's copy names it.
    pub outer: FaceSite,
    /// The `Gap`'s inner face, likewise.
    pub inner: FaceSite,
    /// The two references as an author writes them, outer then inner:
    /// each a selection of one name in its copy's read
    /// ([`QuietingRef::operand`]), a family member's face by the name
    /// its member wraps, so that the assertion reaches the family's index
    /// and each member reads its own face. The kernel mints them only
    /// where the rule reads them back as [`Self::outer`] and
    /// [`Self::inner`].
    pub references: [QuietingRef; 2],
}

impl OpposedPair {
    /// The pair in words, each reference's face as `by` speaks its name,
    /// outer then inner.
    #[must_use]
    pub fn said(&self, by: crate::spoken::Speaker<'_>) -> crate::Sentence {
        let face = |r: &QuietingRef| match &r.0 {
            Reference::Entity { read, name, .. } => {
                crate::sentence!(by.through(*read).name(name))
            }
            Reference::Read(read) | Reference::Body(CountedBody { read, .. }) => by.read(*read),
        };
        let [outer, inner] = &self.references;
        crate::sentence!(face(outer), " and ", face(inner))
    }
}
