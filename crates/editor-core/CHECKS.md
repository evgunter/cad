# Checks (DISCIPLINES-DESIGN DS3, DS6, DS8, DS9)

A **check** is a pure analysis over a finished evaluation that produces
findings and never changes a body (DESIGN `[intent.checked]`). This page
is what a check may refuse and what its residents report. The code is
`src/checks.rs`, `src/checks/` and the sink `src/finding.rs`. The ids
that are missing belonged to a declaration vocabulary that is gone.

## DS3 — No configuration changes the solid

A check may carry a knob if and only if it holds this:

> Whenever a body builds, it is the same body at every position of the
> knob. Positions differ only in what is *accepted*: a refusal, a
> finding, or silence.

- **Tightening only shrinks what is accepted.** So two people with
  different configurations can disagree about whether a document is
  acceptable, never about its geometry.
- **A knob change re-validates and re-evaluates nothing.**
- **There is no per-body state.** The configuration (`ChecksConfig`) is
  a value the caller passes for a run's report, and is not stored. What a
  document means is not configuration: it is said by its assertions,
  which mean the same at every position.

## DS6 — What may refuse

**`run_checks` reports; `enforce_checks` is the one path that refuses**,
over a finished report, where the caller chooses to. Each check is off,
warn or error, warn by default, and is labelled:

- **certified**: the finding is a theorem;
- **heuristic**: a judgement that can be wrong both ways.

The label keeps a message from dressing the second as the first. It does
not cap the level.

**A finding may refuse only where the author has a way to say "I meant
that"** (the waiver rule). Otherwise the only recourse would be to
change geometry on a verdict that may be wrong. So a check offers
`error` only where its findings can be quieted, and a check with no such
way, or one that reports by design, is off or warn (`Advisory`). It
follows that:

- **An assertion quiets a finding it speaks for** (DESIGN
  `[assertions.quiet]`). Its staleness is its own verdict: an `offset = 0`
  whose faces separate is `Violated`, loud by itself. A quiet finding is
  listed with what quiets it.
- **A finding outside what the document can say is loud and refuses at
  no severity**: a pair the census could not look at, an overlap the
  kernel could not intersect, a row no assertion states. It is a
  frontier the census is meant to close. An overlap about ε thick is not
  on it: that is undecidable at the ε, and refuses as a sliver.
- **Nothing acknowledges a finding beside the document.** Otherwise an
  acknowledgement whose subject has gone reads as "checked and fine".
- **"Turned off" and "could not look" are different answers.** The first
  is listed as skipped, the second is a finding with its evidence.

### The residents

All four are certified.

- **`Connectedness`** counts a body's separate pieces, its solids,
  against the count the document states, for what the document says is
  separate: each `⊔`'s arrivals, and the product.
  - **The count is derived, never supplied for a run.** A construction
    states what it built, a `∪` one piece, a `⊔` the sum of its
    arrivals', an `∩` every meeting of its members' pieces, and a cut, a
    blend or a copy what the body it works on states. So only an
    operation can yield more pieces than its inputs state, and the
    finding stands at the earliest that does.
  - **A count that is meant is an assertion**, `solids(x) = n`, over a
    body or one member of a family. It speaks for that body and its
    copies, which have as many pieces as it, and for no other. One body
    has one count: where one that fails is already written, the finding
    offers its new number, or points at it where no one number rights it.
  - **It reports and never refuses**, since it holds at today's values,
    so it is `Advisory` though an assertion quiets it. The viewer reads
    it as a caution.
  - **A shell whose role does not read leaves its body uncounted**, since
    a count over the rest is a guess. Such a body is one that does not
    finish (`src/checks/pieces.rs` says why). A cavity is boundary and
    not a piece.
  - *Not yet:* pieces are counted and not followed, so a piece that a cut
    removes hides one it breaks off
    (`work/coincide/connectedness-counts-pieces-and-does-not-follow-them.md`).
- **`Unused`** reports what the person made and nothing uses (DESIGN
  `[operations]`), off the recipe alone (`Doc::unused`). It names the
  tip of each dead chain: an operation with no used output, and a named
  variable that nothing reads and no reported operation defines. What a
  tip reads is used by it, so deleting the tip surfaces the next. An
  output nobody named and an anonymous variable are byproducts, and a
  part's unused things are the part's. Nothing quiets it but using or
  deleting the thing.
