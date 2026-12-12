## For Ev

**Nothing new is yours to rule on either point.** The contract already decides the first, and the second is a re-posing the README already covers. Two statements in the section you hold need correcting, and one defect on main is to be filed.

**1. An arc whose end stands on the surface.**

- **Terms.** A *stretch* is a longest interval of a span nowhere definitely off the other object. A *meeting* is a longest interval everywhere definitely on it. Within ε is definitely on; beyond Kε is definitely off.
- **What the contract says** (C5 in `crates/geom-brep/README.md`, the definitions you approved on PR 5214):
- A stretch holding exactly one meeting is reported as that meeting.
- A stretch holding none, or more than one, escalates (refuses).
- A span's ends are read before anything else.
- **So such an arc is owed a meeting at its end, or a refusal where the reader cannot decide it. It is never owed "no meeting".**
- The end rule in the same clause agrees: a crossing joined to an end by a run everywhere on the surface is that end's meeting, whichever side of the end it lies on. That sentence was written on 2026-11-30; I found the commits that wrote it but no approval of yours for it.
- **The measured rows** (864 arcs starting within 1e-5 m of a shallow crossing; where the crossing lies just before the start, the start stands at most 0.103 ε from the surface):
- **22 rows:** main answers "no meeting", the recommended state answers a meeting at the arc's start. The state is right and main is wrong.
- **2 rows:** main answers "no meeting", the state refuses. The start is 2.8e-14 m from the surface. The refusal is admissible; main's answer is not.
- **74 more rows:** main and the state both answer "no meeting" with the start within ε of the surface. By the same text both are wrong. The state inherits this from main and does not cause it.
- **Corrections to the section you hold:**
- "No step decides a row differently from main" holds on the two batteries. On these edge rows the state answers 22 differently, each a correction.
- "Nothing main answers is refused" holds on the batteries. On the edge rows 2 are refused where main answered, and main's answer there was wrong.
- **To be filed, not ruled:** the curve-against-surface reader answers "no meeting" for an arc whose end stands on the surface when the crossing lies just off the arc. That is 98 edge rows on main and 74 under the state. It is main's defect in reading a span's ends, not the walk's root step, so this decision neither fixes nor worsens it.

**2. Where the 16 values are read: in double-double, as recommended.**

- **What the `f64` read leaves unaccounted.** The transform cancels: each amplitude is a small difference of values as large as the polynomial's largest over the whole turn. At `f64`, measured in the walk's own metres, the sum's rounding ran 2 to 31 times past the admission floor on ellipses against nearly closed rings, and to within 15% of it on circles against the largest ring.
- That rounding falls on either side of the true value. An understated bound is not a bound, and nothing at `f64` may hold a margin against it.
- **Why the equal answers do not settle it.** With the values at `f64`, no row of either battery changes. That shows the batteries hold no carrier where the error tips a verdict; it does not show the bound is one.
- **Why double-double answers it.** It leaves only the sum's final rounding, which every `f64` value carries. The cost is not measurable (46 to 50 µs against 44 to 51).
- **This needs no new rule.** "Float rounding" already says a formula that loses digits where its result is decided is re-posed. No sign is read off these double-double values, so the sentence in choice 1 is not what admits them. If you decline choice 1, the amplitudes are still read in double-double.
- **The walk's sentence then reads:** "On a torus the walk steps the surface's polynomial, formed at the point from that distance; its amplitudes are interpolated from values at points round the turn, and the values and their sum are read in double-double, because the sum cancels."

## For the orchestrator

**Point 1, what I checked.**
- The harness calls `curve_face::cross`, so the end rule is in play for both main and the state. README C5 says `cross`'s answer is "each meeting a crossing, a touch or an end hit", so the end hit is the reader's to report.
- Texts: C5's stretch and meeting definitions, `crates/geom-brep/README.md` (about lines 1015–1036); the end rule in the module doc of `crates/geom-brep/src/curve_pair/span.rs` and README about line 1523.
- Provenance: the definitions were written by `ffb43b2a02` ("define stretch and meeting in Ev's terms (Ev on 5214)") and `d7da8465aa` ("5214: Ev approved"). The end rule was written by `aece98e459` and `047d728b2e`. The checkout is shallow, so "no approval found" for the end rule means not found here.
- I cross-tabulated the lane's rows (`r8/edge_main_pos.tsv`, `r8/edge_LDF_pos.tsv` at `4f7509ecc`) by the start's distance from the surface. For arcs starting past the crossing with the start within ε:

| main | state | rows |
|---|---|---|
| none | none | 74 |
| none | end meeting | 22 |
| none | refused | 2 |
| end meeting | end meeting | 84 |
| refused | end meeting | 9 |
| refused | refused | 100 |

- The 74 are on R 100 / r 0.01 (29), R 300 / r 299.99 (22), R 100 / r 99.9 (18) and R 1 / r 0.25 (5), with the crossing 1e2 to 1e7 ε before the start.
- A further 17 rows have the start in the band's gap and both answer "none". C5's "a stretch holding no meeting escalates" reads against that too; put it in the same issue as a question.
- The lane's "main answers wrong: 0" is by an oracle that counts roots strictly inside the arc. It does not judge by C5.

**The issue to file** (`scripts/work.py new … --kind issue`): `curve_face::cross` answers no meeting for a conic arc whose end stands within ε of a torus when the crossing lies just off the arc. Cite the two README passages, `span.rs`, and the row counts above with the lane's files. I did not design a fix.

**Point 2.**
- The past-the-floor figures are the lane's from its ellipse run (33–180 and 250–500 against a floor of 16 on ellipses; 13.9 on circles). The zero-difference figure is the lane's from this round.
- The reasoning about an understated bound is mine and matches the lane's caveat.
- I did not re-run either.

**Re-run or taken.** No cargo. My own: the edge cross-tabulation, the provenance search, and reading the README and `span.rs` on main. No scratch directory; `/home/user/cad` is untouched apart from `FETCH_HEAD`.
