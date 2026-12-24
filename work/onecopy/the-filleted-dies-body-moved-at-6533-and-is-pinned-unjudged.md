---
id: the-filleted-dies-body-moved-at-6533-and-is-pinned-unjudged
kind: issue
title: The filleted die's body moved at PR 6533 and nobody has judged it: seat4's die_fillet digest and step-export's filleted_die.step are pinned at main's reading
status: closed
opened: 2026-11-14
priority: P1
cost: E
closed: 2026-12-24
---


Filed by GREEN's `green/goldens` lane, from nightly 43371638371 (main `e36675c1`). This is the fix row for `work/green/main-red-the-filleted-die-moved-in-seat4-and-the-step-export-fixture.md`, which GREEN closed by pinning.

**What moved.** Two slow-set rows read the filleted die and went red together, at all three ε rows:

- `crates/editor-core/tests/seat4_verb_lowering.rs` `the_blend_documents_evaluate_to_their_committed_digests`: `die_fillet` read `0x7418085874f97095` against the committed `0x9d27e739ef2f43bd`;
- `crates/step-export/tests/export.rs` `committed_fixtures_are_byte_golden`: `filleted_die.step` drifted.

**The merge.** PR 6533 (`onecopy/p0-sheared-fillet`, merge `fe7806519a`, "a blend band's directions are read off its stored geometry, not off its feet's points"), bisected first-parent at ε 1e-9 by `onecopy/main-reds-triage` on 2026-11-09: at `fe7806519a^1` seat4's row passes and `filleted_die.step` regenerates byte-equal; at the merge both read what main reads. PR 6533's description discloses neither.

**What GREEN did.** Both are pinned at what main produces, so the suite is green and each reds on the next move:

- `die_fillet` is pinned at `0x56293fdba9cabaed`. That is the reading above with PR 6856's id move over it (a placement mints its source, so every later id moved; with mint ids read by rank of first appearance the document's digest feed is byte-identical across that merge).
- `filleted_die.step` is regenerated with `cargo run -p step-export --example export_fixtures -- crates/step-export/tests/fixtures`. The bytes that moved are in the PR that filed this row.

`m10_p_fence`'s ids-masked row says nothing about this merge: it was last re-cut by PR 6795 (2026-11-11), after PR 6533. That no vertex moved is read off the STEP bytes, below.

**Owed.** Say what PR 6533 changed in the filleted die's body and whether the new body is right. PR 6533 changes how a blend band reads its directions, so the body may be meant to move. If it is right, strike the PINNED paragraph in `seat4_verb_lowering.rs` and say so there; if it is wrong, that is a live wrong answer on a normal verb and this row is P0.

Reproduce: `cargo nextest run -p editor-core -E 'test(the_blend_documents_evaluate_to_their_committed_digests)'` and `cargo nextest run -p step-export -E 'test(committed_fixtures_are_byte_golden)'` at `fe7806519a^1` and at `fe7806519a`.

**What the STEP bytes show** (the regenerated `filleted_die.step` against the committed one, entities compared with their `#n` masked): the file keeps its 648 lines and every `VERTEX_POINT`, `ADVANCED_FACE`, `EDGE_CURVE`, `CIRCLE`, plane, cylinder and sphere. What moved is 24 `CARTESIAN_POINT`s, each the origin of one of the 24 `LINE`s (`(0.88, 0.88, 1.0)` became `(0.5, 0.88, 1.0)`, a slide along the line), and 12 `DIRECTION`s by spelling (`(1.0, 0.0, 0.0)` became `(1.0, -0.0, -0.0)`), read by those lines' `VECTOR`s and four `AXIS2_PLACEMENT_3D`s. So no vertex moved and each straight edge has a new origin on what reads as the same line. That is a description of the bytes, not the judgment this row owes.

**Signed zeros are new in the writer's output, and the pin freezes them.** `filleted_die.step` now writes `DIRECTION('', (1.0, -0.0, -0.0))` where it wrote `(1.0, 0.0, 0.0)`. Part of what this row owes: whether a `-0.0` component should reach a STEP file at all (it is the same direction, and a reader may or may not treat it so), and if not, whether the band's stored direction or the writer is where it is normalised.

## Judged: the new body is right (2026-12-24)

The digest's whole feed was written out on both sides of `fe7806519a` and compared. The 24 foot lines differ and nothing else: no point, surface, arc, attachment or name. Each line's origin went from one end of its edge to the middle and its window from `[0, L]` to `[-L/2, L/2]`, as PR 6533's diff has the edge carry the band arm's own trimline and not a line drawn between its two vertices. That cause is read from the diff, and nobody has isolated it.

Every new line is the old one: the new origin lies on the old line exactly, the directions are equal as numbers, and the edge runs the same way. Each edge meets its two vertices, and each vertex its faces, exactly but for the corner arcs' unmoved 7.7e-18. Main `6693eeefd` still has these 24 lines, bit for bit, in the document and in `filleted_die.step`.

**A `-0.0` should not reach a STEP file.** It says nothing a `0.0` does not, and a reader that takes an angle off a direction can read it half a turn or a turn away. The writer is where it is folded (`step_export::fmt_real`, by `geom_core::fold_signed_zero`): a stored direction may hold either zero, as every negated axis does, and the writer's other fixtures carried signed zeros before this move. 103 `DIRECTION` lines over 11 fixtures change by that alone.
