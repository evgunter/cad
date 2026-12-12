## For Ev

**Recommendation (round 2).** Both reports hold the same final state except for one number. I now agree a single reading is budgeted at 16 roundings, and I recommend the floor be **two** such chains at the box's diagonal, for a stated reason rather than for room.

- **The floor:** 2 × 16 unit roundoffs of the diagonal, 1.23e-11 m. The least ε at K = 10 is 1.4e-12 m (likely).
- **The other report's floor:** one chain, 6.2e-12 m, least ε 6.8e-13 m. It was written before the measurement that moved me.
- **Common to both:** every site reads bare; no charge, branch or second arithmetic; a stored length past the rounding reach is refused or held about a point of its piece; main's charge stays at a site until that lands.

**Terms.**
- *u*: the unit roundoff, 2⁻⁵³, the relative error of one `f64` operation.
- *Diagonal* D = 3,464 m: the farthest apart two points of the session box (each coordinate within ±1 km) can be.
- *Band*: "the same" within ε, "apart" beyond Kε, refused in between. *Headroom*: (K−1)ε.
- *Chain*: the run of operations from stored numbers to one result. *Reading*: the chain a decision evaluates. *Mint*: the chain that computes a stored number.
- *Count*: a chain's rounding to first order. Each operation rounds by at most u times its own result; the count is the sum of these as they reach the result, in units of u times the chain's longest length.
- *Rounding reach*: the longest length at which the floor's rounding still fits the headroom.

**What in the other report moved me.**
- **The count is a first-order count.** My 32 came from an interval evaluation, which rounds every operation outward and so over-counts by up to two. That measured my instrument, not the `f64` lane, and I withdraw it.
- I recounted mechanically, with the first-order arithmetic the tree's own `Rounded` type uses, over 200,000 opposite-corner poses: sphere against torus 12.2, cone against sphere 10.6, apex on torus 11.8, bare distance less a radius 3.3. Sixteen holds as one chain's budget.
- **Its three-clause definition of a posed reading**, which I adopt in the sentences below.
- **Its measurement that a local re-posing of the gap goes 9 floors wrong near the coaxial pose.** That supports both reports' view that the sites need no re-posing.

