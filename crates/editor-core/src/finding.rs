//! **The document layer's finding sink** (DISCIPLINES-DESIGN DS8;
//! #981 part 1): one composition and one list rendering for the
//! layer's finding surfaces — the checks report and refusal, the
//! unrecorded-contact refusal, and the at-rest check's findings — so a
//! new finding kind plugs into a shared shape instead of hand-rolling
//! another renderer.
//!
//! The sink unifies the *rendering around* the findings, not the
//! findings: payloads stay per-site, evidence types stay where their
//! subject lives, and `Display` remains the one rendering surface
//! (the bindings' `kind` tags stay the machine channel). What must
//! NOT grow here, and why:
//!
//! - **no severity and no check identity** — those are report
//!   plumbing ([`crate::checks`]), not part of what a finding says;
//! - **no recourse enum** — the menus are genuinely different
//!   vocabularies per site (`topo`'s `CONTACT_RECOURSE` deliberately
//!   has no "lower the tolerance" arm; see its doc comment), and a
//!   shared enum would invite the generic tail this module exists to
//!   forbid;
//! - **no refusal-to-run types** — [`crate::ChecksError`] and its
//!   kin mean the analysis could not RUN, which is not a finding.

use core::fmt;

/// **How much of a finding is said.** One writer says both depths, and
/// leaves its provenance out at [`Depth::Headline`], so a finding has one
/// description and no second one kept beside it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Depth {
    /// What a person acts on: what was found, of what, and what to do.
    Headline,
    /// The headline with everything it stands on: what `Display` says.
    Whole,
}

impl Depth {
    /// Whether provenance is said.
    pub(crate) fn whole(self) -> bool {
        self == Self::Whole
    }
}

/// **A forwarded refusal's own ending**, read off its sentence: from its
/// last `Recourse: ` on, or from the kernel's statement that there is
/// none. `None` for a refusal that ends in neither. For a refusal that
/// holds its recourse nowhere but its words; one that answers it as a
/// value is asked for it.
pub(crate) fn ending(refusal: &crate::Sentence) -> Option<crate::Sentence> {
    ["Recourse: ", "There is no way through"]
        .into_iter()
        .find_map(|opening| refusal.split_last(opening))
        .map(|(_, ending)| ending)
}

/// One user-facing finding: a subject, one story, and at most one
/// recourse, composed by [`compose`] and listed by [`render_list`].
///
/// `story` may forward a payload's own `Display` — forwarding is the
/// rule wherever the payload has one (the one-vocabulary discipline:
/// a site that re-states a payload it holds invents a second
/// vocabulary for a refusal that already has one).
///
/// `recourse` returns the finding's ONE recourse (the two-tolerance
/// principle's "one message, one recourse"), or `""` when the story
/// already ends in it — a forwarded kernel `Display` that carries its
/// own menu, or pinned prose whose recourse predates the sink. An
/// empty recourse is "already told", never "none": the composed
/// message still renders exactly one, and the sink never appends a
/// generic tail on top of a story that has one.
pub(crate) trait Finding {
    /// Writes what the finding is ABOUT — the attribution a user can
    /// act on (a check and its `(node, output)` subject, a mate's
    /// declaration, a refusing op). No trailing punctuation;
    /// [`compose`] supplies the joint. Nothing where the story names what
    /// it is about, and then there is no joint.
    fn subject(&self, f: &mut crate::Sentence) -> fmt::Result;
    /// Writes what was found — forwarding the payload's own `Display`
    /// where one exists.
    fn story(&self, f: &mut crate::Sentence) -> fmt::Result;
    /// The one recourse, or `""` when the story already carries it.
    fn recourse(&self) -> crate::Sentence;
}

/// The one composition: `subject: story — recourse` (the recourse
/// joint is omitted when [`Finding::recourse`] answers `""`, because
/// the story then ends in the site's own recourse).
pub(crate) fn compose<F: Finding + ?Sized>(f: &mut crate::Sentence, finding: &F) -> fmt::Result {
    let mut subject = crate::Sentence::new();
    finding.subject(&mut subject)?;
    if !subject.is_empty() {
        crate::say!(f, subject, ": ")?;
    }
    finding.story(f)?;
    let recourse = finding.recourse();
    if !recourse.is_empty() {
        crate::say!(f, " — ", recourse)?;
    }
    Ok(())
}

/// **The one list rendering**: one item per indented line under a
/// header the CALLER has already written (headers are per-report prose
/// — a count, a severity, a gate's name — not part of any item).
///
/// The item is whatever renders as ONE line, and the layer has two
/// kinds. A [`Finding`] is three parts and reaches this through
/// [`render_list`], which composes them. A payload that is ALREADY one
/// composed sentence — a kernel `ValidationError`, an
/// [`crate::AtRestEvidence`] — renders through its own `Display` and
/// comes here directly: composing it again would invent a second
/// vocabulary for a refusal that has one, which is what
/// [`Finding::recourse`] returning `""` exists to avoid one rung down.
///
/// Both kinds route through this loop, so the list SHAPE — the
/// newline, the indent — is written once for the layer.
pub(crate) fn render_lines<T, I>(f: &mut crate::Sentence, items: I) -> fmt::Result
where
    T: crate::Put,
    I: IntoIterator<Item = T>,
{
    for item in items {
        crate::say!(f, "\n  ", item)?;
    }
    Ok(())
}

/// [`render_lines`] over findings: each one [`compose`]d onto its line.
pub(crate) fn render_list<'a, F, I>(f: &mut crate::Sentence, findings: I) -> fmt::Result
where
    F: Finding + 'a,
    I: IntoIterator<Item = &'a F>,
{
    render_lines(f, findings.into_iter().map(Composed))
}

// A finding as ONE line: the adapter that lets [`render_list`] be
// [`render_lines`] rather than a second copy of its loop.
struct Composed<'a, F: ?Sized>(&'a F);

impl<F: Finding + ?Sized> crate::Put for Composed<'_, F> {
    fn put(self, out: &mut crate::Sentence) {
        let _ = compose(out, self.0);
    }
}
