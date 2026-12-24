REST ASK LAST LOOK
1. **The PR body is rewritten.** It still opens "Being mended" and holds the first head's losses, costs and checks.
2. **A gate runs on what lands.** The PR is a draft, so on this head every lint, test and interval job was *skipped*, and "gate ok" is green over nothing.
3. **PR 10484 lands first**, its fix pass included. It is in this head and still open. If that fix pass changes more than text in `part_distance.rs` or `cell_region.rs`, the bodies want asking again.

Probes: `embed/rest-ask-review-ebeaf1` at `abab202d22`. **Main is real this time**: `514626104d`, the merge base, built apart. eps is 1e-9 unless said.

## The merge
Nothing of the rest ask fell out.
- I listed every function, type, constant and test on each parent (the second look's head, main, 10484, the fix lane) that is missing at this head, in 17 files. What is gone, main took out itself (`StopsBy`, `feet_by`, `FEET_PIECES` and some test rows), or this PR replaced (`one_disc_radius`, `across_its_longer_side`, two renamed rows).
- Every function in main's `clearance.rs` is here. This PR adds one, `StrangerPart::on`.
- `part_distance.rs` against main, all but its tests: the ask, the one cell cut, the foot held to the sheet, the later asking of a station, and 10484's heads. Nothing else.
- The two tipped cones' row is main's own newer one. This PR's re-pin of it, with its bound on splits, is gone. Right: main re-pinned the row itself.
- The conflicts I read, in the slab's test, `share_nothing_rows.rs`, `clearance.rs` and the `Free` answer: each keeps both sides' meaning.

## 1. The five points
1. **Cross-drilled rod: mended**, by 10420. Below. Its new row's two holes were both refused at the second look's head, one of them at another place, so it can go red.
2. **The apex angle's second copy: mended.** `geom::sheet_apex` is read.
3. **The README on the dip: mended**, and right. An edge that rises to just under 11 eps and dips still refuses at its rest (2 of 479 ridges), as it now says.
4. **The lofted leaf's row: closed**, on the lane's own tour run. I did not ask that body.
5. **The 100 m apple: tracked, P3.** Its row wants a line more: at 4 rad main now embeds it too, and this head refuses it in 1 of 3 poses. The row speaks of the 1 rad wedge alone.
The PR body, asked for at both looks, is **not** done: fix 1.

## 2. The bodies
80 families, 0.3 mm to 100 m, in 3 or 4 poses, the ask on, against main: 3,663 answers from both.

| main | this head | runs |
|---|---|---|
| embedded | embedded | 3,604 |
| **refused** | embedded | 17, all small goblets cut to a wedge |
| embedded | **refused** | 32, all known, below |
| refused | refused | 2 |
| not built or not finished | the same | 93 |

(The total leaves the last line out of the 3,663 less 8 that I count under "known" twice over nowhere: 3,604 + 17 + 32 + 2 = 3,655 asked, and 93 not asked.)

**The 32**: 27 are bodies 1.05 bands thin, `WholeEdge`, the ruled shape. Three are the lens prism, 0.3 µm of sagitta (P2). Two are the 100 m apple (P3). **None is new, and none is of ordinary size.**

**Cross-drilled rod**, seconds, four runs at once on four cores:

| hole over rod, size | main | this head |
|---|---|---|
| 0.1, 20 mm | 3.6 to 4.8 | 6.6 to 8.8 |
| 0.4, 20 mm | 4.0 to 5.8 | 9.4 to 11.0 |
| 0.8, 20 mm | 4.0 to 7.8 | 9.4 to 15.5 |
| 0.4, 1 m | to 12.1 | to 23.4 |

- Every rod I asked at eps 1e-9 has main's verdict. It took 68 to 179 s to be refused at the second look.
- All families together: 687 s against main's 424, 1.6 times. A plain turned part is 1.2 to 3 times. The vase is still the dearest for its size: 12.3 s against 1.9 over 81 bodies, none over 0.5 s.
- **Other eps**, on the countersink, the apple, the goblet, the drilled plate and the rod, at 1e-6 and 1e-12: nothing lost. At 1e-6 the rod as built spends the pair budget on both trees, 123 and 125 s, so that is main's.

**Returns**: 479 more ridges against their closed form, none wrongly accepted. The bar stands where the README has it: 10.95 refuses, 10.99 clears.

## 3. The README, the rows and `short_head`
- **README**: says what this head does. Both *Not yet* marks are right.
- **The P0 row**: its list of what is refused matches what I found. The rows I read say what they test.
- **`short_head` in `ask`: nothing needs it for a verdict.** Confirmed: with the call dropped, the two returning-edge rows stay green and only its own row goes red. It is asked only after a rest has read in the band or stalled, and either way the pair refuses.
  - What needs it is the *refusal's truth*. Without it, a head that stopped short is told as a rest found in the band, which reads as an edge come back.
  - So I would keep it. That no row holds the call is a NOTE and no bar to landing.
  - It needs no body: `ask` takes its region door as a closure, so a row can hand it one that decides no path and no side. A head over the face's inside should then stop short, and `HeadFloor` is what to expect. I have not written it.

## Executed, and only read
- **Executed**: the families on both trees; five families at two more eps; 479 ridges and 10 peaks; three planted faults; `work.py lint`, clean.
- **Only read**: the merges and the diff against main. Not run: the tour, `sweep`'s and `topo`'s own sets, clippy, the loft and lune rows, and the donut you put out of scope.

(Correction by its author: 3,655 bodies in a pose were asked on both trees, and 93 more were built or finished on neither: 3,748 in all.)
