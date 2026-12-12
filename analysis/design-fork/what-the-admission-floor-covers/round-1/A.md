## For Ev

**Recommendation: the admission floor is mis-sized, and the problem is the floor rather than the sites. Restate it at the scale a reading of in-box geometry actually rounds at, which is the box's diagonal. Say in words what a "short chain" is, so that a reading can be checked against it. A reading that falls outside is a defect, fixed by re-posing it or by refusing the data at its door. It never gets a run-time branch, a charge or a fallback.** Confidence: likely.

Terms used below:
- **Unit roundoff** u = 2⁻⁵³: the relative error of one f64 operation.
- **Box**: the session cube, every coordinate within E = 1 km.
- **Floor**: today 16·u·E ≈ 1.8e-12 m.
- **Headroom**: (K−1)·ε, the gap between "same point" (within ε) and "definitely apart" (beyond Kε). A run is admitted only where the headroom is at least the floor. At K = 10 that makes the least admitted ε about 2e-13 m.
- **Charge**: a rounding estimate a site adds before deciding. Your principle removes charges.

**Premise check (sure).** The floor promises that the rounding of "a short, division-free chain of operations on in-box coordinates" fits the headroom. Two things in that promise are false:
1. **Magnitude.** Each coordinate is at most E, but two in-box points stand up to 2√3·E ≈ 3.46 km apart. Every distance, projection or norm between them rounds at that size. Sixteen unit roundoffs of E is only about 4.6 roundings at the diagonal. The plainest posed reading, the distance between two points less a radius, already takes about 4.5 of them.
2. **Count.** "Short" is defined nowhere. Typical well-posed readings take 9 to 13 roundings at the diagonal: a difference of two centres, a projection onto an axis, the perpendicular part, a norm, a final subtraction. None of them divides by anything that can vanish, so all of them are well conditioned in your sense, and yet they still exceed the floor.

So the wrong answer that was found is not a badly posed formula; it is a constant that cannot hold. The case: a sphere of radius 3,289 m, tangent to a small torus at the opposite corner of the box, at ε = 2e-13. The f64 gap reading was 1.2 to 1.3 floors off, so it read "not tangent" at a true gap of 1.3e-13 and "tangent" at a true gap of 2.1e-12. I re-measured that chain against a 60-digit oracle over 40,000 opposite-corner poses and found at most 0.76 floors. The worst case is rare, but it is real.

**Ratified text this would change (sure about provenance).** The floor bullet in `crates/geom-core/README.md`, "Float rounding". The principle above it is yours (PR 6329: "make our operations nicely conditioned and then treat things like real numbers and ignore float error aside from that"). The constant was agent-written. On PR 6329 you accepted it as "comparing to some constant", and on PR 6380 you wrote "i don't remember what the floor is". I would change the constant and its definition, and leave the principle as it is.

### The answers, as final states

**A. An honest floor (recommended).**
- The floor becomes 16 unit roundoffs of the box's diagonal: 16·u·2√3·E ≈ 6.2e-12 m. The least ε at K = 10 rises from about 2e-13 m to about 6.8e-13 m. CI's tightest run is ε = 1e-12, and 2e-13 is only two float spacings of a coordinate at the box edge, so nothing anyone uses is lost.
- The README states what the promise covers. A reading is **posed** when:
1. every number it reads is stored data no farther than the rounding reach, defined below;
2. nothing in it divides by, or cancels into, a quantity that can vanish (that is a pose decided first, as today);
3. it is a straight run of differences, products, sums, norms and a last subtraction, with at most 16 roundings at the diagonal, counted to first order.
- The admission check stays a comparison against a constant, and nothing is measured at run time.
- **How a site is known to be inside:**
- by its form, argued with its rounding count in the PR that writes the reading or deletes its charge (the review rule already asks for this);
- and, for each family of readers, by a test guard that compares the worst admitted poses against an exact oracle. Tests may measure rounding; production code does not.
- **The rounding reach** already exists: the length over which a posed reading's rounding still fits the headroom. Restated at the diagonal, it equals the diagonal at the least ε, about 5 km at ε 1e-12, and about 5,000 km at ε 1e-9.
- **A datum past the reach** (a sphere radius or centre distance larger than that): its carrier is refused at the door where it comes into being, as a typed kernel-limit refusal. The mate solver already refuses this way "past the rounding reach". The other way out is to re-mint it in a form held at a point of its in-box patch, as conics already are. This matters because a radius is not bounded by the box when only a patch of the surface is inside it. Today main's charge covers that case by escalating; bare f64 would answer wrongly.
- The other lane's first-order table bounds the worst of the ten failing sites at about 14 roundings at the diagonal (radius ≤ diagonal). So all ten fit A as written, except one site whose count is still owed (`solid_contain`'s torus root slack). Example: the sphere-torus gap is bounded at about 4.9e-12 m, against a headroom of at least 6.2e-12 m.
- What it still leaves possible: first-order counts made by hand can be wrong, which is what the guards are for. And it is a calibration, not a proof. That is by design: proof is the Interval lane's job, which is your principle.
- Easy to reverse: it is one constant and one paragraph.

