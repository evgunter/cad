# Review of PR 11092, "the torus is claimed once"

Head `02878d0390d`, base `30b71e616c8`. The PR's branch has since moved to `584aedb6e36`, which I did not read.

## Verdict: NOT-MERGEABLE-AS-IS

The count is right, and it closes what it was built for. Two things stand in the way:
- It refuses everyday sound bodies at ε 1e-6 that main passes (finding 1, a small mend).
- The arc-loop reading that the brief put in this PR is untouched, and the design page says that it is gone (finding 2).

## Findings

**1. MAJOR, DEMONSTRATED, sure. A split ring is refused at ε 1e-6, and main passes it.**
A region of two faces is decided by the gap that they leave. The code meters that gap over the whole rim of *both* faces, seams counted twice (`torus_cover.rs`, `told`: `length = length + own`). So a slot reads as `slot·r/(2R)`, and not as its own width.

`Revolution::Partial(2π − slot/R)` at ε 1e-6, in mm:

| R, r | slot | main | head |
|---|---|---|---|
| 50, 1.5 | 0.2 and 0.5 | passes | `SeamRegionCoverUnresolved` |
| 50, 1.5 | 1.0 | passes | passes |
| 25, 1 | 0.2 and 0.5 | passes | `SeamRegionCoverUnresolved` |
| 300, 4 | 1.0 | passes | `SeamRegionCoverUnresolved` |
| 300, 4 | 2.0 | passes | passes |

- A Boolean reaches it too: a ring R 50, r 5 with a 0.1 mm saw cut passes on main (2.4666e-5 m³). At head it is `ResultInvalid { SeamRegionCoverUnresolved }`.
- A 0.5 mm slot is 50 bands wide, so the doc's "thin gap" does not describe it.
- At 1e-9 and 1.4e-12 all ten of these rings pass. The limit there is under a micron.
- The sphere's census has no such case, because it subtracts the area that the region's *boundary* claims.
- Where every member reads, the seams cancel in the sum. So metering over the region's boundary alone would give the slot its own width. That is reasoning; I did not build the mend.
- Rows to keep: `c4_split_ring_revolved` and `c4_split_ring_sawn` on my branch.

**2. MAJOR, DEMONSTRATED, sure. Claim 7 is false: a loop of arcs is still read for a side, and wrongly.**
- `boundary_material_sign_holding` still sends `Surface::Torus` to `torus_material_sign`. Check 6 compares that with the bit before it reaches the new `lane_side` exit.
- Body: one radian of the tube beyond x = 1.7 (R 1.5, r 0.5), a cylinder patch, two caps and one torus face of four arcs. With everything turned but the torus face's bit, it is the donut with a notch, a sound body.
- It is refused `CurvedSenseInverted`, on main and at head alike.
- The door answers **−0.3614 m³** on both, where the body holds 7.0408. So the closed-form *flux* reads the disc too. A mend at check 6 alone would leave a wrong volume.
- The brief's section "Added 10:20Z" puts this in this PR, with the notched donut as its row. There is no row, no tracker file on this head, and no word in the PR body.
- The PR's lone-face row passes because its loop is a spiric, which the closed form refuses.
- Probe: `c7_notched_donut_of_arcs`.

**3. MINOR, DEMONSTRATED, sure. The design page states what the code does not do, with no *Not yet*.** See question 12.

**4. MINOR, DEMONSTRATED, sure. The new row's body passes with ONE bit turned, and the row's proposed fix would not catch it.** See question 13.

**5. MINOR, BY-INSPECTION, sure. The widening of the words is a half-fix.**
- `classify_mass_props` (`validate.rs:4685`, `:4692`, `:4697`) still says "the faces of one sphere overlap", "whether the faces of one sphere overlap" and "two faces of one sphere meet".
- Those are the words for the same three errors where they arrive as a volume's refusal.

**6. MINOR, DEMONSTRATED, sure. Three guarantees are unpinned.**
- I ran ten mutants of `torus_cover.rs` against its six unit rows. Seven went red. Green were: the sense ignored in `torus_region_cover`, `Unresolved` read as `Once` at the last round, and the length taken from the last face alone.
- The sense mutant matters. In both arms of the PR's `claimed_once` the torus bits are *true*, because `turned` reverts and then flips back. So by inspection its rows do not reach the false arm. A groove (a block less a donut) does: the mutant refuses it, though it is sound. Row to keep: `c1c_groove`.
- By inspection, no row covers `SeamRegionSensesDisagree` for a torus at the door, or `SeamRegionCoverUnresolved` on a torus body.

**7. MINOR, DEMONSTRATED at `told` only, likely. The torus's count can answer only `Once` or `n`.**
- The proof starts from "the bits under which the members overlap nowhere". Faces that wrap the torus twice have none.
- For 5, 6 and 8 equal faces whose claims sum to 2W, `told` answers `Once`. Four give undecided.
- The sphere's census counts whole surfaces and would say 2. I know no door that builds such a body, and did not look for another check that would see it.
- Subtracting the boundary's claim, as the sphere does, would answer this and finding 1 together.

