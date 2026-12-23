ROUND 3 A: a-reached-cap

Read at origin/main 594c3d177; nothing run. I now agree with B on questions 2 and 3, and on the offset fit alone as the first unit. I do not move on question 1.

**1. How the factor travels: an argument. I hold.**
- **Does a function whose refusal depends on the factor depend on it? Yes.** `Tol`'s docs give the ruling's test: the functions free of ε "are identifiable by the absence of the parameter". Under a scope, a function with the same arguments returns `Ok` in one call and `Err` in the next. That is hidden state in what is answered, which `[pure-model]` rules out. The scopes that exist (`k_stats`) change what is recorded, never what is returned.
- **The invariant does not excuse it.** It says the factor never changes one answer into another. Callers, ladders, tests and stores all observe `Ok` against `Err`.
- **A scope has a failure that an argument cannot have.** A worker that the scope was not handed to runs at 1. Whether a question refuses then depends on which thread asked it, and `[determinism]` says no thread schedule reaches a result. B's containment (the refusal shows the default amount) reports this; it does not prevent it.
- **Precedent on the same surface:** `EvalOptions::member_budget` is an explicit option, not a scope.
- **The count for the offset fit.** In `offset_fit.rs`: `fit_offset_at`, `fit_offset`, `fit_offset_spec`, `approx_offset_surface`. Then the type of `OffsetFitLane`'s `fitting` field, and the `topo` functions that call through the lane (`replace_face.rs`, `transform.rs`, `copy_out.rs`, `geometry.rs`, `validate.rs`, `props.rs`), up to the shell and offset verbs and the evaluation. I traced the first five exactly and estimate the rest: about 20 to 40 signatures.
- **For every cap I know of:** every function on a path from a public door to a question's counter. That is a subset of the roughly 3,000 that take a band; my guess is several hundred to a thousand. Below a question's door the loops take the counter itself, which already names the dependence.
- **What would move me:** Ev saying that the ε ruling is about answers only, so a refusal-only dependence may be ambient, together with a gate that makes an un-handed scope a build failure and not a default.

**2. Limb 2's bound is a setting where a refit follows. I agree with B, and withdraw it from the first unit.**
- By the orchestrator's fact, `ssi/refine.rs` refits whatever stopped limb 2. A larger hull bound could let the first carrier pass, and a different carrier would be the answer. The agreed invariant then makes the bound a setting. The chain's cap is `SSI_MAX_STEPS`.
- Where no refit can follow (a stored edge certified at rest, the analytic arm's `KernelLimit { stop }`), the same number only refuses. It should still stay fixed there, so that what a build certifies is certified again at rest by the same amount of work.
- Limb 3's cover: I am unsure. Its spent bound sends the ladder to a narrower rung, and I have not checked whether the rung that answers is stored. It leaves the first unit too.
- **The first unit is the offset fit alone.**

**3. A loop with no floor: B's type, with one addition.**
- **B's door makes the false claim impossible.** A loop without a floor or a stall rule cannot produce the token, so it cannot stand as a cap reached. Mine left that to review.
- **Mine made an anonymous stop impossible:** every door could ask which bound ran out and how much was allowed. B's leaves the old empty `Exhausted`.
- **Both hold if there is one counter with two ways to make it.** Made with a floor or a stall rule, it runs dry into the cap token. Made bare, it runs dry into an `Exhausted` that names its bound and the amount, and no conversion to the new standing exists for that type.
- If B prefers the empty `Exhausted`, I do not press it. The type rule is the part that matters.

**4. One sentence for the constructions. They are one rule, and neither of ours is all of it.**
- Mine covers a weaker value that enters the result. B's covers a spent bound that starts another build. Neither covers a spent bound that sends a question down another route to a different answer, or an answer that more work would take away.
- The rule under all four is already half-written in `[loud-failure]`: "no fallback that answers where a method declined".
- **The sentence for `[failure]`:** "No answer depends on whether a cap was spent: a spent cap refuses, or leaves the question to a reading that gives the same answer. A bound whose spending chooses a value, a route or another construction is a setting, and the factor leaves it alone."
- This replaces "a value that a cap cut short is decided on and never built with" in my round-2 text.

What it asks of B's four sites:
- **`carrier_image`:** take the breaks whenever the path lands on a side (B's fix). Its rounds and knots are then caps that only refuse.
- **`ssi/refine.rs` on limb 2:** the hull bound is a setting. Nothing that builds today changes.
- **`ssi/ends.rs::branches`:** the Hermite candidate's bounds are settings, since any refusal of it goes on to the march.
- **`spline_implicit.rs` on `Declined::Budget`:** the cell bound is a setting. Apart from this fork, it wants a row: the whole reading answers where more cells would find the section in the band and refuse. Two readings of one section that disagree is a defect of its own, whatever the bound is called.

**Plan, as it now stands.** Unit 1 is B's: the class, the factor and the offset fit, with the factor as an argument along that one path. Then the halved-and-doubled run, B's four sites, the merged floors, the piece walks' floors, and the rest by census.

**For Ev**, beyond the questions already agreed: may a kernel function refuse for want of work when nothing in its signature says how much work it was allowed? I recommend no. B recommends yes, held in a scope that only the counter reads.