**B. Keep the floor; make every reading fit it.**
- Every reading that combines distant data would be rebuilt from error-free primitives, such as main's `difference_dot`, which rounds once, plus compensated norms, so that it rounds only once or twice at the diagonal.
- It keeps the least ε at 2e-13. But it puts numerical analysis in every reader, and even a distance less a radius sits right at the edge.
- It is the opposite of "treat values as reals". I would not choose it (likely).

**C. A run-time escape where a site can be outside.**
- The site reads at Interval or double-double and decides on the enclosure. PR 9001 proposes this for a conic's walk, and PR 9016 certifies a volume's sign this way.
- It is rigorous, but each such site carries a second path for the same decision, and someone still has to know which sites are outside.
- It is defensible for a sign that is certified anyway (PR 9016 is fine under A). As the general answer to "past the floor" I would not choose it (likely).

### What follows under A

- **Main's ten charged sites** keep their charge until the new floor lands. They are then deletions of the same kind as the first unit (the formula is already well conditioned), each with its rounding count. The datum-past-reach refusal has to land before the sites whose count includes a radius term: the sphere-torus gap, the cone against a sphere, the torus sites.
- **The census's remaining units:** a re-posing is finished only when its rounding count fits the floor and it reads no datum past the reach.
- **PRs 9005, 9006, 9008, 9015, 9016:**
- each owes the rounding count of the readings it left bare, with the diagonal and radii allowed in;
- 9006, the frame squaring, is relative to unit-length vectors and is not affected;
- 9016 is interval-certified and is not affected;
- 9008 rounds once through `difference_dot`;
- 9005 and 9015 read differences of in-box data and are likely to fit A. Their counts are not checked.

Confidence:
- the floor cannot hold as stated: sure;
- A is the right final state: likely;
- the ten sites fit A: likely, resting on another lane's unchecked table plus one site still owed;
- radii past the box are reachable today: likely, not verified at the constructors.

## For the orchestrator

- **What I ran:**
- a private Python 60-digit oracle, at `/root/.local/share/cad-work/designer-floor-365001f8A/scratch/gap.py` and `gap2.py`. Over 40k poses, main's sphere_gap chain went at most 0.76F (about 3.5uD). I did not lift the reviewer's rows, so their 1.2–1.3F is still their figure;
- one variant reading the gap from the nearest core point, `|C − p|`. It is 27% tighter on random axes but 9F off when the sphere's centre nears the torus axis (ρ → 0, the coaxial pose). A naive local re-posing brings in a vanishing quantity, and that is part of why B is poor.
- Nothing was built in Rust, and nothing is left running.
- **What I only read:**
- the README "Float rounding" section, DESIGN `[simple.conditioned]`, `[verdicts]` and `[tolerance.recourse]`;
- `tolerance.rs` and `running.rs`;
- `torus.rs::sphere_gap`;
- the census row and the 2026-12-12 log entries;
- the bodies of PRs 9005, 9006, 9008, 9015 and 9016 (first 1.5k characters each);
- Ev's comments on PR 6329, and comment 6594257162 on PR 6380.
- **Provenance:**
- the floor's text came in at `31576a6c6e` (PR 6329), with the ε_min rule at `ac9df97234`;
- Ev's own words are the principle and "comparing to some constant ... seems fine". The constant 16·u·E is agent-calibrated.
- **Not verified:**
- whether sphere, cone or torus constructors admit a centre outside the box or a radius above the diagonal. The README says the box is a region predicate, "never a carrier's stored terms", so probably yes;
- the count for `solid_contain`'s torus root slack (the table says "≥ several uD").
- **Collateral if A is taken:** about 30 test files reference `EPS_MIN`/`eps_min`, and some will move. Any test pinned at ε below 6.8e-13, including the reviewer's 2e-13 runs, becomes inadmissible. `rounding_reach` and `cull_rows.rs`'s "10⁶-m lever" comment should be re-read against the new constant.
- **The choice of 16 at the diagonal** rests on the table's worst first-order count, about 14uD. If a census unit finds a posed reading that genuinely needs more, the count should be argued, not padded per site. Ev may prefer the count stated as a rounding budget (for example 16) with the diagonal as its unit; that is the same thing.
- **Possible gap:** `[intrinsic.contingent]` ("nothing decided on how floating-point arithmetic happened to round") is consistent with A only because the headroom absorbs the rounding. Worth one clause in the README text when it is written.
- **No defects found off the question.**
