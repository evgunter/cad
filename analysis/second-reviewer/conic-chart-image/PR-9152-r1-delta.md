# PR 9152, delta read: R1's report, as delivered (2026-12-13T21:08:52Z, by send_message to the orchestrator; recovered verbatim from the reviewer's transcript)

# Delta read r1 — PR 9152 at 53e9aa2c58 (diffed against a9c8ce8769)

## Verdict: APPROVE-WITH-FIXES

Both MAJORs of my first report are closed, demonstrated. Nothing on this head is a wrong answer. Three small things are owed (below); none needs a design change. Probe head: `conic/review-9152-r1` at f1b444499c.

My scratch and build were lost between the two reads (fresh container), so every number here was re-taken on this head. The base column of the centre-held table is my first read's, taken at a3f6d07a0d, not at a9c8ce8769.

## Owed

**FIX-1 (MINOR). Item M and the compact `Debug` have no home.** After your 20:55Z ruling, "deferred to `FirstDegree`" is a deferral with no schedule. `mesh/src/memo.rs:1173` still keys by `jet_at(0)`, the PR body still says the compact form is "asked of that lane", and `work/` has no row naming either (`grep -rn FirstDegree work/` is empty). M is cost, not a defect (claim 5). It needs a row or the three-line change, and the body's sentence corrected. sure.

**FIX-2 (MINOR). Two terms of the new envelope have no row.** `pcurve_cache.rs:6884` (`plane_along_envelope`). DEMONSTRATED by mutant, over 77 rows (`a_far_sections|a_conic_images_channels|pcurve_cache::tests::|plane_a_radius|pcurve_conic|harmonic_sup_rows`); likely for the whole suite.
- Normal component of the miss zeroed (`−G_n`, the off-plane distance): 77 of 77 pass. A carrier 0.9 ε off its plane would then certify with an envelope near 0.
- Frame-rounding charge zeroed: 77 of 77 pass.
- Mid-span only: killed, by row H and by `harmonic_sup_rows::plane_a_skew_unequal_pair_reads_its_singular_value`. So item H holds for the in-plane terms it names.

**FIX-3 (NOTE). The envelope reads below the 60-digit sup, and below the sampled max, at rounding level.** `PcurveCertificate::envelope`'s doc says "Always ≥ the true sup, hence ≥ `max_residual`". DEMONSTRATED, sure.
- Oracle: 4 of 199 certified rows have envelope < true sup, by 2–7 %, at 2e-17 … 9e-15 m (worst: a = 1e4 thin, span 1e-3 rad, 3.86e-17 against 3.59e-17).
- `d1`: a = 1e9 thin certifies with envelope 1.11e-14 and `max_residual` 1.60e-14; a = 1e4 fat 1.99e-15 against 2.51e-15.
- This is the values-only posture item A chose, and `[simple.conditioned]` allows it. No verdict depends on it at these sizes. The field doc is what is now untrue; the first head's bound held on all 230 rows.

## Claims

**1. Every finding answered or standing.**

Mine:
- MAJOR-1 (centre-held refusals): closed. See claim 2.
- MAJOR-2 (`conic_in_a_plane_chart_is_exact`): closed. Envelope reads 0; the `pcurve_cache::tests` filter and the PR's two files give 60 of 60 at both ε.
- MINOR-3 (degree two): closed. `ImageMismatch` "a conic's height channel is of degree one" at f64 and at `Interval` (probe `p3`).
- MINOR-4 (panics): closed. (`Along`, `Free`) on an ellipse and (`Along`, `Along`) on a line both `ImageMismatch`, f64 and `Interval`. `stated_coefficients` still ends in `unreachable!` (`:316`); I found no path to it past `check_channels`.
- MINOR-5 (derived constant): closed. Error 0 at r = 1…1e9 (probe `p8`); `centre_constant` returns the stored `h` on a centre-held conic.
- MINOR-6 (expects' row): closed. The circle-datum row now names all three functions.
- MINOR-7 (gate wiring): closed. `DOORS` holds the three; `conic-centre-reads.sh --selftest` passes and fires on the dropped door.
- NOTE-8 (memo key): stands, as FIX-1.
- NOTE-9 (cone negative row): closed by `a_far_cone_sections_arc_off_its_cone_reads_the_distance`. Passes at both ε.
- NOTE-10: inherited, not re-run.
- Style, `Free`/`Along` two spellings: closed. A `Free` restatement of a conic's plane image is `ImageMismatch` at a = 1e3, 1e6, 1e9 (`p4`, `p5`).
- Style, `free_restated`: closed. Zero occurrences.
- Style, surviving mutant: half closed (FIX-2).
- Style, two entries two rules: closed. One `check_channels` at `run_harmonic_checks`, `closed_bound.rs`, `chord_join.rs:3764`.
- Style, stale prose: closed. The three sentences I cited are gone.
- Style, `Debug`: stands, as FIX-1.
- Style, `stored_point` through `Curve3::data()`: not answered. Stands, unsure it matters.
- Style, `ConicPoly`'s size in every `Channel`: stands, as FIX-1.

r2's, from your summary only (I did not have r2's report text):
- MINOR-1 panic on mixed channels: closed (same as my MINOR-4).
- MINOR-2 `large_enum_variant`: closed. Scoped clippy with `-D warnings` gives zero diagnostics outside the census lint.
- MINOR-3 derived constant: closed (same as my MINOR-5).
- NOTE-3 and S4, envelope guarded only by older rows: half closed (FIX-2).
- S1, cylinder's axial channel: answered by prose and the periodic row. I did not re-read that row's new sentence against the code.
- S3: closed. S7: stands (FIX-1).
- S10, `cone_conic_incidence`: the comment is there; I showed `max(lo, −hi) = |c| − amp` by hand in my first read.
- S9, "an unguarded measurement claim": UNTESTED. I cannot tell which claim it names.
- Brief correction on FocalSection numbers: the body now carries them to `conic/chart-focal`. Numbers UNTESTED.

