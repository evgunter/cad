# Re-read brief: PR 9245, the fix pass and two merges with main

You reviewed this PR at `356f46240`. This is a re-read of what changed since, not a second full review. Both of its reviewers get this same brief; do not read the other's branch or report.

- **Head to read:** `54c961ad88e` on `scalar/an-admitted-fit-is-a-pcurve-arm-of-its-own`. It is frozen while you read.
- **The fix list:** `briefs/fix-an-admitted-fit-is-a-pcurve-arm-of-its-own.md` on `scalar/briefs`. Its 20 items come from both reviews.
- **The author's account:** the PR body, sections "Fix pass" and "The merge with main".
- **Your own rows and probes** are on your review branch. Re-run them on this head; they are the cheapest check of your own findings.

## What to read

Main moved by several hundred commits, so do not diff the two heads. Read these:

1. The fix commits, with `git show`: `f5218a16040`, `442b58956b7`, `139503514e8`, `c16618dea67`, `4f9e555f58a`, `b0734e5df31`.
2. The two merge resolutions, with `git show --remerge-diff`: `e12933aa1dc` and `54c961ad88e`.

## Questions

1. **Your own findings.** Is each one fixed, and does its row go red without the fix? Name any that is not.
2. **How a held fit crosses scalars under main's new walks** (`geom_core::scalar_map`). None of this existed when you reviewed.
   - `MapScalar for Pcurve` answers `Option<Pcurve<U>>`, and a fit walks to `None`. `Reads for Pcurve` stays.
   - `RowImage`, `SharedRow` and `EdgeDescriptionSpec` cross by hand, and the target earns its own fit.
   - DL5.3 (`crates/geom-core/README.md`) says "Nothing maps one", and that a reading taken from an admitted value "is held in no `Admits` and is never stored in a body". Find a path where a fit's net is mapped, where a reading of it is stored in a body, or where a fit is lost without a refit or a refusal.
3. **Clearance's reading.** `clearance::bracketed` puts a fit's brackets into a `Pcurve::General`, which the site says no body stores. Is that so?
4. **The gap decision at a fit** (fix item 2). Is a defect ever reported as the lane's frontier, or the lane's frontier as a defect? One case escalates by design: at the witness band, a gap inside the sliver.
5. **`SharedRow`'s remaining `unreachable!`** (item 6). Can anything reach it?
6. **Answers that moved.** The body says none moved beyond three crossings that now refit. Check that against the test changes in the merge resolutions, above all any expectation that was re-pinned.

## Evidence that already exists

- Local fast sets (`--profile ci`) of geom-core, geom-brep, topo, mesh and sweep on this head: 13,979 of 13,979 at each of ε 1e-9, 1e-6 and 1e-12.
- fmt, workspace clippy with all targets and features, the run-gates and `work.py lint` are clean.
- The author is re-running the item 8 mutants on this head now, so do not repeat that table.
- Do not wait for hosted CI. Run only what answers a question above.

## Report

- Lead with a verdict: MERGEABLE, or what must change first.
- Then each finding with its severity, DEMONSTRATED or BY-INSPECTION, and `file:line`.
- Then the six questions, one or two sentences each.
- Say what you ran and what you did not.
- Name no model, and do not post on GitHub. Send the report to the orchestrator with `send_message`, session_id "@parent". Rows go on your own review branch, and your commits carry no `Co-Authored-By` trailer.
