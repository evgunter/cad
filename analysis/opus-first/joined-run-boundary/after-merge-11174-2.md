# PR 11174 at `e76a6aa50`, against `e3f2b080819`

**NOT CONFIRMED.** The new rule mends edges that stand on a face with their foot. It does not mend the poses at 0.15 and 0.19 that I reported.

**A. MAJOR. An edge that goes through a face's plane at the face's side still refuses the carry**, for sines of about 0.1 to 0.2 (6 to 11.5 degrees). The same operations are lost as at the last head.

**A correction first.** I told you the edge that fails stands with its foot on the plane. That was by inspection, and wrong. This time I traced the pair:
- The edge crosses the plane, with one end over it and one beneath, exactly where the face ends. In the "near" scene it is the diamond's edge and the bottom of the wall or the bar, at `z = 0.5`. The plate has not been joined yet.
- Its stretch on the plane is 2ε over the sine: 13.3ε at 0.15. That is longer than the band's escalation, so `RunShort` does not speak.
- The side then cuts the stretch in two, 6.7ε each. `run_in_plane_face` asks each part its length, and both are in band (`SpanGap`).
- **A suggestion:** ask the part in a cell the question you now ask of the whole stretch. Not shown longer than the escalation: not held.

## 1. Chains of operations

| battery | ε | operations | right on both | lost | wrong |
|---|---|---|---|---|---|
| the sheared scenes, sines 0.15 and 0.19 | 1e-9 | 636 | 598 | 6 | 0 |
| the same, the touching edge ending 20, 60, 100 or 200ε past the seam, sines 0.1, 0.15, 0.19 | 1e-9 | 3,192 | 768 and 832 (see below) | 10 | 0 |
| ordinary scenes | 1e-9 | 2,640 | 2,330 | 0 | 0 |
| ordinary scenes, another draw | 1e-6 | 1,080 | 962 | 8 | 0 |
| the same draw | 1.37e-12 | 1,080 | 962 | 8 | 0 |

- **Ordinary scenes:** a block; ramps of 1 to 15 degrees, flush with its side or set back; upright boxes; a bar; and a prism that touches a ramp by an edge. In every order for four members, every fifth for five. No shallow roof as such.
- **The 8 lost are one ordinary scene** in 8 of its 24 orders: two adjoining 8 degree ramps, a bar and a prism on a block. `CarryRefused { Carried(A), Unread { [Edge, Face] } }`, traced to the same cause, with halves of 7.19ε. This is no near miss.
- **Short edges:** all 10 lost are the "near" scene in the same two orders, with `[Edge, Face]` unread again. At 200ε the sine of 0.1 loses too. I did not trace these. 12 operations are gained. No short edge standing by its foot lost an operation, but at 20ε nothing built on either commit, and at 60ε only the sine of 0.19 did.
- For 832 of the short ones my volume still counted the whole diamond. Both commits give the same volume there, and it is short by what I cut off.
- **Row:** `a_record_carried_past_a_leaning_riser_refuses_no_union` is still red at this head, at the three ε. I corrected its words. Branch `splice/review2-11174-carry-rows` (`c171d2405`).

## 2. The place of a cell by its foot: held
- Flush ramps and upright boxes on a side are in the ordinary scenes; nothing is lost there but the scene above.
- **Single touches** (`rv8_touch`) that the old commit calls stale and the head leaves unread fell from 1,072 to 239 of about 1,500 at a sine of 0.195, from 1,053 to 292 at 0.18, and from 876 to 682 at 0.1 (ε 1e-9). At 1.37e-12, where nearly all my poses have long edges, none is left at 0.195 or above, and 7 to 8 percent at 0.16.

## 3. Is a wrong "stale" always loud? I found no silent one
For each result that built I ran the whole census (`validate_pseudomanifold`) with the records it holds. In 4,254 results on each commit it found nothing: no unrecorded contact, so no touch lost in silence. I did not try to make a "stale" that is wrong by hand.

**B. MINOR. One record on two pairs: yes.** In the ordinary set at 1e-9, 8 of 2,330 results hold a record more than the old commit's. It is one scene, two adjoining 5 degree ramps, in 8 of its 24 orders.
- The extra record says that the prism's edge from `(1.35, −6.2865, 0.45)` to `(1.35, −5.715, 0.5)` lies in the bottom face at `z = 0.5`. The edge only ends there, at a point that is a corner of that face.
- At a sine of 0.087 it is within the zero for 11.5ε, so the rule holds it. The old commit consumed the record.
- The volume is right and the census has no complaint. But what a result records now depends on the order of its members. An edge that ends on the face's own corner is structure, which could be asked before its length.

## The earlier results: held at the three ε
- **Dives and rests** (`rv7_dive`): no dive held, none held whose run misses the face, no true rest called stale.
- **The 18, and the older dives and pierces:** none confirmed. True records as before, with the same two in band.
- **Thin plate:** 0 lost; 12, 12 and 20 gained.
- **Bars at 1e-9** (corner, notch and slot families): 0 lost, 548 gained, 0 wrong.
- Your rows on dives and touches are green.

## What I ran
Builds of this head and of `e3f2b080819` with my probe files added. The traces and the listing of records come from a second build of the head with prints added. Two builds failed for memory or by my slips and were rerun. No full suites, no `editor-core` or `sweep`, no `clippy`, and not the two slow rows.

Started 19:21 UTC, ended 20:20 UTC, 2026-12-25. Tokens, from my own transcript, summed a few minutes before the end: 23,546 output, 42,940 cache writes, 9,206,923 cache reads, 30 uncached input. Nothing was posted on GitHub but the branch.
