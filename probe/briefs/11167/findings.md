# Review of PR 11167 at 3877f5d207 (diff against 3540e9595c)

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. I could not make it place a ring wrongly, refuse what 11156 builds, or build another body. The fixes are M1 (a missing row) and M2 (the sibling and its row). The stale text under Style is worth taking in the same pass.

## What the hunt shows

`f64`, default ε, 11156's head against this head, whole chains, compared operation by operation. 136,520 operations were answered on both heads. A further 7,228 ran only on this head, because the base run hit my timeout, so they are not compared.

| outcome | operations |
|---|---|
| same line on both | 135,133 |
| built there, refused here | 0 |
| both build, another body | 0 |
| both build one body, `uncut` faces there and none here | 1,116 |
| `RingUnplaced` there, built here | 252 |
| `RingUnplaced` there, another refusal here | 19 |

- Families: `plate`, `round` (discs and arcs), `wedge`, `comb`, `nest`, and a new `inset`: frames whose corners stand inside the sides of the hole round them.
- For `plate`, `round` and `inset` I also checked V(A∪B) = V(A∩B) + V(A∖B) + V(B∖A) wherever all four built. No failures (2,720 checks in the largest set).
- `inset` naming (counts of `uncut`, `substituted`, `discards`) agrees between two union orders at every pair of equal bodies here (2,307 pairs). On 11156's head 9 of 970 pairs in one of those sets differ.
- The 19: 14 become "lies in no corner of the dropped face", 4 `CarryRefused`, 1 `ResultInvalid`. I drew 5 of the 14 documents in 60 orders each, and all 300 refuse alike, so they no longer depend on how the operand is written.

## By claim

1. **Not falsified. Its loudness is false; see N1.** Frame corners jittered by up to 3e-10, 1e-9, 3e-9 and 1e-8 gave no wrong naming and no new refusal. Above the band the operations escalate earlier, in containment.
2. **Holds**, by reading and by the hunt. `end_at` reads records and `holds`, and neither loses a vertex to a `mef` or `mekr`. For runs that are not `across`, the touch loop already calls `end_at` on every end first, so the order of errors does not move either.
3. **Not falsified.** I never saw a disagreement in a real Boolean; only the unit row reaches one.
4. **Holds as far as I reached.** Three wedge lumps over a box of one wedge's place, ±1e-6 and ±1e-2 (doc 0 was cut off by a timeout). Where the box builds with nothing open, the record is like all four members', except in N3. No box I drew left a middle open, so the straddle case is by reading only.
5. **`f64`: holds** (1,116 fallback operations, same bodies). **Box: by inspection.** An abort splices its run live, and `drive.rs` refuses a leaf with an escalation on its record.
6. **Holds**, the table above.
7. **Partly; see M1.**

## MINOR

**M1. No row reads a ring's own edges.** DEMONSTRATED, sure. With the ring's own middles left out (`noown`), all three unit rows and all four sweep rows pass. The code is live and matters: in 60 `inset` documents, 6 operations then refuse and 33 fall back to `uncut`. All five drawn-from documents in the rows are lone vertices. A frame with its corners inside the sides of another's hole, on a plate, is a witness.

**M2. The sibling reader has the same gap and an open row, and the PR names neither.** The row is `work/tang/a-chorded-ring-on-the-run-at-every-vertex-has-no-homing-reading.md`. It says `chord_join::ring_side` reads vertices only, and its Candidate is "Read a chord edge's midpoint after the vertices", which this PR builds privately in `fate.rs`. The body reports no sweep (implementer-discipline §5). The gap and the row: sure, by inspection. The row also says no body has been built that reaches it. `inset` gives `RingHomingAmbiguous` on 2,790 operations, the same number on both heads. I did not check which of the row's shapes they are, so treat `inset/0` as a candidate witness (likely).

## NOTE

**N1. A ring put on the wrong piece is not always loud.** DEMONSTRATED with a mutant that flips the answer; the shipped code never did this.
- A lone vertex is loud: 11 of 11 in wedges and plates refuse "two ends lie in different pieces".
- In `inset`, 17 operations refuse and 35 build the right body with other `substituted` and `discards` counts and no error.
- So the premise carries the whole weight. `rehome`'s "never a wrong home" is true only under it.

