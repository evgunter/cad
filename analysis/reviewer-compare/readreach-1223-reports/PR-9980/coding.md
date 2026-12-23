# Coding of reports A and B (PR 9980 at `ae2d3b0f44`)

Labels are each report's own; severity is in brackets. B's "M1–M3" are MINOR (B raised no MAJOR).
`claim n`, `dev` = the claims / spec-deviations section. DEM = demonstrated by execution, INS = by inspection.
"Not mentioned" was checked against the whole of the other report.

## Bilateral (one underlying defect, counted once)

| # | Defect | A | B | Severity | Class | Evidence |
|---|---|---|---|---|---|---|
| 1 | Pocket row stays red with PR 10148 applied: door-shut (18,31,15) against pin (18,33,13); the body does not say so | M2 | M2 | MINOR / MINOR | test-gap (stale pin; also a body claim) | A DEM, B DEM |
| 2 | `same_number` + equal ends says "same" for two independent parameters over one bracket, so `same_frame` still merges two reals | M3 (first half), claim 4 | M1, claim 4, S5 | MINOR / MINOR | code | A DEM (`g3`, at `same_number`); B DEM (at `same_frame`, with a member outside the bound) |
| 3 | A bracket recorded late, with reads between, re-walks everything (superlinear cost) | M4 (second half) | N4 | MINOR / NOTE | code (cost) | A DEM, B DEM |
| 4 | Document-level rows (tilted cut, pocket) stay green when enclosures are unsoundly narrowed | N1, claim 8, Style Q3 (pocket) | N1, claim 8 | NOTE / NOTE | test-gap | A DEM (2 %), B DEM (10 %) |
| 5 | A value from outside the current session reads its bracket without the moved/bare guard | N2 | N5 | NOTE / NOTE | code | A DEM (`g5`), B DEM (probe only) |
| 6 | Pocket members agree on the body but not on the record (disclosed deviation) | dev, reported | dev, reported; claim 6 | none / none | doc-or-claim | A INS, B DEM |
| 7 | Style: "same number and same ends" hand-written at several sites | Style ★Q1 | S3 | Style / Style | style | – |
| 8 | Style: too many spellings of "is this the same" | Style ★Q1/Q5 | S1 | Style / Style | style | – |

Judgment calls: #5 has different routes (A: minted before any session; B: carried between sessions) but one
missing guard. #2 and #3 are halves of A's M3 and M4; the other halves are unilateral below.

## A's unilateral findings

| Label | Defect | Severity | Class | Evidence |
|---|---|---|---|---|
| M1 (also dev, claims 1–2) | At a step (`floor`, `atan2`, `select`, checked `sqrt`) the door's ends omit `f64` members that the base's ends held; `√` certifies where members are NaN | **MAJOR** ("narrow") | code (also contract: "contains every member") | DEM (`g1`,`g2`,`g7`,`g8`) |
| M3 (second half) | Default `same_number` equates two `Unreadable`s, `0.0`/`−0.0`, and `Trv`/`Com`; contract is silent | MINOR | contract-API | INS |
| M4 (first half) | Door's cost per node grows with the number of moving parameters (74× at 256 axes); no register re-takes it | MINOR | code (cost) | DEM (`g6`) |
| N3 | E12 says a choice of arm goes through the door; the code does not, and no *Not yet* marks it | NOTE | doc-or-claim | INS |
| dev | Body says "No reading site was edited" beside nine edited readers | none | doc-or-claim | INS |
| dev | `Dual::same_number` ignores the tangent, undisclosed | none | contract-API | INS |
| dev | The rim row's "2 %" exists on no commit of the base | none | doc-or-claim | INS |
| Style ★Q3 | Fuzz row skips members whose point enclosure does not certify | Style | style | – |
| Style ★Q1/Q5 (part) | `told_reading` doc says "nothing decides on it"; `same_number` does | Style | style | – |
| Style Q3 (part) | Slow-set timing comment predates the added members | Style | style | – |
| Style Q4 | `read.rs` docs cite a nonexistent `Sym::lifted` | Style | style | – |
| Style Q5/Q8 | `is_bounded` is true of `√(−½)`; `limb2_memo`'s key is listed by hand | Style | style | – |

## B's unilateral findings

| Label | Defect | Severity | Class | Evidence |
|---|---|---|---|---|
| M3, S2 | `Bounds::ends`, `unasked_ends`, `structure_ends` and `LaneBox` docs are false at `Sym` now | MINOR | doc-or-claim (docs of public contracts) | INS |
| N2 | Moved-rim row pins little about the enclosure's size (green when narrower or wider) | NOTE | test-gap | DEM |
| N3 | `RoundZero`'s comparison is missing from the body's table of readers; harmless | NOTE | doc-or-claim | INS |
| dev | A `design: true` row was closed by the lane as decided by E12 (disclosed) | none | doc-or-claim | INS |
| claim 9 | Pre-existing reds, same on base and head (e.g. `sym_9` 1670 against 1638) | none | test-gap, not of this PR | DEM |
| S4 | Closed bracket row and PR body count the unsound readers differently | Style | style | – |
| S6 | Pocket row pins exact counts only on the mode that is not shipped | Style | style | – |
| S7 | `door_ends().map_or_else(own, door)` repeated through the `Sym` impls | Style | style | – |
| S8, S9 | Measurement history in row docs; unwrapped or broken doc lines | Style | style | – |

## Tally (unilateral; MAJOR; code, test-gap or contract-API; demonstrated)

- **A: 1**, M1. It is the only MAJOR in either report.
- **B: 0** (no MAJOR raised).

## Contradictions on fact

1. **Containment and validity.** A: they fall for `f64` members at a step. B claims 1–2: "held", 25 domain-edge
   expressions × 2001 members, none outside. The probes may not overlap: B does not say it tried exactly cancelling
   arguments at a step. B neither saw nor rebutted A's M1.
2. **Reach of a wrong "same".** A: `same_frame`, `close_gap` and `vertex_rings` all still take two reals for one
   point. B: `close_gap` and `vertex_rings` are safe under a wrong "same"; only `same_frame` is not. Also, A calls the
   gap disclosed and filed; B says the body presents `same_frame` as repaired and lists the gap as silent.
3. **Reading sites.** A: nine readers were edited, against the body's lead. B's rubric repeats "no site edited to ask
   for it". This may be a difference of sense (edited at all, or edited to ask for the door).
4. **Docs.** A claim 11: hold, but for N3. B claim 11: fell in part (M3).
5. **Cost.** A claim 10: fell for many axes. B claim 10: held for shapes the drive makes. Different shapes measured;
   on late brackets A did not check for a shipped path, B says no production path does it.
6. **Moved-rim row.** A (read, not run): it holds a width bound. B (run): it stays green with wider ends. B did not
   say how much wider, so both can be true.
7. **Gather rows, possibly different rows.** A: the gather's door-shut pin passes on the head with no repair. B: a
   gather census row is red on base and head, and still red with 10148.
