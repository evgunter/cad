# Review: `embedcorner/line-arc-tangent`, PR 11495

Common terms: `briefs/review-duet-common-1226.md` (binding). Implementer brief: `briefs/line-arc-tangent.md`.
Rows: P1 `work/embedcorner/a-plane-cell-where-a-line-and-an-arc-leave-a-vertex-tangent-is-presented-by-no-reading-on-the-departure-path.md`,
P1 `work/embedcorner/valid-fillet-junction-boxes-read-crosses-at-a-shared-line-on-main.md`, and the fact Ev decided
in `work/embedcorner/a-face-tangent-to-anothers-edge-at-a-vertex-is-no-tied-pair.md` ("Decided", PR 9070).
**Frozen head: `94e68ad5b376191526eb2754c35bdece31018780`.** Your report branch and file are given in your dispatch
line; nothing else in this brief differs from another reviewer's.

Claims to falsify:
1. No census-door verdict moves from `Crosses` or from a pinned refusal to `Embedded`. The only asks that move are the
   20 `Departure` asks of `a_box_along_an_inflection_ruling` at `24v1`/`25v1` (face `6v1` against `4v3`, `9v3`,
   `10v5`, `12v3`, `14v5`), and they move to `Embedded`.
2. The reader's Within does not rest on the fact being right: a wrong side can only split or refuse.
3. The Taylor identity `f = f(c) + g_a·a + ½H_aa·a² + b·C` is exact with each `H` enclosed over the hull, because a
   plane's chart is affine.
4. `(H(along+across) − H(along−across))/4` encloses `H_ab` over the hull.
5. For a plane, cylinder, sphere or torus, the gradient of `implicit_of` is the chart's normal, so `toward_of` is
   correct; a cone is excluded.
6. A Refuse at the vertex's point is final: every cell that holds the point fails the same reading.
7. `EdgeIntoCornerUnparted { Cross }` is never raised on a valid body.
8. A Zero bend keeps no fact and refuses nothing, so the reading there is main's.
9. The fact is invariant under rigid motion and reflection.
10. With no kept fact, `into_corner_apart` returns None and the choice of arm is main's.
11. A bend in the band refuses `InBand`, sized by the curvature difference; a decided side is decided at a lever no
    longer than the shortest of the edge and the corner's two sides.
12. On main, no ask of the three junction box tests reads `Crosses` at ε 1e-9 or at the least ε.
13. On the turned part-turn torus face (`crates/sweep/tests/a_torus_is_claimed_once.rs`,
    `a_part_turns_torus_face_with_its_bit_turned_is_refused_by_name`), every `EdgeIntoCornerUnparted` finding is a
    true crossing.

Also weigh, and say what you find (the orchestrator decides, and asks Ev where it is Ev's): Ev's ruling says "a bend
inside the band refuses, naming the contact"; the PR refuses an in-band bend at tier 3 as `InBand` and keeps no fact
and refuses nothing at a Zero bend. Is that within the ruling, and what are the four valid rows that refusing a Zero
bend turned red? And the unpinned mutant m4 (an edge tied to a side read anyway): a row, or remove the guard? The
hosted ε 1e-9 re-measure on the head (probe run 51939572458, branch `embedcorner/line-arc-tangent-measure3`) had not
run when the lane reported; read it if it has landed.
