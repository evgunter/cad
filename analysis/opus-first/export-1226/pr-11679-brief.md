# Brief of the review of PR 11679 (identical for both reviewers, but for `<S>`)

You review one unit of the EXPORT program of `evgunter/cad`, a B-rep CAD
kernel in Rust: PR 11679, a document that holds an imported STEP file.
Review the **frozen head** `548b805804fc903200b2fd4744cc00a58a341738`
against its merge base with `origin/main`,
`e2e933bebdabdfb42553ee03d97e6db4b1ad0c88`. It is a FULL review: claims to
falsify, and style.

## Read first

- `CLAUDE.md`;
- `docs/prompts/reviewer-style-lane.md`, in full: it is the second half of
  this brief;
- `memories/review-and-dependency-policy.md`;
- the PR's body, its comments, and the row it closes,
  `work/export/a-document-cannot-hold-an-imported-body.md`;
- `docs/DESIGN.md`: `[import]`, `[import.document]`, `[import.revision]`,
  `[pure-model]`; `crates/editor-core/src/names/README.md`: N1 and NS4;
- the rows that the PR files.

The PR's text and this brief are hypotheses. Correcting either is a
finding.

## Your place

- Worktree: `~/.local/share/cad-work/review-node-<S>/cad`, detached at the
  frozen head. Start every shell command with `cd` into it.
- Build with `CARGO_TARGET_DIR=/home/user/review-node-<S>-target
  CARGO_INCREMENTAL=0`, and take the machine's build slot for each heavy
  cargo command (`local-scripts/with-build-slot.sh`, or
  `local-scripts/test-fast.sh`, which takes its own). Another agent shares
  this machine (4 cores, 15 GB of memory) and the slot. Hold the slot for
  one command at a time. Watch `df -h /home/user`: 25 GB are yours. Stop no
  process that you did not start.
- Private files: `~/.local/share/cad-work/review-node-<S>/notes`.
- **Another review of the same head runs at the same time. Until your
  report is delivered, do not read its worktree, its notes, its target, its
  branches or anything that it posts.** Say so in the report if you saw
  any by accident.
- Post nothing on GitHub, and push nothing. Commit nothing with a model
  name or a co-author trailer. Your report does not name your model, nor
  guess who wrote the code.
- Spawn no agents.

## Claims to falsify

Each by an attempt to break it, by execution where that is possible: a
probe, or a fault planted in the source that a test should catch.

1. **The document is whole.** A document with an import saves, loads and
   replays to the same bytes, pin, body and names with the original file
   gone, for any bytes: CRLF, a BOM, NUL, invalid UTF-8, an empty file, a
   very long one. No byte is changed by the wire. A saved form that is
   hand-edited (a wrong id, an unknown field, `hex` where text would do)
   either loads to the same meaning or refuses.
2. **The saved form is one that we can live with.** This is the part that
   is hard to change later, so give it the most thought: the node, the
   `Imported` segment and everything under it, the mint preimages, the
   maintenance and edit forms in a history. Is anything there that depends
   on the importer's present behaviour, on a private order, or on a
   spelling with two forms for one meaning? Does an old document still
   load, with its pin unchanged? What does adding a second solid, a merged
   or a kept name, or another scalar later do to a document saved now? Is
   the claim right that keeping the file once, beneath the canonical
   bytes, needs no migration?
3. **Every cell has a name, no two cells have one, and a name never says
   what operations the entity passed through** (NS4, N1), on every file in
   the tree that imports to one solid, at its own uncertainty and at a
   written one.
4. **No old name resolves after a file is replaced**, the same bytes
   included, and every selection, appearance, assertion or other carrier
   that spelled one is reported in the maintenance, however deep the name
   is nested in other operations' names. Nothing is stranded in silence,
   and nothing is reported that still resolves. Undo, redo and a replay of
   the history restore exactly what was there.
5. **Changing the uncertainty keeps every name that still means a cell**,
   and says so of those that do not.
6. **Every door that carries a name or a node carries an import
   rightly**: duplicate, split, inline, an instance of a part that holds
   one, a merge of documents, remapping of ids, and the walk that
   collects spelled ids. In particular, a file id that comes from another
   document neither collides with one of this document's nor resolves to
   the wrong file.
7. **The content key is right.** Two evaluations that must differ have two
   keys (another file, another uncertainty, another file id), and an
   import's memo is never served to another node. A value edit that
   changes nothing recomputes nothing.
8. **The refusals are the table's**, each reachable, each typed, and each
   with a recourse that a user can follow and that works. A valid document
   that holds an unreadable file loads, saves and is repaired. No input
   panics, at any lane, through Rust or Python.
9. **Operations read an import as any other body**: selection, drafts,
   fillets, booleans, patterns, splits, clearance, mass properties, export
   to STEP and import of the result, through Rust and Python. Try several
   real files of the tree, those with seams, poles and divided faces
   included, and not the unit's own examples alone.
10. **The tests pin the contract.** Plant faults of your own in the edits,
    the load door, the refactoring's map, the reader's match onto the saved
    names and the content key. Which survive?
11. **The docs are true**: every *Not yet*, every row, the README, the
    audit, the stub, and the measured numbers. Does anything still say that
    a document cannot hold an import? Is each departure from the row an
    improvement, or scheduled?

Style emphasis: Q1 (the types of `names/imported.rs` mirror
`step_import`'s: is that seam worth what it costs?), Q4 and Q7.

## The report

- A verdict: APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT.
- Findings as MAJOR, MINOR and NOTE, numbered (`M1`, `m1`, `n1`), each with
  `file:line`, whether it is DEMONSTRATED (say by what, with the probe's
  path in your notes) or BY-INSPECTION, and a confidence (`sure`, `likely`,
  `unsure`). A MAJOR is something that must be fixed before the merge.
- Deviations from the row or the design: disclosed, or silent.
- A `## Style` section, by the style brief, naming the questions
  exercised.
- Three ratings, 1 to 5, with one line of evidence each: idiom and
  structure; test quality (do the tests pin the real contract?); honesty of
  docs and comments.
- For each of the eleven claims: held, broken, or not tried, and how.
- What you ran, with counts, and what you did not.

Write the whole report to `notes/report.md`, commit no part of it to the
repo, and return it in full as your answer. Restore the worktree's sources
when you are done, and cancel any timers of your own.
