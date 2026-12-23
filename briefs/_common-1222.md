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

## Added 2026-12-23: CI is in busy mode

Read section 2 of `docs/prompts/implementer-discipline.md` on current main (it changed today). For our lanes:
- **Your local run is the gate.** On your final head, with `origin/main` merged in, run once what the gate would: fmt, clippy `--all-features`, `scripts/gates/`, `work.py lint`, the `ci` profile of every crate your diff touches, the slow tests your diff names or whose files it edits, and the 1e-6 and 1e-12 rows of the test files it adds or edits.
- `closure` does not run, so add the `ci` profile of the crates that depend on what you touched and that your change could reach: for `topo` that is `sweep`, and `mesh` and `editor-core` if a verdict of a body can move; for `geom-brep`, `topo` and `sweep` as well.
- Do not wait for hosted CI. Say in your report which commands ran on which head, with their counts.
- Dispatch no probe unless your brief asks for one.
- **The endpoint census is a slow test**: the `ci` profile skips it, so a green `geom-core` run does not cover it. If you touch a file it counts (`crates/geom-core/tests/certified_endpoint_census.rs`' table), run `cargo nextest run -p geom-core -E 'test(certified_endpoint_census::)'` once on your final head.
