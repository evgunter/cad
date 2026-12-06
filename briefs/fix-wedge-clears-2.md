# wedge-clears (PR 8359): the last fix pass

Both reviewers re-read the fix pass at `29b0908fcb`: APPROVE-WITH-FIXES, no MAJOR, both first-round MAJORs closed, no verdict moved that should not, the tour's 85 verdicts identical to the base. What follows is the adjudicated union of what they left. Their delta probe branches are `origin/embed/wedge-clears-review-1a7fe8-delta` (P1: `delta_probe_*` rows in `tongue_rows/rows.rs` and `revolved_notch_bodies/rows.rs`, mutants in `probes/wedge-clears-review-delta/mutants.py`) and `origin/embed/wedge-clears-review-fa4ba3-delta` (P2: mutants are runtime switches `WC_MUT=<id>`, NOT for merge). Take rows by re-typing or cherry-picking hunks; merge neither branch.

`docs/prompts/implementer-discipline.md` binds as before. Commit and push after each lettered item; no history rewrite. There is no further review round: I read your delta and the hosted run, then land the row and merge. So the report matters: at most 70 lines, per letter what changed, row names, each mutant BUILT and red by name with the tree diffed clean after, the new head, the hosted run's result on it as you read it (`gate ok`, every red row by name with its `work/` row), the corrected PR body PASTED whole, sent with `send_message` at the end to `session_018u3gVFQSECnnYvnvggrF2a`. Timebox the whole pass at about two hours; where a letter says "else file", file and move on.

## A. Test gaps (taken)

**A1. A crossing through a face's inside has no fast guard** (P2, demonstrated). Mutant y2, "a routed pair is discharged unasked when EITHER cell holds no boundary of its face", turns `a_dip_through_…` (`t=5e-5 y0=0.01 d=0.05 g=0.05`, 314 splits) and `a_face_through_…` (`t=1e-3 y0=0.01 xt=1.05`, 1997 splits) `Embedded` at both scalars with the whole fast set of topo and sweep green (7846 passed). The present fast guard reads a far corner, whose cells hold boundary. Add a fast-set guard (under 0.25 s alone in the gate profile; the dip's 314-split setting is the candidate) that is red under y2 at both scalars, built from the grid row's own builder and setting rather than a second hand-written copy of the body (the present guard repeats one grid setting by hand: fold it the same way). Name it and its time in the PR body.

**A2. Nothing tells the edge's two ends apart** (P1). Mutant "the grown rectangle holds the cell and the edge's FIRST end only" leaves all 27 rows and the fast set green. Add the setting that makes the other end matter (the far-corner body with its far corner beyond the edge's second end, or the same body with the edge's direction reversed) to the far-corner grid, red under that mutant. Else file it (EMBED, P3: a guard that cannot go red) with the mutant's definition.

**A3. No crossing closes inside both faces** (both). Mutant y1, "discharged unasked when BOTH cells hold no boundary", survives every row and turns no crossing `Embedded`: every crossing row refuses at a cell holding a boundary edge. For two planes a crossing cannot close inside both; for curved faces it can. Spend at most 30 minutes on one curved body (a routed pair, one face bulging through the other away from every edge of both); if it reads never `Embedded` and is red under y1, land it as a slow row. Else file it: EMBED, P3, the mutant's definition and what you tried.

**A4. The notch row pins the one refusal measured** (both). At the mirror, `Interval`, ε < 1e-10 the whole-body assertion accepts the `P`,`T` depth refusal or a departure on `S` with either step wall at any cell. Measured there on the head: `Uncertified { S, stepR, …, Departure }`, one refusal. Your proposed commit is right: that cell reads `S`,`stepR` `Departure` exclusively, the guard is on the ε measured (1e-12), and the doc names the measured value. Name `departs_in` and `steps_depart` for what they pin once they pin one thing.

**A5. Skips by predicate become skips by name** (both; P1 demonstrated it over every setting). The turned-pose skip at `Interval` below 1e-10 passes over 82 settings, of which 23 fail on `newell_plane_residual`, 5 on `DescriptionUncertified { Escalated { SurfaceResidual } }`, and 54 build and read exactly what the row would assert. The ε ≥ 1e-7 skip passes over 78 per scalar: 54 escalate `dihedral_wedge`, 18 are refused by tier 3, 3 build and refuse, and 3 build and refuse where the row would assert `Embedded` because at that ε the setting is not the valid body the row means (`Tb` stands exactly one band over `A`). The sliver row in this same PR already does this the right way. Do the same here: a setting is skipped only where its fixture fails to build with a failure named in the row (anything else is red), every setting that builds is read and asserted, the count of each kind is pinned per scalar and ε and printed, and the expectation is computed from the setting's gap in bands at the row's ε, not from a constant chosen at 1e-9. `poses()`'s doc, `read_at_this_eps` and the dip's inline `d < 1e-2` then go or say what is true. If this cannot be done inside an hour, correct the three docs to the measured counts above and file the remainder (EMBED, P4), saying so in the report.

