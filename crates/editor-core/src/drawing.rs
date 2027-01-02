//! **A profile's drawing** (`crates/editor-core/README.md`, W1): its
//! sketched numbers as the person last left them, and each other value
//! that it read then.
//!
//! A sketched number is a definition ([`crate::Sketched`]) and holds its
//! own drawn value, so a number with no place in the drawing cannot be
//! written, nor a place with no number. The other values are the
//! document's own table ([`DrawnWith`]), by profile. Nothing but an act
//! that draws writes either, and each writes the values whole, as they
//! stand at it: [`crate::DocEdit::Sketch`], [`crate::DocEdit::Redraw`],
//! and [`crate::DocEdit::DefineVar`] on a number that was sketched.

use std::collections::{BTreeMap, BTreeSet};

use crate::doc::{Doc, FreeValue};
use crate::expr::ParamValue;
use crate::node::{Node, RecipeNodeId};
use crate::say;
use crate::spoken::{SpokenNode, SpokenVar};
use crate::var::{Sketched, VarDef, VarId};

/// **A profile's drawing**: what [`Doc::drawing`] reads and
/// [`crate::DocEdit::Redraw`] writes.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Drawing {
    /// Where each sketched number was drawn, in kernel units.
    #[serde(with = "crate::persist::strict::drawn_numbers")]
    pub numbers: BTreeMap<VarId, f64>,
    /// The other values that the profile read then: every variable its
    /// evaluation reads, however far up, but for one that had no value
    /// ([`Doc::read_by_profile`]).
    #[serde(with = "crate::persist::strict::drawn_values")]
    pub values: BTreeMap<VarId, FreeValue>,
}

/// The values one profile read when it was last drawn, by variable: a row
/// of the document's table.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
#[serde(transparent)]
pub(crate) struct DrawnWith(pub(crate) BTreeMap<VarId, FreeValue>);

impl<'de> serde::Deserialize<'de> for DrawnWith {
    fn deserialize<D: serde::Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        crate::persist::strict::drawn_values::deserialize(de).map(Self)
    }
}

impl DrawnWith {
    /// Bit-semantic equality.
    pub(crate) fn bit_eq(&self, other: &Self) -> bool {
        self.0.len() == other.0.len()
            && self
                .0
                .iter()
                .zip(&other.0)
                .all(|((a, x), (b, y))| a == b && x.bit_eq(y))
    }
}

/// **What is wrong with a profile's drawing**: one vocabulary for the
/// edit that would write it ([`crate::EditError::Drawing`]) and the file
/// that holds it ([`crate::persist::SnapshotError::Drawing`]).
///
/// The last three are of an act alone, since a later edit of the steps
/// leaves a drawing that stands with each of them.
#[derive(Debug, Clone, PartialEq)]
pub enum DrawingFault {
    /// It is of a node that is no profile of the document.
    NotAProfile {
        /// The node.
        node: SpokenNode,
    },
    /// It is of a profile with no sketched number, which has no drawing.
    NothingSketched {
        /// The profile.
        profile: SpokenNode,
    },
    /// Its row of values is empty, which is written as no row.
    Empty {
        /// The profile.
        profile: SpokenNode,
    },
    /// It holds a variable that the document does not.
    NoSuchVariable {
        /// The profile.
        profile: SpokenNode,
        /// The variable.
        var: SpokenVar,
    },
    /// It holds a number among the profile's sketched ones that is not
    /// sketched in it.
    NotDrawnHere {
        /// The profile.
        profile: SpokenNode,
        /// The variable.
        var: SpokenVar,
    },
    /// It holds among the values that the profile read one that its own
    /// drawing gives: a number sketched in it, or one worked out from
    /// such a number.
    OwnNumber {
        /// The profile.
        profile: SpokenNode,
        /// The variable.
        var: SpokenVar,
    },
    /// It holds a value of another type than its variable's.
    Type {
        /// The profile.
        profile: SpokenNode,
        /// The variable.
        var: SpokenVar,
    },
    /// It holds a number that is not finite.
    NonFinite {
        /// The profile.
        profile: SpokenNode,
        /// The variable.
        var: SpokenVar,
    },
    /// It is to hold a number that no step of the profile reads.
    NoStepReads {
        /// The profile.
        profile: SpokenNode,
        /// The variable.
        var: SpokenVar,
    },
    /// It is to hold a value that the profile does not read
    /// ([`Doc::read_by_profile`]).
    NotRead {
        /// The profile.
        profile: SpokenNode,
        /// The variable.
        var: SpokenVar,
    },
    /// It leaves out values that the profile reads.
    Missing {
        /// The profile.
        profile: SpokenNode,
        /// Each variable, in id order.
        vars: Vec<SpokenVar>,
    },
}

