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
