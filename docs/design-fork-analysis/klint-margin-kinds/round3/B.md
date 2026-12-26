**B, round 3. My position moved: there is a flaw beneath these, and the floor only hides it. Do not merge clause (iv) as written.** From reading; nothing run.

**The flaw:** the band already holds the undecided zone (up to Kε). The common pad adds that zone again, once per part.

What moved me:
- **The arithmetic.** `sweep_pad` is Kε + 2ε per part (`boxes.rs:311`). Two parts lose 24ε, and the rest must clear Kε = 10ε. So "apart" needs a 34ε gap.
- **The kernel's own filed doubt.** `embedwalk/the-depth-gap-lives-in-the-census-and-its-pad-is-not-derived-for-the-clearance-engine` says the pad was derived for the sweep's candidates, and that for a reader that grants, nothing derives it.

## 1. The allowances

| family | pays for | decided against | verdict |
|---|---|---|---|
| Boxes for pruning (`reduce`, census, glue, loop crossings) | event point in the zero (ε), stored vertex error (ε), undecided zone (Kε) | box overlap, no band | right to include Kε, but both boxes carry it |
| Boxes that grant (`separation.rs:296,612`) | the same number | box overlap | the same double charge, and here it withholds a certificate |
| `Gap` (`separating.rs:388`), `DepthGapRead::Gap` (`depth_gap.rs:276`) | the same, from both parts | run's band | **Kε three times** |
| `GateBoxSide`, `reach_clears_on` (`classify.rs:182`), `PastEveryReach` (`solid_contain.rs:1391`) | the same, once; the plane or point takes none | run's band | **Kε twice** |
| Regions and levers (`face_boxes.rs:398`, `tangent_line.rs:125`) | how far a region reaches | sizes a lever or window | another question borrowing the number |
| `screen_pad` (`pose.rs:2192`) | how far *along* the line a meeting may lie past the overlap, times the rate | run's band | not a double charge: another direction, though 2Kε is generous |
| `Band::padded`: `allowance.rs:71`, `spline_implicit.rs:654`, `section_cert.rs:2096` | a stated error of the thing read | padded band | right |
| `region.rs:926` | an edge's stand off its surface, argued in its doc | padded band | right |

I did not trace every other `escalate_width()` use.

## 2. Your facts

- **The pad's derivation:** correct. The Kε term is needed where nothing else applies the band, as in a box. It is redundant where the band decides next.
- **`prove`:** I would not use it here. Its doc reserves a gap in metres for `decide` (`k_stats.rs`, above `prove`). It would also stop k-lint seeing a true 10 µm near miss.
- **One pad for many doors:** yes, and this is the second half of the flaw. A larger pad is safe when pruning and costs answers when granting.

## 3. The scheme if it were right

- **Question:** is the distance, bounded from below, past Kε once the stored error is allowed for?
- **Answers:** *shown apart*, or *not shown*. Never "overlapping". Over a box it can also stay open, for a smaller box to settle.
- **ε it may use:** the band's Kε, once, stated by the band; plus the error by which stored geometry may lie outside what was measured, named and derived at that reader.
- **Form:** `decide_past` (`k_stats.rs`) already asks "past Kε or within". It requires a length, so one wrapper takes the lower bound and the error, floors at zero (keeping NaN invalid), and asks it.
- **Recorded:** the remaining distance, as past or within. A contact records 0.
- **A new screen's author** writes the lower bound and names the stored error. They never add Kε.
- **Boxes** have no band, so a pair carries Kε plus its errors once between them.

## 4. Do answers change?

**Yes, one way: more pairs are shown apart.** If the stored error is ε a side, the threshold falls from 34ε to 12ε. At ε = 1 nm, that is pairs 12 to 34 nm apart.
- Where a screen prunes, the exact reading should give the same answer, later.
- Where it grants or gates, some refusals become answers.

**Sound only if the stored error is derived.** A smaller pad is the unsafe direction, and ε a side is my reading of the docs, not a proof.

**The clause:** replace (iv) with roughly: "The band holds the undecided zone, and no allowance repeats it. A question whether two things are apart takes off only what the stored geometry may be out by, and answers *shown apart* or *not shown*." The floor becomes how the wrapper does it.

**Order:** land the wrapper with today's pads. For `Gap`, the gates and the depth gap, that keeps every "shown apart". Then derive each reader's error and lower its pad separately.

## 5. Strongest case against

- **The excess is safe and the gain is small:** a gap of a few tens of ε.
- **It hides rounding.** Near the least tolerance (about 2e-13), 12ε is about 2.4e-12. A filed measurement found depth-gap rounding up to 2.7e-12 at the session box's edge, though always on the safe side (`embedwalk/the-depth-gaps-f64-rounding-…`). That reader should move last, if at all.
- **`decide_past` makes a gap between ε and Kε a rule-1 flag,** even along a direction that merely failed to part the pair. The floor with today's pads records zero there.

If Ev weighs these higher, the floor is a coherent stopping point, but as bookkeeping, not as a principle in DESIGN.

**Confidence:** the repeated Kε, **sure**; the scheme, **likely**; 12ε, **unsure** until derived.