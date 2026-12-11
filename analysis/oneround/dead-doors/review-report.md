# Review — PR 8987 `oneround/dead-doors` at `439a94aa45` (style lane)

Base `bdc488b88d`. Brief: `analysis/oneround/reposing-briefs/u0-review-brief.md` at `1eb9f2f9eb`.

## Verdict: APPROVE-WITH-FIXES

There is no MAJOR. The deletions are sound: every deleted item was callerless, and no production
code changed apart from docs, so A5 holds. The fixes needed are stale text that the deletion
left true-sounding (M1–M3), two new rule sentences that the tree contradicts (M4), and gaps in
the report: a gate obligation left without a home (M5), two row notes (M6, M7) and one more
callerless item (M8).

## What I executed, and what I only read

- EXECUTED
  - The brief's `RUSTDOCFLAGS=-D warnings cargo doc -p geom-brep -p geom-core -p geom --no-deps`.
    It fails, but only on errors that predate this diff (`dual.rs` `KinkJacobian`, `exact.rs`
    `low_bit`, `k_stats.rs` `Probe`, …), because it lacks the doc gate's flags.
  - The same build with `scripts/doc-gate.sh`'s flags (`--document-private-items --all-features`,
    `-D warnings -A rustdoc::private_intra_doc_links`): it is clean. No broken intra-doc link is
    left.
  - `bare-rounding-allowlist.sh`: OK at 779 sites / 272 in production. Its `--selftest`: OK.
  - `BARE_ROUNDING_LINES` on `conic.rs` and `carrier_resolution.rs`.
  - A compile probe in a scratch worktree. Every `pub fn` in `running` was marked
    `#[deprecated]`, then `cargo check --workspace --all-features --lib --bins` was run, and the
    uses outside `running.rs` were counted per item.
  - Name greps over every cargo root, at the base and at the head.
- READ
  - `running.rs` end to end.
  - `implicit.rs` production half (1–1598) end to end, and the test half around the deletions.
  - The whole diff, the rows, the parent's "census and cut", and the deleted gate.
- CI on the head: `gate ok`, `lint`, `test (kernel)` and `closure tests` all green. I did not run
  `system-libm-scopes` or `conic-centre-reads`; their counts are as the lint job checked them.

## The author's claims

- **A1: true.** No name was found outside `crates/` at the base. Every kept item has a
  production reader:
  - `chord_dip_charge`: `pcurve_cache.rs:1055`.
  - `circle_sphere_harmonic`: `curve_face/pose.rs:2025`.
  - the harmonic builders: `curve_face/conic_quadric.rs:457,464,523`.
  - `running_sin_cos` and `running_offsets`: `conic.rs:1031,1813,1818`.

  Every `pub` item left in `implicit` has a caller outside it.
- **A2: true** for `Rounded::abs` (`implicit.rs:1067`: `h.abs()` on a `Rounded` from `dot`) and
  for `euclidean` (`running.rs:534` only). But the sweep missed one more item; see M8.
- **A3: true as stated.** Two kept functions lost rows of a kind (N2, N3).
- **A4: counts verified for bare-rounding.** Removing the reason `door` is complete: it is gone
  from the header, from `REASONS`, from the selftest and from every `.tsv` row. No script, `yml`
  or README names `rounded-bound-reads`. What that gate held is M5.
- **A5: true.**

## MINOR

**M1 — `implicit.rs` doc still names the deleted whole-turn readers.** *(sure)*
- `implicit.rs:627-628` (`ConicHarmonics`) says "read by the whole-turn range here and by the
  boolean's conic root doors".
- `implicit.rs:1491-1492` (`CircleSphereHarmonic`) says "read by the whole-turn range here".

The whole-turn ranges were `conic_residual_extremes` and `circle_residual_extremes`, both
deleted. Only the root doors read these now.

**M2 — test and production prose still describe the sampled arc enclosure.** *(sure)*
- `sweep/tests/germ_torus_doors.rs:19-26`: the module header lists the doors "each with the row
  that holds it". Door 2 is still "a coincident pair whose sampled clearance reads definitely
  negative". The row that held this was deleted, and no sampled enclosure exists any more. The
  section banner at `:217` was edited; the header was not.