impl DrawingFault {
    /// What mends an edit that would write it.
    pub(crate) const fn recourse(&self) -> &'static str {
        match self {
            Self::NotAProfile { .. } => "name a profile",
            Self::NothingSketched { .. } => "sketch one of its numbers first",
            Self::Empty { .. } => "remove the row",
            Self::NoSuchVariable { .. } => "leave it out",
            Self::NotDrawnHere { .. } => "sketch it there first, or leave it out",
            Self::OwnNumber { .. } => "place it among the drawing's numbers",
            Self::Type { .. } => "give a count an integer, and any other variable a number",
            Self::NonFinite { .. } => "give it a finite number",
            Self::NoStepReads { .. } => "sketch a number that one of its steps reads",
            Self::NotRead { .. } => "leave it out",
            Self::Missing { .. } => "give each one the value it was drawn with",
        }
    }

    /// Each node and variable spoken from `doc` instead.
    pub(crate) fn respeak<P>(&mut self, doc: &Doc<P>) {
        match self {
            Self::NotAProfile { node: profile }
            | Self::NothingSketched { profile }
            | Self::Empty { profile } => *profile = profile.respoken(doc),
            Self::NoSuchVariable { profile, var }
            | Self::NotDrawnHere { profile, var }
            | Self::OwnNumber { profile, var }
            | Self::Type { profile, var }
            | Self::NonFinite { profile, var }
            | Self::NoStepReads { profile, var }
            | Self::NotRead { profile, var } => {
                *profile = profile.respoken(doc);
                *var = var.respoken(doc);
            }
            Self::Missing { profile, vars } => {
                *profile = profile.respoken(doc);
                for var in vars {
                    *var = var.respoken(doc);
                }
            }
        }
    }
}

impl crate::Say for DrawingFault {
    fn say(&self, f: &mut crate::Sentence, by: crate::Speaker<'_>) -> core::fmt::Result {
        match self {
            Self::NotAProfile { node } => say!(
                f,
                by.mention(node),
                " is no profile, and a number is drawn in a profile only"
            ),
            Self::NothingSketched { profile } => say!(
                f,
                by.mention(profile),
                " has no sketched number, so it has no drawing"
            ),
            Self::Empty { profile } => say!(
                f,
                "the drawing of ",
                by.mention(profile),
                " has an empty row of values, where a drawing that read none has no row"
            ),
            Self::NoSuchVariable { profile, var } => say!(
                f,
                "the drawing of ",
                by.mention(profile),
                " holds ",
                by.var(var),
                ", which the document does not"
            ),
            Self::NotDrawnHere { profile, var } => say!(
                f,
                by.var(var),
                " is not sketched in ",
                by.mention(profile),
                ", so no drawing of it places that number"
            ),
            Self::OwnNumber { profile, var } => say!(
                f,
                by.var(var),
                " is given by what is sketched in ",
                by.mention(profile),
                ", so it is no value that the profile reads from outside"
            ),
            Self::Type { profile, var } => say!(
                f,
                "the drawing of ",
                by.mention(profile),
                " holds a value of another type than ",
                by.var(var),
                "'s"
            ),
            Self::NonFinite { profile, var } => say!(
                f,
                "the drawing of ",
                by.mention(profile),
                " holds a number that is not finite for ",
                by.var(var)
            ),
            Self::NoStepReads { profile, var } => say!(
                f,
                "no step of ",
                by.mention(profile),
                " reads ",
                by.var(var),
                ", so it is not drawn there"
            ),
            Self::NotRead { profile, var } => say!(
                f,
                "the drawing of ",
                by.mention(profile),
                " is given a value for ",
                by.var(var),
                ", which that profile does not read"
            ),
            Self::Missing { profile, vars } => {
                say!(
                    f,
                    "the drawing of ",
                    by.mention(profile),
                    " is given no value for "
                )?;
                for (i, var) in vars.iter().enumerate() {
                    match i {
                        0 => {}
                        i if i + 1 == vars.len() => f.write_str(" and ")?,
                        _ => f.write_str(", ")?,
                    }
                    say!(f, by.var(var))?;
                }
                f.write_str(", which that profile reads")
            }
        }
    }
}

