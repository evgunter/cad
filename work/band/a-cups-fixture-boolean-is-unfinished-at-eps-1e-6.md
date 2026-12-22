---
id: a-cups-fixture-boolean-is-unfinished-at-eps-1e-6
kind: issue
title: The cups-mouth fixture's own boolean returns an unfinished body at eps 1e-6 (a face's area not certified positive), so band_strip_mouth_cups' trimline row is red on main
status: closed
opened: 2026-11-12
closed: 2026-12-11
pr: 8989
branch: band/cups-1e-6
priority: P1
cost: M
---


Found while bringing PR 6520 up to date with main. CI on its head
`2fe187ca58` (job `test (kernel)`) went red here, and the test fails
identically on origin/main `9ee1c046ef` and `6c70512339`, so it is not
6520's. Not yet in nightly 42965378060's failure list.

`CAD_TOLERANCE_EPS=1e-6 cargo nextest run -p sweep --test all -E
'test(a_cups_mouth_a_hair_across)'` fails
`band_strip_mouth_cups::a_cups_mouth_a_hair_across_the_trimline_crosses_and_one_inside_goes`
(`crates/sweep/tests/band_strip_mouth_cups.rs:444`) at the fixture's own
boolean, `crates/sweep/tests/band_concave_bar.rs:74`, before any blend code
runs:

> the fixture's boolean builds, got the Boolean's result is not a finished
> body … a face's area could not be certified positive at this tolerance.
> Recourse: widen the face well past the tolerance, or … tighten the
> tolerance below 9.9999999995104e-7 m

The "hair across the trimline" geometry leaves a face about one tolerance
wide at eps 1e-6. The fixture either scales its hair with the eps or states
the eps it is meant for; or, if the sliver face is the boolean's to merge
away, the row goes to the boolean's owner.

## Bisected and pinned (GREEN, 2026-11-14)

In the nightly: it passed at ε 1e-6 on 11-11 (main `b2916558`) and has failed since 11-12 (main `da77d875`), with this message.

Bisected, first-parent, at ε 1e-6: green at `690c83eb6` (PR 6511) and `e996c0049` (PR 6672); red at `9e1484043`, the merge of PR 6505 (`onedoor/one-surface-record`), whose first parent is `e996c0049`; red at `90998fa0b`, `ae97403b4` and main `b363f5fa1`. Four volume rows went red at the same merge (`work/onedoor/a-planar-faces-volume-term-reads-its-unweighted-mean-vertex-so-in-band-vertices-lever-over-the-face.md`). What PR 6505 changed for this fixture is not measured here: the merge is named, the face whose area fails is not. Whether the hair is the fixture's to scale or the boolean's to handle is still this row's question, now with ONEDOOR as the other party.

The row is under `test_utils::pinned_red::row` at ε 1e-6 on the fixture's message (`green/eps-1e-6`). Take the pin off with the fix.

**Whose it is** (GREEN, 2026-11-14, PR 6934's fix pass). The first move is ONEDOOR's: the fixture built at ε 1e-6 until PR 6505, so ONEDOOR says which face the one surface record leaves unmeasurable and whether that is intended (`work/onedoor/log.md` carries a line pointing here). The row stays on BAND's slate because the fixture and the row it blocks are BAND's, and BAND acts only if ONEDOOR's answer is that the hair is the fixture's to scale.

## Closed

2026-12-11, PR 8989. The hair was the fixture's.

**Measured.** A probe at the boolean's finish gate, on the last red merge `4096468a92`, at ε 1e-6:

- **The face.** The refusal is `VolumeUncomputable` on face `13v11`. That is the boss's half-cylinder wall: radius `0.006`, `z` from `0.5` to `0.50001`, true area `π·a·h = 1.885e-7 m²`. It belongs to the cup a hair across the trimline, `1e-5` deep.
- **The certificate.** `cylinder_chart`'s `require_extent` (`props_face_extent`, `PropsCheck::Extent`) reads the wall's axial extent. Its enclosure was `[9.9999999995104e-6, 1.0000000000842668e-5]` against the escalate edge `9.999999999999999e-6`, so Indeterminate.
- **The depth.** The fixture's `1e-5` is exactly `10ε` at 1e-6.

**Why it moved.** PR 6505 anchored the carrier at the face's mean vertex (`extent::surface_anchored_at`). In the interval lane that anchor is an enclosure, and its width widened the wall's extent across the edge.

**Why it is green now.** On main `76c8fa4d8b` the row already passed under its pin. A first-parent bisect names PR 7659 (`ca6b6414cf`, `onehome/anchor-at-a-point`), which reads the anchor at a point of its enclosure. The enclosure is now `[1.0000000000065512e-5, 1.0000000000176534e-5]`, a few ulps clear of the edge.

**The fix.** The fixture sat on the edge either way, so the three trimline cups now take one depth, `SHALLOW = 3e-5`:

- `30ε` at 1e-6;
- above the fillet arc's `5·10⁻⁸` stand-off;
- under the chamfer chord's `1e-4`.

The row stands down above ε `1.5e-6`, and its pin is off. It was not ONEDOOR's planar volume term (`work/onedoor/a-planar-faces-volume-term-reads-its-unweighted-mean-vertex-so-in-band-vertices-lever-over-the-face.md`).
