(SCALAR review, PR 9142) frozen head 2072dbd8, base 3220734c

## Verdict: NOT-MERGEABLE-AS-IS

The fold itself is sound (one derivation, locus inside the held record, a dual runs nothing at rest, gates right). Two things stop it: the closure red is this PR's and its fix is a choice (finding 1), and the mint still runs the incidence read at a dual, now written down as the mint's (finding 2). One move answers both.

## Findings

**1. MAJOR, DEMONSTRATED. The closure red is the "first refusal moves" case, on an at-rest `Chart` edge over a box.**
- What moved: the seam edge (EdgeKey 2v1, a line stated on the cylinder's chart). Base: `Escalated { check: EndpointStart, predicate "carrier_endpoint_start" }`, ending "Recourse: narrow the box, or evaluate at the symbolic scalar". Head: `Incidence(Undecided { sample: NOT_A_SAMPLE, predicate "pcurve_line_chart_incident" })`, ending "Recourse: move the geometry so the boundary lies clearly on the face…". Edges 1v1 and 3v1 (`Intersection`) are unchanged.
- Why: the mint's `stated_analytic_read` (`certify.rs:2568-2570`) now runs before check 3 (`certify.rs:5810-5826`). At base it sat in the engine after the pins. Mutant "mint skips the stated read" puts 2v1 back on `EndpointStart`, so it is that read and not `canonical_of`.
- Red at default eps and at 1e-12, on both motions (translation and turn).
- Right or regressed: both readings are true at base and head (base's pcurve rows on half-edges 3v1/4v1 already report the same predicate at the same margin 0.8333). Nothing is unsound. But the edge finding now duplicates the pcurve row's finding and carries the incidence lever, where `a_boxed_motion_moves_a_finished_body.rs:166` (fork 259 item 2) pins the box recourse for an edge certificate. Over a box, "move the geometry" names the wrong lever. I read it as a regression in what is reported; moving the row's expectation edits a ruled sentence's pin.
- Reproduce: print `finding:?` in that row at both trees.

**2. MAJOR, BY-INSPECTION with a probe. Claim 2 is false: the mint reads certification, at a dual too.**
- `stated_analytic_read` (`certify.rs:5559`) calls `crate::read_incidence`, the read the pcurve-door row's item 2 lists as `Certifies` end to end. That row's 2026-12-02 measurement names this exact call as a dual path ("`mint_checks`… reads pcurve incidence today"), and `canonical_of` → `chart_pcurve_over` as another.
- It is not a construction's refusal: the image is stated, nothing is built from the read, its return is `Result&lt;(), _&gt;`.
- Pre-existing at a dual. What this PR adds: (a) the non-spline read moved out of the certify engine into the mint (`stated_analytic_bound` now `return Ok(())`, `certify.rs:5602`); (b) the README and `MintedEdge::of`'s doc call it the mint's, beside "No sample is read and nothing is certified" (`certify.rs:2546`) and "no code path at that scalar can call a certifying function"; (c) `2072dbd8` branches on the read's verdict inside the mint.
- Does `2072dbd8` let a dual build on a reading its base refuses: yes, by inspection (`certify.rs:5571-5575` against `pcurve_cache.rs:11964-11975`): in-band sample, then limb 2 refuses at the base, nothing at a dual. This was already so for a net off between samples. Probe: the rows' millimetre-off witness refuses at `f64` and `Interval` on plane, cylinder and cone, and attaches at `Dual64` on all three. That is DL5.3's design; what is left is that a dual's mint ends "off at a sample" and not "off between samples".
- Putting the read in the certify half (after the pins) restores finding 1's order and closes this path.

**3. MINOR, DEMONSTRATED. Two guarantees are unpinned, and the PR adds no row.**
- Mutant "the mint ends no spline read, definite included": green over geom-brep's 1845 unit rows at default and 1e-12, and sweep's 2958.
- Nothing pinned "a dual's reattach runs nothing". Row offered: `a_dual_runs_nothing_past_the_mint_at_the_door_or_at_rest` on `scalar/review-edge-door-r1` (commit e48317e1, `crates/geom-brep/tests/analytic_rung3_certificate.rs`), green at head; it goes red on a dual re-mint at rest.

**4. MINOR, DEMONSTRATED. The doubled sampled read costs 5–9% at `f64` and 17–34% at `Interval`** per certification of a spline net stated on an analytic chart (attach and every at-rest pass). 200 certifications, best of three, eps 1e-12, head against "mint skips the net's read":
- `Interval`: cone steep 396 vs 337 ms; on-image nets 80 vs 61 (plane), 103 vs 78 (cylinder), 118 vs 88 (cone).
- `f64`: 172 vs 164; 31 vs 28; 41 vs 38; 40 vs 38.
Disclosed in the body, with no `work/` row.

**5. MINOR, BY-INSPECTION. The body's roster of readers of the endpoint kind misses the one that went red:** `topo/src/validate.rs:3998` (`certify_undecided`) and `classify_certify` (`validate.rs:3682`), which word and end an at-rest edge finding by its check. Its "no moved refusal" rests on geom-brep and topo door rows only.

**6. NOTE, BY-INSPECTION. P3 is low for the copy-out follow-up; I would file P2.** The removed arm was the only test read of a locus's equality (`Debug` never printed it). Rows that compared through it: sweep `a_dual_body_copies_out_to_its_plain_build` (2 sites), `review_copy_out_1` (5), `review_copy_out_differential` (3); editor-core `a_dual_corpus_copies_out_to_its_plain_build` (2), `a_dual_stores_a_searched_crossing_as_its_record_does` (1); topo `copy_out.rs:597` and the helper at `validate.rs:12369`. Each now passes a copy whose locus is absent, or differs in pair, band or recorded decisions. PR 9108 keeps this compare (`format!("{locus:?}")` on its `HeldLocus`), so the fold cannot carry 9108's copy-out compare as written: the merge resolution has to pick a reader.

**7. NOTE, BY-INSPECTION. Dropping `StatedSpan::at_a_door` from the engine's errors is safe:** the four refusals it rewrites arise only in `decide_turn` (`certify.rs:5094-5140`), inside the mint, which still maps them.

## Claims
1. **One derivation: held.** `ReadSpec::of`, `resolve_spec`, `canonical_of` are called once (`certify.rs:2564-2571`); `decide_turn` only inside `ReadSpec`. `EdgeCurve::carried`'s `reading_of` (`:4080`) is on the mapped carrier. One re-derivation remains: `StatedChart::of(resolved)` at `:2568` and again at `:5830`.
2. **The mint reads nothing that is certification: falsified** (finding 2).
3. **A dual runs nothing at rest, no `Option` answered `None`: held.** Probe at `Dual64`: attach with the start a metre off is `Ok` (`ResidualExceeded{EndpointStart}` at `f64`/`Interval`); reattach with every surface stale is `Ok` (`UnresolvedSurface` at `f64`/`Interval`). `Certificate::locus` is `Some` exactly on `Resolved::Intersection` (`certify.rs:6417`) at every certifying scalar; a dual holds `Uncertified`.
4. **The order change moves nothing silently: falsified by the closure row; nothing else found.** Head sweep fast set (2958) at default and 1e-12 has no other red. Hosted `test (kernel)` on this head is green at default (9167), 1e-6 and 1e-12 (7913 each), geom-brep and topo included; hosted closure is 9990/9991 at default. Tags, rosters and `Display` key on the variant.
5. **The `2072dbd8` fix is right at a certifying scalar: held.** Mutant "no filter" reds exactly the two cone rows at 1e-12, green at default. Cost: finding 4.
6. **Locus compare lost: held as disclosed; priority disputed** (finding 6).
7. **Gates and prose: held, three prose misses** (Style 1–3).
   - `bounds-allowlist.sh` passes (40 files, 398 occurrences); 9 is 7 plus the two halves' `run` clauses (`certify.rs:2630`, `:2672`); the ledger sentence names both.
   - `policy_lane.rs` holds no compound bound.
   - Census door list is the six; its self-test is in the green hosted kernel job (not run here).
   - `Certificate`'s `Debug`: print diff of `{:?}` and `{:#?}` over six edges, two motions, at `Interval`, base against head: identical (66 lines).
   - No removed name left in `.rs`, `.md`, `.sh`, `.py`, `.yml` outside `work/`.
- **Slow-set red:** the hosted printout matches main's row (the `1v1` `TiedVertexUnread` missing, cause `CurveAlike` as its 12-10 note says). Read from the hosted log, not reproduced.
- **9108:** besides finding 6, `SpanTurn` for `CertifiedTurn` and its `Minted` tuple are textual.

## Style
Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 not done (certify.rs is 11k lines; I read the diff and the functions it touches).
1. Q5, sure. `EdgeCurve::attach`'s doc cites the README section "Every scalar's edge door" (`certify.rs:2450`); no such heading exists.
2. Q4, sure. `EdgeCurve::carried`'s doc says "The certificate is `{samples, max_residual}`" (`certify.rs:4054`); it now also holds a locus whose support is the pre-map carrier, which `Certificate::locus()` hands out on the mapped edge.
3. Q5, sure. `MintedEdge::of`: "No sample is read and nothing is certified" (`certify.rs:2546`), three lines above the sampled read.
4. Q1, sure. The "end only a definite read" filter is written twice (`certify.rs:5572`, `pcurve_cache.rs:11970`), kept in step by a doc sentence. Same class: any other caller of `read_incidence` ahead of `read_net_bound`.
5. Q1/Q7, likely. Four certifying entries with near-equal bodies: `attach`, `certify_stated` (`:2842`, mint + engine + `T::carried`), `reattach`, `recertify_stated`. `AtRest::run` is a forward to the last. The lane-taking pair is a second spelling of the door at a certifying scalar.
6. Q7, likely. Doors that keep a locus now pass whole held certificates (`NewCurve::Kept`, `SegmentCurve::kept`, `GraftDoor`); at a dual these are `Some(Uncertified)`, a `Kept` that keeps nothing.
7. Q3, sure. A unit that changes the door at every scalar adds no row (finding 3).
8. Q6, sure. The doubled read is disclosed and unscheduled; `TangentTransport::uncertified` is left with no caller, deferred to another lane with no row.
9. Q2, unsure. `stated_analytic_bound`'s "Every other carrier's read is the mint's" holds only because `MintedEdge` has one constructor; one integration row pins it (`chart_incidence::a_stored_chart_edge_on_a_moved_chart_ends_as_its_incidence_read`), no unit row.

## Executed
- Built head and base (`CARGO_TARGET_DIR=/home/user/review-target`, CI profile env, two jobs).
- The red row with a print probe: base, head at default and 1e-12, head under "no mint read".
- Head `sweep --test all` fast set at default and 1e-12: 2958 passed each, apart from the red row (my probe swallowed its assertion; its output shows the failure).
- Env-switched mutants over geom-brep unit rows (1845, both eps) and integration rows (1023, default):
  - no filter: 2 red at 1e-12.
  - filter all: 0 red.
  - bound skipped: 4 red (`analytic_net_rows`).
  - no mint read: 0 unit, 1 integration.
  - locus dropped: 0 unit, 3 integration.
  - kept ignored: 0 unit, 1 integration.
- Probes: per-scalar doors (`f64`, `Interval`, `Dual64`), timing, `Debug` print diff.
- `scripts/gates/bounds-allowlist.sh`.

**Not executed:** topo and editor-core locally (topo's test build ran out of memory at four jobs; I rely on the hosted kernel and closure runs). Sweep's slow set at 1e-12. editor-core at 1e-12 anywhere. The in-band case at `DualInterval`: my fixture panicked lifting a frame (`rigid_motion.rs:1745`), not settled whether that is the fixture or the tree.

**Method caution:** base and head first shared one target directory and cargo reused artifacts across them; every number above is from a run after a forced clean head rebuild, or from the base binary taken straight after its own build.

## Deviations
- The minted edge holds `Resolved`: better than the brief.
- The mint is private: better.
- `stored_differences` loses the locus: disclosed and filed; priority disputed (finding 6).
- Silent: the stated analytic read moved from the certify engine into the mint for non-spline carriers at certifying scalars. The body gives it as an order change only; it is the cause of finding 1 and widens finding 2. Owes a fix or a row.
- Silent: the PR adds no rows. The keep-row is on `scalar/review-edge-door-r1`.
