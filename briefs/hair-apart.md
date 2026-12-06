# Lane `heldrecords/hair-apart` — three_solids_on_one_line's two cells about 2e-16 apart

Row: `three-solids-on-one-line-leaves-two-vertices-a-hair-apart-unrecorded` (P0, M), filed by PR 8628's lane. It is on branch `heldrecords/slit-pinch-records` (`git show origin/heldrecords/slit-pinch-records:work/heldrecords/three-solids-on-one-line-leaves-two-vertices-a-hair-apart-unrecorded.md`) and reaches main with that PR. Read it whole. Also read `work/embedgate/the-embedding-question-reads-two-vertices-on-one-point-key-as-one.md` and PR 8574's ties rule (`[topology.tiers]`: the at-rest gate infers no tie, so the door that makes a meeting says so).

Branch `heldrecords/hair-apart` off `origin/main`; PR base `main`. Before you open the PR, merge `origin/heldrecords/slit-pinch-records` only if your fix needs its code. Otherwise carry the row by its id, and close it in a dated section once PR 8628 brings it to main.

Owed:
1. **Trace first, fix second.** On `origin/embedgate/gate` (a throwaway local checkout, never pushed), run `crates/topo/tests/three_solids_on_one_line.rs`'s refused rows and identify the two cells behind each `BoundaryMeetsItself` witness: which kinds (vertex, edge, face), which keys, which op minted each. Then settle which of the row's two readings it is:
   - (a) The Boolean decided them one and wrote neither a shared key nor a record. Name that door with file:line.
   - (b) The Boolean wrote a record and the test's `fold` dropped it: it re-finishes each step with `Built::of(r.body.into_body())` and no records.
2. **Fix at the right end.**
   - If (a): the door writes the record, or lands the mint on the existing key. The latter is `crossings-at-one-point-take-one-key-three-ways-with-no-shared-home`'s direction; read that row and say whether your fix is an instance of it.
   - If (b): the fold hands the next step its operand's records, as the other suites' folds do. Check whether other test folds drop records the same way (`git grep 'Built::of(' -- '*/tests/*'`), and list them.
3. **Pin it.** The rows' bodies hold the record or shared key (assert it), and tier 3′ on the body's own records passes. Show on `embedgate/gate`, with your diff applied locally, how many of the eleven clear.
4. **Evidence.** The bar in `briefs/common.md` against `origin/main`, using hosted `probe.yml` for slow sets. You may push `heldrecords/hair-apart-base` for a clean base probe (branch deletes are refused here; leave it).
5. **Report:** head sha, the two cells and their door, the fix, the per-test diff, the embedgate count, and `gate ok`. Do not merge.

Coupling: PR 8628 is editing `crates/topo/src/boolean/slit.rs` `part_riders`. Avoid that function, and say so first if you must touch it.

Review tier: single FULL review.

Standing rules: `briefs/common.md` on this branch.
