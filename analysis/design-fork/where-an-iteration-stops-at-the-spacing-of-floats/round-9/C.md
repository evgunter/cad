## For Ev

**Decision (likely).** Ratify the two "Float rounding" sentences with no clause after "names the stop that ended it", and put the rule about the arm in DESIGN `[tolerance.recourse]` (iv), where arms are ruled. I am not moved from last round. The other two reports put the same rule in "Float rounding" as a clause. All three reports want the same code.

**"Float rounding"** (`crates/geom-core/README.md`), as I would have it read:

> "An iteration whose progress the spacing of floats ends stops on its own progress, read off its iterates; its refusal names the stop that ended it. The spacing of adjacent floats at a coordinate is a fact about representable numbers, which a site may hold and compare exactly; a count of spacings standing for a computation's error is an estimate, which no site holds."

**`[tolerance.recourse]` (iv)** (`docs/DESIGN.md`), one sentence after its definition of "definite", only if you rule that (iv) does not already say it. The wording is yours; this is my proposal:

> "The same holds of a refusal no predicate decided: an approximation that stopped short of its target (a root that would not settle, a fit short of its bound) is definite only where the value it stopped at is past the band, and is undecided otherwise."

**Terms.**
- *Spacing*: the distance between adjacent floats at a coordinate, 1.1e-13 m between 512 m and 1024 m.
- *Band*: within ε is "the same point", past K·ε is "definitely apart", between is undecided.
- *Arm*: which of those a refusal stands on. *Definite* (sign-certain) means certainly on the refused side.
- *March*: the untrusted `f64` tracer of an intersection curve. A *settle* is Newton bringing a state onto both surfaces.
- *Past a build*: a door reading a stored body (at rest, or at import). There a definite miss ends "kernel or file defect".

**What is agreed** (every report).
- A loop that stops short refuses undecided when the value it stopped at is inside K·ε, and definite past it.
- Ratified text does not clearly bind that today. (iv) is headed "The rule binds a predicate's DEFINITE arms too", and the march is not a predicate.
- No cause clause. Scale is not asked of you. The march's stop lands with its door's re-posing; the other loops land at once.

**Why the rule goes in (iv) and not in "Float rounding".**
1. **The gap is wider than float spacing.** On main, five endings stand definite with no value read (`crates/geom-brep/src/ssi.rs`, lines 1586 to 1716).
 - Two are settles: a step that will not settle, and an end root that will not settle.
 - Three are not: a lost branch, a march short of its fit, and a fit that failed on its own arithmetic.
 - A clause in "Float rounding" covers the two settles. The sentence in (iv) covers all five.
2. **The clause ends up a duplicate either way.** The other three endings still need (iv) settled.
 - If you rule (iv) already covers every refusal with an arm, the clause restates it.
 - If you add a sentence to (iv), the clause restates that.
3. **One place.** DESIGN's one-place table gives "a refusal's recourse" to `[tolerance.recourse]`.
 - This is a matter of degree: "names the stop that ended it" is already a line about the refusal, and all reports keep it.
 - That line is about the loop's own stops. The arm is the refusal vocabulary (iv) defines.
4. **Nothing visible waits on it.** At a build these endings read the same words on every arm. I found no door past a build that runs a march; that search was not exhaustive.

**What the other placement has for it.** The clause is 11 words, true, and lands in the one file this change already edits. If you want the smallest change now, it does no harm. Its cost is the later duplicate and the three endings it leaves.

**The one line to rule on.**
*Is the rule that a stopped loop's refusal takes the band's arm written in `[tolerance.recourse]` (iv), for every refusal no predicate decided, or as a clause in "Float rounding", for spacing-stopped loops alone?*
- **(iv), and it already says so:** nothing is added; the five endings are filed as defects.
- **(iv), by the sentence above:** the five endings are filed against it.
- **"Float rounding":** the first sentence gains ", on the arm the band gives what it stopped at", and the three other endings are filed as an open question on (iv).

**Confidence.**
- The agreed state: likely.
- That the gap is (iv)'s and wider than this fork: likely. It rests on my reading of five endings; I have not shown any of them reached past a build.
- The placement: likely. It is a judgement about where text lives, and yours.
- My (iv) wording: unsure. It is a proposal, not a reading of what you meant.

## For the orchestrator

**Not moved.** I hold round 8: no clause in "Float rounding", the arm rule in `[tolerance.recourse]` (iv).

**Is my round-8 argument answered?** No. Neither report had it when written.
- Both now agree with its factual half: (iv)'s heading limits it to predicates, and the march's refusal reads the stop event, which is certain.
- Neither addresses the three non-settle endings or the one-place table.
- One report cites `[one-way.places]` against stating a rule twice. That cuts my way once (iv) is settled for the other three endings.

**One concession,** stated to Ev above: the one-place point is a matter of degree, since the agreed "names the stop that ended it" is itself a refusal line in "Float rounding". My placement rests mainly on coverage (two of five endings) and on the clause becoming a duplicate under either ruling on (iv).

**The difference as it stands.** Two reports: the arm clause in "Float rounding". This report: a sentence in (iv), or nothing if Ev reads (iv) broadly. The line for Ev is the one above. One report's own line ("does (iv) govern every refusal that carries an arm, or only a predicate's?") is the same question up to its narrow branch: there it keeps the clause, and I put the sentence in (iv).

**What would change my answer.** A showing that the three non-settle endings are rightly definite, for example that each can only arise from a kernel defect. Then the gap is the settles alone and the clause in "Float rounding" covers it whole.

**Relied on, not rechecked this round.** My round-8 reading of `SsiError::end` and `Unsized::Fit` at `origin/main` `11fcb8a706`, and the provenance of (iv) (PR 5134, merged by `evgunter`).

**To file** (I am read-only): the five definite endings against the foot's opposite comment, and `STEP_BUDGET_FLOOR_RECOURSE`'s argued cause.

**Ran nothing and read nothing in the tree this round.** No worktree exists and nothing is running.
