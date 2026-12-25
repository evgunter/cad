//! **What a person calls a step, and how a step order is said to them.**
//! The transition table's own spellings ([`Verb`]'s identifier and method
//! name, [`TipState`]'s) are an API reader's; a person writing an outline
//! step by step reads the phrases here, on every surface: the editor's
//! menus and rows, and the evaluation's sentence for a chain whose steps
//! do not follow or do not end ([`Order`]).

use core::fmt;

use super::program::{
    ArcMode, ReplayError, ReplayErrorKind, TargetKind, TipState, Verb, arc_specs_at,
};
use geom_core::Real;

/// **What a program's steps are read as**: a profile's closed loops, or
/// a path's one open chain. The two are written in the same steps, and
/// differ in where a chain may end. The one home of the words for each:
/// a path is not said to have loops, or to be a profile.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ReadAs {
    /// A profile's loops, any number, each closed.
    #[default]
    Loops,
    /// A path's chain: one, ending open at a leg end.
    Path,
}

impl ReadAs {
    /// Both, in declaration order.
    pub const ALL: [Self; 2] = [Self::Loops, Self::Path];

    /// What the whole program is called.
    #[must_use]
    pub fn noun(self) -> &'static str {
        match self {
            Self::Loops => "profile",
            Self::Path => "path",
        }
    }

    /// What one of its chains is called.
    #[must_use]
    pub fn chain(self) -> &'static str {
        match self {
            Self::Loops => "loop",
            Self::Path => "path",
        }
    }

    /// **Its chain numbered `loop_`**: by the number, or, a path being
    /// one, by none.
    #[must_use]
    pub fn chain_at(self, loop_: impl fmt::Display) -> String {
        match self {
            Self::Loops => format!("loop {loop_}"),
            Self::Path => "the path".to_owned(),
        }
    }

    /// **Step `step` of its chain numbered `loop_`**, as an address.
    #[must_use]
    pub fn step_at(self, loop_: impl fmt::Display, step: impl fmt::Display) -> String {
        match self {
            Self::Loops => format!("loop {loop_} step {step}"),
            Self::Path => format!("step {step}"),
        }
    }
}

impl Verb {
    /// **The phrase a person reads for the verb.** Exhaustive, so a verb
    /// the table gains does not compile until it has one. `Display` is
    /// the method name, for API readers.
    #[must_use]
    pub fn phrase(self) -> &'static str {
        match self {
            Self::At => "at point",
            Self::Angle => "head at angle",
            Self::Toward => "head toward",
            Self::Tangent => "continue smoothly",
            Self::Cusp => "turn back (cusp)",
            Self::Turn => "turn by",
            Self::Line => "line of length",
            Self::LineTo => "line to",
            Self::ContinueTo => "continue straight to",
            Self::ArcTo => "arc",
            Self::EllipseTo => "ellipse arc to",
            Self::TangentArcTo => "tangent arc to",
            Self::ArcOnto => "arc onto",
            Self::Fillet => "fillet corner",
            Self::FilletArc => "fillet corner onto arc",
            Self::ArcFillet => "arc, then fillet corner",
            Self::ArcFilletArc => "arc, fillet corner, arc",
            Self::FarEndTo => "end fillet side at",
            Self::CloseTo => "close with the fillet",
            Self::Circle => "circle",
            Self::Ellipse => "ellipse",
            Self::CircleSplit => "split circle",
            Self::Rectangle => "rectangle",
        }
    }

    /// **The phrase for a step of the verb written at a tip in `state`**:
    /// [`Self::phrase`], except where one verb does different things at
    /// different tips and a phrase true of one would be false of another:
    /// `at` starts the chain at the entry, and anchors a side a fillet
    /// opened everywhere else. The verb's own phrase where the tip is not
    /// known.
    #[must_use]
    pub fn phrase_at(self, state: Option<TipState>) -> &'static str {
        match (self, state) {
            (Self::At, Some(TipState::Entry)) => "start at",
            (Self::At, Some(_)) => "anchor side at",
            (verb, _) => verb.phrase(),
        }
    }
}

impl ArcMode {
    /// The word a person reads for the mode.
    #[must_use]
    pub fn phrase(self) -> &'static str {
        match self {
            Self::Radius => "radius",
            Self::Bulge => "bulge",
            Self::Via => "via",
            Self::Center => "centre",
            Self::Sweep => "sweep",
            Self::ArcLen => "arc length",
            Self::End => "end",
        }
    }
}

impl TargetKind {
    /// The word a person reads for the form.
    #[must_use]
    pub fn phrase(self) -> &'static str {
        match self {
            Self::Point => "point",
            Self::Start => "Start (close)",
            Self::StartArriving => "Start, arriving tangent",
        }
    }
}

