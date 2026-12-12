## For Ev

**Recommendation.** The ten sites are not badly posed. The admission floor is stated at the wrong length. Correct the floor and no site holds anything.

1. **State the floor at the box's diagonal, not its half-edge** (sure), **with 32 unit roundoffs instead of 16** (unsure between the two counts). The least admitted ε at K = 10 goes from 2.0e-13 m to 1.4e-12 m (6.8e-13 m if the count stays 16). Nothing is added to any reading.
2. **A surface whose stored lengths are longer than the run can resolve is refused where the box is asked** (likely). The alternative, when a model needs it, is to hold such a surface about a point of the piece it serves, as a conic already is.

**Terms.**
- *u*: the unit roundoff, 2⁻⁵³ ≈ 1.1e-16, the relative error of one `f64` operation.
- *Box*: every coordinate within ±1,000 m. *Diagonal* D = 3,464 m: the farthest apart two points of the box can be.
- *Band*: two things are "the same" within ε and "apart" beyond Kε; in between the kernel refuses. *Headroom*: (K−1)ε, the width of that zone. A rounding error smaller than it cannot turn "same" into "apart".
- *Admission floor*: the rounding the headroom is promised to cover. A run is admitted only if headroom ≥ floor. Today it is 16·u·1,000 m = 1.78e-12 m.
- *Reading*: the formula a decision evaluates. *Charge*: a rounding allowance a site adds to its own band (what your principle removes).
- *Rounding reach*: the admission rule read as a length, headroom / (count·u), the longest length whose rounding still fits the headroom.
- *Interval scalar*: the kernel's scalar that carries a rigorous enclosure of rounding.

**The premise, corrected.**
- **These readings are well conditioned.** The sphere–torus gap is a distance: it moves no more than its inputs do. Its error is not amplification. It is the spacing of `f64` numbers at the size of the lengths involved: near 3,300 m consecutive values are 4.5e-13 m apart, and each operation rounds by up to half that.
- **No re-posing at `f64` removes it.** The shortest reading there is (the distance between two points, less a radius) already costs 3.5 u·D to first order. The floor as written allows 4.6 u·D. A reading that first splits the difference along and across an axis, as these sites must, counts 9 to 14.
- **So the error is the floor's.** "Sixteen roundings of in-box coordinates" multiplies by the bound on one coordinate (1,000 m). A reading is formed from the difference of two points (up to 3,464 m).
- **Provenance.** The principle is in your words (PR 6329). The floor's number is agent text: the 16 was written on 2026-10-20 for a per-site charge of "16·u × the site's own size", and was reused × 1,000 m when the admission rule was built. You approved the floor's sentence in passing on PR 6380 ("i don't remember what the 'floor' is…"). No test measures it.
- **One figure given to me is off by two.** Main's charge is 16·u × the site's size: 3.5 floors at the diagonal, not 1.7, and about 7 floors at the demonstrated pose. At the four sites I checked that is above the lane's worst-case bound, so main is not short there. Main's charge at a diagonal-sized reading is the corrected floor at count 16.

**Worked example.** The demonstrated pose: a small torus near one corner, a sphere of radius 3,288.8 m centred at the opposite corner.
- At ε = 2e-13 m the headroom is 1.8e-12 m, four steps of the `f64` grid at that size. The reading makes about eleven roundings of up to half a step each. The reviewer found it off by 1.2 to 1.3 floors.
- With the corrected floor the least ε is 1.4e-12 m and the headroom 1.2e-11 m, 27 steps. A rigorous enclosure of this reading's rounding comes to 19 u·D against a floor of 32 u·D.

