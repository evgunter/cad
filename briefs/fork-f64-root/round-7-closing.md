# Round 7 (closing): the "no" text for PR 9181's diff

All three of you recommended "no" in round 6. Ev was told so at 17:21Z (PR 9181, comment 7707654979). The diff on `scalar/ev-a-searched-root-at-f64` still states "yes". Below is the orchestrator's draft of the "no" text. Each edit is set against the file on `origin/main`: `git show origin/main:crates/geom-core/README.md`, DL5.2 near line 200 and "Float rounding" near line 615.

CLAUDE.md binds the wording: ratified text states a principle, and a detail in it is marked as its current means.

## Edit 1: DL5.2, after "...and the admitted `T` with what the check produced, or the refusal, comes out."

> At `f64` a search proves which root a number stands for, not how near it lies: the number's residual reads zero within the band, but rounding over the crossing's sine can carry the sign change between two adjacent floats far from the model's root along the curve. So the enclosure a search proves at `f64` is the piece of the curve that holds that one root (today, the run between two places read past the band on opposite sides).

The claim sentence after it stays as written: "this number lies within that enclosure of the true root and its residual reads zero". At `f64` it now means that piece.

## Edit 2: DL5.2's readers paragraph, after "...and where it can do neither it refuses as unresolved at the band."

> At `f64` a decision about where a root stands against a feature (an end, a trim edge, another root) is asked of the model, whether the curve comes within the band of that feature, and never of the stored number's place against it; the stored number is where the body is split.

## Edit 3: "Float rounding", replacing the sentences the diff now adds after "`R` is read through one `Tolerance` door, never a site's own constant."

> A searched root's place along its curve is such a quotient, its residual over its crossing's sine. The question that needs that place is re-posed instead (DL5.2): whether the curve comes within the band of a feature has no sine in it. The residual a root is searched on is formed so that its rounding scales with the numbers the crossing depends on, not with where the part sits.

## Answer in under 50 lines

1. **Sign or amend.** For each edit, sign it as it stands, or give your replacement text with a one-line reason. Check three things:
   - every claim against the code on main;
   - that no detail reads as a rule;
   - that nothing claims more than round 6 established.
2. **Contradictions.** Name any sentence left elsewhere in DL5.2, DL5.3 or "Float rounding" that contradicts "no" once these edits land, and say how it should read. In particular check:
   - the reach channel ("The door therefore returns the admitted value with that bound ...");
   - "two solved corners agreeing";
   - the pole clause's "no re-posing removes it".
3. **#8145's example.** Does it now read as stated to Ev: a root 500 bands inside a trim edge at slope 1e-3 reads as a meeting on that edge? Answer yes or no, with one line.
4. **Anything Ev must be told** that the 17:21Z comment left out.

Read only: no edits, no pushes.
