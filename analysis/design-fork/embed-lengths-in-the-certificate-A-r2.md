## For Ev

My recommendation has changed in one substantive way. A curvature's sign alone does not prove what the certificate claims beside a tangent contact. It also needs one distance, which bounds how deep the conceded crossing can be. The rest of the earlier For Ev stands, except for the replacements below.

**Headline, replace with:**
> **Recommendation: the embedding certificate multiplies no rate by any length.** Each reading it rests on is one of two kinds:
> - a sign, read off an enclosure;
> - a distance in metres that it concedes, decided at the band's zero (ε).
>
> A fact tier 3 has already decided (an end, a tie) is read from tier 3, never decided again. Beside a tangent contact this means two readings over each cell: the sign of the relative curvature, and the depth of the crossing the first order leaves, ≤ ε. (likely)

**§1, Final state, replace with:**
> Over a cell holding a tangent contact the certificate reads two things:
> - The sign of the relative curvature.
> - The depth of the crossing the first order leaves: (the face's rate across the contact)² ÷ (2 × the least relative curvature over the cell), decided within ε. This is a distance in metres, and no length of the faces enters it.
>
> Where it is not within ε, the cell splits. Where the curvature's sign does not read at the contact itself, the contact refuses by name.

**§2 (the tie), replace "What the arm is evidence of" and "Final state" with:**
> **What the arm does today.**
> - The question checks that the two tied sides leave along one ray to within ε at the arm ("level"). It also checks that they bend apart past the band at the same arm.
> - Together these hold the conceded crossing at a tie to ε/(4K), and the arm cancels from that bound.
> - Tier 3 alone holds less: it keeps a tie whose first-order angle is anywhere inside the band. That allows a crossing up to K·ε/4 (2.5ε) deep.
>
> **Final state.**
> - The tie is read with the same two readings as an edge: signs, and the depth (slope difference)² ÷ (2 × least bend difference), within ε. The arm goes.
> - Separately, tier 3 should refuse a tie whose first-order angle lies inside the band. Tier 3 already refuses that at an edge's end. It is a tier 3 consistency fix and is not needed for the certificate to be sound.

**§3, the cusp bullet, replace with:**
> - The cusp site decides nothing that certifies. It fires only on a shared edge tier 3 left unclassed, and only chooses the name of a refusal. It should read the sign of the two normals' sum, with no reach.

**Add, as "How deep can a conceded crossing be?" (your question on PR 8059):**

| place | main today | recommended |
|---|---|---|
| an edge's end, at tier 3's stations | ≤ ε + ε/(4K) | ≤ 2ε |
| an edge's end, between those stations | **not bounded** | ≤ 2ε |
| a tied vertex | ≤ ε + ε/(4K) (held by the question's arm reading) | ≤ 2ε |
| a lens's node | ≤ ε | ≤ ε |

In each row, one ε is the stored edge's own distance off the other face's carrier.

> On PR 8059 you were told "at most ε". That is about right at tier 3's stations. Between them, main proves no bound at all. Tier 3 decides that the faces' angle is zero only at its stations, and the certificate does not read the angle over its cells. This was already noted on the open row about a wedge end being legal by its stations, and judged implausible to reach, not shown unreachable.
>
> The recommendation closes it by having the certificate read that angle over every cell. The ≤ 2ε could be tightened to ≤ ε by deciding the two parts together, at the cost of refusing stored edges whose own error is already near ε.

**Ratified text: replace the second-order sentence with:**
> "the angle between them is zero and the parting is read one order up: over a cell, their relative curvature across the contact is decided one sign, as the first order decides each face's side, and the crossing the first order leaves there, its rate squared over twice the least relative curvature, is decided within ε, a distance the proof concedes. A cell holding such a contact is read by that reading and never cut down to the walk's floor; where the relative curvature at the contact itself is not decided one sign it refuses at once as ambiguous, naming the contact, its recourse the relative curvature's reciprocal ([tolerance.epsilon])."

**Ratified text: the added sentence of principle, replace with:**
> "Each reading it stands on is a sign read off its enclosure or a distance in metres it concedes, decided within ε, beside what the cells share; no rate in it is multiplied by a length, and what tier 3 decided there it reads and does not decide again."

**Confidence:**
- Sign alone is insufficient beside a tangent contact: sure.
- The depth reading closes the gap between stations: likely.
- The numbers in the table: sure at the stations and at the lens; likely between stations.

## For the orchestrator

**1. The tie's `level`: B's account is true of the code, and I MOVE to it in part.**
- `tied_vertex::tied` keeps a pair as a tie unless sine × arm is decided Positive (≥ K·ε). So a first-order angle inside the band is kept. `read_tie` decides only the sagitta, below and above the arm.
- `level` is `is_zero(slope difference × arm)`, which is ≤ ε (`Band.zero`). With the sagitta ≥ K·ε at the same arm, the depth is ≤ ε/(4K). That is the "within ε/(4K)" in `tied_parted`'s doc.
- My "tier 3 already carries it" was wrong. Tier 3 alone carries K·ε/4.
- C's account does not hold: `tied_parted`'s doc says the side on ψ "is not checked to be the tie's edge, and need not be". `level` reads the presented sides' slopes, whichever they are. Matching by key is harmless but replaces nothing.
- **Final state:** a depth distance in the certificate (item 3), with no arm. Tier 3 refuses an in-band first-order tie for consistency with `read_dihedral`, where an end's first order must read Zero at the folded arm and an in-band one is the Sliver escalation. That refusal is a separate row and not load-bearing.
- B's "the tie change moves no body today" is wrong. `tied_side`'s doc names the boss over a hole (`a_closed_conic_in_the_partners_face::a_boss_over_a_hole_by_pose`) as reaching a side through a tied vertex. B conflated this with the empty-tie-list refusal, which no body reaches.

**2. The numbers, with their code.**
- **At an end:**
  - `read_dihedral` classifies Smooth only where sin θ × r is decided Zero (≤ ε), with r = `folded_lever_arm`.
  - `tangent_second_order` decides |κ_rel| × r²/2 ≥ K·ε at the same `folded_lever_arm`.
  - So the first-order part is ≤ ε/(4K), and r cancels.
  - e0 is the zero side on ψ, `side_on` → `is_zero`, ≤ ε.
  - All of this is at stations only (`interior_stations`).
- **At a tie:** as in item 1.
- **At a lens:** `pencil` decides R ÷ r Zero over each presentation's whole image, which bounds the depth ≤ ε over the cell.
- **Defect, to file whatever this fork decides:** the certificate's conceded depth at an end is unbounded off tier 3's stations. It is already recorded as the 2026-12-04 note on `work/select/a-wedge-end-is-legal-by-its-stations-not-certified-along-the-edge.md` (PR 8142 review). It should be its own EMBED row, because the fix I propose is the certificate's, not tier 3's walk. Ev was told "< ε" on PR 8059 without that caveat.

**3. What bounds the depth over a cell: MOVE.** My first report claimed tier 3's fact bounds it. It does not, for two reasons:
- (a) Tier 3 reads stations, not cells.
- (b) Even with tier 3 certified along the whole edge, the crossing can sit up to about r/K from the edge (w* = 2·e1/κ). So what matters is the least κ over the cell. A sign gives κ > 0 and no more.

So the proof is incomplete without a bound of the form e1_max² ÷ (2·κ_min) over the cell. The rest:
- It is length-free, a distance.
- e1 is the face's rate across its zero, which `curving` does not read today and `departing` already computes the form of.
- It is owned by the certificate. It is the slack of its own Taylor proof, like the pencil's R, `side_on` and `on_vertex`.
- It decides something tier 3 never decided (a per-cell depth). It is not a re-decision of tier 3's legality of the end.
- A and C each set this distance aside in round 1. I now recommend it.
- At a lens, tier 3 holds no fact, and R within ε over the cell already serves as this bound. No change is needed there beyond the sign.

**4. The cusp: B is true of the code; MOVE.** `first_order` calls `cusp` only where `classes.iter().all(|(_, class)| class.is_none())`, and it returns `Outcome::Cusp`, a refusal the sweep types `SecondOrder`. So there is no end class to read. Final state: decide the sign of |nx + ny| at `Band::enclosure_sign`, with no `ball.reach()`.

**5. Refusing at once: HOLD on keeping it in the question, and amend its trigger.**
- What the question does today:
  - `curves_off` false → `EndRead::Undecided` → split unless stuck.
  - At once only on `Never` or stuck.
  - The pencil refuses at once (`Unread`) when the pair stays unparted and the cell is no wider than √(2ε/κ).
- So the DESIGN trigger, "curvatures not decided apart", is not what the edge arm does. On that, C's correction is right.
- When the sign never resolves (κ_rel crosses zero on the contact, as on the stations row's elbow arc, or at a lens), cells split to budget.
- **Final state:** read κ_rel at a point of the contact inside the cell. If that does not read one sign, refuse at once by name. Otherwise split.
- B's "fold into tier 3" leaves the lens and the gaps between stations with no refusing reader.
- The recourse stays the question's and keeps `[tolerance.epsilon]`'s tangency lever.

**6. The principle sentence is owed.** It must cover both kinds of reading (signs, and conceded distances at ε) and say tier 3's facts are read, not re-decided. Without the second kind it would wrongly rule out `on_vertex`, `side_on`, the pencil's R and the new depth reading. My text is in For Ev above.

**Moved / held:** moved on items 1, 3 and 4; held on items 5 (amended) and 6. Nothing was built or run.
