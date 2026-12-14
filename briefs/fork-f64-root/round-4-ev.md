# Round 4: Ev's questions on `[ev]` PR 9181

Your three round-3 `For Ev` sections went to Ev verbatim, labelled A, B and C, in PR 9181's body. Read that body with `gh api repos/evgunter/cad/pulls/9181 --jq .body`. Ev answered at 2026-12-14T05:35Z.

The same rules hold: read-only, no builds, and `docs/prompts/designer.md` binds, §1 and §4 above all. Ev's comment, verbatim, numbered by the PR body's three decisions:

> 1. this sounds like a lot of complexity. is there any way to make things better conditioned so we don't have to do some weird conditional interval thing? are the cases that wouldn't work without this actually natural?
> 2. i don't think i understand the difference between this and the rejected thing
> 3. is this the same thing as 1? i would definitely like to avoid this, but if it's forced then i guess so. the mention of treating a sentence as final is concerning though. there is a lot of text that says some detail rather than the underlying principle, and it keeps getting interpreted as something that can't change, which is bad

**What this asks of you.** Ev is questioning the final state itself, not its wording. Take the questions on their merits. Your earlier agreement is not a position to defend: if you no longer hold it, say so.

1. **Conditioning.** Can the problem be posed, at whatever layer, so that the conditional machinery is not needed? That machinery is the pose's steep/shallow split, and on the shallow side a second kind of bracket and the optional `Interval` read.
   - Say which part of the ill-conditioning is intrinsic to the geometry and which part comes from how the residual is formed.
   - For each part, say what would remove or shrink it and at what cost in the final state.
   - If the split can go, give the simplest final state. If it cannot, say why in terms Ev can check.
2. **Naturalness.** Which real modelling situations make a crossing shallow? Give concrete cases, with the part size, the distance from the origin, the sine and ε, and say how common each is. Do this under the session box that stands in for R today, and under R. Include what a user sees in each case under each candidate final state: an answer, a refusal, or a wrong answer.
3. **Decision 2 against the rejected re-wording.** Explain the difference so that Ev can see it. Use one worked example: the same two floats, the same residual signs, and what each wording lets the door conclude.
4. **Decision 3.** Is it a separate question from 1, or part of it? Ev would rather not read `Interval` inside an `f64` run. Say what is lost if it is never allowed, and whether anything forces it.
5. **Ev's remark on "final".** Ev objects to text that states a detail rather than its principle, and to such text being read as something that cannot change. Re-read the sentences you proposed. Rewrite each so that it states the principle, and so that a detail (a bracket's form, a constant) reads as a current means and not a rule. Where a principle cannot be stated without a detail, say so.

**Report.** As before:
- a `## For Ev` section, which goes to Ev verbatim, unsigned;
- a `## For the orchestrator` section;
- ≤150 lines in total.

Answer Ev's three points directly and in plain words, before any design.
