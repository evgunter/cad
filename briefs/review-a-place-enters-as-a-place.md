# Review: a number the code chose, or found, enters as what it is

Common brief: `briefs/reviewer-common.md`. Verification follows `docs/prompts/ci-and-merging.md`: run what can tell you something. The frozen head and the PR are in your prompt. Parent row: `work/scalar/from-computed-claims-a-zero-tangent-at-a-dual.md`. Implementer's brief: `briefs/a-place-enters-as-a-place.md`, which has what each mark may become. Rule: `crates/geom-core/README.md` DL5.1 to DL5.3.

**In one line.** Some twenty places handed an evaluator a computed `f64` as a scalar whose tangent is zero, which can be false. Each now takes it as what it is: a place that the code chose (the evaluator takes the `f64`), a number that a search found (a private step, under a bound that no dual meets), or the whole reading is on the values, and only a selection leaves it.

## Claims to falsify

1. **A place is a place, a found number is found.** For each mark that went: who reads what was evaluated there? Can any of it be stored, returned as geometry, or read with its tangent? This is the claim that would lie quietly. Follow each to its callers, across crates.
2. **A place's reader decides the same wherever the place had been** (DL5.2). The code says it in a line at each site: try to make two places that decide differently.
3. **A reading that moved to the value channel hands out a selection and nothing else** (a sign, a parity, an index). Look for a margin, a point or a parameter that leaves with it, and for one that is compared later with a number that has a tangent.
4. **No dual reaches the private steps.** The bound is on the step itself, and not only on today's callers; the gate's list (`FROM_COMPUTED_FOUND_STEPS`) names a step that is as narrow as it could be.
5. **At `f64` nothing moved, to the bit.** Build the base beside the head and compare on inputs of your own.
6. **At `Sym` a chosen place is now a number, where it was an unknown.** Which identities prove now, and is each true? A place that was chosen *from* a value that moves (the middle of a span, a foot) is no constant: does any such enter by the door for constants?
7. **At a dual**, on real curves and bodies: what a reader gets at each group, against a difference quotient at two step sizes, or the compile error that keeps it out.
8. **`project_seed`'s bound**, if it was narrowed: whoever wrote that the width is meant, and whether Ev ratified it. The doctest now shows the other side.
9. **The marks and the rows agree**: each mark that stays names an open row that says what is left; what the unit left as "no place" has its reader named.
10. **The rows (tests) would have caught it**: put the old line back at each group and see it red, or not compile.

The rest is yours: the style lane, and whatever the diff shows you that this list does not.
