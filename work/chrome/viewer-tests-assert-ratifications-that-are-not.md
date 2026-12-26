---
id: viewer-tests-assert-ratifications-that-are-not
kind: issue
title: Viewer test docs call something ratified that no ratified clause decides, and the README's ratif lines are unverdicted
status: closed
opened: 2026-09-24
priority: P3
cost: E
branch: embedsmooth/quick-chromedocs
closed: 2026-12-26
pr: 11445
---

Found by VNEWS's census,
`work/vnews/ratified-is-asserted-across-viewer-src-and-some-was-never-ratified`
(§Population 4), at merge base `f4b178189`.
`grep -rniI ratif crates/viewer/tests` gives the population. The
census verdicts every line there, and the members that are not TRUE
are these:

- **FALSE**: `crates/viewer/tests/frame_policy.rs`, the doc on the
  checks-badge row (:1162), says *"The checks badge is a BUTTON, and
  that is ratified rather than incidental"*. `checks badge` occurs 0
  times in `crates/viewer/GUI-DESIGN.md` and `docs/DESIGN.md`. The only
  backing is `crates/viewer/README.md:944-946`, and the origin is
  `bce8486e9` (agent, 2026-09-01). The src twin, `frame.rs`
  `Affordance::Opens`, is VNEWS's and stays with the census.
- **PARTIAL**: `crates/viewer/tests/story_parametric.rs` module docs
  (:11) and its story step 7 (:391) cite G4 for a NUMERIC WRITE.
  `GUI-DESIGN.md` G4 as Ev wrote it (`5267a9193`) is about a drag.
- **PARTIAL**: `crates/viewer/tests/panel_edits.rs`, an assertion
  message at :657, says *"it renders the ratified wording"*. G4
  ratifies the refusal and its affordance. Ev's parenthesised example
  sentence was illustration, and an agent dropped it (`585b3422f`); no
  wording is decided.

**Not verdicted, handed over with the rule:**
`grep -niI ratif crates/viewer/README.md`. Most of its lines use
*"ratified list"* or *"ratified kind"* as the README gate's own
vocabulary. That is a different sense of the word, and itself a
reader hazard beside a companion table where "Ratified" means Ev's.
The census's sorting test (find the clause, then the commit) applies
to the rest.

## The test-file members fixed (2026-10-26, tracker sweep)

All three verdicted members are re-worded, and no assertion moved:
- `frame_policy.rs` (~`:1585`): the checks badge being a button is now
  *a decision rather than an accident*, citing the README's badge
  paragraph and saying that no GUI-DESIGN clause rules it.
- `story_parametric.rs` (module doc ~`:12`, step 7 ~`:428`): it cites
  G4's affordance as ruled for a drag and applied to the typed write.
- `panel_edits.rs` (~`:674`): the assertion message reads *the
  affordance's wording*.

**What is left is the README half**, which this row handed over
unverdicted: `grep -niI ratif crates/viewer/README.md`, sorted by the
census's test (find the clause, then the commit).

Moved from VDOC to CHROME on 2026-11-20, by `git mv`, when VDOC merged into CHROME: VDOC held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one CHROME carries.

## Closed

The README half has no member left. `grep -niI ratif
crates/viewer/README.md` finds nothing: the rewrite at `05fadff1e8a`
(2026-12-23) took every such line out. The three test-file fixes above
still stand. One of them, on the checks badge in `frame_policy.rs`, cited
a README sentence that the same rewrite removed, and now cites
`frame::Affordance::Opens`, where the argument is written.