**Decision 1, as final states.**
- **A (recommended): floor = count·u·diagonal; every site bare.**
- True of every reading that is sums, products and square roots of lengths no longer than D and of pure numbers no larger than 1, with nothing that can vanish divided by.
- Still possible: a reading with more than `count` roundings at the diagonal. See "how a site is known" below.
- Count 16 holds the lane's first-order counts (at most 14) with little to spare, and not the rigorous 19.
- Count 32 holds both. It costs the 1e-12 test row, which falls just below the new least ε and moves up to it.
- I lean 32: lengths under 1e-12 m have no use, and a promise with no room is how this was found. Reversible: one constant.
- **B: floor unchanged; a reading across the box is taken in double-double** (two `f64`s carrying about 32 digits).
- It makes ε = 2e-13 m honest.
- It needs a per-site judgement of which readings qualify, the judgement that just failed, and a second arithmetic at ten sites and every later one.
- It buys only ε between 2e-13 and 1.4e-12 m.
- **C: main as it stands**, each site adding sixteen roundings of its own size.
- First-order sound where I checked, and it follows any radius.
- It is "handling rounding everywhere", which you declined on PRs 6329 and 8299.
- At the least ε a charged site can never read a tangency: the charge exceeds ε.

**How a site is known to be inside the rule.** Two things are visible in the formula: its lengths are in-box differences or stored lengths within the reach, and it has no vanishing divisor and no cancelling square form (the existing re-posing rule). The count is settled by a test, not by argument: the same generic formula read at the interval scalar on inputs a diagonal apart, its half-width held against the floor. The lane's table becomes that test (likely).

**What a decision outside the rule does.**
- Outside by its operations: re-posed, as ratified. Its charge stays until then, per your PR 8299 answer.
- Outside by a stored length: decision 2.
- Never a site allowance, and never a second arithmetic.

**Decision 2: stored lengths.** The box bounds where geometry is, not the numbers a surface stores. A sphere with a patch in the box may have a radius of 10,000 km and a centre as far away, and a reading on it rounds by count·u·radius. The reach says how far the rule covers: 2,500 km at ε = 1 nm with count 32, falling to D at the least ε.
- **(i) Refuse past the reach, once, where the session box is asked** (lean).
- One comparison against a constant of the run; no site is involved.
- Newly refused: a surface whose centre or apex is beyond the reach. At 1 nm that is, for example, a cone of 1 m radius with half-angle under 4e-7 rad.
- Main builds such bodies today where margins are clear. One test body of the kind is known, with its apex about 10,000 km away.
- **(ii) Hold the surface about a point of its piece.**
- For a sphere: a point p₀ of the patch, the normal n there, and the curvature κ = 1/R. A point x = p₀ + w stands (κ|w|² + 2 w·n) / (|κw + n| + 1) from it.
- Every length is in the box, nothing cancels, and κ = 0 is the plane.
- No refusal at any radius; the cost is a second stored form per surface kind.
- (i) is the smaller state and (ii) can be added later without undoing it. Until one is built, main's charge stays at the sites that read a radius.

**What follows.**
- **Main:** the ten charged sites need no re-posing. Once the floor is corrected and decision 2 is built, all nineteen sites of the pads unit read bare.
- **The census's remaining units:** a deletion is argued from the formula's lengths and operations plus the interval row, not from a hand count against the floor.
- **PRs 9005, 9006, 9008, 9015, 9016:** nothing to redo. At ε ≥ 1e-12 m the headroom is already 23 u·D, more than any chain counted. The exposed range is ε from 2e-13 to 1e-12 m, which no test row runs.

**Ratified text I would change** (`crates/geom-core/README.md`, "Float rounding").
- The floor's sentence. "A short, division-free chain of operations on in-box coordinates" has no number and no test behind "short", and coordinates are not what a reading rounds at. Proposed: "at most N roundings, each of a length no longer than the box's diagonal".
- "A run is admitted exactly where R is at least the box" becomes "the diagonal". That sentence is from an earlier fork and was never put to you.
- One added sentence for decision 2.
- `[simple.conditioned]` and `[verdicts]` stand as written.

**Confidence.** The length should be the diagonal: sure. No `f64` re-posing of a cross-box reading fits today's floor: sure for the tabulated sites, likely in general. Count 32 over 16: unsure. Decision 2 (i) over (ii): likely.

**Ran and read.** Ran, in my own transcription of main's formulas, not the crate:
- 60,000 opposite-corner draws against 80-digit arithmetic: the gap's worst error was 0.82 floors, and the bare distance's 0.39.
- A hill-climb over the inputs reached 1.08 floors.
- An outward-rounded interval evaluation gave half-widths of 18.9 u·D (sphere–torus), 15.8 (cone–sphere) and 4.3 (bare distance).

