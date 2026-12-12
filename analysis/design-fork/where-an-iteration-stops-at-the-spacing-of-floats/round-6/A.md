## For Ev

**Decision (likely).** Some iterations in the kernel cannot improve past the spacing of adjacent floats. The recommendation is that every such iteration stops on its own progress and holds no number that stands for rounding.
- Its refusal names the stop that ended it.
- The refusal stands on the arm the band gives the value the iteration stopped at.
- It claims a cause only where an enclosure or an exact comparison shows one.

What is left after that is not a new ruling. Your ratified `[simple.conditioned]` already says that an admitted run in the box is not meant to stall on spacing, so every such stall is a re-posing the kernel owes. What you are asked is whether to accept the stated cost until those re-posings land.

**Terms.**
- *Spacing*: the distance between adjacent floats at a coordinate; 1.1e-13 m between 512 m and 1024 m.
- *Session box*: no coordinate exceeds 1000 m.
- *The floor*: the least ε a run is admitted at, 2e-13 m at K = 10. It is set so that 16 unit roundoffs of the box fit in (K − 1)·ε.
- *Band*: within ε is "the same point", past K·ε is "definitely apart", and between is undecided. A refusal's *arm* is which of the three its value fell in.
- *March*: the untrusted `f64` tracer of an intersection curve. Newton *settles* each *state* onto both surfaces, and the *residual* is how far off a state remains.
- *Certificate*: the `Interval` proof that runs after the march.
- *Limb 1* projects sample points onto a face (the *foot*).
- *Limb 2* halves a hull until its bound clears the band.
- *Stall*: two rounds in a row that do not improve, the rule the crate's `descent` module already holds.
- *Re-posing*: reading a piece about a point of its own instead of in far world coordinates. *Re-minting*: storing a form, such as a large sphere, about a point of the patch it serves.

**What goes, and why.** Each of these is a rounding figure held and compared at `f64`, which your principle ("Float rounding", PR 8299) forbids.
- The march predicts its rounding as 2 or 8 spacings and refuses before it starts (`SSI_*_NOISE_ULPS`, `SSI_SETTLE_MAX`, `SettlingUnresolvable`).
- Limb 2 stops at 16 times a "rounding" width, then picks its story with factors of 16 and 64, one ending being "split the edge into shorter edges".
- The foot projector accepts only within an absolute 1e-13 m, which is less than one spacing past 512 m.

**The final state.**
1. **March.**
 - Newton keeps its lowest-residual state and stops at 1% of ε, on a stall, or at its cap of 8.
 - A state is kept when its residual is within ε.
 - Boundary roots and crossings settle the same way, and the step test reads ε plus the start state's own residual.
 - Deleted: `Readout`, both noise counts, `SSI_SETTLE_MAX`, the refusal before marching, `SettlingUnresolvable`, and its `PARTNER_SCALE` ending.
2. **March refusal.** A state not kept refuses with its residual, on its band arm.
 - Up to K·ε it is undecided, with the kernel's last-resort ending: loosen ε as a last resort, and this may be a kernel defect.
 - Past K·ε it is sign-certain: Newton found no point there.
 - The slab bisection reads only a sign-certain miss as "outside". Today it reads every failed settle that way.
3. **Limb 2.** It stops on its existing stall and work stops, and the story names which one fired.
 - Deleted: `round_floored`, its factor, `CarrierNet::rounding`, `NetSize.rounding`, both `KERNEL_LIMIT_*` factors, and "split the edge". Measured: the far half of a 12 km edge keeps the whole edge's bound.
4. **The foot projector and `geom`'s curve projector** stop on their own progress, and the certificate checks the foot they return.
5. **The certificate's refinement loop and its one-arc tube ladder** stop on the stall rule. Today they run to their caps, which is 8 to 10 s on the rows below.
6. **Re-posing and re-minting** are the owed fix (the next section):
 - far placed pieces read about a point of their own;
 - limb 2's net built at its own span;
 - a far knot domain moved to zero;
 - a large-radius partner held about a point of its patch.
7. **Sentences for "Float rounding"** (`crates/geom-core/README.md`; binding text, your call):
 > "An iteration whose progress the spacing of floats ends stops on its own progress, read off its iterates; its refusal names the stop that ended it, stands on the arm the band gives what it stopped at, and claims a cause only where an enclosure or an exact comparison shows one. The spacing of adjacent floats at a coordinate is a fact about representable numbers, which a site may hold and compare exactly; a count of spacings standing for a computation's error is an estimate, which no site holds."

 What each clause binds that existing text does not:
 - **The arm clause.** `[tolerance.recourse]` defines arms for verdicts, but a stopped iteration is not framed as a verdict. Today it is sign-certain by fiat. The march's comment says "`SettlingUnresolvable` refuses first", and past a build that ends in "kernel or file defect", which is false for a rounding stall. The clause makes the arm the band's.
 - **The cause clause.** "No refusal names a lever the decision does not" governs levers, not causal narration. Today's false stories are narration chosen by fitted factors: "the bound is the curve's own rounding at its length", and "move the geometry nearer the origin" told from a prediction. The cause clause forbids that.
 - "An exact comparison" keeps `exhaust`'s `SweepFloor` refusal (a cell finer than floats can cut), the one scale story that is right by construction.

**Why ε and not a share, and why there is no `Interval` reading.**
- A state within ε of both surfaces is a point of their intersection in the model.
- A share guesses the certificate's room, and the constant's own doc says it was fitted. Measured: at ε = 6e-13 a wall at 700 m and 900 m certifies when kept within ε and refuses at a share of half.
- At the refused states the residual's enclosure is 16 to 48·ε wide and reaches zero at every station, so it says "unresolvable" of every undecided state alike. It adds a mechanism and no information.
- The arm is right by construction: rounding in an admitted run fits (K − 1)·ε, so a rounding stall never reads past K·ε. The worst measured was 4.4·ε.

