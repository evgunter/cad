# Round 3, to close: what a reached cap is

Both second reports are in: `briefs/fork-reached-cap/round-2-reports/A.md` and `B.md` on this branch. Read the other's in full.

**Settled between you**, and not asked again: three stops (floor, stall, cap); one standing, ranked first; what was reached rides in the question's own refusal; the document leaves the factor out; a loop with no floor does not claim that more work would help; the invariant, and the halved and doubled run that tests it.

## Facts that I checked on main

- **An ambient ε was tried and reversed.** `crates/geom-core/src/tolerance.rs`, `Tol`'s docs: ε has to be "named in the signature of everything that depends on it" (ratified 2026-08-21, reversing an earlier "do not thread ε"). `scripts/gates/witness-not-ambient.sh` keeps an ambient read from coming back. DESIGN, *Principles*: "pure functions rather than hidden state"; `[pure-model]`: "no hidden state".
- **Scopes exist too.** `k_stats` holds a thread's role and frames in thread-locals, and `par_map` hands the role to its workers. What they change is what is recorded, not what is answered.
- **`ssi/refine.rs` refits where limb 2 refuses**, whatever stopped limb 2's bound. The refit's own budget (`SSI_MAX_STEPS`) is what ends the chain.
- `EvalOptions::member_budget` is an option of the public call that enters no key.

## Four questions

1. **How the factor gets from the public call to a question's counter.** A: an argument, down to the question's door and no further. B: a scope opened at the public door, read only by the counter's constructor. The first two facts bear on each of you, B's the harder. Count it for the offset fit alone: which signatures between the public doors and `fit_offset` gain the argument? Then for all the caps that you know of, roughly. Does a function whose *refusal* depends on the factor depend on it, in the sense that the ε ruling meant?
2. **Limb 2's bound (`HullStop::Work`).** A's first unit moves it to the new standing. B reads it as a setting, since its spending starts a refit. Which is it? Where does that leave the first unit: the offset fit alone, or with limb 3's cover?
3. **A loop with no floor yet.** Does its kernel-limit refusal carry the counter's token (A), or can such a loop not reach the door that mints one (B)? Name what each makes impossible.
4. **One sentence for the constructions.** A: a value that a cap cut short is decided on and never built with. B: a bound whose spending starts another construction is a setting, and the factor leaves it alone. Are these one rule? Write the one sentence that `[failure]` should hold, and say what it asks of the four sites in B's question 4.

If you now agree with the other on a point, say so in one line. If you do not move, say what would move you. At most 60 lines. Name no model. First line: `ROUND 3 <your label>: a-reached-cap`. Send it with `send_message` as before.
