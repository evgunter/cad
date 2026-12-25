---
id: a-joined-shallow-bracket-wholly-inside-the-face-refuses
kind: issue
title: a joined shallow bracket wholly inside the face refuses: is a crossing within reach of an end vertex on the face that vertex's meeting or a pierce of the face?
status: closed
opened: 2026-12-14
closed: 2026-12-25
priority: P2
cost: M
refs: [9147]
pr: 10816
---


Filed by PR 9147's second delta pass (SCALAR, the ring composite states its enclosure), 2026-12-14, on both re-reads of `900679ed4`.

**What the code does.** A shallow crossing whose span end reads within the band is joined to that end with a band bracket that keeps the end (`geom_brep::curve_face::composite::Closing::Joined`). `topo`'s face reading (`boolean/face_reading.rs`, `joined_on_face` → `walk_joined`) reads such a bracket whole. It places `Pierce … In` only where one piece of the run holds the whole bracket and both of the bracket's ends stand inside the span. A joined bracket's end is the span end, which `Span::place_param` never reads `Inside`, so a joined bracket never places. Where the bracket lies wholly inside the face it refuses typed (`RUN_ACROSS_THE_TRIM`), as it does where the bracket crosses the trim.

**Measured:**
- Review r2's probe: the cubic and brick of `topo` `end_rule_rows::the_spline_count_reads_a_joined_end_through_the_trim`, the start 30Kε and the root 50Kε inside the face.
  - At `y = 0` (posed steep) it reads `NoInterior`, the end vertex's meeting (SPLICE's "started inside the face" convention).
  - At `y = 1, 3, 100, 450` it refuses `RUN_ACROSS_THE_TRIM`, although every candidate lies inside the face.
  - With the slope ×30 (start 1.33Kε inside, root 2Kε inside) it refuses at every `y`, including 0.
- Review r1's scan (720 cases per ε): where the zero is in the face and the start outside it, 25 place and 335 refuse at ε 1e-9. With the start 50 escalations inside the face, 29 read the vertex and 91 refuse.

**The question (design).** Is a crossing within reach of an end vertex that lies on the face that vertex's meeting (the steep `y = 0` answer, `NoInterior`), or a pierce of the face's interior? The two re-reads take ruling 1 differently:
- One expects `Pierce … In` wherever the whole bracket stands inside the face.
- The other reads the refusal as right, since a joined bracket runs from the span end and never stands inside the span.

Until it is answered, the refusal is honest and typed. It over-refuses beside the vertex's own reading.

**The same bracket at a leg's section side** (PR 9176, 2026-12-14, measured on 9147's final head):
- `topo`'s region reader reads a joined meeting's section side at the end's point alone, as that unit's brief kept it.
- A probe over the `ci` profile of `geom-brep`, `topo` and `sweep` found six joined proposed readings there (the torus and sphere spline-end rows). All six were steep adjacent brackets, and every reading agreed with the end's.
- No shallow joined bracket reaches the reader on a built fixture. Where one does, it is read at the end alone.
- Whatever the answer here decides a joined band bracket is, that reader takes the same answer.

## 2026-12-21: what PR 9688 changed under this row

SPLICE's `one-owner-of-an-end` (PR 9688) makes a root that the end rule joins to an end that end's meeting in the face reading too. `JoinedRead::Inside` is deleted, and `joined_on_face` never makes a meeting at the root. The trim reads only whether the end's meeting, along its run, is on the face (`walk_joined`, `stretch_reading::RunRead::toward_end`). So the "pierce of the face's interior" answer to this row's question no longer exists in the tree: a joined crossing within reach of an end vertex is that vertex's meeting, as at `y = 0`.

What may still over-refuse is the reading of a joined bracket that keeps the end. `toward_end` locates the bracket's piece and the pieces between it and the end only where the bracket lies strictly to one side of the end's parameter. A bracket that holds the end reads `Unproved` and refuses `RUN_ACROSS_THE_TRIM`, as before. That is by inspection: r2's probe was not re-run on this head. The question left for this row is narrower: a joined bracket that holds the end, wholly inside the face, should read the end vertex's.

## 2026-12-24: the bracket is not read against the face (branch `splice/joined-run-boundary`)

The face reading reads a joined run from the end and not from the root (`face_reading::on_the_run`), so a joined bracket is read against no trim, whether or not it holds the end. Where the run meets no member of the face's boundary, the meeting is the end vertex's, which is the answer this row was left asking for. Row: `topo`'s `end_rule_rows::a_joined_root_inside_the_face_is_the_ends_wherever_the_part_stands`, r2's cubic at its offsets along `y`.
