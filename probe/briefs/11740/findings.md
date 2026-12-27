# Review of PR 11740 at 741aab7b455 (merge base c9cb14a6a3f)

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. I found no false touch, no bound that is too small, and no certified leaf that a member contradicts. The fixes are two MINORs and the style lane's Q1.

## Findings

**MINOR 1. What a refusal tells the caller and what the record holds can part on the sliver bit.** DEMONSTRATED at `TouchMargin::decide` with hand-built margins, sure. I did not reach it from a document or a drawn rim.
- Case: the enclosure lies wholly inside the band (2ε to 3ε, terminal) and the sum is open and wide, or is no number.
- The caller gets `terminal_sliver: true`. The escalation on the record says `false`, because `asked` softens it when another reading it holds is not terminal.
- E6 reads the record, so by that rule such a leaf splits where main refuses it as a sliver. That costs leaves and is not unsound.
- `ask_of_several`'s `soften` exists so that the two agree, and this site doesn't use it.
- The doc on `decide` and the PR body say that what is refused is the enclosure's. That holds for the margin, but not for this bit.
- In all other pairs of outcomes the two agree.

**MINOR 2. Nothing holds "the margin a refusal quotes is the enclosure's".** DEMONSTRATED, sure.
- With the sum asked first, the two fixed rows and the bound's row stay green, and so does the drawn row at three seeds.
- The order changes which margin a refusal quotes, and no row reads that margin. An assertion on it in `two_distances_within_eps_...` would catch it.

**NOTE 3. A circle that is a torus's tube circle is not helped, and the PR doesn't say so.** DEMONSTRATED at the touch, sure.
- Fixture: a pipe of radius `r` and its elbow (ring 3), touching along the tube's circle, with `r = 1 ± h`.
- At ±1e-8 and ±1e-6 the touch stays open. The sum there is 5.41 m, since `upper` compares only with the coaxial circle and charges `√2·ρ` for the right-angle lean. At ±1e-10 the enclosure alone answers.
- The bound is true there but useless. "They cover a circle against ... a torus" should say coaxial or nearly so.
- `circle_torus::meridian_deviation` already bounds this pose.
- My text search of `work/boxfinish` found no row for this touch. I did not read every row. If none exists, it is owed one.

**NOTE 4. The witness limbs can still refuse what the sum has proved.** DEMONSTRATED on drawn rims, likely.
- Two distances that sum within ε prove both limbs, as the body says, but the limbs run first and read only their own enclosure.
- On rims off by a fraction of ε over wide boxes, 7 of 19 cone cases and 1 of 20 cylinder cases had the touch shown by the sum alone while one limb was undecided.
- Such an edge still refuses, one reading earlier. None of my documents met this.

**NOTE 5. A box can show a touch that its members leave open at `f64`.** DEMONSTRATED, sure on the fact, unsure that it matters.
- It appears at the band's edge on large parts. Example: rim radius 1000 m, true separation 0.990ε, box sum 1.0009e-9, member enclosure up to 1.0026e-9, so the member escalates.
- The certificate is true in every case (the separation is within ε). Only the member's own reading is looser.
- The drawn row allows 1% of slack and draws only at radius 1, so it does not show this.

## The claims

1. **`upper` is an upper bound: holds.**
   - I derived each arm. The turn of at most a right angle, the `√2` chord and the 1-Lipschitz step are right, and the `f64` constant for √2 rounds up. An opposed axis is the same circle.
   - A cone here is both nappes, and `|h|` reads the nearer one. The face reading takes one nappe. By inspection they differ only for circles within about ε of the apex.
   - 60,000 poses at `f64`: right-angle and opposed leans, through the apex, tube circles, radius 2e-8, offsets to 50 m, heights to 100 m, origin 1e4 m out. The worst shortfall is 6e-16 of the pose's scale, which is rounding.
   - Over boxes on six data at once: 19,980 at `Interval` and 400 at `Sym<Interval>`, 12 members each. Every member's distance and bound lay inside.
2. **The sum proves what the touch asks: holds.**
   - `touch_enclosure` divides by the signed divisor, so it reads true distances and not residuals. Units, senses and span match, and the sum covers the whole circle.
   - About 560 drawn rims over boxes, the first surface of each of the five kinds against a torus, with separations at 0.9 to 1.05ε. No box showed a touch whose member parts by more than ε.
