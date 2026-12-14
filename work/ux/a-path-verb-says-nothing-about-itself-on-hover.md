---
id: a-path-verb-says-nothing-about-itself-on-hover
kind: issue
title: A path verb in the profile editor says nothing on hover: no one-sentence meaning, no line of which incoming states it accepts
status: closed
opened: 2026-11-02
priority: P1
cost: M
closed: 2026-12-04
pr: 8203
branch: vnews/path-verb-hover
---

Reported by Ev (in chat, 2026-11-02): "hovering over each path verb
should pop up a 1-sentence explanation of what it is, plus another
line which should have a consistent shared format which says which
kinds of incoming states it's compatible with". Filed by the VSEAM
orchestrator.

Where it lives: the profile editor's step list and the add-profile
path chain draw each verb's name and fields (`widgets::path_step_fields`,
`crates/viewer/src/pane/profile.rs`, `pane/create.rs`).

What a fix needs:
- **A one-sentence meaning per verb.** One home for it, shared by the
  editor and anything else that names a verb, such as the Python
  docstrings if they say the same thing. It should not be a literal at
  each call site.
- **A second line in ONE shared format** listing the incoming states
  the verb accepts. It should be DERIVED from the verb lattice's own
  transition data (the states `profile`'s lattice checks:
  Point / Directed / directed point / pending director, as
  `docs/PATHS-DESIGN.md` §3's table spells them), not written per verb,
  so it cannot drift from what the lattice actually refuses.
- A row that holds every verb in the vocabulary to having both lines,
  so a new verb without them goes red.

Neighbour: `work/smooth/tangent-arc-to-needs-an-explicit-tangent-where-line-takes-the-directed-point`
is one place where the incoming states are currently surprising, and
this hover line would have made it visible.

P1: a GUI defect Ev reported. VNEWS's ground (the words a reader is
shown), with the lattice data coming from `crates/profile`.

## Closed (2026-12-04, PR 8203)

Each verb's one sentence lives in `crates/profile`'s `transition_table!` (`means`, mandatory in the grammar; `Verb::meaning()`, and the verb's rustdoc opens with it). The second line, `viewer::sketch::verb_follows`, reads `Verb::states()`, expanded from the same rows the replay runs, phrased per state with `sketch::tip_state_words`. The hover is on the verb picker (closed, offered, refused) and on rows shown as written. Ev kept the fine-grained vocabulary on the PR; the concision follow-up is `a-verbs-hover-state-line-names-whole-classes-once-verbs-take-them`. The Python docstrings' restated meanings are `work/pydoor/pncad-py-verb-docstrings-restate-the-tables-verb-meanings.md`.

## Adopted by UX (2026-12-13, `ux/profile-rows`)

Moved here under Ev's 2026-12-10 ruling. The hover is unchanged
(`sketch::verb_hover`: `Verb::meaning`, then `verb_follows`); the verb
menu now also shows each verb's sentence beside its phrase, cut to one
line, so a person reads what each does before hovering
(`pane::profile`'s `the_verb_menu_says_each_verbs_phrase_and_sentence`).
