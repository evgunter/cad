# Brief: presented partners, the carrier arm still does not sign (P2)

Row: work/embedchart/presented-partners-the-carrier-arm-still-does-not-sign-at-a-cylinder-or-plane-corner.md. Read it in full. Its measurements date from 2026-11-22. Since then a lot of the corner reading has changed (PRs 9408, 9422, 9443, 9461, 9466, 9472), so many of its 8 tests may have moved.

Branch: embedchart/presented-partners, from origin/main. Measurement goes on embedchart/presented-partners-measure (never merges). Open a PR titled "embedchart: <what it makes true>". Close, narrow or re-scope the row in it, with a log line in work/embedchart/log.md.

## Steps
1. Re-measure first. Run each of the 8 tests on current main through the census door; take the door's harness from embedchart/run-junction-measure-final a9195069a8 (clearance.rs/validate.rs, measure-only). Record which ones still refuse, at which pair, at which exit. Close the row for any that now certify.
2. Trace the rest. For each test that still refuses: is the refusing pair what the row says? Why does the carrier arm not sign? (zero_on=false on the cylinder pair; no side read printed for the plane/plane departure tests.) Group them by cause.
3. If a cause is a sound fix within ratified design, inside injective.rs, implement it with a unit witness and mutants that go red. If the fix site is another program's file (clearance.rs is EMBEDWALK's, and others), STOP: record the trace in our row and report. Don't edit another program's work/ dir. If it needs a design choice, STOP and report the fork with options.

## Constraints
- Keep the census pins honest.
- Run: topo lib nextest --profile ci, clippy -D warnings (topo, geom-core), fmt, work.py lint, certified_endpoint_census.
- Report to @parent: the re-measure table, the trace by cause, the choice, measurements before and after, mutants, and gate ok on your head.
