# Re-read: PR 10173, what the fix pass made new

Your review of `0ecd49c3269` is adjudicated. Your MINOR is repaired by a band with one side, which every classifier reads in one pass: read that as you would a new unit. CLEAR's PR 10161 is on main since, and the branch has taken it in with CIW's named decisions: read how the two met. The rest asks only a look.

- **Frozen head:** `b38356bff796b2c55364f8bc2c3d1efe278afbcb`. The author's own work ends at `cf919b41f23`, and the commit after it is a merge with main. Read `git diff 733b25eb836 cf919b41f23`, then `git show --remerge-diff b38356bff79`.
- **What was asked:** `briefs/fix-a-value-on-the-allowed-side-of-its-bound.md`. The author took the lean of its section 1.
- **Your rows** go on `scalar/review-allowed-side-2`, from the frozen head, pushed. No trailer of any kind on them; the report names no model.

## Claims to falsify

1. **One claim is one decision at every instrument.** `classify_bound` classifies once, against `predicate::Against`, a `Band` with one bit that only `Against::a_claim` sets. The verdict log, the escalation log, the probe's samples, the shape report and `Sym`'s counts each get one. Your two ignored rows are un-ignored: do they still ask what you wrote?
2. **No two-sided band moved a bit.** `sign_within` takes `impl Into<Against>` at every scalar, and a `Band` goes in as itself. Try each classifier over the lattice you used before, against the base's answers, at `f64`, `Interval`, the dual, the probe and `Sym`.
3. **The bit cannot be lost or gained on the way.** Every wrapper scalar (duals, `Sym`, `Probe`, the budget scalar) hands on the `Against` that it was given, and no caller outside `geom-core` can make a one-sided one or hand one to `decide`. A wrapper that rebuilds a `Band` out of the numbers would lose it silently: is there one?
4. **`Sym`'s own shortcuts read the side.** `sym/read.rs`'s `settled` and `deferred::defer` read parts of a margin against the band. With the allowed side read as Zero, can either settle a claim that the whole margin would fail, or defer one with a numeric reading that belongs to the two-sided band?
5. **What a held claim's sample says is true.** The door's doc says what a sample between ε and Kε on the allowed side is, that `tools/k-lint` flags nothing on it and leaves it out of its tally, and what `margin_watch` makes of it. Run both on such a sample.
6. **The merge with PR 10161 kept the tighter reading at each site and dropped only what the door replaces.** `decide_one_sided` and `Bar` are gone. Is every caller of theirs on the door with the same bound and the same strictness: the three lower bounds, the sweep, the verifier, the strict question? Did PR 10161 answer any pose that the merged head does not? Its own rows are the first place to look, and which of them the merge edited.
7. **The cue in `eval/wire.rs` is the verifier's own reading**, and removing it still reddens a row.
8. **The three rows read `band.zero()` and `band.escalate()`**, and pass at a K other than 10.

## Running things

As in the common brief. The author's last list is running beside you, so do not repeat it: your own rows, `geom-core`'s `k_stats`, `predicate` and `sym` rows with and without `probe`, and the `clearance::` rows are enough. The orchestrator runs `sweep`'s slow injectivity rows and the parity rows.

Aim for about 45 minutes. Report whole to `@parent`: the verdict on the unit as it stands, the findings with their grade and with DEMONSTRATED or BY-INSPECTION, and which of these claims you did not settle.