- Same class:
  - `topo/src/boolean/reduce.rs:3105-3108` (production doc) says the arc's residual range "is
    enclosed two ways (… the arc's own chord-dip bound)". `:3135-3137` says "The sampled
    enclosure … reads definitely negative".
  - `sweep/tests/ellipse_torus.rs:8` says "the rim's arc enclosure".

These were already stale at the base, since `conic_clearance` had gone. Now they have no
referent at all.

**M3 — live `work/` rows still send their reader to deleted functions.** *(sure)* The PR body
says the open rows were annotated. These five open rows were not:
- `work/oneround/site-rounding-charges-owed-a-re-posing.md:69-74` and `:168-171` (this program's
  own parent row). It lists `sample_rounding` and `conic_residual_harmonics` as sites owed a
  re-posing, and "the arc enclosure's Bernstein bound".
- `work/conic/the-certified-lanes-harmonics-of-a-conic-are-formed-about-its-centre.md:18`. Its
  work list includes `sample_rounding` and `conic_residual_harmonics`.
- `work/conic/a-section-conic-is-anchored-at-a-general-point-of-its-arc.md:93`. It lists
  `conic_residual_harmonics` among the builders to change.
- `work/germ/curve-surface-crossing-has-no-kind-pair-table.md:24`. It names
  "`implicit::conic_residual_extremes` harmonic, else sampled" as a runtime fallback.
- `work/oneround/a-meeting-on-an-arc-held-ellipse-away-from-its-anchor-is-certified-past-its-evaluators-rounding.md:51`.
  It offers `Height::running_at` as a meter.

The remaining hits are closed or parked rows, logs, dated specs, the audit snapshot, and
`STATUS.md` (generated).

**M4 — two new rule sentences that the tree contradicts and nothing enforces.** *(sure)*
- `running.rs:8-9` says the doors are read by production sites "each counted as `re-pose`".
- `bare-rounding-allowlist.sh:79-80` says "a `prod` row carrying one is `re-pose`".

Both are false for one row. `geom/src/curves/conic.rs` prod holds 12 sites under `far-centre`
alone, and `BARE_ROUNDING_LINES` shows door sites among them: `exact_vec`, `cross`,
`Rounded::exact`, and `Rounded {`. The gate does not check the sentence. This is a fresh
hand-held invariant minted by a unit that closes one.

The header sentence also calls every door call "a charge like any other", which covers
`Rounded::exact`. The `door` text it replaced said, correctly, that `Rounded::exact` forms no
charge.

**M5 — the deleted gate's subject is still live, and no gate now sees part of it.** *(likely)*
`rounded-bound-reads.counts` registered production exits of a bound outside geom-core:
- door calls, at `circle_roots`, `pose`, `implicit` (`summed_bound`), `pcurve_cache`,
  `spline_incidence` and `spline_trim`;
- the `.error` field read as a size, at `vertex_section`.

All of these sites remain. The bare-rounding gate counts door calls but not a `.error` field
read: its KNOWN GAPS exempt a `Rounded` "carried through arithmetic". So a new production
`x.error` combined by hand outside geom-core is now invisible to every gate.

The closing note of `a-rounding-bound-leaves-its-home-as-a-bare-scalar` says the gate's notes
"die with the doors they count; until then they are that row's", meaning the parent row's. The
parent row records nothing of them. The unit row did order the deletion, so this is a gap in
where the obligation is recorded, not a deviation.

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
its severity)* `Tracked::rounding` (`running.rs:511`) has no production caller:
- The deprecation probe finds no use outside `running.rs` in any workspace lib or bin at
  `--all-features`.
- A grep of `demos`, `benches`, `tools` and `interval-transcendentals` finds none.
- `pcurve_cache.rs:4437` and `:5106` call `rounding()` on a carrier net, a different type.
- Its only readers are tests: `running`'s own and `spline_incidence/rows.rs`.

The author's "second pass" checked only free `pub` items of `running`, not methods. Every other
method has a production use per the probe, including `Rounded::doubled` (`conic.rs`).

## NOTE

- **N1 — the brief's rustdoc check is wrong.** *(sure)* It cannot pass on main whatever the diff
  is, for the reasons under "What I executed". With the gate's flags, the three crates document
  clean.
- **N2 — `chord_dip_charge` has no direct row left.** *(likely)* The deleted arc-enclosure
  containment rows (`arc_clearance_tests`, `curved_torus_arc_residual`) exercised it. Now only
  `harmonic_span_box` reaches it, through `envelope_lemma_fuzz.rs:1032`. It is also housed in
  `implicit.rs` (`:612`) while its one consumer is `pcurve_cache` (Q7).
- **N3 — `CircleSphereHarmonic::frame_error` lost its only direct row.** *(likely)* The formula
  is at `implicit.rs:1595`. The deleted `a_circles_extremes_on_a_sphere_are_their_enclosure` was
  its only row asserting `frame_error > 0` on a leaning frame. It is now reached only summed into
  the slack terms (`circle_sphere_rows.rs:374-390,426`).
- **N4 — `running`'s module doc now reads as two contracts.** *(likely)*
  - New lines 3-10 say nothing at `f64` "estimates float rounding". Line 26 then says "It is a
    rounding ESTIMATE in the `f64` lane's sense". `direction_rounding` (`:58-61`) is still "The
    one home of the charge".
  - Lines 21-23 file `euclidean` under "a box of points'". It is the length of a drift vector,
    and only `net_drift` reads it. This predates the diff.
- **N5 — the unit row still says to delete two items that were kept.** *(sure)*
  `uncalled-rounding-doors-readers-and-the-door-gate-are-deleted.md` item 1 lists `euclidean`
  and `Rounded::abs`. The PR rightly kept both; the row should say so when it closes.

## Style

Questions exercised:
- **Q4** (who cites the deleted names or the old premise): M1, M2, M3, M5, M7.
- **Q5** (module docs against contents): M1, M4, N4.
- **Q3/A3** (what each deleted row covered): N2, N3.
- **Q8**: `running.rs` (1472 lines) and `implicit.rs` 1–1598 read whole.
- **Q2**: an asserted invariant nothing enforces, M4.
- **Q7**: N2's placement.
- **The fix-mints-the-defect trap**: M4. The unit that removes a hand-kept reason adds a
  hand-kept rule.

Not exercised: Q1 (a pure deletion adds no parallel), Q6 (no disclosed deviation; A2's
deviation is an improvement).

Class note: M1, M2 and M3 are one class, "prose describing a deleted reader". The sweep that
found them is `git grep -nE` over the 17 deleted names plus "arc enclosure", "sampled
enclosure" and "whole-turn range". A fix pass that fixes only the listed sites, without re-running
that sweep, is a half-fix.