**What it does not answer.**
- **A sampled oracle cannot guard a worst case.** Its guard compares sampled poses against an exact oracle. On the one site demonstrated wrong, its 40,000 poses reached 0.76 of today's floor and my 60,000 reached 0.82; the reviewer's directed 400,000 found 1.2 to 1.3. A guard of that kind would have passed the site.
- **A stored number carries its own chain.** This is new since both reports. A stored fillet end at ε = 1e-12 and r = 1 km stands up to 2.2 ε off its own circle (a reviewer's figure). That is about 20 u·r: the mint is a chain the size of a reading.

**Why two chains.** "Treated as real numbers" means that what is equal in real numbers is never decided unequal. Between such an equality and its reading stand two chains:
- the one that stored the datum and the one that reads it; or
- one quantity read in two frames. DESIGN already requires that "an operation's computing frame changes no verdict outside the sliver band".

With one chain in the headroom, two readings of one in-band quantity can decide "same" and "apart". Worked example, at the one-chain least ε (6.8e-13 m, K = 10):
- A point the kernel placed on a circle a diagonal across is stored up to 9 ε off it, and read up to 9 ε further.
- That is 18 ε against "apart" at 10 ε: the kernel can decide its own construction is off its curve.
- With two chains in the headroom the total is at most 9 ε: it reads "same" or is refused, never "apart".

Two is the least honest multiple, not a theorem. Two siblings minted from one parent and read against each other are three chains apart. The discipline there is the existing one: mint one from the other (unsure).

**What the rule promises, and what it does not.**
- It promises no wrong decided answer.
- It does not promise that a coincidence is decided. Where ε is under one chain's rounding at the geometry's own size, a true coincidence can read in the band and is refused as the kernel's limit. The fillet end at 1e-12 is that case, under either report.

**What shows a site is inside.**
- **Its form:** lengths within the reach; nothing that can vanish divided by or cancelled into.
- **Its count,** stated where the reading is written. Here I move to the other report.
- **The in-tree guard** is the same generic formula read at the interval scalar on inputs a diagonal apart, its half-width held against the floor. It is one deterministic pose and no second copy of the formula. With a two-chain floor the fit is exact: outward rounding at most doubles a count of 16.
- The sampled exact oracle stays a reviewer's instrument.

**The stored-length refusal.**
- **Where:** one predicate beside the session box's, asked by the same doors. The README already has those doors ask "before anything is decided on that region". That is where a surface's piece comes into being with the run in hand; a bare constructor holds neither the run nor the piece. I think this is what the other report's "the door where it comes into being" comes to, but it may mean the constructor.
- **What is measured:** the surface's radii, and how far its centre, apex or axis stands from the box. A lever is a length like any other. A reviewer measured a cone section's sine giving wrong decided answers with levers past the box, on main and on its PR alike, so the rule also closes a live wrong answer.
- **What it newly refuses:** a face whose surface has a radius, or a centre or apex distance, past the reach. That is 2,500 km at ε = 1 nm, about 2,500 m at 1e-12, and D at the least ε.
- Main builds such bodies today wherever margins are clear. One test body is known, a cone wedge with its apex about 10,000 km away. I have not counted bodies.
- Holding the surface about a point of its piece removes the refusal later without undoing anything.

**Sentences for "Float rounding".** Replacing the admission bullet's first sentences:

> A reading is *posed* where every length in it (a difference of two points, a stored radius or distance, a lever) is at most the run's rounding reach; where nothing in it divides by, or cancels into, a quantity that can vanish; and where to first order it rounds by at most `CHAIN_ROUNDINGS` (16) unit roundoffs of its longest length, each operation rounding by at most one unit roundoff of its own result. A stored datum is minted by one posed chain and read by another, and one quantity may be read in two frames, so what is equal in real numbers is read within two chains' rounding. The *admission floor* is that rounding at the session box's diagonal, the farthest two in-box points stand apart: `2 · CHAIN_ROUNDINGS · u · 2√3 · box`.

After the ε_min sentence:

> The rule promises that no posed reading is decided on the wrong side of the band. It does not promise that a coincidence is decided: where ε is under one chain's rounding at the geometry's own size, a coincidence can read in the band, and is refused as the kernel's limit.

For the reach, replacing "a run is admitted exactly where `R` is at least the box":

> `R = (K − 1)·ε / (2 · CHAIN_ROUNDINGS · u)`, the longest length at which two posed chains' rounding fits the headroom; a run is admitted exactly where `R` is at least the box's diagonal.

Added to the session-box bullet:

> The same doors ask the reach of the region's carrier: one whose radius, or whose centre, apex or axis stands from the box, farther than the run's rounding reach is refused as a limit, unless its stored form holds it about a point of the piece it serves.

Added to the backstop:

> A posed reading states its count where it is written, and its guard reads the same generic formula at `Interval` on inputs a diagonal apart and holds the enclosure's half-width against the floor.

**What changes with the number.**
- **Two chains:** ε = 1e-12 falls 27% under the least ε, so the tight test row moves to the least ε.
- **One chain:** the row stays, and the kernel may contradict its own construction between 6.8e-13 and 1.4e-12.
- Either way it is one constant, easy to reverse.

**Confidence.** The length is the diagonal: sure. One chain is 16: likely (three sites recounted, the rest another lane's table). The floor is two chains: likely. The refusal's home: likely. Whether three-chain meetings exist in the tree: unsure, not looked for.

**Ran and read.** Ran: the first-order recount above, in my own transcription of main's formulas, not the crate. Read: the other report, and the three new measurements as their reviewers' figures.

## For the orchestrator

**Where the two reports now differ.**
1. **The floor's multiple.** One chain (theirs) against two (mine). The other designer has not seen the two-chain argument or the fillet-end figure. If it holds one chain, the fork to state for Ev is the promise: "a reading never crosses the band relative to the stored numbers" against "what is equal in real numbers is never decided unequal". That is a real choice, not a calibration.
2. **The guard's instrument.** Sampled exact oracle against the interval read of the same code. I concede the argued first-order count as the criterion. I hold that the standing guard should be a bound and not a sample, on the evidence that both our samples passed the wrong site.
3. **The refusal's home.** Possibly only wording. Ask the other designer whether "the door where it comes into being" means the carrier's constructor in `geom` or the door at which its region comes to exist.

**Checks I owe or could not make.**
- The fillet-end figure is a reviewer's. I read 2.2 ε at r = 1 km as about 20 u·r. If the circle sat a kilometre from the origin its coordinates reach 2 km and the count halves. Either way it is chain-sized. I did not see the pose.
- "Levers past the box give wrong answers on base and head": I assume the lever is a cone's slant reach to a far apex, so the carrier predicate catches it. If the lever is a curvature arm or something else, the predicate as worded misses it and the sentence's "a lever" clause needs its own door. Please check with that reviewer.
- The pole figure (5.9 spacings of R, sampled) is about 7 u·D for R between 2,048 m and D. It fits a 16 budget only if its first-order count is under about twice the sample. Its lane should state the count.
- Whether the crate's `Interval` rounds outward by one spacing per operation. The guard's "at most doubles" rests on it.
- Whether any reader reads a surface before a region of it has passed a box door (a surface minted mid-op by a sweep, offset or fillet and decided on before the finish). If one exists, that reader's door asks the predicate too.
- Whether the box doors hold the run's tolerance.
- My first-order recount models the cone–sphere row more simply than `cones.rs` does. It has no `direction_and_length`, and the lane's 13 + 1 may be the truer figure.
- No pair-lane site other than those three was recounted.

**If the two-chain floor is taken.**
- `rounding_reach` halves at every ε, to 2,533 km at 1e-9. Its readers (the least-turn mint, `mate/value.rs`, the comment at `census.rs:22518`) are unaffected in the box at the default ε.
- PR 9001's proposed double-double floor ("16·u²·box") takes the same length and multiple.
- Tests pinned at 1e-12 move to the least ε. The other report counts about 30 files touching `EPS_MIN`; I did not count rows pinned at the literal 1e-12.
- Evidence gathered at 1e-12 stays valid as evidence about a stricter regime.

**Sequencing.** Agreed with the other report: the stored-length predicate lands before any site whose count carries a radius term goes bare. Nothing in review needs to wait unless it claims something below ε = 1e-12.

**Correction to my round-1 report.** Its interval half-widths (18.9, 15.8, 4.3) used a round-to-nearest-then-step-out interval, which can cost 1.5 spacings a side. They are over-statements even for an interval, and should not be quoted as rigorous bounds for the crate.

**Unchanged from round 1.** The brief's "1.7 floors" for main's charge is 3.46, since `rounding_charge` is 16·u·size. The other report's "main's charge covers that case by escalating" is consistent with this.

**Housekeeping.** Added `first_order.py` to `/root/.local/share/cad-work/designer-floor-365001f8B/scratch/`. Nothing built in Rust, nothing running, no `analysis/` branch read, and no other designer's work read beyond the file you named.
