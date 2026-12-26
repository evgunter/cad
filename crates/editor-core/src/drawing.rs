//! **A profile's drawing** (`crates/editor-core/README.md`, W1): its
//! sketched numbers as the person last left them, and each other value
//! that it read then.
//!
//! A sketched number is a definition ([`crate::Sketched`]) and holds its
//! own drawn value, so a number with no place in the drawing cannot be
//! written, nor a place with no number. The other values are the
//! document's own table ([`DrawnWith`]), by profile. Nothing but an edit
//! that draws writes either ([`crate::DocEdit::Sketch`],
//! [`crate::DocEdit::Redraw`]).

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
    /// evaluation reads, however far up ([`Doc::read_by_profile`]).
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

/// **What no profile's drawing may hold**: one vocabulary for the edit
/// that would write it ([`crate::EditError::Drawing`]) and the file that
/// holds it ([`crate::persist::SnapshotError::Drawing`]).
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
    /// It holds the profile's own sketched number among the values that
    /// the profile read.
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
            | Self::NonFinite { profile, var } => {
                *profile = profile.respoken(doc);
                *var = var.respoken(doc);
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
                " is sketched in ",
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
        for (&profile, numbers) in self.sketches() {
            if !matches!(self.node(profile), Some(Node::Profile(_))) {
                return Some(DrawingFault::NotAProfile {
                    node: self.spoken(profile),
                });
            }
            for &var in numbers {
                if self.sketched(var).is_some_and(|it| !it.drawn.is_finite()) {
                    return Some(DrawingFault::NonFinite {
                        profile: self.spoken(profile),
                        var: self.spoken_var(var),
                    });
                }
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

    /// The first fault of `values` as those that `profile` read when it
    /// was drawn: the row a file holds and the one a redraw writes.
    pub(crate) fn drawn_values_fault(
        &self,
        profile: RecipeNodeId,
        values: &BTreeMap<VarId, FreeValue>,
    ) -> Option<DrawingFault> {
        let spoken = || self.spoken(profile);
        if !matches!(self.node(profile), Some(Node::Profile(_))) {
            return Some(DrawingFault::NotAProfile { node: spoken() });
        }
        if self.sketched_in(profile).is_empty() {
            return Some(DrawingFault::NothingSketched { profile: spoken() });
        }
        values.iter().find_map(|(&id, value)| {
            let own = self.sketched(id).is_some_and(|it| it.profile == profile);
            let (profile, var) = (spoken(), self.spoken_var(id));
            let Some(held) = self.var(id) else {
                return Some(DrawingFault::NoSuchVariable { profile, var });
            };
            if own {
                return Some(DrawingFault::OwnNumber { profile, var });
            }
            let typed = match (value, held.kind().dimension()) {
                (FreeValue::Count(_), Some(crate::Dimension::Count)) => true,
                (FreeValue::Continuous(_), Some(dim)) => dim != crate::Dimension::Count,
                (_, None) | (FreeValue::Count(_), Some(_)) => false,
            };
            if !typed {
                return Some(DrawingFault::Type { profile, var });
            }
            matches!(value, FreeValue::Continuous(v) if !v.is_finite())
                .then_some(DrawingFault::NonFinite { profile, var })
        })
    }

    /// **The rows of a profile that lost its last sketched number, and
    /// the values of a variable that is gone, dropped**: a drawing holds
    /// what the document does.
    pub(crate) fn drop_stale_drawings(&mut self) {
        if self.drawings.is_empty() {
            return;
        }
        let mut drawings = core::mem::take(&mut self.drawings);
        drawings.retain(|&profile, row| {
            row.0.retain(|&var, _| self.vars.contains_key(&var));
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
    /// - So is a variable that has no one value: an index, one that
    ///   reads it, an output, and one whose definition refuses.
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
                    out.insert(
                        var,
                        match *value {
                            ParamValue::Continuous { value, .. } => FreeValue::Continuous(value),
                            ParamValue::Count(value) => FreeValue::Count(value),
                        },
                    );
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

    /// The definitions that a delete of a profile takes: every number
    /// sketched in a node that is no profile of the document.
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
