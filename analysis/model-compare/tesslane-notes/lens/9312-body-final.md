**mesh: a chord whose lens holds a boundary point of its own face is cut at that point's foot.** (TESSLANE orchestrator)

Three words used below. A rim is meshed as a polygon, and each side of the polygon is a **chord** of the rim's arc. The **lens** of a chord is the sliver between the chord and the arc it replaces. The **foot** of a point is the point of the arc nearest to it, and the **sagitta** of a chord is the greatest gap between the chord and its arc.

## What it does

On a plane, cylinder or cone face, if some other boundary point of the same face stands in a chord's lens, the chord gains a point at that point's foot, and the read repeats until no lens holds a point. This is the first of the two rules of PR 8761, which Ev approved on 2026-12-14 ("this plan sounds good"), and it stacks on that PR's branch so that the page text and the code land together.

Before this, such a face came out wrong or refused: the polygon of chords crosses another loop of the face, or (on a cylinder or cone) a triangle from the chord to the point is wound against the face. A shallow frustum, the small step on a turned part, refused `FoldedTriangle` this way at one δ of a sweep (`work/tesslane/a-shallow-frustum-walks-into-a-fold.md`, P1, closed here). A face with a hole inside an outer chord's lens has refused since PR 8771; of the reviewer's readings that refused at the base, 378 now mesh right.

## What changed against the text Ev approved

The rule is as approved: no boundary point stands in the lens of a chord of its own face. What changed is how "stands in the lens" is read, which the page marks as today's means (`CLAUDE.md`, "Ratified text states a principle; a detail in it is the current means").

- The approved text read it by three conditions: the triangle of the chord and the point is wound against the face; the point's foot is strictly inside the arc; and the point is on the face's side of the arc.
- The implementer counted that read over `mesh`'s suite before building the cut: it fires 2,384 times in 25 tests, mostly on cylinder and cone faces with an elliptical rim that mesh right today, at points far across the body (its count). A triangle that is long beside the curvature reads as folded at its far corner, so the first two conditions do not confine the point to the lens.
- So a condition was added: the point is within the chord's sagitta of its foot, to rounding. Every point of the lens meets it.
- The review then showed that the third approved condition (the face's side of the arc) is needed by no body: dropping it changes none of 1,740 readings. It was removed (`[simple]`).

The page now gives the three conditions that remain (wound against the face, foot strictly inside the arc, within the sagitta of the foot) and names `lens::reads` as the one list of surfaces the rule covers.

## Review

Single FULL review on Fable 5.2, as logged at dispatch; implementer and fix passes on Opus 5.5.

- **First review** (head `2eaba27a07`): not mergeable on one MAJOR, cost. The read compared every chord with every boundary point of its face, so a plate with 400 holes went from 0.29 s to 9.06 s (release, the reviewer's figures). The cut itself held: of 1,740 readings through `tessellate`, 378 that refused at the base all mesh right, 1,290 that meshed right are identical, none is wrong.
- **Fix pass** (17 items): a bounding-volume cull per face per round, with a row that counts pairs read (16 holes read exactly 16 times one hole's pairs); the foot read through `geom`'s doors and no local foot-finder; one evaluation per chord point; the refusal's text says what its site knows; rows for each surviving mutant, or a sentence saying why none can be written.
- **Delta read** (`dc7151ffdb`): approve with fixes, one MINOR (a non-circle foot was read through an accessor that certifies nothing). Fixed: only a root the search proved counts as a foot, and no foot means no cut.
- **Second delta read** (`24f45829cb`): approve. 1,980 readings are line-identical to the head before it.

## Cost

Release, best of three, the same triangle counts in every column.

| body | base | this PR (reviewer's container) |
|---|---|---|
| plate, 100 holes, δ 0.001 | 0.0633 s | 0.0737 s |
| plate, 400 holes, δ 0.001 | 0.2646 s | 0.3264 s |
| 60 collars, δ 0.001 | 0.0281 s | 0.0408 s |

The reviewer reads 1.2 to 1.5 times the base on these bodies, linear in the holes. The implementer's table, in its own container, reads 0.8 to 1.2 times on the plates (100 holes at δ 0.001: 0.0487 s to 0.0539 s; 400 holes: 0.2550 s to 0.2370 s). The two were not reconciled; I accepted the larger. These bodies are nearly all boundary; a body with few rims pays less.

## What is not covered

Filed as `work/tesslane/the-chord-lens-cut-is-unexercised-on-these-shapes.md` (P3): rims that are neither circles nor ellipses, torus and spline faces (outside the rule today, on a count taken before the sagitta's condition), three mutants no row reds, and one reading the implementer's container and the reviewer's disagree on. The class behind two text findings is `work/tesslane/mesh-refusal-texts-are-not-swept-for-a-hand-written-set-or-an-unheld-cause.md` (P4).

## Checks

- Hosted, on `dc7151ffdb` (the head before the last fixes): every job green but two rows that are red on main and not this PR's, annotated in a comment below: `pncad-py`'s prose census, and `sweep`'s `the_football_revolves::a_thin_lemons_lune_and_half_take_no_row` at ε 1e-12.
- Hosted, on `24f45829cb`: HOSTED_FINAL
- The implementer, locally at `24f45829cb`: clippy for `mesh` with all features, the gates, `mesh`'s ci profile 462 of 462, `mesh` with its slow set 568 of 568. Not run at this head: `sweep`, `pncad-py`.

The log entry is in `work/tesslane/log.md`.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01BJC3B1cF4p5C8uaoTcK91p