**The question beneath, as you would read it.**

*Inside the box at an admitted ε, is a loop stopped by float spacing a state the kernel is meant to reach?*

It covers both placement (a small piece far from the origin) and scale (a large form, such as a 400 m sphere, that stalls even at the origin). Both are the same thing: a stored form or a formula read where it loses digits.

**The answer is already ratified: no.**
- `[simple.conditioned]` (DESIGN) says: "every computation is posed so that it is well-conditioned where its result is decided, and at `f64` its values are then treated as real numbers … a formula or stored form that loses digits is re-posed or re-minted. The one statement about rounding is the run's admission check."
- "Float rounding" applies that to a conic: it is "held about its centre or about a point of the arc it serves".
- Provenance: written in the `[ev]` commit "margin scale per Ev" (2026-11-02), and reaffirmed by you on PR 8299 ("yes, i want to keep this principle"; "with re-posing is good").
- So a spline wall at 520 m and a 400 m partner stalling at the origin are both owed fixes: re-posing for the first, re-minting about a point of the patch for the second. The earlier objection that "re-posing does not cure scale" is answered by the existing re-mint rule.
- What admission promises: a ruling that refusing there is part of the contract would change ratified text. It would add a second statement about rounding beside the admission check. I do not recommend it.

**What you are asked: accept this interim cost until the re-posing rows land?** (likely)
- The body: a plane against a cubic spline wall about 1 m across, moved along y and z. Measured on a release build of `origin/main`, with items 1 and 4 in place.

| ε | today | this state |
|---|---|---|
| 2e-13 (floor) | refuses from 100 m, instantly, saying "move nearer the origin" | certifies to 100 m; 300 m: the certificate refuses after 9.7 s; 520–900 m: the march refuses, undecided, in 12 ms |
| 4e-13 | refuses from 300 m | certifies to 300 m; 520–900 m: the certificate refuses after 8.4–8.9 s |
| 6e-13, 1e-12 | refuses from 300 m or 520 m | certifies everywhere |
| 2e-12 to 1e-10 | the foot refuses at some far placements | certifies everywhere |

- Item 5 cuts the 9 s waits.
- **Also certifying where today refuses:** a cylinder against a sphere at 500 m and 1000 m at the floor.
- **Refusing with the stall story:** rims of radius 335–900 m at limb 2, in tens of milliseconds.
- **The loss:** about seven in-box rows that today refuse instantly with a true but unproven "move it nearer the origin" now refuse undecided with the last resort.
- Across 22 spline-and-partner pairs at 900 m, the worst state stalls at 0.75 to 4.4 floors. So the band reaches up to about 4 floors until re-posing.

**Confidence.**
- The loop state: likely.
- That ratified text already answers the question beneath: likely. That rests on reading `[simple.conditioned]`'s words.
- The sentence wording: your call.
- The figures: measured, as listed for the orchestrator.

## For the orchestrator

**What moved, and what did not.**
- **Moved: the arm clause belongs in the sentence.** The other report argued it states item 2's rule. I keep the cause clause beside it in the other report's "only where" wording: two of three reports carry it, and it binds narration that `[tolerance.recourse]`'s lever sentence does not.
- The claim "the cause clause binds nothing once no reading is left" does not hold. It binds `SweepFloor`'s exact comparison as permitted, and forbids factor-chosen stories like `kernel_limit_end`'s.
- **Moved: slab bisection.** Already in my round-5 state; still held.
- **Moved: the curve projector.** Also already held.
- **Not moved: carrying the spacing at the state in the refusal.** The `[one-way.places]` recourse row says a failure carries as data "what its recourse determines". Spacing does not determine the last-resort recourse, and shown beside the residual it reads as a cause the clause forbids. It can be derived from the state in a diagnostic if wanted.
- **The partner-scale lever** goes with `SettlingUnresolvable`, since it is one of its endings. The far partner is a re-minting row.
- **Not moved: "a ruling Ev must make".** `[simple.conditioned]`'s words already commit to re-posing and re-minting inside an admitted run.
- Provenance: `git log -S` finds both that clause and "This is the one" in "Float rounding" written in `31576a6c6e` (2026-11-02, "[ev] margin scale per Ev"). The checkout is shallow, so that commit could be a graft. The brief's PR 6329 and PR 8299 quotations agree.

**Figures relied on that I did not check.** All of these are from the report that ran: `4e91ffa08a` and `bcd5634043`, release.
- the placement table;
- share 0.5 against share 1.0 at 6e-13, 700 m and 900 m;
- enclosure widths of 16 to 48·ε, with zero inside at 2000 stations;
- the 22 pairs' stall figures (0.75 to 4.4 floors at 900 m);
- the 400 m partner stalling at 0.36 floors at the origin;
- the cylinder × sphere rows.

**Checked by me:**
- the 12 km split, and `round_floored`-off giving identical outcomes over the whole suite at 1e-12 (my round-2 release run);
- by arithmetic: the worst stall, 4.4 floors ≈ 7.8 spacings, is under the 9 floors that 16·u·box allows, which is item 2's premise.

**Untested premise.** Re-minting curing the 400 m partner is argued from the conic precedent; it has not been measured. The decisive measurement would be that partner's residual read about a point of its patch, at the origin, at the floor.

**Ran nothing this round.** The only repository read was `git log` on `origin/main`. No worktree exists and nothing is running.
