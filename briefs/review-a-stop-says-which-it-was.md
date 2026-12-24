# Review: a search that stops says whether it met its floor or its cap

Common brief: `briefs/reviewer-common.md`. Verification follows `docs/prompts/ci-and-merging.md`: run what can tell you something. The frozen head, the PR, and which part it is (G, `geom-brep`; S, `sweep` and `editor-core`; T, `topo`) are in your prompt. Row: `work/scalar/a-reached-cap-has-no-typed-refusal-of-its-own.md`, units 5 and 6, with "Unit 4: a floor is not a cap" for the form. Implementer's brief: `briefs/a-stop-says-which-it-was.md`, which has the rule, what each site owes, and what a lane leaves alone. Text: `docs/DESIGN.md` `[failure]`, "A cap decides whether there is an answer, never which", `[failure.taxonomy]`, `[tolerance.recourse]`.

**In one line.** A search stops because what is left is too small to matter (its floor), or because it was allowed no more work (its cap). At the part's sites one refusal said both; now each says which.

## Claims to falsify

1. **No answer moved.** An input that built on the base and refuses at the head, or the other way round, or that reads another value, is a MAJOR unless the PR names it. Compare base and head on inputs of your own at each site, at the default ε and at a coarse and a fine one, and through to what the operation answers.
2. **The floor is a floor.** At each: no answer below that width could change what is decided. Try to build one where more work does answer (raise the cap, lower the floor): then the floor is a cap by another name, and the advice that goes with it is false.
3. **The cap is a cap.** At each: spending it only refuses, and more of it could answer. Ask it of a budget that is spent *per attempt, per cell or per seed*: does one that spends it give way to another, whose answer stands? Does a bound decided by it pick a value further down?
4. **Which is asked first.** A search that ends at both says the floor. Look for an order of tests in which it says the cap, and for a floor that is read off a margin that the search has not finished reading.
5. **Every consumer.** For each new or renamed variant: each `match`, `matches!`, `Err(_) =>`, `ok()`, `is_err()`, `unwrap_or` and `?` with a conversion, up to the words that a person reads, across every crate of the workspace, the Python binding and the viewer among them. Look hardest for those that **swallow** a refusal. PR 10672 missed such ones four times.
6. **The words.** What a person is told to do is true of the stop that happened: a floor does not promise that more work helps, and a cap does not ask for another tolerance without a reason. A new tag or a changed one in a public type is named in the PR.
7. **What was left as it is** (a cap with no floor, a site that needs a design, a stop made one on purpose): the reason holds. Read the tracker row or commit that it cites.
8. **The rows can fail**: the cap asked first, the spent arm taken out of each consumer, the floor's margin dropped. A row that says "no input reaches this" is a claim: try for one.
9. **The row in the tracker** tells the truth, site by site, and takes out of "The sweep for a fifth" only what was done.

The rest is yours: the style lane, and whatever the diff shows you that this list does not.
