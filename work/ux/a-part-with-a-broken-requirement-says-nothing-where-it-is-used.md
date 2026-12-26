---
id: a-part-with-a-broken-requirement-says-nothing-where-it-is-used
kind: issue
title: a part whose own requirement is broken says nothing in a document that uses it, nor when it is saved
status: open
opened: 2026-12-23
priority: P2
cost: M
---


## Finding

Found while building `a-broken-requirement-is-seen-only-on-its-own-row`.
A part made of one 20 × 20 × 10 mm block, with a requirement that its caps
be at least 20 mm apart, was stored, and an assembly with one instance of
it opened in a session (a throwaway row over `tests/common/asm.rs`'s
fixture):

- in the part's own document the requirement is broken, and says so;
- in the assembly the checks report has no finding, no row reads a
  requirement, and the instance's row is "ok", its standing current;
- saving the document answers success and says nothing of a requirement.

So the person who puts the part in an assembly is told that all is clear,
as the person who wrote the requirement was before that row was built.

## Where it comes from

A part's own findings are carried into the document that uses it for an
interference and a coincidence alone (`CheckEvidence::CarriedInterference`,
`CheckEvidence::CarriedCoincidence`, `crates/editor-core/src/checks.rs`):
an assertion's verdict is no finding, so nothing carries it. The viewer
counts the open document's own requirements
(`DocSession::requirement_rows`, `crates/viewer/src/session.rs`).
`DocSession::save` (the same file) reads no verdict, and its outcome has no
place for one.

## The choice

- **In use**: whether the instance's row, the `checks:` badge, or both say
  that the part it uses has a broken requirement, and whether **Add part…**
  says it before the part is placed. The answer is the part's, so it is
  read from the part's run and not decided again. A clearance's is certified
  at rest, which the part's run inside an assembly does not do.
- **On save**: whether a save needs to say it at all, now that the badge
  beside it does. A saved document with a broken requirement is ordinary
  work in progress, so nothing should refuse the save.

## Read 2026-12-26 (nothing run)

- Still so. `DocSession::requirement_rows_of` (`session.rs`) lists the
  `Node::Assertion` nodes of the run's own document, so a part's are never
  reached.
- The carrying has one home: `CarriedFindings` in
  `checks/at_rest/carried.rs`, with a list for each kind of finding and a route
  to the part (`Route`, `RouteHop`). A verdict would need a list of its own
  there.
- As a `CheckEvidence` arm it would also meet the exhaustive matches in
  `checks.rs`, where `CarriedInterference` is named in about seven.