**2. Item A's table: HOLDS, with one figure a hair over.**
- Centre-general, base → head, differs in exactly the two named cells: ε 1e-9, a = 1e8 fat, `ResidualExceeded` → `Escalated`; ε 1e-12, a = 1e5 circle, `Escalated` → `ResidualExceeded`. Every row that certified on base certifies (to 1e6 and to 1e3). Envelopes 1.97e-16·a for the circle.
- Centre-aligned circle: envelope 0 at r = 1…1e9, both ε.
- Arc-held, a = 1…1e9, fat and thin, both ε: all certify. Largest envelope 1.1101e-14 (thin, a ≥ 1e6), so "≤ 1.1e-14" is over by 0.1 %.
- Frame charge: charged once, as `(2·d_w + 2·d_u)·sup|offset|` added to the miss. It grows as about 2.7e-16·|w| (2.8e-13 at 1e3 m, 2.7e-10 at 1e6 m of chart origin from the carrier). The oracle rows with the origin far away are among the 199 and none of those under-reads. Sound in what I ran; unguarded (FIX-2).

**3. Item F, "no pin rose for a new read": HOLDS in substance, FALLS in letter for one.** Census on this head: OK, exit 0 (4 crates: geom, geom-brep, topo, mesh).
- `pcurve_cache.rs` 7: two `coefficients` at `:1204`, `harmonic_form_of` at `:1445`, four frame reads. Door bodies, existing code.
- `closed_bound.rs` 1: `:543`, the call that was there on base.
- `injective.rs` 11: `:9382`, `Channel::Along(_) => ch.coefficients()`. Base has no call to `coefficients()` in that file; this arm is new text. It reads the datum the `Free` arm's `c` field held, so no new information is read, but it is a call site this PR wrote.

**4. Item J's premise: HOLDS.** BY-INSPECTION, likely. I listed every non-test line that builds `Pcurve::Harmonic`, `Channel::Free`, `free_harmonic` or `Channel::constant` in `crates/*/src`. On a plane, production has `derive_class_zero`'s two arms only: `Along` for a conic (`:12562`), `free_harmonic` for a line (`:12572`). The other mints are periodic charts'. `step-import`'s `map.image` and `map.whole` build iso lines and rows. `shifted`, `mapped`, `rescaled` and `map_scalar` keep the variant. Blind spot: a row built outside `crates/` (demos, pncad bindings) was not swept.

**5. Item M: no wrong memo hit is reachable. Cost only.**
- `mesh/src/tessellate.rs:270` routes every `Surface::Plane` to `Route::Planar`, and the planar lane does not key or read pcurves (`memo.rs:945`, `if trimmed`).
- `Along` exists only on a plane; `check_channels` refuses it elsewhere. So the `Along` arm of the key is never written in production.
- A colliding pair does exist at the channel level (probe `p6`: a = 1e9, re-seamed, images 1e-8 m apart, equal jets at 0). The two differ in the plane's origin, which the trimmed lane would key anyway.
- Two different conics cannot collide: the carrier's stored data are in the key byte for byte.

**6. Inherited reds: HOLDS for two of three, one unfinished.** On base a9c8ce8769:
- `recourse_roster::every_decided_name_is_read` fails at ε 1e-9 and 1e-12.
- `review_r1_rational_probes::probe_scale_extremes` fails at 1e-12 and passes at 1e-9.
- `probe_sphere_octant` passes at 1e-9; at 1e-12 it was still running past 180 s when I stopped it. UNTESTED.

## Ran
- Head build; probes `p1`–`p8`, `c1`–`c3`, `d1`, `d2` at ε 1e-9 and 1e-12; `oracle.py` (mpmath, 60 digits) over both logs.
- `cargo nextest` filter above, both ε: 60 of 60.
- Three mutants, source restored after each; tree is clean at 53e9aa2c58.
- `CARGO_INCREMENTAL=0 cargo clippy -p geom -p geom-brep -p topo -p mesh --all-targets --all-features --message-format=json -- -D warnings --force-warn clippy::disallowed_methods`, then `conic_centre_census.py --check`.
- `conic-centre-reads.sh --selftest`.

## Not checked
- The full suite, hosted CI, the other crates' pins, the other 73 gates.
- The base column at a9c8ce8769 (see top).
- r2's branch: I read only the function list of `review_9152_r2_probes.rs`, after unblinding.
- `ConicPoly::centre_constant` on an arc-held conic against an oracle.