- **`UnprovenCoincidence`** reports each row the coincidence door leaves
  unproven (DESIGN `[coincidence.door]`), an operation's or a census's.
  What the door proved is kept while everything the proof read stands
  (`crates/viewer/README.md`, *A coincidence is proved once*).
- **`AtRest`** reports what the census at each `⊔` found between its
  arrivals (`crates/editor-core/ASSEMBLY.md` A5): an overlap, and a pair
  it could not look at. It reports rather than refuses by default, so a
  document whose copies interpenetrate still draws: the finding is what
  says that the almost-right picture is wrong. A contact is never its
  finding.

**What says what a row decided** is a holding `= 0` over the measure
that states the same thing, since a bound is a tolerance and not a
statement. An interference is the one that is not a zero:

| The row | Quieted by |
|---|---|
| a contact, a flush pair, a tangency, with a face | `offset` over its two cells, read on their sides, and `min offset` or `max offset` where one is round, or an edge or a vertex. What is measured from is a face |
| a contact of two edges, an edge and a vertex, or two vertices | `min distance` between them |
| a centre on an axis | `offset` between the poses the carriers have |
| two axes that are one | `offset` of either face's stretch of its own axis from the other axis |
| two axes that meet | `min distance` between the axes |
| a vertex or edge on a split's tool | `offset` of the cell from the tool |
| an interference | `offset ≤ b` or `offset = b`, `b` negative, over an opposed pair of faces that bound it, with the `min` or `max` of its contact where one is round |

The measures are ERROR-DESIGN E3's. *Not yet:* the code calls them
`Gap` or `Distance`, and reads an edge or a vertex that a gap is measured
from by the material of its faces (`work/lever/a-measure-is-read-where-its-faces-carriers-are-stored.md`).

**The recourse is the rule read backwards.** One rule matches an
assertion to a row, and the same rule mints the assertion a refusal
offers, as data with the edits that write it (`checks::quieting`,
`Quieting`), kept only where the rule reads it back as that row. So a
refusal cannot offer what would not work. A row between members of
families offers one assertion over the family's index, which quiets each
member's row by its own member, and only where every member reads zero.
Where no assertion says the row, the recourse names the construction
alone.

## DS8 — No registry without a resident

Shared machinery lands with the first check that needs it. Kernel
refusals share the sink only where a second consumer makes the sharing
real, and their predicates stay beside their geometry. A candidate
becomes a resident with Ev's sign-off (`docs/LONGTERM-IDEAS.md`).

**A check asks what every document can be asked.** What needs its author
to say something first, as which way a part leaves its mould, is an
assertion (DESIGN `[assertions]`).

## DS9 — Checks from outside the tree

*Not yet built:* `CheckId` is a closed enum with no registration
(`work/coincide/a-check-cannot-be-registered-from-outside.md`).
Registration is ruled as follows (Ev, 2026-08-25).

- **An outside check is first-class**: every severity, every way to
  quiet a finding. DS3 is what makes that safe, not vetting, since no
  check can change a solid. Whether it is certified is its author's
  claim, and installing it is trusting them. Its report is never
  persisted or keyed on, so one that is not deterministic spoils only
  itself; the checks in the tree must be.
- **The kernel never learns that Python exists.** `editor-core` defines
  the trait, and `pncad-py` ships one adapter that invokes a registered
  callable.
- **Ids are namespaced**, with one namespace reserved for the tree.
- **The framework supplies the record that quiets a finding**, so DS6's
  rule holds by construction for every registered check.
- **`decide` with a `Margin` is the comparison a plugin uses.** Each
  recorded decision then says who produced it, so the K evidence can
  filter to the kernel's own. That field comes before registration.

## Open

- **DS-Q1.** May a document demand a minimum strictness of its reader?
  DS3 makes it safe, since it could only refuse. Lean: yes, later.
- **DS-Q4.** "Lint" or "check" as the public word. The code says check.
- **DS-Q7.** Whether a judgement no measure states ("the 2 µm step is
  deliberate") gets a waiver record or should be an assertion too (Ev,
  2026-10-18: ideally the latter).
- **DS-Q8.** Whether a check should report two free variables that were
  written separately and are equal, beyond the offer the GUI makes at
  entry (VARIABLES VR6).