**8. NOTE, DEMONSTRATED, sure. The PR's own rows are red at the frozen head, for a cause on main.**
- Red in `sweep::all` at ε 1e-9: `a_lone_torus_face_turned…` (116 s), `a_cut_donut…` (1080 s, against 84 s in `nextest.toml`), and `a_hollowed_ends_sphere_face…`. I stopped `a_drilled_donut…` after about 20 minutes. The other 31 of 35 pass.
- All three panic at `k_stats.rs:4301`, "a held value differs from the one derived again".
- The cause: `Kept::get` (`topo/src/kept_reading.rs`) compares two `Debug` texts. One holds `proved_again: OnceLock(())` and the other `OnceLock(<uninit>)`, a memo in `locus_certificate.rs:108`.
- The comparison came with PR 10503, after the PR's own measurements. The base panics the same way on a donut united with a box. It is test-only.
- Without that pin the same Booleans take well under a second to a few seconds. So the slow-set timings, and perhaps the slow-set entry, should be taken again once it is mended.

**9. NOTE, BY-INSPECTION, sure. Stale docs beside the change.**
- `census_finding` (`validate.rs:8465`) says that the census parses no loop and that its one refusal is an untiled count. Both are false for a torus.
- `validate.rs:9917` says that check 6 reads a torus by its Green form's sign. Line 9963 says that no loop of a torus's face encodes a side.
- `seam_refusals`' numbered rules do not mention the torus arm.

## Claims

1. **The count: held.** On paper, agreeing bits and opposite half-edges make the number of claims constant across a shared edge, so it is `k` or `k + 1` everywhere, and turning gives `n − k`. A hole, a self-used edge and a winding loop change nothing. Drawn at random, true against turned (each turned piece refused as over-claimed, each true one passing):
   - cut by planes: 166 pieces at 1e-9, 285 at 1e-6, 7 at 1.4e-12;
   - cut by rods and tilted planes: 30 pieces at 1e-9.
   - Regions had 2 to 6 faces. Where no cut took, the whole donut turned is refused by `CurvedSenseInverted`. The premise fails only as in finding 7.
2. **Bits that disagree: held.** On a cut, a drilled, a part and a whole donut, one bit turned gives `LaminaWedge` (check 4) at the gate and `SeamRegionSensesDisagree` at the door. Main's door answered −2.899 for the cut one.
3. **Area up to whole tori: held** on what I ran: bands that wind, patches, rings 400 m off, R from 1 mm to 300 m, three arcs round the tube. A face of exactly the whole torus reads as nothing and is left out. It shares no edge, so it never counts.
4. **A thin face is left out: held. "The others settle it" at `d = 2`: falsified** by finding 1. A thin complement is handled as a thin face is (either sign of remainder, pinned by the unit row).
5. **Mean width: falsified** by the same body. Shallow cuts of a 100 mm ring (0.01 to 1 mm) at 1e-6 gave no other false refusal.
6. **The door asks the same: held** on every body here. `mass_properties_one_point` (test-only) passes `lane: None` to the census while its faces use the lane, so by inspection a turned torus pair is not refused there. The structural doors have no lane and refuse a spiric face anyway.
7. **Falsified**, finding 2. Only `validate.rs:10061` still asks the closed form for a torus's side; `props.rs:7301` now asks for spheres alone.
8. **A region of one face: held as the brief says.** The PR body does not say what a turned notched donut gives, and it is wrong today.
9. **The sphere: held.** `sphere_region_cover` is untouched. Of its 22 sweep rows 17 pass, and 5 passed my 40 s limit (not settled, probably the pin of finding 8). It is not one census: two functions with two proofs, and the torus's lacks the boundary term.
10. **The words: in part.** Finding 5. For a split ring, "whether the faces … overlap cannot be decided" sends the user after an overlap that is not there. The recourse, a finer tolerance, does work.

## The three questions

**11. A census that the lane refuses.**
- I could not build one where every member is read by the closed form. Arc edges are harmonic, and check 8 asks for the stored pcurves.
- With the torus census switched off, a turned pair of arc faces gives `CurvedSenseInverted` for each face at the gate, and the door answers minus the volume. So today the bits are still read, and only the refusal goes unsaid.
- The comment at `validate.rs:9964` ("check 7 reports it") is false for such faces, since check 7 reads them in closed form.
- **Once finding 2 is mended, this becomes a silent pass.** Check 6 should then refuse where the census errs and some member takes the closed form. `SeamRegionCoverUnresolved` fits. The door's `Err(_) => continue` needs the same.

