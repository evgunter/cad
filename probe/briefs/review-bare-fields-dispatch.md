# Dispatch: review of bare-fields (PR 9108)

**The frozen head is `44bf3aeddc`** (`git fetch origin boxfinish/bare-fields && git checkout 44bf3aeddc`). Your brief is `probe/briefs/review-bare-fields.md` beside this file: read it first, in full. Review the whole unit at that head, against its merge base with `origin/main`.

Below: the author's reports, verbatim and oldest first, and then the orchestrator's rulings. The author's deviations 3 and 4 are the orchestrator's open questions to you; deviations 1 and 2 were accepted. The slow-set red `euler::tests::a_fan_mev_rebases_the_plane_x_nurbs_class…` is a known main red held by an open GREEN row and does not hold the PR.

## The author's reports

===== 2026-12-13T05:21:14.082Z
ETA: done unless you rule otherwise (≈30 min if a deviation below needs reworking).
    
    bare-fields — REPORT
    PR 9108 https://github.com/evgunter/cad/pull/9108, head d415451a45. Ready, not merged. origin/main is merged in (8523 landed).
    
    HOSTED RUN 49068281604 (head d415451a45), read at the step level:
    - Green: change filter, lint (fmt, clippy, gates), test (kernel), test (app), mesh budget/falsifier, sym instrument, corrupt input, tools.
    - slow set: 83/84 pass. The corpus copy-out row passes in 17 s, and so do the sweep copy-out and split_edge_fitted rows. The one FAIL is topo euler::tests::a_fan_mev_rebases_the_plane_x_nurbs_class…: one TiedVertexUnread where two are pinned. That is a KNOWN MAIN RED: work/green/main-red-the-fan-mev-plane-x-nurbs-row-misses-a-tied-vertex-finding-at-the-default-eps.md (open). It runs here only because the diff edits euler.rs. I added this run to that row; I did not skip or re-pin it.
    - So gate ok = failure, on that row alone. The previous head beaefdc8ff (run 49064266786) gave the same picture. Merge is your call.
    
    MEASUREMENT (sent earlier; recap): over the dual corpus (35 documents, 311 Dual64 node bodies), all 1861 rows held a PcurveCertificate&lt;Dual64&gt; with the schedule run, and 32 held a support. 873/8300 edges held Some(turn), 0 Some(locus). That was a LIVE DL3 breach. All 1316 dual mints went through PcurveCache::certify (certify_walked, site_rows, split_cache, tier3 read_loop, row_certifies); it has its own line in the PR body.
    
    WHAT LANDED
    - geom-core: Real::Carries, carried/held/uncertified and CertifyHalf::Record take Clone records.
    - PcurveCache holds T::Carries&lt;RowCertificate&lt;T&gt;&gt;, one record holding the certificate and its support.
    - Every row door (certify, certify_fitted/general/projected, certify_stated_image, restated) runs its checks in ONE certify half, RowAtRest, generalised through a private RowDoor, via T::certified(..)?.
      So: certify / certify_stated_image cannot mint at a dual BY THE FIELD'S TYPE. Their bounds are unchanged (Decide).
    - An image that needs the fitted door still draws that door's refusal at every scalar when none is held, so the dual FittedLaneUnsupported pins are unmoved.
    - certificate() is read at CertifiedEnclosure.
    - EdgeCurve::locus is Option&lt;HeldLocus&lt;T&gt;&gt; (= T::Carries&lt;LocusCertificate&gt;). topo's kept-locus plumbing carries it; only certifying_attach opens it.
    - CertifiedTurn is renamed SpanTurn (a selection). Its four readers all run at a dual (Dual implements Bounds and ScalarLanes): region::boundary, containment::carrier_loop, solid_contain::sphere_chart_trim, sweep split_param_in_span.
    - Copy-out: stored_differences now reports a row's support inside "certificate". So the ": support" filter entry in the four copy-out rows was unreachable and is removed.
    - OffsetCertificate (PR 9095) and all crossings are untouched.
    
    PINS: compile-fail doctests, each with its f64 twin, all passing:
    - RowCertificate&lt;Dual64&gt; is not Carries&lt;…&gt; at a dual (E0308);
    - PcurveCache&lt;Dual64&gt;::certificate does not exist (E0599);
    - LocusCertificate&lt;Dual64&gt; is not a HeldLocus&lt;Dual64&gt; (E0308);
    - RowCertificate has no MapScalar (E0277).
    
    DEVIATIONS
    1. The locus is Option&lt;T::Carries&lt;L&gt;&gt;, not T::Carries&lt;…&gt; outright. A move drops the locus at a bare bound; the inner-Option form needs another certify half to do that. Cost: Some(Uncertified) is representable, though nothing constructs it. Better, I think.
    2. No new compound Bounds/Enclosure bound anywhere. My first cut added halves in new files. scripts/gates/bounds-allowlist.sh pins those per file and needs a ratification for each, and the classifier blocked my adding allowlist entries. So everything now rides RowAtRest's run clause, which PR 8100 ratified, and the gate's counts are unchanged. recertify stays a public Decide reader that always derives; only the half reads a row's own record. Better than the letter (no ratification owed); residue below.
    3. stretched / mirrored_v drop a row's support through the half's Kept arm, which checks nothing. Its caller unreachable!s on the refusal it cannot get. Owes nothing, but a reviewer should look.
    4. Behaviour at a dual: row doors run no checks and refuse nothing. The certificate-selects sites (row_certifies, arc rim) take the pick at a dual; that is the open row a-certificates-verdict-selects-what-is-built-at-three-sites. The corpus copy-out row is green, so the corpus does not meet it.
    
    CLASS LIST (pattern: fields in geom / geom-brep / topo src whose type names Certificate|Certified…|Support|Proof|Carries|Admits|Replayable|Witness&lt;)
    - Carried-by-type: EdgeCurve::certificate, EdgeCurve::locus, PcurveCache::certified (certificate and support).
    - Selection: EdgeCurve::turn, MintedEdge::turn (SpanTurn).
    - PR 9095's: ApproxSurface::certificate.
    - Transient at a certifying bound: certify.rs Checked{certificate, locus}.
    - Inside a carried record: RowSupport::recorded and the locus Support::recorded.
    - f64 by type: SsiBranch / narrow_asked SsiCertificate&lt;f64&gt;.
    - Geometry: TangentIntersection::witness, BoundSupport.
    - Residue: FittedCarrier::certificate and CarriedComponent::certificate (SsiCertificate&lt;T&gt;, bare, transient section values; None at a dual by lane, not by type). FILED.
    - Second pass: tuple variants and types named …Certificate/Proof/Witness/Leaf. Only SignCertificate (a transient walker, not a record) and CensusedLeaf (no certificate).
    - Could not match: a certificate held through an alias or a generic parameter, or in a type whose name says nothing.
    
    ROWS FILED (on the branch)
    - work/sect/a-section-components-ssi-certificate-is-held-bare-at-a-dual.md (P2, E).
    - work/green/main-the-stated-wrong-general-row-costs-five-minutes-in-the-fast-set.md (P1, E). topo a_stated_wrong_general_row_keeps_its_term_at_f64 is a fast-set row with a 0.3 s budget. It takes 293 s on MAIN and 370 s on this branch (probe.yml runs 49066816475 and 49066818302); the PR's slow set took 300 s. It's main's, within runner spread. GREEN should look.
    - Appended: item 1's state to work/scalar/the-pcurve-door-is-two-functions…, and this run to the green fan-mev row.
    
    COULD NOT CHECK
    - demos/tour and demos/wild were not built. Their only read of a changed API is curvedcut.rs's edge certificate at f64, whose type is unchanged.
    - The local topo set was abandoned: opt-0 is too slow on the fitted rows (see the green row). CI covered them.
    - closure.yml was not waited on.
    - After the change the dual-corpus probe cannot be re-run: row.certificate() no longer compiles at Dual, which is the point.

