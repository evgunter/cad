# Review — PR 8987 `oneround/dead-doors` at `439a94aa45` (style lane)

Base `bdc488b88d`. Brief: `analysis/oneround/reposing-briefs/u0-review-brief.md` at `1eb9f2f9eb`.

## Verdict: APPROVE-WITH-FIXES

There is no MAJOR. The deletions are sound: every deleted item was callerless, and no production
code changed apart from docs, so A5 holds. The fixes needed are stale text that the deletion
left true-sounding (M1–M3), two new rule sentences that the tree contradicts (M4), and gaps in
the report: a gate obligation left without a home (M5), two row notes (M6, M7) and one more
callerless item (M8).

## What I executed, and what I only read

- EXECUTED: the brief's `RUSTDOCFLAGS=-D warnings cargo doc -p geom-brep -p geom-core -p geom
  --no-deps` (fails only on errors older than this diff, N1); the same with `doc-gate.sh`'s flags
  (`--document-private-items --all-features`, `-A rustdoc::private_intra_doc_links`): clean, no
  broken intra-doc link. `bare-rounding-allowlist.sh` OK at 779 / 272 production, and its
  `--selftest` OK. `BARE_ROUNDING_LINES` on `conic.rs` and `carrier_resolution.rs`. A compile
  probe: every `pub fn` in `running` marked `#[deprecated]`, `cargo check --workspace
  --all-features --lib --bins`, uses outside `running.rs` counted per item. Name greps over every
  cargo root at base and head.
- READ: `running.rs` end to end; `implicit.rs` 1–1598 end to end and its tests around the
  deletions; the whole diff, the rows, the parent's "census and cut", the deleted gate.
- CI on the head: `gate ok`, `lint`, `test (kernel)`, `closure tests` green. I did not run
  `system-libm-scopes` or `conic-centre-reads`; the lint job checked their counts.

## The author's claims

- **A1: true.** No name outside `crates/` at the base. Kept items have production readers:
  `chord_dip_charge` `pcurve_cache.rs:1055`; `circle_sphere_harmonic` `curve_face/pose.rs:2025`;
  the harmonic builders `curve_face/conic_quadric.rs:457,464,523`; `running_sin_cos` and
  `running_offsets` `conic.rs:1031,1813,1818`. Every `pub` item left in `implicit` has a caller.
- **A2: true** for `Rounded::abs` (`implicit.rs:1067`: `h.abs()` on a `Rounded` from `dot`) and
  for `euclidean` (`running.rs:534` only). But the sweep missed one more item; see M8.
- **A3: true as stated.** Two kept functions lost rows of a kind (N2, N3).
- **A4: bare-rounding counts verified.** `door` is gone from the header, `REASONS`, the selftest
  and every `.tsv` row; nothing names `rounded-bound-reads`. What that gate held is M5.
- **A5: true.**

## MINOR

**M1 — `implicit.rs` doc still names the deleted whole-turn readers.** *(sure)*
`implicit.rs:627-628` (`ConicHarmonics`) and `:1491-1492` (`CircleSphereHarmonic`) say "read by
the whole-turn range here". Those ranges were `conic_residual_extremes` and
`circle_residual_extremes`, both deleted; only the root doors read these now.

**M2 — test and production prose still describe the sampled arc enclosure.** *(sure)*
- `sweep/tests/germ_torus_doors.rs:19-26`: the module header lists the doors "each with the row
  that holds it". Door 2 is still "a coincident pair whose sampled clearance reads definitely
  negative". The row that held this was deleted, and no sampled enclosure exists any more. The
  section banner at `:217` was edited; the header was not.
- Same class: `topo/src/boolean/reduce.rs:3105-3108` (production doc: the arc's range "is
  enclosed two ways (… the arc's own chord-dip bound)") and `:3135-3137` ("The sampled enclosure
  … reads definitely negative"); `sweep/tests/ellipse_torus.rs:8` ("the rim's arc enclosure").

Already stale at the base (`conic_clearance` had gone); now they have no referent at all.

**M3 — live `work/` rows still send their reader to deleted functions.** *(sure)* The PR body
says the open rows were annotated. These five open rows were not:
- `work/oneround/site-rounding-charges-owed-a-re-posing.md:69-74,168-171` (this program's parent
  row): `sample_rounding` and `conic_residual_harmonics` as sites owed a re-posing.
- `work/conic/the-certified-lanes-harmonics-of-a-conic-are-formed-about-its-centre.md:18`: its
  work list holds `sample_rounding` and `conic_residual_harmonics`.
- `work/conic/a-section-conic-is-anchored-at-a-general-point-of-its-arc.md:93`:
  `conic_residual_harmonics` among the builders to change.
- `work/germ/curve-surface-crossing-has-no-kind-pair-table.md:24`: `conic_residual_extremes` as
  a runtime fallback.
- `work/oneround/a-meeting-on-an-arc-held-ellipse-away-from-its-anchor-is-certified-past-its-evaluators-rounding.md:51`:
  `Height::running_at` offered as a meter.

Other hits: closed or parked rows, logs, dated specs, the audit snapshot, `STATUS.md`.

**M4 — two new rule sentences that the tree contradicts and nothing enforces.** *(sure)*
`running.rs:8-9` says door-reading sites are "each counted as `re-pose`", and
`bare-rounding-allowlist.sh:79-80` says "a `prod` row carrying one is `re-pose`". Both are false for `geom/src/curves/conic.rs`: its prod row is `far-centre` alone, and
`BARE_ROUNDING_LINES` shows door sites in it (`exact_vec`, `cross`, `Rounded::exact`,
`Rounded {`). The gate does not check the sentence: a fresh hand-held invariant, minted by a
unit that closes one. The header also calls every door call "a charge like any other", which
covers `Rounded::exact`; the `door` text it replaced said, correctly, that it forms no charge.

**M5 — the deleted gate's subject is still live, and no gate now sees part of it.** *(likely)*
`rounded-bound-reads.counts` registered production exits of a bound outside geom-core: door calls
at `circle_roots`, `pose`, `implicit` (`summed_bound`), `pcurve_cache`, `spline_incidence` and
`spline_trim`, and a `.error` read as a size at `vertex_section`. All remain. The bare-rounding
gate counts door calls but not a `.error` read (its KNOWN GAPS exempt a `Rounded` "carried
through arithmetic"), so a new production `x.error` combined by hand is now invisible to every
gate. The closing note of `a-rounding-bound-leaves-its-home-as-a-bare-scalar` says the gate's notes
"die with the doors they count; until then they are that row's", meaning the parent row's. The
parent row records nothing of them. The unit row ordered the deletion: a recording gap, not a
deviation.

**M6 — a row with nothing left to do is still open.** *(likely)*
`work/germ/torus-curvature-bound-splits-its-residual-term-by-term.md`: the added line says
"Nothing is left here to measure", but the status stays `open`. The board keeps a P2 row titled
after a deleted function (`STATUS.md:271`).

**M7 — the charge-gate row's new note names too few `with_charge` callers.** *(likely)*
`work/oneround/the-charge-gate-finds-charging-methods-by-their-name-prefix.md:41` lists the
callers as `pose`, `spline_trim` and `vertex_section`, and names the units that end each. It
leaves out `running::distance_toward_zero`, which calls `with_charge` (`running.rs:84-86`) and is
read by `topo::cover:2033`. That site is census U8, which waits on Q10. "Stands until its last
caller goes" therefore names an incomplete set.

**M8 — one more callerless item, in the class the author swept.** *(sure on the fact; likely on
its severity)* `Tracked::rounding` (`running.rs:511`) has no production caller. The deprecation probe finds no
use outside `running.rs` in any workspace lib or bin at `--all-features`, and a grep of `demos`,
`benches`, `tools` and `interval-transcendentals` finds none (`pcurve_cache.rs:4437,5106` call
`rounding()` on a carrier net, another type). Its only readers are `running`'s tests and
`spline_incidence/rows.rs`. The author's "second pass" checked only free `pub` items of `running`, not methods. Every other
method has a production use per the probe, including `Rounded::doubled` (`conic.rs`).

## NOTE

- **N1 — the brief's rustdoc check cannot pass on main whatever the diff.** *(sure)* It lacks the
  doc gate's flags; with them the three crates document clean.
- **N2 — `chord_dip_charge` has no direct row left.** *(likely)* The deleted arc-enclosure
  containment rows (`arc_clearance_tests`, `curved_torus_arc_residual`) exercised it. Now only
  `harmonic_span_box` reaches it, through `envelope_lemma_fuzz.rs:1032`. It is also housed in
  `implicit.rs` (`:612`) while its one consumer is `pcurve_cache` (Q7).
- **N3 — `CircleSphereHarmonic::frame_error` lost its only direct row.** *(likely)* The formula
  is at `implicit.rs:1595`. The deleted `a_circles_extremes_on_a_sphere_are_their_enclosure` was
  its only row asserting `frame_error > 0` on a leaning frame. It is now reached only summed into
  the slack terms (`circle_sphere_rows.rs:374-390,426`).
- **N4 — `running`'s module doc reads as two contracts.** *(likely)* New lines 3-10 say nothing
  at `f64` "estimates float rounding"; line 26 says "It is a rounding ESTIMATE in the `f64` lane's
  sense", and `direction_rounding` (`:58-61`) is still "The one home of the charge". Lines 21-23
  (older than the diff) file `euclidean` under "a box of points'"; it is a drift vector's length,
  read only by `net_drift`.
- **N5 — the unit row still says to delete two items that were kept.** *(sure)*
  `uncalled-rounding-doors-readers-and-the-door-gate-are-deleted.md` item 1 lists `euclidean`
  and `Rounded::abs`. The PR rightly kept both; the row should say so when it closes.

## Style

Q4 (who cites the deleted names): M1, M2, M3, M5, M7. Q5 (docs against contents): M1, M4, N4.
Q3/A3 (what each deleted row covered): N2, N3. Q8: `running.rs` (1472 lines) and `implicit.rs`
1–1598 read whole. Q2 (an invariant nothing enforces): M4. Q7: N2's placement. The
fix-mints-the-defect trap: M4, where the unit that removes a hand-kept reason adds a hand-kept rule.

Not exercised: Q1 (a pure deletion adds no parallel), Q6 (A2's deviation is an improvement).
Class note: M1, M2 and M3 are one class, "prose describing a deleted reader". The sweep that
found them is `git grep -nE` over the 17 deleted names plus "arc enclosure", "sampled
enclosure" and "whole-turn range". A fix pass that fixes only the listed sites, without re-running
that sweep, is a half-fix.
