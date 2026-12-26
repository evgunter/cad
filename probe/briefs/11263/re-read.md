RE-READ of PR 11263 at 32bc56d313 (diff e262dc930d..32bc56d313; main at 3dffda8e3f)

VERDICT: APPROVE-WITH-FIXES, and the fixes are words. No MAJOR. 1 MINOR, 4 NOTE. No wrong body.

## 1. M1 to M6

- **M1 cured.** `arcplug/4` in the order that refused builds, as do `arcplug` 4 and 14 in 12 fresh drawn orders per operation.
- **M2** has its rows; see F1 below.
- **M3 cured**: the row has the pose.
- **M4 cured**: two of the rules are gone, `in_one_face` too, and rows hold the straight middle and the middle that does not settle. By reading; I did not run the unit rows again.
- **M5 cured**, all three texts.
- **M6 cured.** `seam_wedge all`: 108 operations, each one answer in every turn of its list, the right volume, no panic with debug assertions on.

**The new design.** I put an audit into `rehome_rings`: at each division it reads every point of every ring by itself, and the middle of each segment to come, and compares them with what was decided. `arcplug`, `corners`, `holes`, `tilt`, `tubes`, the seam wedges, and drawn orders of two families. DEMONSTRATED:

| claim | read | contradicted |
|---|---|---|
| every point of a ring that decides says one side (plane) | about 28,000 rings | 0 |
| the same on a curved face, each point by its own paths | about 3,600 rings | 0 |
| a segment's middle is on the side where its placed ends went (plane) | about 60,000 | 0 |
| a group's placed ring agrees with its middles; its middles agree | 214 groups on a plane | 0 |

- So "no crossing lies between a segment's ends" and "the first point speaks for the ring" hold wherever I could look. A segment on a conic states no middle, so for those the first is by reading only.
- **A wrong side is loud, both ways in.** A group put on the other side by its middles: 37 operations change, all refused (`SectionLoopUndecided`, `SectionLoopMixed`). By a placed ring: 43, all refused (`JoinDesync`, two faces).
- `Together::of` by reading: complete over every later segment, no pass over passes, and an end on a waiting ring says nothing. An end on a third face never came up in any draw, and counting it as "old" changed nothing, so what holds that rule is the unit row alone.

## 2. The five rules

**No question is answered twice with a chance to part.** On a plane: own points, then the group. On a curved face: paths from vertices, from middles, width, then the door, then the group. The door overlaps the paths, as the P2 row says, and comes after them.

**Over a box, "the first point that decides speaks for it".** Sound, by reading, and only on its premise. A point left open that some member reads on the other side means that the ring crosses the run at that member. Both are sections of one valid body (or edges of the kept copy), which cannot cross there, so such a box has to be open in the reduction already. What I could try agrees: the flush frame and plug over a box, five lengths, three bases in and across the band, ±1e-9, ±1e-6 and ±1e-3, 180 poses: 27 certify, none against a member. The premise is not checked in this arm, and `path_ring_side`'s doc says so. Good.

The middles of what is to come must agree, and are gone past only in band: right, and the row pins it.

## 3. The merges

I took every line that main added since fd87bd8bc9 to `chord_join`, `fate`, `join`, `loop_side`, `ring_path`, `splitting/join` and `ops`, and read each code line that the head lacks. **Nothing of main's is dropped.** What is gone is the `Pinch` kind of waiting with its readers, by design, and `corners_on_chord`, which is #11156's own rewrite and keeps main's typed escalation. #11306, #10418 and #11344 are whole. One is bent a little: N1.

## 4. The hunt, seeds 5000 to 5900, both ways

| family | operations | main builds, refused here | main refuses, builds here |
|---|---|---|---|
| `arcplug` | 11,537 | 0 | 744 |
| `corners` | 14,856 | 0 | 18 |
| `holes` | 13,802 | 8 | 98 |
| `tilt` | 12,308 | 1 | 0 |
| `tubes` (fresh seeds, no torus) | 212 | 0 | 0 |

- No other solid: 43 bodies differ in the hash, and 39 have the same faces, rings and volume. The other four are `corners/5499`, whose plate main refuses to cut and this builds; its volumes add up. No volume check failed on either side.
- Drawn orders, 2,700 operations in six each: no other solid. See N2.

**F1 (MINOR). Nine lost operations are not in the body's table.** DEMONSTRATED, sure. All `EdgeInFace`, the kind of `an-edge-in-a-face-is-parted-or-refused-...`:
- `holes` 5015 b∩a, 5071 a∩b, 5572 a∩b, 5617 b∖(the result met again), 5737 a∩b, 5807 b∩a, 5838 b∩a, 5886 b∩a: `Shared`
- `tilt` 5158, slab ∖ lump: `Unplaced`

Drawn orders build 5015, 5572, 5617, 5807 and `tilt` 5158 here; the other four I did not draw. Main refuses `EdgeInFace` where this builds in four: `holes` 5700 twice and 5759, and `corners/5499`. So it is **a rate and not a list**: about one `holes` document in 110. The body says "on the documents that were run", which is true, but a reader takes 13 documents for the price. I would state the rate there and in the row. The decision to land is yours and I don't reopen it.

## NOTE

- **N1. `ring_in_run` calls a reading that did not settle a pass, and the ring now goes on to its group.** `Ok(Refusal::InBand | Refusal::Unsettled) => Rung::Passes`, then `Ok(None)`, then `Unsaid`. Main refused there. `rehome_rings` says "Any reading left open refuses first", which is not so for that one. Harmless as far as I can see, since the group's answer is right on its own premise, but the sentence or the arm should change. BY-INSPECTION, sure of the text.
- **N2. "None refuses where the list's own order builds" is not so on fresh seeds.** `arcplug` 6014 and 6019, lump ∪ plate, build in their own order and refuse `RingHomingAmbiguous` in one drawn order of six. Both plugs are all arcs, so it is the filed row, which could say that a document that builds can refuse. DEMONSTRATED.
- **N3. The splitter's new comment is a proof in a call site** ("one that a segment ends on crosses the plane, so it has a vertex off every chord"). I believe it, and nothing checks it. likely.
- **N4. Style.** `Together` answers my first style point: one grouping, asked once, and `rehome_rings` can be followed now. What is left: `ring_side` smuggles a fault out of an iterator through a `let mut fault`, which I read twice; and `[true, false]` in `reaches` stands for old and new by position, where two named fields would say it.

## Ran, and only read

Ran: the above, `f64` at default ε, opt 1, debug assertions on. Read: the unit rows, `Together`, `side_of_what_is_to_come`, the merges. Not run: suites, 1e-6, `wlong`, `chain`, `inset`, splits, a torus, names.

Probes: `review/ring-goes-with-its-partner`, README's last section.

Correction from the reviewer: in the audit table, the last row is 231 groups on a plane, of which 202 have a middle that decides and so could be compared, not 214. Contradicted: still 0.