/// Its sentence, each node said by tag ([`crate::Speaker::TAG`]).
impl core::fmt::Display for DrawingFault {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::spoken::display_said(self, crate::Speaker::TAG, f)
    }
}

impl<P> Doc<P> {
    /// **The number `var` is sketched as**, `None` for a variable that is
    /// not sketched.
    #[must_use]
    pub fn sketched(&self, var: VarId) -> Option<&Sketched> {
        self.var(var)?.def().sketched()
    }

    /// **The numbers sketched in `profile`**, in id order.
    #[must_use]
    pub fn sketched_in(&self, profile: RecipeNodeId) -> &[VarId] {
        self.sketches().get(&profile).map_or(&[], Vec::as_slice)
    }

    /// **The numbers sketched in `profile` that nothing fixes**, in id
    /// order: a profile with one does not build (DESIGN
    /// `[sketches.fixed]`).
    #[must_use]
    pub fn loose_in(&self, profile: RecipeNodeId) -> Vec<VarId> {
        self.sketched_in(profile)
            .iter()
            .copied()
            .filter(|&var| self.sketched(var).is_some_and(|it| !it.held))
            .collect()
    }

    /// The sketched numbers of each profile that has one.
    pub(crate) fn sketches(&self) -> &BTreeMap<RecipeNodeId, Vec<VarId>> {
        self.kept.sketches.get_or_init(|| {
            crate::kept::derived();
            let mut out: BTreeMap<RecipeNodeId, Vec<VarId>> = BTreeMap::new();
            for (&id, var) in self.vars.iter() {
                if let Some(it) = var.def().sketched() {
                    out.entry(it.profile).or_default().push(id);
                }
            }
            out
        })
    }

    /// **The profiles whose sketched numbers a read of `var` reaches**,
    /// itself or through definitions: what a formula that reads one
    /// depends on.
    pub(crate) fn drawn_in(&self, var: VarId) -> &[RecipeNodeId] {
        self.kept
            .drawn_in
            .get_or_init(|| {
                crate::kept::derived();
                let mut out: BTreeMap<VarId, Vec<RecipeNodeId>> = BTreeMap::new();
                for (&profile, numbers) in self.sketches() {
                    let reached: BTreeSet<VarId> = numbers
                        .iter()
                        .flat_map(|&number| self.reached_through_definitions(number))
                        .collect();
                    for var in reached {
                        out.entry(var).or_default().push(profile);
                    }
                }
                out
            })
            .get(&var)
            .map_or(&[], Vec::as_slice)
    }

    /// **The drawing of `profile`**: `None` where nothing is sketched in
    /// it.
    #[must_use]
    pub fn drawing(&self, profile: RecipeNodeId) -> Option<Drawing> {
        let numbers: BTreeMap<VarId, f64> = self
            .sketched_in(profile)
            .iter()
            .filter_map(|&var| Some((var, self.sketched(var)?.drawn)))
            .collect();
        (!numbers.is_empty()).then(|| Drawing {
            numbers,
            values: self
                .drawings
                .get(&profile)
                .map(|row| row.0.clone())
                .unwrap_or_default(),
        })
    }

