# PR 10073: a mirrored body's stated chart images are placed again

- **Protocol:** a1a39cc344c
- **Unit:** PCERT, `tier-3-refuses-a-filleted-plates-mirror-image-with-its-rows-completed`. Kernel code in topo's mirror, reversal and rigid map, and geom-brep's edge descriptions.
- **Letter:** M. **Tier:** single, because it changes what a mirrored body carries into its certificates. **Review:** FULL.
- **Draw:** byte 154, 2026-12-23T12:24:26Z → Opus. Frozen head `f459ad388`.
- **Models:** implementer Opus 5.6; reviewer Opus 5.6; fix pass Opus 5.6 (the implementer's session); orchestrator Opus 5.6. Each as the harness reports it served.

## The implementation

- **Verdict:** APPROVE-WITH-FIXES. MAJOR 1, MINOR 4, NOTE 2.
- **Spec deviations:** reported: a public door takes a tolerance; no row takes a projected image through the mirror; closed-form chart images left as they are. Silent: a shared row's image on a plane, which the text said was handled.
- **Rubric:**
  - idiom and structure 3: typed refusals and one shared derivation, but which form needs repair is known in three files;
  - test quality 3: the plate rows ask the whole question and go red; one arm has no row through the mirror;
  - doc and comment honesty 3: the cause is explained well, and several statements are false.
- **Hosted CI on the first pushed head:** never ran the gate (a draft; busy mode).
- **Fix pass:** eight items; four commits, 667 lines added and 203 removed summed over them, tracker rows included, beside two merges of main.

## The review

| finding | how | adjudication |
|---|---|---|
| MAJOR 1: a shared row's image on a plane is not restated by a reversal, so mirrors of swept bodies are still refused; on main too | DEMONSTRATED | TAKEN: one exhaustive walk over the images an edge states, read by the map, the reversal and the mirror; a subtraction was refused by it too |
| MINOR 1: `under_a_motion` panics on a mirror's refusal | DEMONSTRATED | TAKEN |
| MINOR 2: `EdgeCurve::carried`'s contract is false | BY-INSPECTION | TAKEN |
| MINOR 3: no row reaches the projected arm | DEMONSTRATED | TAKEN: a ball with a circle drawn on it |
| MINOR 4: a placed image that is no row is reported as a corrupt body | BY-INSPECTION | TAKEN: a refusal of its own |
| NOTE 1: the mirror of a body with a wrong stated image has a right one | DEMONSTRATED | ARGUED DOWN: the result is right; documented |
| NOTE 2: SPLICE's item says that no body at rest carries a shared row | BY-INSPECTION | TAKEN |
| style, eleven items | read | nine TAKEN; S6 (a map answers `Ok` with an image that is none of its carrier) offered if easy, and taken inside `reflected_image`; S7 (small shape points) ARGUED DOWN |

- **Adjudication:** by the orchestrator, UNBLINDED.
- **Executed:** probes at head and base at three ε and both scalars; 708 sphere and torus cases by 5 planes; 60 split-ball mirrors; three planted wrong images; four mutants, one of them a prototype of the fix; the two plate rows. Kept at `9e96b6499` on `pcert/review-10073`.

## Time and tokens

| phase | wall-clock | input | output | cache write | cache read |
|---|---|---|---|---|---|
| implementation | in PR 10002's row, whose session it shared (05:00:54Z to 12:23:57Z) | not separable | not separable | not separable | not separable |
| review | 50 min (12:25:50Z to 13:15:57Z) | 1,820 | 58,802 | 410,811 | 10,419,589 |
| fix pass, to 14:28Z | from 13:17Z, in PR 10002's row | not separable | not separable | not separable | not separable |
| fix pass, after 14:28Z | LAST | | | | |

- **Dispatch to merge:** 2026-12-23T05:00:54Z to about MERGE.

## Relaxations

None.
