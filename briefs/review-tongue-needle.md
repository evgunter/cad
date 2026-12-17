# EMBEDCORNER: review of tongue-needle (PR 9512), first review of a sequential DUAL unit (letter M)

**What you review:** PR 9512, `embedcorner/tongue-needle`, frozen head `592efe089f` (base main).
Row: `work/embedcorner/the-control-tongues-needle-face-is-never-presented-beside-its-corners.md`.
Implementer brief: `briefs/tongue-needle.md`. Common terms: `briefs/review-duet-common.md`.

The unit adds a new refusal, `EngineRefusal::OpensWithinBand { a, b, vertex, edge }`,
via `opens_within_band` in `injective::departure` after `first_order` returns
Split: at a shared vertex V of two plane faces, where the lever any V cell can
get is bounded by the faces' edge runs and the chord |ê − â| levered by it is
in band, it refuses at once instead of splitting to the depth floor/budget.
B,G and A,F of the control tongue now refuse typed. It touches `clearance.rs`
and `shell.rs` (NOT_YET_ENDING cavity sentence) — outside topo's injective core.

## Claims to falsify

1. **The refusal is never wrong-way: no pair it refuses would have certified.**
   The argument: every V cell levers at or below `lever`; each corner's piece
   holding V (cone with Point(V) zero, or the corner at V) has rate ≤ its edge's
   sine against the separator; so `parts` is never definite Positive in any V
   cell at any depth. Check each step against the code (`extent_of`,
   `edge_runs`, how `present_plane` reads convex obtuse and reflex corners,
   `lipschitz`). Find a pair the guard catches that main (or main + gate)
   certifies Embedded — the census, the body rows, editor-core unions. A
   refusal that pre-empts a certificate the pair could reach is a MAJOR.
2. **"Neither cell can do better" holds in every cell holding V, not only at the
   depth reached.** Is the lever really a face property? Look for a separator or
   arm (carrier arm, `graph_read`, the sliver branch, a curved partner) whose
   rate is not bounded by the chord.
3. **The five unpinned guards** (near, line, q, p, off). The PR reports no row
   reds under them. Are they load-bearing for soundness (line, q, p are argued
   so)? Build or describe a fixture that reds each, or confirm by inspection that
   no current input reaches it. A soundness guard with no red row is at least a
   MINOR unless argued unreachable.
4. **This is a refusal, not a conceded width, and it is the right answer now.**
   The lane filed a P2 design row
   (`the-departure-levers-a-corners-edge-sine-at-the-run-across-its-shared-edge`)
   saying a different lever could certify these pairs Embedded. Is the tongue
   owed a certificate? If so, is refusing now acceptable as an interim (is it
   recorded, scheduled, and not pinning a wrong answer as right)? Do the pins
   say "refuses" in a way that will need re-pinning?
5. **No verdict moves outside the witness family.** Check the PR's reported
   suites (`injective::`, `clearance::`, the census) on a run of your own where
   you can. Does `OpensWithinBand` fire anywhere else in the kernel suites at
   1e-6 / default / 1e-12?
6. **The new variant is wired everywhere the others are.** `say()`, cavity
   sentence, `NOT_YET_ENDING`, any match over `EngineRefusal` in other crates
   (pncad, editor-core, the Python binding, docs). Grep for exhaustive lists of
   refusal kinds kept by hand.
7. **Territory.** clearance.rs belongs to embedwalk and shell.rs to shell. Is the
   cross-territory change minimal, and does the PR body state the coupling?