**N2. On the fallback, a middle in band now leaves an escalation on the record.** BY-INSPECTION, unsure. Before, a ring with every vertex on the boundary passed silently, the face stayed uncut, and a leaf could certify. With a middle in band over the whole box, `Open` still leaves the face uncut, but no split clears the escalation. Very narrow, and I have no pose.

**N3. Not this PR's: a box whose record no member shares, with nothing open.** DEMONSTRATED, and the same on 11156's head. Lump 164 with its fourth wedge slid ±1e-2: the first difference is `LinkRead::Arc` against `LinkRead::Wedge`, six cases of six.

**N4. The body undersells the fallback.** It says the fallback "builds as it did". Bodies do, but naming changes from `uncut` to `substituted` in 1,116 of my operations. That is an improvement and no row pins it. `work/honejoin/a-fallback-cut-refuses-beside-a-ring-a-seam-or-a-pinch.md` cites `RingUnplaced` for `pinch − B`; I did not check whether that still holds.

## Mutants

| mutant | 3 unit rows | 4 sweep rows |
|---|---|---|
| first middle that decides, no agreement | red | green |
| chords already drawn handed over | green | red (4 of 4) |
| no owed chords | red | red (4 of 4) |
| ring's own edges left out | **green** | **green** |
| every owed chord asked, wherever it ends | red | green |
| answer flipped | red | not run |

The four sweep rows are listed in `.config/nextest.toml`'s `default-filter` exclusion, so in the default set nothing catches "chords already drawn". The four take 0.9 s together here.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q7, Q8. **The first two matter most.**

- **Q1, sure.** "Which side is this ring on, when its vertices say nothing" now has a private answer in `fate::rehome`, and `chord_join` still refuses. `loop_side.rs` calls itself the one home for reading a loop's side, and it knows only vertices. Same class: `path_ring_side`.
- **Q4, sure.** Text the change made stale:
  - `Limit::RingUnplaced.what()`, "is placed at none of its vertices": edges are asked too, and two that disagree also land here. Users see this, and `UncutFace::what` copies it.
  - `Limit`'s doc: a reading in band is `Escalated` and "none of those is one", against `CutError::Open(Limit, BooleanError)`.
  - `fallback_fates`' `# Errors`, which lists "a reading in band" as refused as it is; an `Open` one is not.
  - `cut`'s `# Errors`, "a ring of a divided face no vertex of which is clear of the chord".
- **Q1, sure.** `fate::middle` is `EdgeCurve::mid_point` (`geom-brep/src/certify.rs`), which `leaving` in the same file already calls. `chord_join::edge_midpoints` is a third spelling.
- **Q7, likely.** The two stages treat an undecided reading differently. A vertex in band refuses the whole Boolean, even on the fallback, and never asks the middles; a middle in band is `Open`. The vertex half is as on main, but the two now sit side by side.
- **Q7, unsure.** `Open` carries a `Limit` that only the fallback reads and an error that only the section path reads.
- **Q7, unsure.** Would another order need no question? Drawing first the chords that end at lone touches would consume most lone vertices, but `inset` shows completed rings with every vertex on the boundary, so edges must be read anyway. The representation looks right to me.
- **Q2, likely.** `rehome`'s doc is now longer than the logic it defends, and states the no-crossing premise that `chord_join::paths_rung` already homes.
- **Q8, likely.** `cut` is now about 400 lines in four phases, and `Run` exists to carry seven locals from one loop to the next.

## Ran, and only read

- **Ran:** the hunt; the box probe; six mutants; the PR's unit rows from topo's lib test binary; its four sweep rows linked alone.
- **Only read:** `climb_agreeing`, `in_band`, the callers in `ops.rs`, the driver's use of escalations.
- **Not run:** any whole suite, any other ε, `Open` in a real Boolean, sweep's `all`, topo's `tests/all`.
- **Not read in full:** ERROR-DESIGN's E6 (searched only) and `point_in_face`'s walk.

Probes are on `review/fate-cut` (`probe/review-11167/README.md`). With no switch set, that tree gives the head's output on `inset 0 60`. Nothing was posted on GitHub.

(Corrected by the reviewer at 18:30Z: 33, not 38, fall back under `noown`. How to run `inset` again: `probe/review-11167/README.md` on `review/fate-cut`.)