    /// The first fault of the document's drawings, or `None`: the one
    /// predicate that the save and load doors ask.
    pub(crate) fn drawing_fault(&self) -> Option<DrawingFault> {
        for (&id, var) in self.vars.iter() {
            if let Some(it) = var.def().sketched()
                && let Some(fault) = self.drawn_number_fault(it.profile, id, it.drawn)
            {
                return Some(fault);
            }
        }
        for (&profile, row) in &self.drawings {
            if row.0.is_empty() {
                return Some(DrawingFault::Empty {
                    profile: self.spoken(profile),
                });
            }
            if let Some(fault) = self.drawn_values_fault(profile, &row.0) {
                return Some(fault);
            }
        }
        None
    }

    /// **Why `node` has no drawing**: it is no profile of the document.
    fn no_profile_fault(&self, node: RecipeNodeId) -> Option<DrawingFault> {
        (!matches!(self.node(node), Some(Node::Profile(_)))).then(|| DrawingFault::NotAProfile {
            node: self.spoken(node),
        })
    }

    /// **Why no drawing of `profile` holds `value` for `var`**, a number
    /// of it or a value that it read: its profile is none of the
    /// document, or the number is not finite.
    pub(crate) fn drawn_number_fault(
        &self,
        profile: RecipeNodeId,
        var: VarId,
        value: f64,
    ) -> Option<DrawingFault> {
        self.no_profile_fault(profile).or_else(|| {
            (!value.is_finite()).then(|| DrawingFault::NonFinite {
                profile: self.spoken(profile),
                var: self.spoken_var(var),
            })
        })
    }

    /// The first fault of `values` as those that `profile` read when it
    /// was drawn: the row a file holds and the one an act writes.
    pub(crate) fn drawn_values_fault(
        &self,
        profile: RecipeNodeId,
        values: &BTreeMap<VarId, FreeValue>,
    ) -> Option<DrawingFault> {
        let spoken = || self.spoken(profile);
        if let Some(fault) = self.no_profile_fault(profile) {
            return Some(fault);
        }
        if self.sketched_in(profile).is_empty() {
            return Some(DrawingFault::NothingSketched { profile: spoken() });
        }
        values.iter().find_map(|(&id, value)| {
            let Some(held) = self.var(id) else {
                return Some(DrawingFault::NoSuchVariable {
                    profile: spoken(),
                    var: self.spoken_var(id),
                });
            };
            if self.drawn_in(id).contains(&profile) {
                return Some(DrawingFault::OwnNumber {
                    profile: spoken(),
                    var: self.spoken_var(id),
                });
            }
            let typed = match (value, held.kind().dimension()) {
                (FreeValue::Count(_), Some(crate::Dimension::Count)) => true,
                (FreeValue::Continuous(_), Some(dim)) => dim != crate::Dimension::Count,
                (_, None) | (FreeValue::Count(_), Some(_)) => false,
            };
            if !typed {
                return Some(DrawingFault::Type {
                    profile: spoken(),
                    var: self.spoken_var(id),
                });
            }
            match *value {
                FreeValue::Continuous(value) => self.drawn_number_fault(profile, id, value),
                FreeValue::Count(_) => None,
            }
        })
    }

    /// **What an edit leaves that no drawing holds, dropped**: the row of
    /// a profile that lost its last sketched number, and the value of a
    /// variable that is gone or is now worked out from the profile's own
    /// numbers.
    pub(crate) fn drop_stale_drawings(&mut self) {
        if self.drawings.is_empty() {
            return;
        }
        let mut drawings = core::mem::take(&mut self.drawings);
        drawings.retain(|&profile, row| {
            row.0.retain(|&var, _| {
                self.vars.contains_key(&var) && !self.drawn_in(var).contains(&profile)
            });
            !row.0.is_empty() && !self.sketched_in(profile).is_empty()
        });
        self.drawings = drawings;
    }
}

