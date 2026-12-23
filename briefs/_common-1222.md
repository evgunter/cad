# Standing rules for the lanes dispatched 2026-12-22

- Before anything else, read `CLAUDE.md` and `docs/prompts/implementer-discipline.md` in full.
- GitHub is reached with `gh api` REST only (`gh pr` porcelain does not work here). You push your branch; you open no PR, comment on none and merge nothing. The orchestrator does.
- Push only to the branch your brief names. Merge-only: no rebase, no squash, no force-push.
- No `Co-Authored-By` trailer in your commits, and name no model anywhere (commits, files, report). If one lands in a pushed commit, say so in the report and carry on.
- Never skip, disable or loosen a test to get green.
- `.config/nextest.toml`: resolve conflicts hunk by hunk, keeping both sides. A test row you add that runs over 0.25 s (in a file your diff edits) or 1 s (anywhere) goes in the slow set, with a timing comment.
- Read the current text of `docs/DESIGN.md` `[topology.tiers]` and `[tolerance.measure]` where your unit touches them. If the right fix would change what a ratified sentence decides, stop and report that; do not build it.
- Tracker: `python3 scripts/work.py lint` must pass. A defect you find and do not fix is a row (`python3 scripts/work.py new …`), with `file:line` citations.
- Split independent slow commands and run them at once, within the machine's cores.
- Report to the orchestrator by `send_message` to session `session_018u3gVFQSECnnYvnvggrF2a`. The first line is the marker your brief names, then the head sha. Then: what is true now, what you ran with its result (failures verbatim), what you did not run, deviations from the brief, and what you filed.

## Verification (2026-12-23)

Section 2 of `docs/prompts/implementer-discipline.md` on current main is the rule: verify once, whichever way is faster. For our lanes that is a local run:
- On your final head, with `origin/main` merged in, run once what the gate would, and add the `ci` profile of the crates that depend on what you touched and that your change could reach: for `topo` that is `sweep`, and `mesh` and `editor-core` if a verdict of a body can move; for `geom-brep`, `topo` and `sweep` as well.
- Say in your report which commands ran on which head, with their counts. Do not wait for hosted CI, and dispatch no probe unless your brief asks for one.
- **The endpoint census is a slow test**: the `ci` profile skips it, so a green `geom-core` run does not cover it. If you touch a file it counts (the table in `crates/geom-core/tests/certified_endpoint_census.rs`), run `cargo nextest run -p geom-core -E 'test(certified_endpoint_census::)'` once on your final head.
- **A change to a reading that a verdict rests on also runs the slow rows of `sweep` that bear on it**, once, on the final head: those whose bodies meet the reading you changed, picked by name, and at most about 200. Never the whole slow set: that runs once for the batch, on the last merged head. The `ci` profile and the gate both skip slow rows, and PR 9890 put two reds on main that way. Give each test a cap of 20 minutes. Set each red against `briefs/main-red-1223.md`, and run on `origin/main` only one that is not there. Report which are new. Say in the report what you did not run.
