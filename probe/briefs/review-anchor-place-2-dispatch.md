# Dispatch: review of anchor-place (PR 9047), on the head after its fix pass

**The frozen head is `68f8b03c043`** (`git fetch origin boxfinish/anchor-place && git checkout 68f8b03c043`). Your brief is `probe/briefs/review-anchor-place.md` beside this file: read it first, in full. It is the brief the unit was first reviewed under, unchanged; where it says "the FROZEN HEAD named in your dispatch message", that is the head above, and where it names a branch for your rows, use **`boxfinish/review-anchor-place-2`** instead. `probe/briefs/review-anchor-place-dispatch.md` holds the author's first report, which the brief refers to.

You review the WHOLE unit on this head, every claim in the brief, not only what changed. The unit has been reviewed once, on `5d503e3cb0`, and fixed; the adjudicated findings of that review and the author's account of each fix are below. They are two more hypotheses for you to check against the tree: for each, say whether the fix closes the finding, half-closes it, or mints a fresh instance of it; and do not let them narrow what you look at. The head also holds a merge of main and of the earlier review's rows (`boxfinish/review-anchor-place` @ `1457f93d3a`).

Three things on this head that the brief could not have asked about:

- **The class fix changes CI for every PR.** `.github/workflows/ci.yml`'s lint step now runs its first, gating clippy UNFORCED (`-D warnings` with no `--force-warn clippy::disallowed_methods`) and the forced JSON passes after it; `scripts/gates/conic-centre-reads.sh` holds that wiring. Check: (a) a new unannotated call to a path a `clippy.toml` lists is RED in the step as the workflow runs it, at a scope other than the author's `-p topo`, in a crate other than topo, and in test code if the roots deny it there (the author's ten plants; plant your own); (b) the two censuses still read every site, annotated or not (their counts on the head against the base); (c) what the change costs: the first and second clippy invocations no longer share arguments, so the second may no longer replay from cargo's cache — measure the lint job's clippy step on this head against a workspace-scope run on main (the bar for a PR's CI is 15 minutes, 25 for a diff that seeds geom-core); (d) whether any OTHER open branch or main itself holds an unannotated call that this makes red (the author ran one plain workspace pass on its tree, green).
- **Two items were ARGUED, not taken** (15: `None` has one meaning; 16: the census rows at exactly the `CertifiedEnclosure` impls) and one SPLIT (18). Say whether each argument holds.
- **The clamp was removed** (item 5) on the argument that an anchor's coordinates sum finitely inside the session box. Is that argument true of every caller, and does a row see it?

Report as the brief says (verdict first; MAJOR / MINOR / NOTE, each DEMONSTRATED or BY-INSPECTION; deviations; the rubric; `## Style`; what you executed; rows pushed), plus one section, **"The earlier findings"**: one line per item of the list below, CLOSED / HALF / NOT / FRESH INSTANCE, with how you know.

## The adjudicated findings the author fixed from (sent 04:52Z 2026-12-13)

