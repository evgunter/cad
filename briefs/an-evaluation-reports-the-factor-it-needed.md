# Unit: an evaluation reports the work factor that its answers needed

Row (P1): `work/scalar/a-reached-cap-has-no-typed-refusal-of-its-own.md`, unit 7 of "The design (2026-12-23)". Read the row's first 230 lines whole. Text: `docs/DESIGN.md` `[failure]`, "A cap decides whether there is an answer, never which"; Ev's approval and its reasons are in PR 10010, decision 4 above all. Common brief: `briefs/implementer-common.md`. Branch `scalar/an-evaluation-reports-the-factor-it-needed` from `origin/main`.

## What it is for

A run can be given a work factor, which multiplies the kernel's caps (`EvalOptions::allowance`, Python's `work_factor=`). The document does not record it, on purpose: no shape depends on it. The cost of that is named in PR 10010: *authors are not told when their model needs more than the default*. Whoever builds at 4 and saves has a file that refuses at 1 on another machine, and nothing said so.

So an evaluation says **the least factor at which every answer it holds would have been given**: 1 for almost every model.

## What is settled

- The need of a question is a function of its input: the work that it spent when it answered, over its cap's size, rounded up. A cap decides whether and never which, so a question that answers at 2 spends the same at 4. That is what makes the number worth saying, and it is the main row to write: for a model that needs `n > 1`, a run at `n` answers with the same bits and the same report, and a run at `n − 1` refuses with a reached cap.
- Only caps that the factor reaches count (`Allowed`'s `factor`). Today that is the offset fit's two, `OFFSET_FIT_SAMPLE_CAP` and `OFFSET_FIT_WORK`. A cap on one round's object and a cumulative budget are spent differently (`geom_core::work`): the first needs the largest object that it built.
- It is **returned**, as the allowance is an argument: no ambient state, no thread-local, no log that is read back. More questions take the factor soon (the ruling sweep is next, about 125 signatures), so whoever adds one should have one line to write at the question and none on the way up, if there is such a form.
- It enters no key and no bits of the document, and it changes no answer.
- It is a maximum, so no schedule can move it (`[determinism]`).
- A node's need rides with its value: a value taken from a prior, a store or a build of record brings the need that it was made with, whatever factor this run has.
- A refused node adds nothing: its refusal names its cap already. Say in the docs that the report is of the answers alone.

## What you decide

- **The carrier.** The need has to come out of the fit, through `replace_face`, the shell and `offset_general` to the node. Look first at what comes back beside a body today (the operation's own report or certificate, `FitCertificate` or whatever the fit leaves on the face): if the fitted face's certificate already holds what was spent, or can, the report may be a reading of the body and need no signature at all. Weigh that against a value returned beside the body, by the row's own rule, "a refusal that depends on it is part of what a function returns", and by what happens to a face that a later operation rebuilds, moves or drops: the need of an operation outlives the face that needed it. Take the simplest that is right, and say in the body why the other lost.
- The names, and where a person meets it: a method on the evaluation, per node and for the whole; Python's; and one line in the viewer or in the CLI only if there is a place that already says such things about a run.

If it turns out that the need of some question is *not* a function of its input (a loop that spends by what it is allowed, for instance), stop and tell me what you found: that is a break of `[failure]`'s sentence and more important than this unit.

## Checks

- The main row, on a real shell that needs 2. The row's "Measured" list names bodies that do, and says which are too slow for a test; the review rows of PR 10241 have fast ones for the fit alone.
- Two nodes, one of which needs more; a node from a prior made at another factor; a drive's store; a build of record; a part. In each the report is what a fresh run says.
- A mutant for each: the spent count read off the wrong cap; the need rounded down; the prior's need dropped.
- `scripts/gates` and the binding's own censuses (`crates/pncad-py/tests/test_binding_census.py`, `pncad.pyi`).
- Mark unit 7 done on the row, in a short section of its own at its end.

## Other lanes

PRs 10833 (`geom-brep`), 10835 (`sweep/src/blend/reach.rs`, `editor-core`'s `range.rs`) and part T (`topo`'s clearance, `shell.rs` at its refusals) write on the same row and near `shell.rs`. Keep off their files where you can. Letter M, tier SINGLE.
