# Blind coding, PR 12100

Severities are each review's own. protocol.md does not make style answers findings, so Q1 to Q8 are not coded. It names the BILATERAL / UNILATERAL coding rules of `docs/DUAL-REVIEW-PROTOCOL.md`, which was not among the three files and was not read.

"In MAJOR 1" means the review states the point inside that finding, with no severity of its own.

## Findings table

| id | finding | severity in A | severity in B | class |
|---|---|---|---|---|
| F1 | When the curved next edge starts slightly off the vertex and outside `R`, no piece of it meets `R`, `walk_from_vertex` returns `Holds` and `off_the_near_side` passes vacuously, so the fold-back is taken and crossing faces are certified. | MAJOR (1; pre-existing), demonstrated | MAJOR (1), demonstrated | both |
| F2 | `leaves_curve` reads circle arcs on a plane by the same walk, and a gapped corner of two arcs puts face points on the wrong side of the shared arc. | likely MAJOR (2; outside the diff), presentation demonstrated, no pair asked | — | A only |
| F3 | Two rows (`fold_near_side_rows.rs:423`, `:445`) stay green without "rises" and "past the band", because another reader still presents the cell; their "red without" claims are false. | MINOR (3), demonstrated | MAJOR (2), demonstrated | both |
| F4 | Several other mutants of the rule survive every row, notably dropping `end.away()`, which reopens holes; no row has an `End::Finish` crossing. | MINOR (in 3), demonstrated | MINOR (3), demonstrated | both |
| F5 | The doc's premise "The vertex is in `R`, so the edge is no nearer to that side than there" holds for the vertex, not for the next edge's own start. | NOTE (4), by inspection | in MAJOR 1 | both |
| F6 | The `graph_read` argument at `:24928` and the PR body claim the hole is closed, which F1 makes false. | in MAJOR 1 | NOTE (6), by inspection | both |
| C1 | Confirmation, not a defect: with an exact start the rule leaves no hole and certifies no crossing pair. | no severity ("Claims checked"), by run | NOTE (4), demonstrated | both |
| C2 | Confirmation, not a defect: the rest of the path argument and the metric hold. | no severity ("Claims checked"), by inspection | NOTE (5), by inspection | both |

Differences inside matched rows:

- F1: A demonstrates a start outside the vertex's column at a reflex corner. B demonstrates that form and also a start below the near side (see contradiction 1). B alone logs a real `sweep` body: 3 of 232 asks had no piece meeting `R`. A cites a work file's count instead.
- F4: only A lists "pieces not reversed at `End::Finish`" and "metric replaced by 1". Only B says "forget the later pieces" would be unsound for an edge that rises and curls back, undrawn.
- F6: only B names the work file's `status: closed` and the PR body's "This fixes it". A names the PR body's "the walk already reads it strictly on the face's side".

## Contradictions

1. **Does a start past the near side open a hole?**
   - A (NOTE 4): a rising `O` starts "up to ε away, possibly past the near side. I found no hole from this beyond the conceded ε."
   - B (MAJOR 1): with the start below the near side by 1.2e-11 ε, 92 of 92 crossing poses are certified, up to 76 ε deep; "The start can be below the near side."
2. **Long next edges and certified crossing pairs (a tension; the draws differ).**
   - A (MAJOR 1): crossing pairs were certified with next edges "100 to 10,000 ε long, so this is not a short-edge defect."
   - B (MAJOR 1): "Length does not limit it" for presentations, but "None of 48 long crossing pairs was certified, though."

Differences of judgement, not of fact: the verdict, and the severity of F3.

## Ratings

| | A | B |
|---|---|---|
| idiom | 4 | 3 |
| tests | 2 | 2 |
| honesty | 3 | 3 |
| verdict | APPROVE-WITH-FIXES | NOT-MERGEABLE-AS-IS |

## Counts

Defects (F1 to F6):

| severity (A / B) | both | A only | B only |
|---|---|---|---|
| MAJOR / MAJOR | 1 (F1) | – | – |
| MINOR / MAJOR | 1 (F3) | – | – |
| MINOR / MINOR | 1 (F4) | – | – |
| NOTE / in MAJOR 1 | 1 (F5) | – | – |
| in MAJOR 1 / NOTE | 1 (F6) | – | – |
| likely MAJOR / — | – | 1 (F2) | – |
| **total** | **5** | **1** | **0** |

Confirmations (C1, C2): 2, both; B labels them NOTE, A gives them no severity.

By each review's own numbered findings:

| | MAJOR | MINOR | NOTE | total | demonstrated by a run |
|---|---|---|---|---|---|
| A | 2 (one "likely") | 1 | 1 | 4 | 3 (1, 2, 3; finding 2 for the presentation only) |
| B | 2 | 1 | 3 | 6 | 4 (1, 2, 3, 4; 4 is a confirmation) |