(BOXFINISH orchestrator) Anchor-place, PR 9047: the review of `5d503e3cb0` is in. APPROVE-WITH-FIXES: the slide, the door and the numbers hold (your slide against a replica of main's deleted `chosen_point`, 200,000 anchors × 2 kinds, bit for bit; the dual scalars do not compile through the door), with ONE MAJOR. This is the ONE fix list; the freeze is lifted. First merge `origin/main`, then `origin/boxfinish/review-anchor-place` (`1457f93d3a`: four rows in `geom_brep::extent::anchor_rows`).

A. MAJOR: THE GATE DOES NOT RED WHERE CI RUNS IT
1. A new production caller of the slide, or a second door, with no `#[expect]`, PASSES the hosted lint job. `ci.yml`'s lint step runs every clippy pass with `-D warnings --force-warn clippy::disallowed_methods`; the force-warn overrides the crates' `deny` and `-D warnings` does not raise it; the two censuses that read the forced reports do not hold these paths (`conic_centre_census.py` sets them aside in this PR; `system_libm_census.py` reads libm only). Demonstrated with nine plants in `topo` (a second caller, a second door, `use … as` of each, `<AnchorPlace<_>>::new`, a call through a re-export, each function pointer taken bare, a door in generic `T: CertifiedBounds` code): plain `cargo clippy -D warnings` reds all nine; the lint step's exact sequence for `-p topo` exits 0 on every command. Your mutation check was plain clippy, which CI does not run on these crates. And inverted: an ANNOTATED new site reds (`system-libm-scopes.counts`), the unannotated one does not.
   Owed: the final state is that an unannotated site of a `clippy.toml`-listed path that no census counts reds in the hosted lint step. That is a class (`scripts/gates/README.md`'s hazard-site rule is inert there for any listed path no census counts; these are the first such paths), so fix the class if it is in reach: the forced report is already on disk, and an expected site emits nothing, so every `disallowed_methods` diagnostic left in it is either a census's or a defect. Read PR 8965's rule first, and shape it to that. Prove it by the nine plants through the lint step's own command sequence (not plain clippy), plus one annotated plant, and say what each does. If the class fix is not yours to make where you stand, make this unit's paths red and file the class on the program that owns `scripts/gates/` (`work.py territory --files -`), and tell me which program so I can note its log.
   Then correct the four sentences that say clippy reds a site: PR body item 6, `geom-core/src/real.rs` near 2360, `clippy.toml` 49–52, the `AnchorPlace` doc.

B. ROWS
2. `anchor_rows::at_sym_the_slid_axis_point_is_on_the_axis_as_an_identity` is titled as the place being its own unknown and stays green with the step made a literal; its last assertion pins the middle bit for bit, the choice the sentence says is free. Re-cut it to what it holds (the reviewer's `at_sym_a_reading_through_the_slid_point_does_not_revalue` now holds the unknown), and drop or justify the assertion that pins the choice.
3. The deleted `interval.rs` row was the only pin of the skip conditions (poisoned, unbounded, point); the reviewer's rows pin all three. Keep them; say in the body that the coverage moved.
4. No compile-fail pin is in the suite for the type's headline claim: add the pins (`AnchorPlace::new` at `Dual<f64>`, `Dual<Interval>`, `Sym<Dual<f64>>`, `Dual<Sym<Interval>>`, and a struct-update from an `Interval` door).
5. No row runs the clamp (green without it; it bites only where `lo + hi` overflows): one row at a near-MAX anchor, or remove the clamp if nothing needs it and say which.
6. `shell_reference_rows` (`props.rs` near 10904 and 11019) pass `None` for the place under `QuadLane::certified()`: if they run at `Interval` they measure as no production scalar does. Check; fix or say why not.
7. The conic census's self-test has the slide case only: add the case the reviewer demonstrated by hand (a conic-centre read under an `anchor_place:` reason still reds).

C. SENTENCES
8. The ledger (`real.rs` near 2386), the filed row and the body say `rounding_bound`'s lever "bounds the rounding of the closed form actually computed about that datum". It is not that datum: the closed form slides the surface MOVED by `−about`, and `rounding_bound` slides the stored one again, a second place read (at `Sym`, three fresh unknowns per face per call). Correct all three.
9. Not stated anywhere: a plane with loops goes to `planar_face` before `face_anchored`, so the slide's PLANE arm has one production reader, `rounding_bound`, which is the leak; and `AtRestPolicy::anchor_place()` is public and unlisted, so only the slide's listing stands between the door and a use. State both in the ledger entry.
10. At `Dual<Interval>` the anchor is read whole, so PR 7659's 1e-12 widths stand there: same as main, stated nowhere. One sentence in the unit row and the policy doc.
11. The two policies' `#[expect]` reasons say where the door is minted, not why the result is the same set, which is what `clippy.toml` says a site says. Re-word.
12. PR body, Sweep: "a midpoint can only come back as a `T` through `from_computed` or `from_f64`" is false at concrete `Interval`: `Interval::from_bounds(m, m)` and `Interval::point(m)` are read by neither gate (`geom/src/surfaces/nurbs.rs` near 1857, `geom/src/curves/nurbs.rs` near 2205, `geom-brep/src/patch_bound.rs` near 365), the spelling `chosen_point` itself used. Re-run the sweep at that shape, list every hit with its disposition, and correct the sentence.
13. `work/onehome/real-chosen-point-…-no-gate.md` near line 68 names `bounds-allowlist.sh`'s `ANCHOR_PLACE_SITES`, which was withdrawn; say what holds the line after item 1. `topo/src/props.rs` near 8723: "two of the eleven doors … the other eight" is nine.
14. The Sym measurement (20 reads at `Sym<Interval>` in the tour) cannot speak for a document that reads many, and nothing guards it: at the claim site either a guard, or the sentence saying why it can have none; if a decision's cost can turn on it, file the row.

D. STYLE: take or argue each in one line
15. `Option<AnchorPlace>`'s `None` says two things ("nothing to read" at `f64`/`Probe`, "not permitted" at a dual), while `Sym<f64>` answers `Some` for a door that reads nothing there.
16. `extent.rs` `wiring_rows`: pointer-identity rows at `f64` and `Probe` pin a door no policy mints; they read as existing for the door census's roster.
17. `real.rs` near 2377: "this entry and the one call site are what hold the line" is a comment doing a type's work; the entry is 50 lines for a 9-line read. Once item 1 holds the call site, shorten it to the invariant.
18. The door is fetched at four sites and threaded through six signatures to reach one call, and `quad_lane` fetches the concrete `Interval` policy's answer before its plane early-return.

Then hosted CI polled in the foreground, and ONE report: head sha, each item TAKEN or ARGUED, what ran (the plants through the lint sequence in particular), rows filed. Time estimate on the first line of your first reply. A second review of the whole unit reads your fix-pass head, so freeze it when you report.

## The author's fix-pass report (06:05Z 2026-12-13), verbatim

anchor-place FIX-PASS REPORT. PR 9047, head 68f8b03c04, FROZEN. `gate ok` GREEN (CI 49072072352; the ci.yml change made it a full-workspace run). Main and boxfinish/review-anchor-place (1457f93d3a) merged first.

A1 MAJOR — TAKEN, class fix in reach, made.
- Premise: the reviewer's "an expected site emits nothing" is false. A forced pass reports annotated sites too (all three of mine are in the forced JSON). So the forced report cannot tell annotated from unannotated; only an unforced pass can.
- Fix: the lint step's first (gating) clippy is now unforced: `cargo clippy $SCOPE --all-targets --all-features -- -D warnings`. Each root's deny then reds every listed path with no #[expect], and stale expects. The forced JSON passes after it still feed both censuses.
- Before changing it: a plain workspace pass (`--workspace --exclude viewer --all-targets --all-features -D warnings`) was green on today's tree. On CI, lint ran at SCOPE --workspace, gating pass green, conic census 174 reads/55 files at pins, libm OK.
- scripts/gates/conic-centre-reads.sh (which required every pass forced) now holds one unforced gating pass plus the rest forced. Self-test plants the gating pass forced (red) and a second unforced pass (red); selftest OK.
- ci.yml and that gate are CIW's territory: done here as the class fix, so note CIW's log. Shaped to 8965: no table; the site's #[expect] carries the decision.
- PLANTS, through the step's own `run:` block extracted from ci.yml (bash -eo pipefail, SCOPE=-p topo), each appended to topo/src/props.rs:
  - p1 second caller, p2 second door, p3 `use … as` slide, p4 `use … as` door, p5 `<AnchorPlace<_>>::new`, p6 a crate re-export, p7 slide as a bare fn pointer, p8 new as a bare fn pointer, p9 a door in generic `T: CertifiedBounds` code: every one exits 101 with "use of a disallowed method <path>".
  - p10, an annotated caller: no disallowed error. system-libm-calls.sh reds it on the scope count (4 vs 3): the inversion. That counts file is a per-file table under 8965, filed on CIW (system-libm-scopes-counts-is-a-per-file-copy-of-every-disallowed-methods-scope).
  - p1 through MAIN's step sequence: no disallowed error.
  - Clean tree at -p topo alone: exit 1 from a frame-mint census line (topo/src/region.rs, revolved_notch_bodies/rows.rs), identical with and without plants, absent at CI's scope. A local narrow-scope artifact, not this change.
- Four sentences corrected: PR body item 6, ledger (real.rs), clippy.toml comment, AnchorPlace doc.
- conic_centre_census.py keys its anchor-place exclusion on the PATH. Its self-test now has the slide case plus (B7) a conic-centre read whose note names an anchor_place reason: still red.

B ROWS:
2 TAKEN. Mine re-cut as at_sym_the_slid_axis_point_lies_on_the_stored_axis_as_an_identity: (c−o)×d Zero whatever the station, plus slid point <1e-11 wide (a place was read, not the anchor whole). The middle-pin dropped. Mutation (no place read) → red.
3 TAKEN. The reviewer's rows kept. an_anchor_with_no_readable_place_… compared Interval::repr_bits, which bit-identity-consumer.sh reds (retired channel); now compares ends plus is_certified, which still catches laundering. The body says the skip coverage moved there.
4 TAKEN. Compile-fail doctests on AnchorPlace: new at Dual64, DualInterval, Sym<Dual64>, Dual<Sym<Interval>> (E0599); struct update from an Interval door (E0451); plus a passing Interval/Sym<Interval> case. All 6 run.
5 TAKEN, clamp REMOVED. At f64 mid_param lies in [lo,hi] unless lo+hi overflows (its doc); an anchor is a mean of loop points inside the session box, so its coordinates sum finitely. Said in the body.
6 TAKEN. Both run at f64 (Body<f64>, QuadLane::<f64>), so None was already production's answer; they now ask `<f64 as AtRestPolicy>::anchor_place()`.
7 TAKEN (see A1).

C SENTENCES:
8 TAKEN in ledger, filed row and body: rounding_bound slides the STORED surface again, a second place read (3 unknowns per face per call at Sym), not the closed form's datum (that one slides the surface moved by −about). Not admitted.
9 TAKEN in ledger: plane arm's only production reader is rounding_bound; AtRestPolicy::anchor_place is public and unlisted, so the slide's listing is the only thing between door and use.
10 TAKEN: unit row and the policy doc. The doc states it as an invariant (the slid datum carries the anchor's whole width at Dual<Interval>), with no PR number.
11 TAKEN: both policy reasons now say the door is spent only by the slide, whose carrier is the stored set at every place.
12 TAKEN. The sentence is corrected.
- Third sweep: every Interval::point(…)/from_bounds(x,x) in crates/ production (502), narrowed to a midpoint argument on the line or within the 12 lines above. 13 hits, each disposed in the body: NURBS rational-slope cell origins (curves/nurbs read_span_deriv, surfaces/nurbs restricted_jet), mean-value/Krawczyk centres (ssi/enclose ~1704, ssi/four ~320/368/371), section_bounds ~794 station and ~810 Poincaré–Miranda centre, net.rs ~300 origin, patch_bound ~365 cfg(test).
- All are inside one operation whose true result doesn't depend on the point, at concrete Interval. Added as evidence to points-are-chosen-out-of-a-box-values-enclosure.
- Blind spot stated: >12 lines or another binding, or other constructors (from_certified, hull).
13 TAKEN: the ONEHOME row says what holds the line now (clippy listing plus gating pass); "the other eight" → nine.
14 TAKEN as a sentence plus a row. No guard is possible: whether an unknown moves a decision is a property of what each document decides on. A cost can turn on it, so filed work/boxfinish/at-sym-each-face-anchor-mints-unknowns-a-margin-through-the-slid-datum-cannot-cancel.md (P3, suggests a k_stats count).

D STYLE:
15 ARGUED. None has one meaning, "no place is read at this scalar"; only the reason differs, and the dual's half is the type's (no constructible value, pinned by B4). Sym<f64> answers Some because the impl is generic over Sym<T>; telling it apart needs specialization. There the door meets a point bracket and keeps the coordinate (the reviewer's at_a_point_valued_sym row pins it).
16 ARGUED. The door census's Formed::CertifyingScalars requires rows at exactly the CertifiedEnclosure impls, and AnchorPlace::new is a public constructor callable at f64 and Probe, so the rows pin what any minter there would hold.
17 TAKEN. Ledger entry 50 → 36 lines: the invariant, necessity, decides-nothing, the admission test, what holds it, and the leak.
18 SPLIT. TAKEN: quad_lane fetches after its plane return. ARGUED: threading through six signatures is the brief's "no bound climbs" price; the alternative is AtRestPolicy on the Decide chain.

ROWS FILED this pass: the BOXFINISH Sym-unknowns row above; the CIW counts row (filed earlier, cited above). Updated: boxfinish rounding-bound row (corrected), points-are-chosen (evidence), unit row (Dual<Interval> sentence), ONEHOME closed row.
RUN: anchor_rows+wiring_rows 9/9; doctests 6/6; topo shell_reference_rows+door census 13/13; all scripts/gates green; conic-centre-reads and conic census self-tests OK; clippy -D warnings (geom-core/geom-brep/topo, all features/targets); plain workspace clippy green; plants as above; hosted gate green.
Scratch worktrees removed; no background jobs. Holding at 68f8b03c04.
