---
id: check-4-levers-a-wedge-at-the-farther-faces-run-so-a-narrow-face-inside-the-band-reads-a-crease
kind: issue
title: check 4 levers a wedge at the farther face's run, so a narrow face inside the band reads a crease
status: closed
opened: 2026-11-22
priority: P1
cost: M
branch: restfront/shorter-run
closed: 2026-12-28
---

## Finding

From EMBED's design fork `embed-wedge` (fork-log row 304, PR 7456,
2026-11-22).

`crates/topo/src/wedge_reach.rs` takes the reach of an edge as the
farther face's ("the reach is the farther face's … one large face
beside a small one reads the gap the large one opens"), and check 4
levers the wedge at it. Take a flat strip 1e-7 m wide folded off a 1 m
plane at a sine of 5e-5: its far edge is 5e-12 m from the plane, so the
whole strip lies inside the band. Nothing is curved, so the fold is the
reach, 1 m, and check 4 reads 5e-5 × 1 = 5e-5: a crease. A 1 µm chamfer
tilted 1e-5 off a metre face reads a crease the same way, its far edge
1e-11 m off the big face's plane.

Ev ruled on PR 7456 that the embedding question levers its own reading
at how far the NARROWER face runs from what the faces share, measured
across the edge. Once that is built
(`work/embed/the-embedding-question-reads-tier-3s-class-and-the-pairs-extent-from-the-verdict.md`)
the question refuses the strip (5e-5 × 1e-7 = 5e-12) where check 4
passed it: the right verdict at the wrong door.

`reach_from_vertex` has the same shape (the farthest of both faces).
`[topology.census]` already reads a meeting pair "over the shorter
cell", and the profile's joint reading is levered at the shorter of the
two legs (`work/honeone/the-wedge-reach-counts-a-faces-run-along-its-edge.md`
records that as Ev's ruling on #5354).

## Design question

Should check 4 take the same extent as the question (the narrower
face's run across the edge), so one recipe on the verdict serves both
readers? All three designers thought so and left it out of PR 7456 as
tier 3's own question. No README or DESIGN sentence was found that
ratifies "farther"; `crates/geom-core/README.md`'s "a lever is never
shorter than the region its verdict governs" is the nearest.

## The recommendation (2026-12-21)

Weighed together with its sibling row by three designers (fork-log
row on the `[ev]` PR from `restfront/check4-meter-ev`), who agreed
after three rounds. Check 4 calls the tangent planes apart (a crease)
only where the greatest parting the first two orders give across the
edge over the narrower face's run R,
max over 0 ≤ s ≤ R of (sin θ·s − ½|κ_rel|·s²), is past the band:
a crease reads it from below (R from below, |κ_rel| from above, where
κ1 + κ2 bounds it) and a tangency from above (R from above, the jet's
lower bound on |κ_rel|). κ_rel is unsigned. The principle goes into
`crates/topo/README.md` tier 3 in place of "bounded away from the ends
by θ = ε/r". The run is computed in tier 3; whether the embedding
question keeps reading a kept run is PR 8537's. Measured consequence:
`restfront/check4-tangent-measure`, and the program log's entry of
this date.

## Spec (2026-12-22): one unit for both check-4 rows

Ev approved the meter on PR 9727 (2026-12-22). The rule is
`crates/topo/README.md` tier 3. Its principle is the acceptance: a
crease is an edge no move within the band takes off either face or
turns tangent beside. The formula is today's means, so where a case
shows the formula missing the principle, say so; do not defend it.

- **The meter**, one reading in `geom_brep` with two levers:
  max over 0 ≤ s ≤ R of (sin θ·s − ½|κ_rel|·s²) against the band, R the
  narrower face's run across the edge, κ_rel unsigned. A crease reads
  it from below (R from below, |κ_rel| from above; κ1 + κ2 bounds it),
  a tangency from above (R from above, the jet's lower bound).
- **Check 4 reads it** in place of `folded_lever_arm` at the farther
  face's reach. `folded_lever_arm`'s other readers are listed in the
  PR with what each asks; one asking check 4's question moves with it,
  one asking another is left and named.
- **The run** is computed in tier 3 and nothing new is kept on the
  verdict. PR 8537 (EMBED) has been asked to keep the recipe.
- **Rows.** The strip (1e-7 m wide, sin θ = 5e-5) and the cylinder
  sliver (r = 1e-3, sin θ = 1e-4), each as a whole body through
  `validate_geometric`; the wide pair with the cylinder turning away
  refuses at every description; a crease at a right angle beside a
  small radius stays a crease; the 4/3 case (R = θ/(2κ), the exact
  form inside the band where the min form is past it).
- **The census of moved verdicts.** Over the suites, every edge whose
  class changes, with the door that built it. A door found building an
  edge the meter refuses is fixed where the fix is local, or filed on
  its program. The same-side sliver (R ≤ 2e-7) is measured before
  anything is claimed about it.
- Not here: certification's parallelism lever, which is HONEONE's row
  `a-declared-tangencys-parallelism-check-is-levered-at-a-curvature-arm-the-reach-never-caps`.

Review tier: single FULL review. Every edge of every body reads this.