/// **A step order a chain does not have, said to a person**: a step that
/// cannot follow the one before it, or a chain that ends before it is
/// the loop, or the path, it is read as. Its `Display` is the clause
/// that goes on from the chain's name ("the path", "profile loop 1"),
/// and [`Self::recourse`] what to write instead. A chain is offered the
/// steps a chain holds and no complete loop, and a path none that closes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Order {
    /// The step that does not follow, or how many there are.
    pub step: usize,
    /// The tip before it.
    pub state: TipState,
    /// The step's verb, `None` where the chain ends there.
    pub verb: Option<Verb>,
    /// The verb of the step before it, `None` at the first, or where it
    /// is not known.
    pub after: Option<Verb>,
    /// What the chain is read as.
    pub read: ReadAs,
}

impl Order {
    /// The order `error` refuses, `None` where the geometry is what it
    /// refuses.
    #[must_use]
    pub fn of<T: Real>(error: &ReplayError<T>) -> Option<Self> {
        match error.kind {
            ReplayErrorKind::Transition { state, verb } => Some(Self {
                step: error.raised_at(),
                state,
                verb,
                after: error.after(),
                read: error.vocabulary().read_as(),
            }),
            ReplayErrorKind::Path(_) => None,
        }
    }

    /// What to write instead.
    #[must_use]
    pub fn recourse(self) -> Instead {
        Instead(self)
    }

    /// The step before, quoted.
    fn before(self) -> Option<Quoted> {
        let entry = (self.step == 1).then_some(TipState::Entry);
        // Any tip but the entry says the same of a later step.
        let state = entry.or(Some(TipState::Open));
        Some(Quoted(self.after?.phrase_at(state)))
    }
}

/// A phrase in quotation marks.
struct Quoted(&'static str);

impl fmt::Display for Quoted {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "\"{}\"", self.0)
    }
}

impl fmt::Display for Order {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            step, state, read, ..
        } = *self;
        let Some(verb) = self.verb else {
            if state == TipState::Closed {
                return f.write_str(" closes on its start, and a path ends open");
            }
            let Some(last) = step.checked_sub(1) else {
                return f.write_str(" has no steps yet");
            };
            f.write_str(match read {
                ReadAs::Path => " does not end yet",
                ReadAs::Loops => " is not closed yet",
            })?;
            write!(f, ": it stops after step {last}")?;
            return match self.before() {
                Some(before) => write!(f, ", {before}"),
                None => Ok(()),
            };
        };
        let said = Quoted(verb.phrase_at(Some(state)));
        write!(f, " refused at step {step}: {said} ")?;
        if state == TipState::Closed {
            return write!(f, "comes after the step that closes the {}", read.chain());
        }
        if !arc_specs_at(verb, state).is_empty() {
            f.write_str("cannot have an arc of this form")?;
        } else if step == 0 {
            return f.write_str("cannot be the first step");
        } else {
            f.write_str("cannot come")?;
        }
        match self.before() {
            Some(before) => write!(f, " after {before}"),
            None => f.write_str(" there"),
        }
    }
}

/// [`Order::recourse`].
#[derive(Clone, Copy, Debug)]
pub struct Instead(Order);

/// **How one more step closes a loop.**
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Close {
    /// It ends on a target, and the start is one it can end on.
    EndsAtStart,
    /// It closes with no target to give it.
    Itself,
}

impl Close {
    /// How a step of `verb` closes a loop whose tip is in `state`, where
    /// the table has a row for it there and it does: the arcs by the
    /// forms the row takes ([`arc_specs_at`]).
    fn at(verb: Verb, state: TipState) -> Option<Self> {
        if !verb.states().contains(&state) {
            return None;
        }
        match verb {
            Verb::LineTo
            | Verb::ContinueTo
            | Verb::EllipseTo
            | Verb::TangentArcTo
            | Verb::ArcOnto => Some(Self::EndsAtStart),
            Verb::ArcTo | Verb::FilletArc | Verb::ArcFillet | Verb::ArcFilletArc => {
                (arc_specs_at(verb, state).iter())
                    .flat_map(|specs| specs.forms())
                    .any(|&(_, target)| target == Some(TargetKind::Start))
                    .then_some(Self::EndsAtStart)
            }
            Verb::CloseTo => Some(Self::Itself),
            // An arc already ending at the start waits for its heading.
            Verb::Angle | Verb::Toward => {
                matches!(state, TipState::ViaArrivalStart | TipState::ArcOntoStart)
                    .then_some(Self::Itself)
            }
            Verb::At
            | Verb::Tangent
            | Verb::Cusp
            | Verb::Turn
            | Verb::Line
            | Verb::Fillet
            | Verb::FarEndTo
            | Verb::Circle
            | Verb::CircleSplit
            | Verb::Ellipse
            | Verb::Rectangle => None,
        }
    }
}