Everything else is read.

## For the orchestrator

**Errors in the brief.**
- "Sixteen unit roundoffs of a size near the diagonal, about 1.7 floors" is 3.46 floors. `rounding_charge(t)` is `16 · EPSILON · 0.5 · t` = 16·u·t, and the lane's "8u·size" halves it.
- So "main's charge is itself below its worst-case bound" is false at the sites I checked on main:
- `sphere_gap`: size is `ring.size + radius + ρ + |h|`, at least about 2|q|, so the charge is at least 32u|q| against the table's 11uD + 2uR.
- The coaxial tube, the same way.
- `apex_on_torus`: 16u(|q| + size) against 11uD.
- `cones::against_sphere`: 32u·max(|c| + |apex|, R) against 13uD.
- That is first-order only. Against my rigorous interval figure (19u|q|) `apex_on_torus`'s 16u|q| is short. I did not check the other six failing sites.
- "The guards that measure them": I found a guard for `DIRECTION_UNITS` only. `SHORT_CHAIN_ULPS` has none. That belongs on the ONEROUND row; I filed nothing (read-only lane).

**What I could not reproduce or check.**
- The reviewer's literal pose reads 0.455 floors in my transcription, with an exact gap of 1.0e-13 against the reviewer's 1.30e-13. I used the axis as printed; the crate builds a frame from it, so its stored axis may differ by ulps. I take the reviewer's 1.2 to 1.3 as the crate's figure. My hill-climb's 1.08 is independent support that the chain passes one floor.
- Whether the crate's `Interval` rounds outward by one ulp per operation, as mine did.
- Whether any decision has a chain longer than about 19 u·D rigorous.
- Any of the roughly 100 other production `rounding_charge` sites.
- Rows 12, 13, 18 and 19 of the lane's table.
- That no door bounds a surface's radius. I rely on the reviewer's M2 (`Radius::given` and `RingTorus::given` refuse only non-finite) and the census note. `rounding_reach` is read only by the least-turn mint and the mate code (grepped).

**Design notes not for Ev.**
- With the floor as N·u·D, `rounding_reach` is headroom/(N·u). At N = 16 its value is unchanged and only the admitted comparison moves (R ≥ D, not R ≥ box). At N = 32 it halves, to 2,533 km at 1e-9.
- N = 23 is the largest count that keeps 1e-12 admitted at K = 10 (ε_min 9.8e-13), if the row's literal value matters more than a round number.
- The tight CI row is better named "the least admitted ε" than 1e-12. Today it sits at 5× ε_min, which is why M1 was invisible to every suite.
- PR 9001's proposed double-double floor ("16·u²·box") inherits the same length error. If Ev takes decision 1, it follows the diagonal.
- Decision 2 (i) is a class of valid bodies newly refused (the line-foot lane's wedge with its apex about 1e7 m away is one), so it goes to Ev as its own class with a count. I did not count bodies.
- The door needs the run's tolerance where the box predicate is asked. I did not check which of those doors hold a `Tol`.
- Without decision 2, rows 4 and 11 of the nine "fit" sites are exposed past a radius. PR 9010's deletion at the nine leaves that open today: the table's own limits are 16 km and 7.5 km at the least ε, and about 4.6e3 times that at 1e-9.
- The stop fork's conclusion (a refusal caused by where a piece sits is owed a local re-posing) is compatible. The dividing test is whether the reading can be taken about a point near where it is decided, so that every length in it is small. A piece against its own carrier can; a distance between two things a diagonal apart cannot, and the floor is for those.
- The census's "gap" note (no stored-form rule for a surface past the reach) is decision 2. It deserves a row of its own, since the ten charges are its debt and not ten site re-posings.
- The interval-row test is my proposal, unbuilt. The funnel in `k_stats` already sees every margin's enclosure, which may allow one instrument instead of a row per reading. I did not design that.

**Housekeeping.** Scratch is in `/root/.local/share/cad-work/designer-floor-365001f8B/scratch/`: `chain.py`, `pose.py`, `ival.py`. I made no worktree, ran no cargo, left nothing running, and read no `analysis/` branch or other designer's work.
