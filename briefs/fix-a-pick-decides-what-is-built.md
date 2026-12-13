# Fix brief: PR 9170, a pick decides what is built; a certificate only checks it

Branch `scalar/a-pick-decides-what-is-built`, head `f4040b57e` (the reviewed head). The review (SINGLE FULL) is APPROVE-WITH-FIXES. Its rows are on `scalar/review-a-pick-decides-what-is-built` @ `dda4c42a7`: five rows in `spline_known.rs`, three green, and two red on purpose at the head. Every finding below is taken. The review is appended verbatim after the list.

Read `docs/prompts/implementer-discipline.md` again before you start. Foreground rule: never arm waiters or background chains for your own builds or tests; launch any job that outlives a 600 s foreground call `setsid`-detached with output to a file, then poll it in the foreground.

**Merge main first** (merge, no rebase). BOXFINISH's PR 9108 (`boxfinish/bare-fields`) has landed, and it changes the chart-row doors this PR calls. At a dual, `PcurveCache::through_the_door` runs a door's checks itself on the value channel and drops the record, where at a certifying scalar the half runs them and holds the record. Expect conflicts at sites 1 and 2. Keep this PR's rule at each site: the pick decides, the certificate checks, and a refusal is a finding. If the merge forces anything else, STOP and tell me.

## The list

1. **No picked row is left out silently** (finding 1, MINOR leaning MAJOR, demonstrated). `topo/src/boolean/spline_known.rs` `images` reads `derived_pcurve_of(body, he, band).ok()?`, so site 1's new `PcurveMintError::Certify` drops the row from `KnownPair`. That is the defect the PR closes, minted one call up. The same shape appears in two more places:
   - `pcurves/mint.rs` `seam_intersection` (~565–566): a derive refusal becomes `None` and selects the witness selector;
   - `seam_face` (~536): it `.ok()?`s `pcurve_of`.
   At each of the three, a certificate's refusal propagates as a finding: the boolean's `KnownRowUncertified`, or the site's own typed refusal. Where a derive refusal of another kind (not a certificate's) is a legitimate "no row here", keep it and say in a comment why it is not a certificate's verdict.
   - Port the review's row `a_row_picked_on_f_whose_certificate_refuses_is_the_booleans_finding`; it is red at the head and must go green.
   - Then sweep `.ok()?`, `.ok().flatten()`, `.ok()` and `if let Ok` on derive or certify results across `topo`, `geom-brep` and `sweep`, and give the hit list with each hit's disposition.
   - Measure whether any body that built now refuses: the fast sets, the tour and the slow rows of every touched file. Name each mover.
2. **`KnownRowUncertified` is classed by its payload, not whole** (finding 2, MINOR, demonstrated). `PcurveCertifyError` mixes classes, and the taxonomy says a payload that mixes classes is split (`geom-core/src/ladder.rs`, the `Refusal` doc). Class each kind:
   - in band → 1(b);
   - a definite off on a finished body's own stored row → a fault or a band mismatch, whichever the taxonomy names;
   - unsupported → a limit.
   Port `an_in_band_known_row_refusal_is_not_a_limit_no_tolerance_moves`, which must go green.
3. **Rows that raise `KnownRowUncertified`** (finding 3, MINOR, demonstrated). Port `a_row_picked_on_g_whose_certificate_refuses_is_the_booleans_finding`. Add a row that pins F's own `certify_side_row` (`spline_known.rs` ~75), and re-run the reviewer's mutant (`shared` swallowing both refusals, `continue`) to see the rows go red. Port `a_dual_reaches_the_known_rows_certificate` as well.
4. **The site-mint row is re-filed for what it is** (finding 4). It fires on everyday bodies: 14 events in 8 fast-set tests, 66 in the tour, 710 in 12 slow-set tests. Changing it would move everyday booleans, so it is a design question, C4 against DL5.3, not a P3 cleanup.
   - Re-file it at **P2, `design: true`**, with the counts and the bodies.
   - Add the second clearing arm in the same function (`site.rs` ~1111–1114, `walk_cycle` refusing, which a derive refusal reaches), and `body.rs` ~1002–1005 (the sense-flip door drops completion's refusals: the same C4 class), each with a line.
5. **Stale text that tells the old fallback** (finding 5). Correct each to what the code now does:
   - `sweep/src/blend/surgery.rs` ~6380, a user-facing string;
   - `sweep/src/path_sweep.rs` ~262 and ~428, `JointUnstated`'s text; a certificate refusal there is now an `EulerOpError`;
   - `scripts/gates/bit-identity-consumer.sh` ~23, which names `side_row_certifies' same_span`;
   - the open rows that cite `row_certifies`: `work/scalar/the-pcurve-door-is-two-functions-and-a-dual-holds-no-proposal.md` ~31 and ~55, and `work/certread/the-certification-files-hold-body-data-beside-certification.md` ~50. A one-line note is enough in another program's row; better still, a note on `work/certread/log.md`.
6. **The refusal cites its entity** (finding 6). `site.rs` ~420 files `KnownRowUncertified` under "keys of the combined or result body", but its `face` and `half_edge` are operand A's. Either carry the operand in the variant, or file it where operand keys go, so the refusal cites an entity.
7. **The row file's site-1 sentence** (finding 7): at base the mint already refused the in-band ring, and only the derive-only door `pcurve_of` moved. Say so, and say that no body that built before refuses now.
8. **Counts and wording** (findings 8 and 9): `exact_arc_rim` fires 6 times, not 3 (`onpair_plane_nurbs` ×2, `spline_pair_arc_rim` ×3, `edge_nurbs::in_band_rim_rows` ×1). At site 3, a dual's `FittedLaneUnsupported` gives carried rows for the whole face (`not_owed`): say "carried, not refused".
9. **Style.**
   - Rename `a_rim_off_the_row_is_no_shared_row` and `a_rim_across_a_closed_charts_closure_is_no_shared_row` (`geom-brep/tests/a_shared_row_is_certified_per_wall.rs` ~467, ~572): they now assert that the pick does read a shared row.
   - `side_image_of`'s doc (`mint.rs` ~730): an undecided pick is also `Ok(None)`; say so, or make it a refusal if DL5.3 calls for one.
   - `shared` certifies G inside `side_image_of` and F beside it, through the same `certify_side_row`: make it one call site for one check.
10. **The slow set.** The reviewer could not run it in a dev build. Run the slow rows of every file you touch, and the whole slow set of `topo::boolean` and `sweep` if a release-profile build makes that feasible. Run the tour's 1e-6 walk once. List what ran in the PR body.

Push, then report to the orchestrator session `session_013mPGJ2tTi93avT9LQ3X7aF` with `send_message`: the head, each item done or not and why, what moved, and what ran. Do not write the state-sync; it is mine and goes last.

## The review

The list above restates every finding and claim correction of the report (sent at 21:33Z) with its citations; the review's rows and their docs are on `scalar/review-a-pick-decides-what-is-built` @ `dda4c42a7`. Other points from the report: claim 3 held for the paths traced (each certifies through `run_checks`' `SharedRow` arm before the description is stored); `is_side_row` and the four-side probe are picks; a dual reaches a certificate at both changed call sites as at base, and answers as its base; `pair_rows` no longer certifies, an improvement at a dual. Not run by the reviewer: clippy, the python suite, the full slow set, the eps rows.
