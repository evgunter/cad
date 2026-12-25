# Fixes: regions ordered by the face's sense (PR 11137)

The review is `briefs/reports/review-pr-11137.md`: APPROVE-WITH-FIXES, no silent wrong answer. Fuzz, movers and seven claims at three ε. Its probes are on `scalar/review-chart-regions-ordered-by-sense` @ `331697e7304`. 18 mutants are still running; what they show comes in a second message.

**The frozen head is released.** Everything goes on your `-fixes` branch, with section 2 of `fix-the-rest-of-a-closed-surface.md`, and the branch goes to the PR's. PR 11121 merges first: take main after it.

## Before the merge

- **Findings 1 to 3**: fmt, clippy on `topo` with all targets and features (the unused `sphere`; look for more behind it), and `system-libm-calls.sh`. If the `#[expect]` on `ScaledFace::build` stays, its pin in `system-libm-scopes.counts` goes to 3 with the reason. First see whether the call can use a scope that is there.
- **Finding 4**: the text is false and the code is right. Say it as `shared_area`'s doc has it: no reading that *walks the outline by its order* certifies anything of it, and the interior witness still answers. In the PR's body, in the row file and in the test's name and doc. Take the dumbbell (a neck under ε wide, two wide lobes, over its partner: `PositiveArea`) as a row, so that the statement has one.
- **Finding 5**: `CarrierPremise`'s doc says two things more: a caller who misstates the facing gets `SenseInverted`, whose words blame the face; and the facing is not read where the pair shares one surface key, or on a cylinder pair.
- **Finding 6**: the plane and the ring torus go into `a_sense_is_stated_against_the_charts_own_normal_on_every_kind`.
- **Finding 7**: the two sheets of `census/standing_rows.rs` get their back faces' sense, as the other sheet fixtures did.
- **Finding 8**: the body's table and the README say that a full wall's band answers from heights alone and checks no sense.
- **Style**: `build`'s match splits on `closed_surface` first, so that each of the two rules reads whole. A face asked against itself is `Facing::Same`. The broken wrap in `SenseInverted`'s doc. The two stale mentions (`work/onecopy/chart-region-refusals-that-mix-classes-await-their-split.md`, `work/charttail/declared-pair-overlap-takes-door-ones-verdict-from-its-caller.md`). The row's "Unit 5, where it stands" goes.

## Runs, once, on the head with main in

- `topo`'s fast set, `sweep`'s and `editor-core`'s, clippy on the workspace (`--exclude viewer`), the gates, the doc gate.
- The PR's own rows and the fuzz rows at 1e-6 and 1.37e-12.
- `revalue`'s slow rows only if the fast set of `editor-core` moves a count. **Three of them are red on main today** (`revalue_boss_union`, its `_apart_to_its_parting`, `revalue_plate_param_apart_to_its_parting`), and I am bisecting that: they are not yours.

Then send me the head: I read the delta and merge.

## Added 2026-12-25, from the reviewer's mutants (`reports/review-pr-11137.md`, second message)

18 mutants over `topo`'s fast set; 12 go red. Of the six that stay green, two want a row:

- **`closederr`**: on a closed surface the turn's own escalation is dropped and the outline is read on as thin. That is the case the PR body gives for refusing. A row at `Interval`: an outline on a sphere or a torus whose area box straddles the bound, with a face inside it that must not be called apart.
- **`inband`**: the facing that `census.rs`'s in-band reading of the same-side pair hands over, stated the other way round. A row on a sound pair there, which goes red as `SenseInverted`.

The other four (`spliceall`, `dropall`, `outlines`, `match`) change what is on the record or which refusal is said, and no answer: leave them. Say in the body that they are held by reading.

The six slow rows that are red at the head are main's, all six.
