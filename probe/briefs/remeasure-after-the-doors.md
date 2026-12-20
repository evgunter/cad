# Probe: BOXFINISH's open P1 rows, re-taken after the two doors landed

You are a BOXFINISH lane (branch prefix `boxfinish/`, tag `(BOXFINISH orchestrator)`). This is a measurement lane: you build nothing in production code. Your output is a report, and a small PR of tracker edits.

## Read first
- `CLAUDE.md`, then `docs/prompts/implementer-discipline.md` in full.
- `work/README.md` (the tracker contract), `work/boxfinish/plan.md`, and the tail of `work/boxfinish/log.md` from 2026-12-19.

## Why
On 2026-12-20 two units landed on main:
- **The read door** (PR 8459). A margin's sign over a box is read on the intersection of the value's enclosure and the certified enclosure of its expression over the box's brackets (`crates/geom-core/src/sym/read.rs`; ERROR-DESIGN E12).
- **The reader door** (PR 8457). A reader that tries readings in turn owns its attempts.

Most of BOXFINISH's open P1 rows were written before either landed. Several name a stop the read door may lift, for example "the symbolic tier valuing a form that is constant in the parameters (`(h − s) − h` is `−s`)". Before any of them is dispatched as a unit, each row's own closing test is re-taken on current main.

## The rows (all in `work/boxfinish/`)
1. `the-aimed-faces-advance-is-zero-only-through-its-first-edges-incidence`
2. `a-walls-aim-hangs-from-its-moving-edge-so-its-ray-reads-a-box-a-tenth-as-wide`
3. `a-moving-face-whose-normal-has-no-zero-component-reads-its-side-only-over-a-narrow-box`
4. `the-two-parameter-plates-volume-refuses-on-a-junction-margin-that-is-not-a-number`
5. `the-embedding-census-is-undecided-on-a-tilted-moving-cap`
6. `ordinary-documents-fail-a-node-at-a-box-a-millionth-wide-that-builds-at-no-width`
7. `a-shell-whose-rays-read-nothing-takes-its-role-off-its-own-volume-so-a-wrong-sense-cavity-can-pass-check-10`
8. `a-line-edges-description-lerps-its-two-points-beside-a-carrier-that-reads-its-stride`
9. `fillet-side-and-centre-arcs-and-off-axis-hops-record-no-direction`

Rows 1 to 4 block `delete-the-box-scalar-sweep-leaf-switch`, the track's charter. Take them first.

## For each row
1. Read the row in full, with the rows it cites by id.
2. Re-take its measurements and its "test that says it is closed" on current `origin/main`, at the profile and ε the row names. Where a row names none, use CI's profile and ε 1e-9.
3. Say which of these holds, with the numbers on both sides (the row's, and main's now):
   - **CLOSED**: the closing test holds on main. Name what closed it, by commit or PR, where you can find it.
   - **MOVED**: the finding stands but its numbers or its stop moved. Say what stops it now: the predicate or reading, its file:line, and the box at which it stops.
   - **STANDS**: unchanged.
   - **MOOT**: the code it is about is gone or rebuilt.
4. For a row that MOVED or STANDS, give the smallest unit that would close it, as one paragraph. Say whether that unit needs a design fork; row 1 names one ("may the walk read a face's first edge as lying on the face's plane"). Do not weigh the fork: state it.
5. Note any other open BOXFINISH row you see closed or moved on the way, by id, one line each.

Measure rather than infer. A claim "the door lifts this" needs the row's own numbers re-taken. Where a measurement would take more than 30 minutes of compute, say so and take a smaller instance that answers the same question.

## What you change
- On a branch `boxfinish/remeasure-after-the-doors` from `origin/main`:
  - Append to each row a dated section `## 2026-12-20: re-taken after the two doors`, holding your result for that row (the verdict, the numbers, file:line).
  - Close a CLOSED or MOOT row: `python3 scripts/work.py set <id> status=closed closed=<date>` and say why in that section.
  - Where a closed row was a trigger, `python3 scripts/work.py lint` names the parked rows it frees; re-park or open them as lint says.
  - `python3 scripts/work.py lint` must pass.
- Open a PR against main titled `boxfinish: the open P1 rows re-taken after the two doors`, its body a table: row, verdict, numbers then and now, next unit. Do not merge it.
- No production code. A measurement harness you need may live in a test file you add, `#[ignore]`d with a reason; say in the PR which ones you added.

## Report
When done, send the orchestrator (your parent session, `@parent`) one message:
- the PR number and its head sha;
- the table;
- your total wall time.
Then stop and hold. Do not begin any unit.
