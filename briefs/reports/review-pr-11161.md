# Review of PR 11161 at b2561a70fa5 (against 4701258a466)

**Verdict: NOT-MERGEABLE-AS-IS.** The gate closes the crack where the two faces share a carrier exactly. A pair that Door 1 calls two carriers still passes with no proof, and the crack then comes back as `Ok` (finding 1). The base passes over every curved pair, so for curved seats this is a hole left open and not a regression.

My rows are on `scalar/review-a-curved-seat`, in `crates/sweep/tests/review_a_curved_seat_probes.rs`. They print `ROW` lines and assert nothing, so they are probes for the fix pass to turn into rows. Unless said otherwise, a scene is cut whole out of a big brick, which makes one solid of whatever is left.

## Findings

**1. MAJOR, DEMONSTRATED, sure. `DoorOne::Neither` passes two faces that rest on each other** (`census.rs`, `opposed_rest`). Its doc says "two carriers share a point or a line at most". That is false inside the band, for four reasons:
- **Same kind, turned.** A coin of radius 1 and height 0.02 in its own bore, turned 10, 20 or 40 eps, is at most 0.1, 0.2 or 0.4 eps off and builds. The same happens on a cone from 10 eps. Seen at 1e-6, 1e-9 and 1.37e-12.
- **Same cone, nothing turned.** A washer in a hole, both drawn from r = 1 + s z, so the walls agree to rounding. The apexes read apart. It builds at 1e-9 for s = 3e-4 and below (some heights), and at 1.37e-12 for s = 3e-3 (heights 0.02, 0.1, 0.3) and s = 1e-3 (0.02).
- **Two kinds.** A washer of a cone of slope 1e-5 in a cylinder's bore, and a coin in such a cone's hole, build when at most 0.5 eps off. At 1e-6 that is a washer 0.1 high. Not built at 1.37e-12.
- **Flat (PR 11129's arm).** A bar 7.8 x 0.08 on a bar 8 x 0.1, turned 20 eps about their length and at most 0.8 eps off, builds by cut and by union with a clamp, with 12 findings on the result. `pair_door_reading_over` runs the ladder over the ball first and reads the faces only after a One, so a plane pair's `Apart` is always the ball's.

In each, the operand has at-rest findings already. With `Neither` made a refusal, the two-kinds and flat scenes refuse `JoinedRestUnread`. I did not run the turned and same-cone scenes under that mutant.
`work/lever/a-definite-sign-over-a-face-is-levered-past-its-displacement-arm.md` calls this `Apart` not shown sound, and says it is not known whether a consumer builds on it. This is one, and that row should say so.
The closing note of the PR's own row admits the cone against a cylinder, yet the row is closed. The PR body and README claim "only a pair certified to share no area passes".
Simply sending `Neither` to `faces_apart` is not a mend: that mutant turns three of the PR's rows red, sound scenes among them.

**2. MINOR, DEMONSTRATED, sure. Several arms are unpinned.** I ran 16 mutants over the PR's 13 faster rows, and three of them over the spline row. These stayed green there:

| Mutant | My 582 probe answers |
| --- | --- |
| on a closing surface, the door's "no area" passes | none moved |
| `closes` always false | none moved |
| `closes` always true | none moved |
| an undecided same-facing pair refuses | none moved |
| "no area" on the in-band premise refuses | none moved |
| `Carriers` refusal passes | 10 moved, all to cracks |
| `Unparted` passes (spline row too) | 1 moved, a sound loose peg |
| `faces_apart` never proves (spline row too) | 1 moved: only the pair it refuses on |

- The `Carriers` arm matters most: a coin turned 2 to 5 eps is a ready row.
- The guard for closed surfaces is the subject of commit 03e84cb3de. I found no scene that reaches it: two spheres or tori drawn separately nearly always refuse as `ChartDivergence` first. `the-region-door-reads-the-rest-of-a-torus-as-its-hole` says no finished body reaches that misreading today.

**3. MINOR, DEMONSTRATED, sure. The recourse fails for a seat in band.** For the coin turned 3 eps, one piece at a time refuses at the second step (`CurvedPierceUnsupported`) in three of four orders. In the fourth, union with the pin first, the first step refuses (`CurvedPairUnsupported`). The sentence also carries two recourses: the margin's "move the geometry" inside the parentheses, then the PR's own.

**4. NOTE, DEMONSTRATED, sure. Other refusals meet these scenes.** A flush pin or flush cone, or a ring whose seam lies on its groove's, cut from the inside, refuses `Revert` with "no way through yet". One piece at a time builds there too. The long flat bar turned 5 or 10 eps validates as an operand, and the op refuses `EdgeInFace` with "this is a kernel defect; report it". That refusal is not this PR's code and I did not compare it with the base.

## Claims

1. **No crack comes back as `Ok`: falsified** by finding 1. Otherwise it held over:
   - 216 pairs of cylinder sectors, 100 of ball, ring and cone sectors, and 122 zones of a sphere or torus. Many scenes refused `Revert` before the gate, so it was not reached there.
   - filled cavities and caps in cups, and splines on splines (same net, extra section, other heights, other seams).
   - operands mirrored, with one piece mirrored, moved, or themselves a result; `∪` in the n-ary door in two orders; `∩` and `two ∖ clamp`, which keep two solids.
   - Not tried: an imported operand, a knot shifted by hand.
2. **`Neither` falsified; `aligned: true` held.** Mirroring both pieces or one never made an opposed pair read aligned.
3. **`face_interiors_meet == Ok(false)` is a proof: held**, by reading its argument and by scenes (one face inside the other, only a rim shared, whole spheres and tori with their seams). A face with no edges returns `Unbuilt`, not `false`.
4. **The measure: held for this gate.** No operand with no findings was refused by it. That covers gaps of 1e-2 to 1e-7 for ball, ring, cone, pin and bore; 1e-8 fell under my 20 eps floor at 1e-9. It also covers rings round rods and balls in a cage. Two linked rings had findings of their own at rest, and built.
5. **Held, by reading.** Neither other reader can meet `Unparted`. `one_side`'s two callers take only planes, cylinders and spheres of one kind, and `planar_face_pairs` takes only planes. I did not compare decision logs.
6. **Held, by reading, and the PR's two dual rows pass.** `copied_out` clones the face arena and re-keys points and surfaces under their own keys. No dual scene of my own.
7. **Held.** 36 pins of 8 cone bands each in one plate, joined to it by one bar: 438 faces, 576 pairs, 0.30 s for the reading inside an op of 13.0 s (debug build). With 16 pins: 0.11 s of 5.2 s.
8. **Partly held.** One at a time built a valid body, in both orders, for a ball, a ring, a flush cone, and a pin through, flush and half down, by union and by cut. For the plain cone the cut built, and the union met an unrelated `GermSectionOpenConic`. It fails for finding 3's coin. Keeping the joiner off one piece builds (the plain cone meets the same unrelated refusal), but the result keeps the operand's own at-rest findings, so it is not a body that validates.

**Correction to your note:** that two planes are read over the faces and over the ball only as a fallback is true of the Zero alone.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. The first two matter most.

- **Q5, sure.** `opposed_rest`'s doc and the README bullet promise a certificate that `Neither` does not hold.
- **Q4, sure.** `OpposedArea`, `opposed_area` and `rests_over_area` still say "two opposed planar faces", and curved pairs now go through all three. `rest_witness` does say it answers false for curved faces. Likely a class: I would look at the other docs under `opposed_area`.
- **Q1, likely.** `RestUnread::Unparted` and `DoorOne::Unparted` are one word for two things. The first also covers two faces of one closed surface, where Door 1 did decide one carrier.
- **Q7, likely.** `opposed_rest`'s match decides, returns and builds a reason at once, and the proof comes after it. A reader has to track which arms return to see what passes. `closes` is a closure shadowed by its own result.
- **Q7, likely.** On a closed surface `face_interiors_meet` runs up to twice for one pair: in `opposed_rest`, and again inside `opposed_area` when the region door refuses.
- **Q1, unsure.** `closes` lists the surface kinds that do not close by hand, as a negated `matches!`. A new kind falls on the safe side, but I would expect that fact to live with the kinds.
- **Q3, sure.** See finding 2. The scenes' table itself reads well, and `clear` earns its column.

## Deviations

- The boss declared on its socket is not written, and the PR says so with a reason. Fine.
- The recourse wording changed against the lane's brief. It is disclosed and better than the old one.
- Cone against cylinder "nothing here says so" is disclosed only in the closed row and scheduled nowhere. It is part of finding 1.

## Executed

- Head and base built in their own worktrees, with a cut-down `all.rs` holding this suite and my probes.
- The PR's 13 faster rows at 1e-9, all green with no mutant on. The spline row only under mutants: red when `Unread` passes, green under the two above.
- My 13 probe tests at 1e-9 on the head. The four for finding 1 also at 1e-6 and 1.37e-12; in the slow-taper one the fixture stopped building partway at both.
- On the base: an early version of the turned coin, the near-and-apart scenes and the timing.
- `work.py lint`: clean.
- Not run: the PR's rows at the other two eps, `topo`'s tests, `editor-core`, clippy, the gates, hosted CI. One early probe, `p4_two_kinds`, panics in its own fixture and is superseded by `p12_two_kinds`.