impl<P: crate::program::ProfilePayload> Doc<P> {
    /// **Every value that `profile` reads today and is not its own**, at
    /// the document's nominal: what a redraw records beside the numbers
    /// (W1). Each variable that its evaluation reads, however far up: at
    /// its steps, its plane and its traces, in the definitions of those,
    /// and in every operation that they stand on.
    ///
    /// - A number sketched in another profile is a value of that profile's,
    ///   and nothing beyond it is read.
    /// - The profile's own sketched numbers, and what is worked out from
    ///   them, are left out: the solve gives them.
    /// - So is a variable that has no value to record: another profile's
    ///   loose number, and what is worked out from one; an index, and what
    ///   reads it, which have one value for each member; an output; and
    ///   one whose definition refuses.
    #[must_use]
    pub fn read_by_profile(&self, profile: RecipeNodeId) -> BTreeMap<VarId, FreeValue> {
        let env = self.nominal_env();
        let mut out = BTreeMap::new();
        let mut nodes: BTreeSet<RecipeNodeId> = BTreeSet::from([profile]);
        let mut frontier = vec![profile];
        let mut seen: BTreeSet<VarId> = BTreeSet::new();
        while let Some(at) = frontier.pop() {
            let Some(node) = self.node(at) else {
                continue;
            };
            let mut reads: Vec<VarId> = self.node_exprs(node).into_iter().copied().collect();
            reads.extend(node.operand_rows().into_iter().map(|(_, var)| var));
            while let Some(var) = reads.pop() {
                if !seen.insert(var) {
                    continue;
                }
                let own = self.drawn_in(var).contains(&profile);
                if !own && let Some(value) = env.bindings.get(&var) {
                    out.insert(var, recorded(*value));
                }
                reads.extend(self.definition_reads(var));
            }
            for input in self.reads_built(at, node) {
                if nodes.insert(input) {
                    frontier.push(input);
                }
            }
        }
        out
    }

    /// **The drawing of `profile` as a redraw writes it today**: its
    /// numbers where they are drawn, beside the values it reads now
    /// ([`Self::read_by_profile`]). `None` where nothing is sketched in
    /// it.
    #[must_use]
    pub fn redrawn(&self, profile: RecipeNodeId) -> Option<Drawing> {
        Some(Drawing {
            values: self.read_by_profile(profile),
            ..self.drawing(profile)?
        })
    }

    /// **Whether a step of `profile` reads `var`**, itself or through
    /// definitions.
    pub(crate) fn read_by_a_step(&self, profile: RecipeNodeId, var: VarId) -> bool {
        let reached = self.reached_through_definitions(var);
        self.node(profile)
            .is_some_and(|node| self.node_exprs(node).iter().any(|at| reached.contains(at)))
    }

    /// **Why `values` are not those of an act that draws `profile` now**:
    /// such an act names each value that the profile reads
    /// ([`Self::read_by_profile`]), and no other.
    pub(crate) fn values_read_fault(
        &self,
        profile: RecipeNodeId,
        values: &BTreeMap<VarId, FreeValue>,
    ) -> Option<DrawingFault> {
        let read = self.read_by_profile(profile);
        if let Some(&var) = values.keys().find(|var| !read.contains_key(var)) {
            return Some(DrawingFault::NotRead {
                profile: self.spoken(profile),
                var: self.spoken_var(var),
            });
        }
        let vars: Vec<SpokenVar> = (read.keys())
            .filter(|var| !values.contains_key(var))
            .map(|&var| self.spoken_var(var))
            .collect();
        (!vars.is_empty()).then(|| DrawingFault::Missing {
            profile: self.spoken(profile),
            vars,
        })
    }