## B. Words that say more than was read (taken)

**B1. The control tongue's row** (`work/embedcorner/the-control-tongues-needle-face-…`). Its title gives a cause ("its needle face G is never presented beside its corners") traced on the pair `A`,`G`; the body's own refusal is `B`,`F` at `Tb–Te`, which was not traced. Keep the id; re-title it to what was read, and replace "neither the routing, the strip nor the distance asks is the cause" by what was measured: on the head five pairs refuse `Uncertified { Departure }` read alone, `A`,`G` (170 splits), `B`,`G` (6 282), `B`,`F` (55), `A`,`F` (318), `F`,`G` (3 269), and `A`,`B` is `Embedded` (P1). The `A`,`G` trace stays, as the trace of that pair.

**B2. The routed arm's comment in `Bound::pair`** (`clearance.rs`, the fourteen lines over the three-line call). It says the near vertices "were read by no arm", which is too strong, and its clause about the lens is wrong (`lens` searches `near.vertices` with no "holds" check; `stuck` filters). Cut it to the invariant: the pair is asked twice and why, and the near set of a routed pair is its shared edges. `as_near`'s doc states that invariant and cites no argument elsewhere. The argument goes in the PR body, with what did read a near vertex as other than a zero (P2's five: `present_plane`'s `Local` for a cell holding no edge; `first_order`'s one-shared-vertex arm; `planes_through`'s guard on the plane through two shared lines; `anchor`; `lens`) and the measurement that settles it (vertices put back: 73 of 251 receipts move, no verdict moves, 146 pass and the same 3 fail either way; the tour's 85 verdicts identical).

**B3. "(the strip is not needed here)"** in the clear tongue's doc and "not the strip" in the PR body: a reviewer's first trace had the strip discharge one of 73 routed pairs there. Cut both or say what was traced.

**B4. `.config/nextest.toml`'s timing comment for the notch row** says 30.9 s and 49.3 s; on the head it is 3.2 s and 4.5 s. Re-time it alone and correct the comment.

**B5. The `#[path]` double compile** (`tongue_rows/at_f64.rs`, `at_interval.rs`): "One file, compiled once per scalar" says what, not why the rows are not generic over the scalar. Either make them generic (`contact9_side_codes.rs`'s `sliver_asked<T>` shows the bound list) or write the reason in one line at the site. Your call which; say which in the report.

## C. Filings (taken)

**C1. `the-euler-op-polyhedron-builder-has-no-home`** misses the copy on the tree: `revolved_notch_bodies/rows.rs`'s `topology` is byte-identical to `tongue_rows/rows.rs`'s. Give the two one home now (a `#[cfg(test)]` module both row files read), and correct the row to what is left (the probe-branch copies). Add to the same row the second hand-written Rodrigues turn (`tongue_rows/rows.rs` `turned`, beside `contact9_side_codes.rs`'s and `sweep::test_support::turn_about`); fold it too if a home both can reach exists, else the row says where the copies are.

**C2. Bands.** `a-planes-chart-image-of-a-point-is-written-at-five-sites` and the builder row are P4 by `work/README.md` (code improvement that is not architectural; hygiene), not P3.

**C3. The routed pairs' cost.** The drum row is 1.39× base with or without the strip. One reviewer's untried cut: a routed pair's near set is one per face pair, so a cell's presentation against it could be kept per cell as `Local` is. Add it as a line to the row that tracks that cost, or file one (EMBED, P4) if none does.

## Not taken

- "Never embedded" rows accept any `Refused(_)`: they are guards against a certificate, and the rows that pin a refusal's kind are the ones named for it.
- One sentence of the call-site argument about a collapsed side: moot once B2 cuts the argument.

## Last

Merge `origin/main` if the head is behind it (a PR that conflicts with main gets no hosted run; the log merges by union locally only), read every hunk of the resolution, push, confirm a hosted run started on the head by its jobs, and read it when it lands. The PR body's gates line names the final head.