**12. The README paragraph.** It leaves the sphere's text alone. But it does decide something, and it is ahead of the code:
- *New decisions:* a torus face whose side is not read is not refused (the row had that open), and the sphere's rule now binds the torus. I think both right. "Nothing decided there moves" is true of the old text only, so the PR body should name these two as additions, for the orchestrator to judge whether they wait for Ev.
- *Not what the code does:* "No loop of a torus's face says its side", against finding 2.
- *Missing marks:* `CLAUDE.md` asks for *Not yet* with a tracker link beside the rule. Two are owed: the arc loops, and the two regions that share no edge.
- *A mismatch:* "the rule is the sphere's", but the sphere's text subtracts the boundary's claim and this count does not.

**13. What it closes and what it leaves** (ε 1e-9 unless said; volumes in m³):

| body | truth | main | head |
|---|---|---|---|
| donut less x > 0.5, turned | 4.503 | passes, 10.301 | over, 2 |
| donut drilled by a round rod, turned | 7.332 | passes, 7.472 | over, 2 |
| donut through a wall, turned | 54.77 | `NegativeVolume` | over, 2, both regions |
| block round half a donut, turned | 44.31 | `NegativeVolume` | over, 2 |
| part ring, or a ring of three arcs, turned | – | `CurvedSenseInverted` | the same, and over, 2 or 3 |
| notched donut (**sound**) | 7.041 | refused, door −0.361 | **the same** |
| split ring at 1e-6 (**sound**) | – | passes | **refused** |
| hexagon plate and donut, both bits turned | 28.827 | passes, 14.023 | **the same** |
| hexagon plate and donut, ONE bit turned | 28.827 | passes, 21.425 | **the same** |

- The class left open is everyday in its *sound* form. A plain `union` of a prism and a donut gives it wherever the donut bulges out in two places through one half of its tube. I know no Boolean that produces the *wrong* form.
- The one-bit case, which the row says "was not tried", passes. The turned face is the rest of the torus and lies over the second bulge.
- The row's idea is that faces with their material on the *same side* cannot claim more than the whole. Here the bits differ, and the claims sum to `W − a + b`, which need not exceed W. So no sum of areas settles it; it needs a point read against both faces.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. The two that matter most are first.

- **Q1, sure.** `sphere_region_cover` and `torus_region_cover` play nearly the same role with different arithmetic, and the doc says "It is the sphere's count". The part left out is the one that costs findings 1 and 7.
- **Q2/Q4, sure.** Check 6 now argues in three places that a torus loop encodes no side, while the call just above reads one. The `CurvedSenseInverted` doc says "a torus face *no closed form parses*", so the exception was seen and not named as a gap.
- **Q7, likely.** `ReadRegion { torus: bool, … }` has `loops`, `side` and `entered` each meaningful for one kind only, and two `if torus { … continue }` arms. An enum by surface kind would say it.
- **Q3, sure.** `claimed_once` asserts with `any`, so the drilled row's "no other check says a word" is not pinned. It is true in my run.
- **Q7, sure.** In `torus_cover_by_count`, `|| senses.len() < 2` is implied by the test before it.
- **Q5, likely.** The comment above the raw door in `claimed_once` says "covered twice" beside a `times` argument.
- **Q1, unsure.** `torus_region_cover` sums the areas for `run.stop`, and `told` sums them again.
- **Q2, sure.** Several rewrapped docs in `props/mod.rs` and `rotational.rs` run well past the file's line length.

## What I executed

- **PR rows** at opt 0: 35 rows of `sweep::all` (finding 8), and the 6 unit rows of `torus_cover` (green).
- **Probes** in `crates/sweep/review/torus_review.rs`, at opt-level 1, on branch `scalar/review-the-torus-is-claimed-once` (`98dde3f2556`, no trailers).
- **Local patches, not pushed:** the `Kept` pin made to print instead of panic, later switched off; a switch that skips the torus census, used for main's column; and the ten mutants.
- **Main's answers** for the split rings, the notched donut and the donut through a wall come from a build of the base. The rest come from the switch.
- **ε:** 1e-9 and 1e-6 throughout. At 1.4e-12: the split rings, the far and small rings, and 7 random pieces.

Not done: the fast sets, clippy and gates, `topo`'s own rows about seams and check 6, STEP import, a loop that winds both channels, and a drilled hole at 1e-6 (the Boolean refuses every one that I tried).

## Deviations

- *Silent:* the arc loops and the notched donut's row (finding 2). Worse than the brief, and unscheduled on this head.
- *Silent:* the brief preferred one census with two answers, or a reason why not. The doc gives a likeness and no reason.
- *Silent:* the brief asked to try whether the other faces settle a thin one, and to count the undecided. "633 censuses, none undecided" was taken at ε 1e-9, where finding 1 cannot show.
- *Disclosed:* two regions that share no edge. It has a row, which needs finding 4's correction.
- *Disclosed:* the drilled row not run again at 1e-6. Still owed.