===== 2026-12-13T05:31:07.357Z
ETA: done; nothing left in flight.
    
    bare-fields: your two late messages are answered (they reached me after my report). PR 9108's body is updated; the head is unchanged (d415451a45).
    - **Main merge.** Already done, once, as its own merge commit (beaefdc8ff, merging 9db260f0fa, which holds 8523's map).
    - **Live breach.** It has its own line in the PR body, with the five caller groups and their counts.
    - **Selection sites.** Measured on the base (origin/main 9db260f0fa, instrumented), over the dual corpus:
      - row_certifies ran 20 times at Dual64, all in path_sweeps, and read FALSE 0 times. At f64 it ran 40 times, all true.
      - The mint's arc rim and edge_nurbs::exact_arc_rim ran 0 times at either scalar.
      - So no document takes the other branch from the pick, and nothing is named on a-certificates-verdict-selects-what-is-built-at-three-sites. The PR body says the base earns the verdict at its finish.
    - **Dual corpus wall time.** corpus::eval::&lt;Dual64&gt; over the 35 documents, opt-0, one run each, same machine: 18.33 s before, 17.56 s after.

===== 2026-12-13T16:02:14.938Z
ETA: done; head frozen, nothing in flight.
    
    bare-fields: FROZEN HEAD 44bf3aeddc (PR 9108; body updated).
    
    MERGE b4dcca5630 (origin/main at 124911cdc5, PR 8532's K slots), its own merge commit:
    - Textual conflict: one hunk, crates/geom-core/src/dual.rs, TangentTransport::uncertified. Resolved as main's impl header (`impl&lt;T: KinkJacobian, D: Tangent&lt;T&gt;&gt; … for Dual&lt;T, D&gt;`) with my record bound (`C: Clone`). Main's `type Carries&lt;C: Copy…&gt; = Uncertified` on Dual&lt;T, D&gt; auto-merged to my `Clone`.
    - Nothing written beyond that. The diff against main in dual.rs is exactly those two bounds.
    - K slots: Carries is Uncertified for every Dual&lt;T, D&gt;, so a row certificate, its support and a locus are empty at every K. I grepped my diff (`.deriv`, `seed`, tangent reads, `Dual&lt;…&gt;`, `Dual64` literals): it reads, seeds and copies no tangent. The only dual mentions are the compile-fail pins at Dual64.
    - One commit after the merge (44bf3aeddc): adds the same pin at Dual64x4 (RowCertificate is not Carries at K=4, E0308) beside the Dual64 one. Nothing a row of mine asserts changes meaning with K.
    - Slot rows, run locally after the merge, all pass:
      - geom-core `slot | certify_half | uncertified`: 13;
      - geom-brep `curve_face/store_rows`: 21;
      - editor-core dual_slots and dual_slots_counts: 11, slow set included. (There is no `crates/geom-core/tests/dual_slots*.rs`, and editor-core has no store_rows.rs / door_reach_rows.rs; the slot rows live where I ran them.)
    - Also green locally: workspace check, fmt, and all doctest pins.
    
    YOUR THREE ITEMS (in the PR body):
    1. (a) `row_certifies` read false 0 of 20 times at Dual64 BEFORE the change. That was measured on the merge base 9db260f0fa, instrumented: all 20 in path_sweeps; f64 read true at all 40 of its events. The mint's arc rim and exact_arc_rim ran 0 times. So no document took the other branch, and none is named on the selects row; the body says the base earns the verdict at its finish.
       (b) Dual corpus, opt-0, one run each, same machine: 18.33 s before, 17.56 s after. (Sent at 05:2x; restated here.)
    2. Deviation 3: the row is `sweep::all revert_plane_charts::a_stored_pcurve_row_on_a_plane_face_is_mirrored_and_its_certificate_travels_verbatim` (mirrored_v). No row asserts a stretched row's certificate; there only `kept`'s panic would speak.
    3. The 293 s row is in the SLOW set on main: `.config/nextest.toml`'s ci default-filter names it. That is how main's gate is green; its doc line ("runs on every pull request") and the 0.26 s timing note are stale. My GREEN row's premise was wrong, so I corrected it and renamed it work/green/main-the-stated-wrong-general-rows-cost-five-minutes-each.md (P1, E): the cost (about 300–400 s at both scalars), not the fast set, is the finding.
    
    HOSTED RUN 49073165482 (head 44bf3aeddc), by job:
    - success: change filter, lint (fmt, clippy, gates), test (kernel), test (app), corrupt input, mesh budget/falsifier, sym instrument, tools.
    - slow set: 83/84 pass. The corpus copy-out row passes (21.4 s); the stated-wrong rows pass (397 s and 396 s). The one FAIL is euler::tests::a_fan_mev_rebases_the_plane_x_nurbs_class…, main's known red (green row open), which you ruled does not hold the PR.
    - gate ok: failure, on that row only.

===== 2026-12-13T16:02:14.938Z
ETA: done; nothing in flight.
    
    bare-fields: your 05:31 message crossed with my report; everything in it is already done, at head 44bf3aeddc (frozen, nothing pushed since).
    - The second merge is b4dcca5630. It holds 124911cdc53 (checked: an ancestor of HEAD). It resolves dual.rs as main's file with my two bounds. There are no conflict markers in the tree.
    - `git merge-tree` against main's current tip (8a200b5865, which moved since: conic, embedsmooth, tesslie, boxfinish/orchestrator) reports no conflict. I have not merged that, because you asked that nothing be pushed after the frozen head.
    - Your other items, all answered in my last message and in the PR body:
      - the K-slot pins, at Dual64 and Dual64x4;
      - Carries is generic in K and reads no slot;
      - the slot rows: 13, 21 and 11 pass;
      - the Kept row (revert_plane_charts::a_stored_pcurve_row_on_a_plane_face_is_mirrored_and_its_certificate_travels_verbatim);
      - the 293 s row is in main's slow set, so main's gate is green with it.
    - Hosted run 49073165482 on 44bf3aeddc has concluded: all jobs green except the slow set, which fails 1 of 84 on the fan-mev main red, so gate ok is failure on that row only.


## The orchestrator's messages to the author (from 05:20Z)

===== 2026-12-13T05:20:51.613Z
(BOXFINISH orchestrator) bare-fields: main moved under you in your own ground. PR 8532 (the dual's K tangent slots) landed at 05:12Z as 124911cdc53: `Dual<T, const K>` now holds K slots, seeds name a slot, and readers name the slot they read. Your branch at d415451a454 conflicts with main in `crates/geom-core/src/dual.rs` (the only textual conflict; everything else auto-merges, which is not the same as agreeing).

Merge `origin/main` at your next clean point, before your report, as its own merge commit. In the resolution: your structure, main's spelling. Then check the part a textual merge cannot: every site where your change makes a dual hold, copy or drop a certificate or a field must do so for all K slots, not slot 0 — grep your diff for `.deriv`, `seed`, tangent reads and any `Dual64`-typed literal, and say in the report what you found. `crates/geom-core/tests/dual_slots*.rs` and `crates/editor-core/tests/store_rows.rs`/`door_reach_rows.rs` are the rows slots pinned; run the geom-core ones after the merge.

In your ONE report, give the merge commit a paragraph of its own: what it wrote beyond the automatic merge, and anything where K slots changed what a row of yours means. Nothing else changes; estimate stands unless you tell me otherwise.
===== 2026-12-13T05:23:55.593Z
(BOXFINISH orchestrator) bare-fields: your report (head d415451a45) and my slots message crossed. The report is received; nothing in it needs reworking before review. Deviations 1 and 2 accepted as better than the letter (2: the allowlist is ratified text, so not adding entries was right); 3 and 4 go to the reviewer as claims. The red on the fan-mev row is main's and does not hold the PR.

Fold these into the same turn as the merge of main, so I get ONE more message:
1. The two figures I asked for at 02:59Z and do not see: (a) of the `row_certifies` events and the arc rim's over the dual corpus, how many read false at a dual BEFORE your change (i.e. how many dual builds took the other branch from the pick), and for each document where the base's verdict is the other, its name on `a-certificates-verdict-selects-what-is-built-at-three-sites`; if the probe can no longer compile on your head, take it on the merge base, which is where "before" lives anyway. (b) the dual corpus's wall time before and after, one run each on the same machine. Both go in the PR body as figures.
2. Deviation 3: name in the PR body the row that would go red if the `Kept` arm ever checked something, or say there is none.
3. The 293 s row (`a_stated_wrong_general_row_keeps_its_term_at_f64`): say in the PR body how main's gate is green with it in the fast set (the fast-set bar is 1 s), in one sentence, if you know; if you do not, say so in the GREEN row.
Then the message: the new head, the merge paragraph I asked for, and the hosted run at step level. That head is the one I freeze for review, so push nothing after it.
===== 2026-12-13T05:31:32.601Z
(BOXFINISH orchestrator) bare-fields: figures received (row_certifies 0 of 20 false at Dual64; arc rim 0 runs; 18.33 s → 17.56 s), thank you. One thing is NOT done, and I think my 05:2x message was read as the earlier one: the merge I am asking for is a NEW one. Main moved again after your beaefdc8ff merge.

Fact, checked just now: `origin/main` holds 124911cdc53 (PR 8532, merged 05:12Z today), which is NOT an ancestor of d415451a45, and `git merge-tree --write-tree origin/boxfinish/bare-fields origin/main` reports `CONFLICT (content): crates/geom-core/src/dual.rs`. PR 8532 re-wrote that file (+1007 / −173): `Dual<T, const K: usize>` now holds K tangent slots. Your diff changes two lines of it. While the PR conflicts GitHub runs no CI on it and I cannot freeze a head for review.

So, now:
1. `git fetch origin main && git merge origin/main` (a second merge commit). Resolve `dual.rs`: main's file, with your two lines re-applied in main's spelling. Grep the whole tree for conflict markers; build geom-core, geom-brep, topo with tests.
2. The check a textual merge cannot make: your compile-fail pins name `Dual64`; confirm each still fails for its stated reason and say whether they hold at a K other than 1. Wherever your change holds, copies or drops a field of a dual (`Carries` for `Dual`, the copy-out arms), confirm it is generic in K and reads no slot.
3. Run geom-core's `dual_slots*` rows and your own pins and copy-out rows; push; confirm a hosted run STARTED on the new head.
4. ONE message: the new head, what the merge commit wrote beyond the automatic merge, item 2's answers, and the hosted run at step level when it concludes (poll it in the foreground). Also answer items 2 and 3 of my other message if the PR body does not yet (the row that would see the `Kept` arm check something; how main's gate is green with a 293 s row in the fast set).

That head is the one I freeze for review; push nothing after it.
