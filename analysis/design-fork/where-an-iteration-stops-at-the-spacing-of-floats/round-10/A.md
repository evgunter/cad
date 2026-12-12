## For Ev

**Decision (likely).** Ratify two sentences in "Float rounding" and one sentence in DESIGN `[tolerance.recourse]` (iv). All three design reports hold this final state. They differ only on whether to write the (iv) sentence, or to leave you to say that (iv) already means it. I recommend writing it.

**1. `crates/geom-core/README.md`, "Float rounding", two sentences added:**
> "An iteration whose progress the spacing of floats ends stops on its own progress, read off its iterates; its refusal names the stop that ended it. The spacing of adjacent floats at a coordinate is a fact about representable numbers, which a site may hold and compare exactly; a count of spacings standing for a computation's error is an estimate, which no site holds."

**2. `docs/DESIGN.md` `[tolerance.recourse]` (iv), one sentence added after its definition of "definite":**
> "The same holds of a refusal no predicate decided: an approximation that stops short of its target (a settle, a fit, a projection, a refinement) is read at the value it stopped at, definite only where that value certainly lies on the refused side, and otherwise undecided, ending as its undecided sibling does."

**Terms.**
- *Spacing*: the gap between adjacent floats at a coordinate; 1.1e-13 m between 512 m and 1024 m.
- *Band*: within ε is "the same point", past K·ε is "definitely apart", and between is undecided.
- *Definite* (sign-certain): certainly on the refused side. A refusal's *arm* is definite or undecided.
- *Sibling*: (iv)'s word for the other arms of one decision, which tell one story.
- *Stop*: what ended a loop: its target met, a *stall* (two rounds in a row with no improvement), or its work cap.
- *Past a build*: a door reading a finished or imported body. There, a definite miss ends "kernel or file defect".

**Why sentence 2 is needed, and why it goes in (iv).**
- **The tree reads this case three ways today** (`crates/geom-brep/src/ssi.rs`, `SsiError::end`):
- Five endings call an approximation that stopped short definite, with no value read: a step or end root that will not settle, a lost crossing, a march short of its fit, and failed fits.
- The foot projection's ending says the opposite: "never decided".
- Stalled refinement takes no arm at all.
- **(iv) does not settle it.** It is headed "The rule binds a predicate's DEFINITE arms too", and these refusals come from no predicate.
- **The effect today:** past a build, a step that only float spacing stalled ends "kernel or file defect". That is false.
- **The undecided arm is the true one for such a stall.** DESIGN `[verdicts]` already says "K's headroom absorbs f64 rounding by the run's admission rule", so the stall never lies past K·ε.
- **(iv) is the one place DESIGN gives a refusal's arm,** and the case is wider than float spacing: three of the five endings are not settles. A clause in "Float rounding" would be a second place, and would cover two of the five.
- **If you would rather rule that (iv) already says this:** leave sentence 2 out, and the five endings are filed as defects against (iv). The code is the same either way.

**What the code becomes** (told, not asked; all three reports agree):
- **Intersection march.**
- Newton keeps its best state and stops at 1% of ε, on a stall, or at its cap.
- A state is kept when its residual is within ε. A state not kept refuses on the arm its residual gives.
- Deleted: the predicted rounding counts (2 or 8 spacings), `SSI_SETTLE_MAX`, the refusal before marching, and its endings.
- **Limb 2**, the edge certificate's distance bound:
- It stops on its existing stall and work stops, and says which one fired.
- Deleted: its 16× rounding floor, its 16× and 64× story factors, and "split the edge into shorter edges". That advice is measured false: the far half of an edge keeps the whole edge's bound.
- **The foot and curve projectors** stop on their own progress, not on an absolute 1e-13 m, which is less than one spacing past 512 m.
- **The certificate's refinement loop and its tube ladder** stop on the stall rule. Today they run to their caps, 8–10 s on far rows.
- **No site holds a number that stands for rounding.**

**The order** (follows from your PR 8299 answer, "with re-posing is good").
- The march's new stop lands together with its door's *re-posing*: reading a far piece about a point of its own, by exact subtraction.
- Landed alone, it would cost seven in-box rows near the least admitted ε their immediate "move nearer the origin". Four of those would wait 8–10 s for an undecided refusal.
- The other loops refuse nothing that certifies today, and land at once.

**Confidence.** The final state and the order: likely. That (iv) needs the sentence: likely. The wording is yours.

## For the orchestrator

**The (iv) wording** combines the other two reports' wordings with mine:
- "The same holds of a refusal no predicate decided" is from one report. It ties the sentence to (iv)'s predicate heading, which is the exact gap.
- The parenthesised list, "certainly lies on the refused side" and "ending as its undecided sibling does" are from the other. They use (iv)'s own vocabulary.
- Dropped: that report's "past the band". A decision's refused side is not always past the band.
- Dropped: my own "of the band" wording, which the combination supersedes.

**Write it or leave it to Ev:** write it. The tree reading this case three ways is evidence the text does not say it. The one report that would write it only on Ev's ruling agrees with the home and the content, so the alternative is stated in one line in `## For Ev`.

**To file** (`geom-brep` program; check the tracker first):
- the five sign-certain endings in `SsiError::end` against the foot's "never decided" comment;
- `STEP_BUDGET_FLOOR_RECOURSE`'s argued cause ("the arithmetic's floor, not the geometry's size"), which should name the stall and drop the inference;
- `refine_by_certificate` and the one-arc tube ladder running to their caps while "Stalled";
- `kernel_limit_end`'s false "shorter edges", and its pinned 12 km fixture, which lies outside admission;
- the comment and ending near `ssi.rs` line 1681;
- `SSI_SETTLE_MAX`'s doc, which was measured at a raised target;
- the foot row (`work/sectarms/a-chart-limb-1-foot-refuses-a-pose-far-from-the-origin.md`), to close by the stop rule;
- red on main: `recourse_roster::every_decided_name_is_read`; and at 1e-12, `review_r1_rational_probes::probe_scale_extremes` and `probe_sphere_octant`.

**Relied on, not checked by me:**
- the placement table and the seven-row cost (another report's runs at `4e91ffa08a`);
- `Unsized::Fit`'s defect ending past a build;
- that no door past a build runs a march (that search was not exhaustive).

**Ran nothing this round.** No worktree, nothing running.