/// How a loop whose tip is in `state` closes: by a step it takes next,
/// or, where none closes it yet, in both ways a last step does.
fn closes(f: &mut fmt::Formatter<'_>, state: TipState) -> fmt::Result {
    let by = |close| (Verb::ALL.iter()).filter(move |&&verb| Close::at(verb, state) == Some(close));
    let start = Quoted(TargetKind::Start.phrase());
    if by(Close::EndsAtStart).next().is_some() {
        return write!(f, "end the last step at {start}");
    }
    let itself: Vec<String> = by(Close::Itself)
        .map(|verb| Quoted(verb.phrase_at(Some(state))).to_string())
        .collect();
    if itself.is_empty() {
        let close = Quoted(Verb::CloseTo.phrase());
        return write!(f, "end the last step at {start}, or make it {close}");
    }
    f.write_str("make the last step ")?;
    list(f, &itself)
}

/// `items`, the last after "or".
fn list(f: &mut fmt::Formatter<'_>, items: &[String]) -> fmt::Result {
    for (i, item) in items.iter().enumerate() {
        let sep = match (i, items.len() - i) {
            (0, _) => "",
            (_, 1) => " or ",
            _ => ", ",
        };
        write!(f, "{sep}{item}")?;
    }
    Ok(())
}

impl fmt::Display for Instead {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Order {
            step,
            state,
            verb,
            read,
            ..
        } = self.0;
        let path = read == ReadAs::Path;
        let specs = verb.map_or(&[][..], |verb| arc_specs_at(verb, state));
        if !specs.is_empty() {
            f.write_str("give it an arc by ")?;
            for (slot, forms) in specs.iter().enumerate() {
                if slot > 0 {
                    f.write_str(", then one by ")?;
                }
                let modes: Vec<String> = (ArcMode::ALL.iter())
                    .filter(|&&mode| forms.admits_mode(mode))
                    .map(|&mode| {
                        let ends: Vec<String> = (forms.targets(mode))
                            .map(|end| Quoted(end.phrase()).to_string())
                            .collect();
                        let mode = Quoted(mode.phrase());
                        if ends.is_empty() {
                            mode.to_string()
                        } else {
                            format!("{mode} to {}", ends.join(" / "))
                        }
                    })
                    .collect();
                list(f, &modes)?;
            }
            return Ok(());
        }
        if state == TipState::Closed {
            return f.write_str(if path {
                "end its last step somewhere else than its start"
            } else {
                "take out the steps after the one that closes the loop"
            });
        }
        if verb.is_none() && !path && state != TipState::Entry {
            return closes(f, state);
        }
        let takes: Vec<String> = (state.verbs())
            .filter(|verb| !verb.is_loop_form() && !(path && *verb == Verb::CloseTo))
            .map(|verb| Quoted(verb.phrase_at(Some(state))).to_string())
            .collect();
        f.write_str(match (step, verb) {
            (0, _) => "start with ",
            (_, Some(_)) => "write there ",
            (_, None) => "go on with ",
        })?;
        list(f, &takes)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::{Order, ReadAs};
    use crate::path::program::{TipState, Verb};
    use crate::test_support::every_state;

    /// **No tip state and no verb is said by its identifier**, wherever a
    /// step can fail to follow or a chain can end: each of the table's
    /// names is looked for in every sentence. Red if a sentence falls
    /// back on the table's spelling. A one-word verb's identifier can be
    /// a word of its own phrase (`Line`, "line of length"), so the look
    /// is for the capitalised spelling.
    #[test]
    fn no_identifier_is_said_to_a_person() {
        let verbs = || Verb::ALL.iter().copied();
        for state in every_state() {
            for verb in verbs().map(Some).chain([None]) {
                for after in [None, Some(Verb::Fillet)] {
                    for read in ReadAs::ALL {
                        let order = Order {
                            step: usize::from(state != TipState::Entry) * 3,
                            state,
                            verb,
                            after,
                            read,
                        };
                        let said = format!("{order}. {}", order.recourse());
                        let names = (every_state().into_iter().map(TipState::identifier))
                            .chain(verbs().map(Verb::identifier));
                        for name in names {
                            assert!(
                                !said.split(|c: char| !c.is_alphanumeric()).any(|w| w == name)
                                    // The start's own label.
                                    || said.contains("Start (close)") && name == "Start",
                                "{state:?} {verb:?} says {name}: {said}"
                            );
                        }
                    }
                }
            }
        }
    }

    /// **A path's writer is told of no loop by a verb a path takes**, and
    /// each verb means one sentence to either reader.
    #[test]
    fn a_verb_a_path_takes_means_nothing_of_a_loop() {
        for &verb in Verb::ALL {
            assert_eq!(verb.meaning_as(ReadAs::Loops), verb.meaning());
            let said = verb.meaning_as(ReadAs::Path);
            assert!(said.ends_with('.') && !said.ends_with(".."), "{said}");
            if !verb.is_loop_form() && verb != Verb::CloseTo {
                assert!(!said.contains("loop"), "{verb:?}: {said}");
            }
        }
    }
}