    /// **The numbers that no profile of the document draws**, each with
    /// the node it names: what an edit that removed a profile, or rewrote
    /// it as another node, has to take with it.
    pub(crate) fn orphaned_numbers(&self) -> Vec<(VarId, RecipeNodeId)> {
        self.vars
            .iter()
            .filter_map(|(&id, var)| match var.def() {
                VarDef::Sketched(it) => Some((id, it.profile)),
                _ => None,
            })
            .filter(|&(_, profile)| !matches!(self.node(profile), Some(Node::Profile(_))))
            .collect()
    }
}

impl<P: Clone + crate::program::ProfilePayload> Doc<P> {
    /// **The values beside `profile`'s numbers at the act that makes
    /// `var`, sketched in it in `before`, ordinary**: each that the
    /// profile reads in this document, as it stood with `var` where it was
    /// drawn. The value that the act gives `var` is a change of a value,
    /// which the drawing does not follow (W4).
    pub(crate) fn values_as_drawn(
        &self,
        before: &Self,
        var: VarId,
        profile: RecipeNodeId,
    ) -> BTreeMap<VarId, FreeValue> {
        let mut drawn = before.clone();
        if let Some(number) = before.sketched(var) {
            let held = crate::WrittenDef::Sketched(Sketched {
                held: true,
                ..*number
            });
            drawn.vars_mut().insert(var, crate::Var::written(held));
        }
        let env = drawn.nominal_env();
        let mut values = self.read_by_profile(profile);
        for (at, value) in &mut values {
            if let Some(stood) = env.bindings.get(at) {
                *value = recorded(*stood);
            }
        }
        values
    }
}

/// A variable's value as a drawing records it.
fn recorded(value: ParamValue<f64>) -> FreeValue {
    match value {
        ParamValue::Continuous { value, .. } => FreeValue::Continuous(value),
        ParamValue::Count(value) => FreeValue::Count(value),
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use crate::test_support::len;
    use crate::{
        Dimension, DocEdit, DocumentId, DrawingFault, Formula, FreeVar, LoopProgram, Node,
        ProfileDoc, ProfileProgram, Sketched, Var, VarDecl, VarName, WrittenDef,
    };
    use geom_core::Tol;

    /// No door and no file writes a number that is not finite, so a
    /// document that holds one is one that this crate wrote wrong, and it
    /// is not saved.
    #[test]
    fn a_number_drawn_nowhere_is_a_fault() {
        let tol = Tol::witness();
        let apply =
            |doc: &ProfileDoc, edit| crate::apply(doc, &edit, tol).expect("the edit applies");
        let name = VarName::from_static("r");
        let doc = ProfileDoc::empty(DocumentId::derive("drawn-nowhere"), tol);
        let def = VarDecl::Free(FreeVar::continuous(Dimension::Length, 1.0));
        let declare = DocEdit::DeclareVar {
            name: name.clone(),
            def,
        };
        let doc = apply(&doc, declare).doc;
        let circle = Node::Profile(ProfileProgram {
            loops: vec![
                LoopProgram::Circle {
                    centre: [len(0.0), len(0.0)],
                    radius: Formula::named(name.clone(), Dimension::Length),
                }
                .into(),
            ],
            ids: Vec::new(),
            on: None,
        });
        let insert = DocEdit::InsertNode {
            node: Box::new(circle),
            fresh: Vec::new(),
        };
        let applied = apply(&doc, insert);
        let profile = applied.record.minted.expect("a node");
        let sketch = DocEdit::Sketch {
            var: name.clone().into(),
            profile,
        };
        let mut doc = apply(&applied.doc, sketch).doc;
        let var = doc.var_named(name.as_str()).expect("declared");
        let drawn = f64::NAN;
        let number = *doc.sketched(var).expect("sketched");
        let written = WrittenDef::Sketched(Sketched { drawn, ..number });
        doc.vars_mut().insert(var, Var::written(written));
        assert!(matches!(
            doc.drawing_fault(),
            Some(DrawingFault::NonFinite { var: at, .. }) if at.id() == var
        ));
        assert!(crate::save(&doc, tol).is_err());
    }
}
