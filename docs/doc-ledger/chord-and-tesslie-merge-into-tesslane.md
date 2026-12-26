# CHORD, TESSLIE merge into TESSLANE — 2026-12-26

The three `kernel/mesh` tracks held one dispatchable P1 row between them, and one crate, `crates/mesh`, which each claimed whole or in part. Ev suggested uniting them (in chat, 2026-12-26). TESSLANE survives, since it held most of the rows and PR 8752 is open on its prefix.

- **CHORD** — the tessellator's arithmetic and its certificates: the chord counts, the sizing schedules and the guards over them. Opened 2026-09-20. Its 26 item files (12 live, 14 closed) moved to `work/tesslane/`. Its `ab_band` (6900-6999) closes with it.
- **TESSLIE** — the mesh answers Ok, or panics, where it should refuse or mesh right; it had taken in TESSWALK and TESSWORD on 2026-11-20 (`docs/doc-ledger/tesswalk-and-tessword-merge-into-tesslie.md`). Opened 2026-10-28. Its 60 item files (24 live, 36 closed) moved to `work/tesslane/`. Its `ab_band` (15900-15999) closes with it.

The files moved by `git mv`, ids and bodies unchanged, each with a dated note. The closed rows moved too, because comments in `crates/mesh` and `crates/sweep` and rows of other tracks cite them. Path citations outside logs and ledger notes now read `work/tesslane/`. The two charters are in `work/tesslane/program.md`. Neither plan set `## Exit criteria`, so they close without an exit walk.

What a reader of the old logs would come for: TESSLIE's holds the retirement of the chart-coherence examination (PR 7224), the ties ruling `[mesh.ties]` (PR 8836) and the finished-body door (PR 9054); CHORD's holds the decided chart frame (PR 9073).

Recover the program, plan and log files at `b2603b5344`:

    git show b2603b5344:work/chord/<FILE>
    git show b2603b5344:work/tesslie/<FILE>
