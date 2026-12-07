# Review: PR 8716, embedchart/endpoint-census-injective (P0 main red, the endpoint census re-pin)

PR https://github.com/evgunter/cad/pull/8716, head 4bb0b4dd6f. Row: `work/embedchart/main-red-the-endpoint-census-reads-injective-at-331-and-105-since-square-run-poses.md`.
Discipline: `briefs/review-common.md` here, and `docs/prompts/reviewer-style-lane.md` on main. You are the only reviewer.

## The change (the lane's account; verify it)

The census re-pin for injective.rs goes (317, 99) → (335, 117). The 18 new reads since pin commit 58a70e904a are handled as follows:
- 12 already ask on the read: `gradient_norm`, and `present_plane`'s acute quadrant.
- 6 are made to ask: `at_its_pole`'s choice of k and its apart test, and `on_canonical_sheet`.
- −2 come from a removed read (`places_line`).
- Renames are argued in the remainder note.

The lane's case for the asks:
- Each one fails toward refusal or no bound.
- The `at_its_pole` ask is pinned by the new row `meridians_that_do_not_certify_are_not_decided_apart`.
- The `on_canonical_sheet` ask is argued unpinnable.

The CI blind spot was appended to `work/ciw/a-stored-data-change-runs-none-of-the-slow-rows-that-read-it.md`. The lane says the fix for it was priced and deferred by Ev on 11-22.

## Attack

1. **Find the 18 yourself.** Re-count independently: run the census test and diff the per-site reads between 58a70e904a and the head. Does each read sit where the table says, and does the table account for all of them?
2. **"Asks on the read."** For every read claimed to ask, check that the `is_certified()` guards *that* interval on *that* path, and not a neighbour or an earlier copy.
3. **The new asks change behaviour.** Check each against its callers:
   - `at_its_pole` now answers false on an uncertified longitude.
   - `on_canonical_sheet` now answers false on an uncertified singular latitude, so `face_extent` grants no v hull.
   
   Can either turn a previously certified body into a refusal, or worse, flip a refusal type in a way a caller reads as a certificate? The lane ran neither the census door nor the tour walk. Run at least the tour walk (`cargo run --release --example embed_walk` in demos/tour) or the fat-bar census door, unless you can show by inspection that no witness reaches these paths.
4. **Is "unpinnable" real?** Check the claim that `on_canonical_sheet`'s uncertified branch cannot be built in a test: private `SpindleSheet` fields, sealed `Lift`. Is there a test-support door?
5. **The remainder note.** Is its new text accurate and in the file's style? Is `places_line`'s removal reflected?
6. **The CI blind-spot claim.** Verify that Ev deferred the .rs-literal extension on 11-22: find the commit or the row text with `git log -S`.

Push probes to `embedchart/endpoint-census-injective-review`. Do not merge. Report via send_message to "@parent" with findings graded MUST / SHOULD / NOTE, each marked DEMONSTRATED or BY-INSPECTION.