3. **It never refutes: holds**, but for MINOR 1. If the enclosure is off zero, it answers and the sum is not asked. A contradiction needs one of two certified bounds to be wrong, and I saw none.
4. **Later readings: nothing wrong found.** They were reached in the drives below, and every certified leaf agreed with its members. I did not audit each later reading by itself.
5. **The document.** I drove six: the author's, a flare turned inward (tube 0.3), a flare on a cone, one on a half ball, two tori sharing a rim, and an inward flare on a cone.

| document | main | head, ±1e-9, 1e-7, 1e-6 | head, ±1e-5 |
|---|---|---|---|
| the author's | none in 4 leaves | 1 leaf each | 4 |
| inward | none in 4 | 1 each | 4 |
| on a cone | none in 4 (1e-7 only) | 1 each | 4 |
| on a half ball | none in 4 (1e-7 only) | 1 each | 8 |
| two tori | none in 4 (1e-7 only) | 1 each | 2 |
| inward on a cone | none in 4 (1e-7 only) | 1 each | 4 |

   - No leaf was refused at the head. At every certified leaf the two ends and the middle build at `f64` with the same counts, and their volumes run linearly to 5e-11.
   - The volume read at `Sym` came back as one number with pad 0, so I had no bracket to test against. I compared members with each other instead.
   - An inward flare of tube 0.5 on the unit rod refuses at `f64`, because its ring radius equals its tube radius. That is unrelated to this PR.
6. **Cost, in release** (single runs or medians of 5, on a shared machine):

| | main | head |
|---|---|---|
| block with one filleted edge, ±1e-6 | 0.45 s | 0.42 s |
| lantern's fillet, ±1e-11, ε 1e-9 | 459 s | 475 s |
| lantern's fillet, ±1e-11, ε 1.37e-12 | 199 s, refuses `TangentGapHullSup` | 487 s, builds |

   - The second bound costs nothing I can measure. The last line fills the gap in the body ("Main itself was not run again"): main does refuse there, and the head builds.
   - The unpinned row therefore does about 2.5 times the work at the least ε. It is already in the slow set.
7. **Mutants.**

| fault | result |
|---|---|
| sum as `max` | red in the fixed row, and in the drawn row at 1 of 3 seeds |
| lean's `√2` as 1 | red (bound's row) |
| offset left out | red (bound's row) |
| `from_radius` as the residual | red (bound's row) |
| plane's swing out; sphere's offset out; cone's `|h|` as `h` | red (bound's row) |
| sum's off-zero verdict taken as an answer | red in the drawn row alone, 3 of 3 seeds |
| **sum asked first** | **survives** (MINOR 2) |

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 only for the files named here. **The two that matter most are marked.**

- **[most] Q1, sure. The lemma, its constant and its data are already in `curve_face/circle_torus.rs`.** `coaxial`'s doc states `δ = offset + √2·tilt` with the same argument in nearly the same words, and codes it. `Axes { tilt, h0, offset }` and `axes()` are this module's `swing` and `placed`. `strays` is a second copy, and neither names the other.
- **[most] Q1, sure. `from_radius` is a second spelling of `geom_core::radius_gap`**, a norm less a radius as a difference of squares over the sum, kept for the same zero form. The program's own row `a-measured-norm-less-a-stored-radius-...` calls that "the one home of the gap". With `radius_gap` in its place, the bound's row and the two fixed touch rows pass (I did not run the drawn row).
- **Q1, likely.** `within_band::closed_form_lies` already reads a coaxial circle against each of these kinds, and the witness limbs run it just before. The touch then derives the same distances again.
- **Q4, sure. Docs left at the old premise.** `NurbsLane::tangent_touch` and `CertCheck::TangentHull` (`certify.rs`), and `span_witness` (`topo/src/boolean/contact_verify.rs`), still describe the touch as one certified enclosure or one signed reading.
- **Q5, likely.** `TouchMargin` is now two unlike things: a bare enclosure at a point, and two bounds with a rule about which may refute. `apart: Option<T>` is public and unsigned, and only its doc says that it may not refute.
- **Q7, likely.** `apart` is computed whenever the touch is built, also where the enclosure answers. The array of `&dyn Fn` rungs is the only one of its kind in the crates. `Separation` wraps `Sign` only so that `carries` is true.
- **Q3, likely.** The drawn row's 1e-2 slack is far wider than rounding at radius 1, so a bound short by under 1% passes it. The bound's row covers that at `f64`, and nothing covers it over a box.
- **Q3, unsure.** The drawn row uses only a cylinder and a torus, coaxial, at the origin, with no lean or offset. The other kinds are held only by the `f64` row.
- **Q2, unsure.** `decide`'s doc and the field docs on `apart` say the same thing twice.
- **Q6.** The filed row on second-order readings is a proper follow-up. NOTE 3 has none that I found.

## What I ran and what I only read

- **Ran:** the geom-brep probes and mutants (one unit-test binary, opt 1), and the editor-core probes in release at the head and the merge base. `work.py lint` passes at the head.
- **Only read:** `ladder.rs`, `k_stats.rs`, `touch_enclosure`, `within_band.rs`, `certify.rs` and `contact_verify.rs` around the callers, ERROR-DESIGN E1, E6 and E12, and the three rows.
- **Not run:**
  - ±1e-4 and wider, and main at ±1e-5 (long drives);
  - main at ±1e-9 and ±1e-6 for the last four documents;
  - my probes at other ε, but for the lantern;
  - whole suites, sweep's test binary, and the any-first mutant script.

Nothing was pushed, and nothing was posted on GitHub. The probes are committed at `fdc4cb4b983` in the worktree `/home/user/rv-11740` (detached, never to be merged): `crates/geom-brep/src/rv11740.rs`, mutants by `RV_MUT` in `circle_distance.rs` and `edge_nurbs.rs`, and `crates/editor-core/tests/rv_probe/mod.rs`. `/home/user/rv-11740-base` holds the same editor-core probe, uncommitted.

# Decisions of the orchestrator (2026-12-27 02:03Z)

A careful review. APPROVE-WITH-FIXES stands. There is no second review: I read the delta.

**Take now, in PR 11740**

- **MINOR 1.** The caller and the record must agree on whether a refusal is final. Use what `ask_of_several` uses (`soften`), and not a second way of it. A unit row with the reviewer's case: enclosure wholly in the band and final, sum open and wide; and the same with a sum that is no number.
- **MINOR 2.** The assertion on the quoted margin. The mutant "sum asked first" is red.
- **NOTE 3, the words.** The doc and the body say what the bound covers: a torus's coaxial circle, or one nearly so, and not its tube circle.
- **NOTE 5.** One sentence in the body: at the band's edge on a large part the box can show a touch that a member at `f64` leaves open, and the certificate is true. Give the reviewer's example.
- **Style Q1, first.** The lemma has one home. `curve_face/circle_torus.rs` and `circle_distance.rs` take the tilt, the offset, the height and `offset + √2·tilt` from one function. Which of the two modules holds it is yours; the other calls it.
- **Style Q1, second.** `from_radius` goes, `geom_core::radius_gap` takes its place. Run the drawn row too, which the reviewer did not.
- **Q4.** The three docs at the old premise (`NurbsLane::tangent_touch`, `CertCheck::TangentHull`, `span_witness`). Search for others by the shape "one certified enclosure" / "one signed reading".
- **Q5, in part.** `apart` is not public as a bare number that may not refute: a private field with one constructor, or a type whose name says that it only proves. Whichever is less code.
- **Q3.** The drawn row's slack comes down to what rounding at radius 1 needs. It also draws a small lean and offset, and at least one other kind over a box (a cone or a ball). If that takes the row over 0.25 s, it goes to the slow set.
- **Q2.** Said once.
- The body: the table of six documents; the cost lines, with main's refusal at the least ε; the doubled footer out. The P2 row on second-order readings: its two forms corrected, as told before.

**File rows for**

- **NOTE 3, the pose: a pipe and its elbow, whose radius moves.** A round pipe that runs into a bend is an ordinary part, and its touch stays open at ±1e-8. Drive the document first, main and head, at ±1e-6 and ±1e-4, made as a user makes it (a sweep, or an extrusion and a revolve joined). If it refuses at every width it is P1, M, and your next unit; `circle_torus::meridian_deviation` bounds the pose already. If it certifies by another road, say which, and the row is P3.
- **NOTE 4 with the likely Q1 (`within_band::closed_form_lies`).** The witness limbs and the touch derive the same two distances, each for itself, and the limbs can refuse what the sum has proved. One reading of the two distances that both use would answer both. P3, M, unless the pipe's drive stops there.

**Leave**: Q7 (`apart` made whether or not it is needed: no cost that can be measured; the `dyn Fn` rungs; `Separation`).

**How it lands**: merge main first (PR 11677 changed the margin doors at e89bcab3980: `Margin::less` never final, `less_unsettled` gone), compile the tests of geom-brep, topo and editor-core, run the unit's own rows at three ε and geom-brep's fast set, then the sha and the body to me.
