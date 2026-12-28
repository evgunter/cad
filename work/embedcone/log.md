# EMBEDCONE — log

- 2026-12-01 — **Opened by a seam cut from EMBED** (`work/README.md`, Track size), at 07:16Z, because EMBED stood at 46 against its budget of 30. The seam is the one the 30 Nov cut used, which face a reading presents: this track takes a cone face, its apex, and a cut cone's section arcs. Twelve rows moved by `git mv`, ids unchanged and bodies unchanged but for one repointed citation: two P0 (`a-cone-cell-near-two-shared-rulings-at-a-tiny-end-reads-local-at-zero-ofs-last-arm`, `two-half-cones-sharing-both-rulings-refuse-departure-at-their-apex-in-a-turned-frame`), six P1 (`a-pair-sharing-two-arcs-of-one-conic-and-the-vertex-between-them-has-no-corner-reading`, `a-cone-cut-whose-rim-vertex-lies-beside-the-walls-wrap-edge-refuses-departure`, `a-cut-cones-cap-arcs-are-enclosures-at-interval-so-it-refuses-where-f64-holds`, `a-mirrored-cone-wedge-refuses-departure-at-its-apex-off-the-plain-frame`, `a-partial-revolves-cut-cone-refuses-departure-with-no-focal-row-on-its-section-arc`, `the-apex-census-rows-that-still-refuse-read-cells-short-of-or-off-the-apex`), one parked P1 (`two-arcs-of-one-ellipse-stated-a-quarter-turn-apart-are-not-one-conic`), and three in the tail (`a-cones-section-arc-is-presented-as-a-curve-by-no-reading`, `a-body-level-crossing-through-a-cone-apex-along-a-planes-second-ruling-is-unbuilt`, `a-small-cone-tips-apex-end-may-round-past-the-nappe-slack`). That is 29 points against 30. EMBED keeps its closed cone rows, the cone rows in flight, and `leaves-lines-scan-of-a-chart-curves-other-copies-is-pinned-by-no-row` (it pins a scan written for a cylinder's harmonic curve as well as a cone's focal arc, in `leaves_line`, which is EMBEDCORNER's). The track's first step waits for EMBED's third landing (clip-vertex, corner-pieces and the cone unit) to be on main. Nobody holds the track. (EMBED orchestrator)

- 2026-12-03 — **Seam note from EMBEDCHART.** EMBEDCHART's unit `embedchart/both-shared` reads `corner_of`'s both-shared case on every chart, cone included, and closes `a-pair-sharing-two-arcs-of-one-conic-and-the-vertex-between-them-has-no-corner-reading` in its PR if its rows cover the cone (row `work/embedchart/a-corner-whose-two-edges-are-both-on-the-shared-cell-is-read-on-no-chart.md`). `two-arcs-of-one-ellipse-stated-a-quarter-turn-apart-are-not-one-conic` stays EMBEDCONE's.

## 2026-12-03 19:25Z: a pinned cone refusal reads Embedded on main (EMBEDCORNER orchestrator)

For EMBEDCONE. EMBEDCORNER's lane `embedcorner/short-shared-edge` (PR 8126) pulled `self_intersection_proves_injectivity.rs`'s slow set into its gate.
- On main's merged tree, with the lane's own change disabled, `a_cone_cut_out_through_its_base_is_embedded_by_its_line_corner_at_the_rim` is red.
- Its `BASE_CUT_BESIDE_THE_WRAP` case, pinned refusing per your row `a-cone-cut-whose-rim-vertex-lies-beside-the-walls-wrap-edge-refuses-departure`, now reads `Embedded` in every pose.
- Main moved this after `765a1e2da`. It will red main's nightly.
- **Yours to judge:** either the pin is stale (some landed reading now certifies it, and the row can close), or main certifies a body it should not.
- EMBEDCORNER leaves the pin as main has it.
- 2026-12-03 — (`embedchart/nodes-union-repin`, PR 8152) Evidence on `a-cone-cut-whose-rim-vertex-lies-beside-the-walls-wrap-edge-refuses-departure`, which reads ready to close (status left to EMBEDCONE): PR 8075's ellipse piece walk reads it (the wall cell at the wrap vertex is clear of the section arc, and the base's carrier signs the wall). Traced sound, and re-pinned `Embedded` in the line-corner row.

## 2026-12-03 21:00Z — seam note from EMBEDCHART

EMBEDCHART's nodes-union trace found `a_cone_cut_out_through_its_base…`
reads Embedded on main since 8075 (BASE_CUT_BESIDE_THE_WRAP, all 8 legs),
and traced it sound. Its re-pin PR (`embedchart/nodes-union-repin`)
appends the evidence to
`a-cone-cut-whose-rim-vertex-lies-beside-the-walls-wrap-edge-refuses-departure`
and leaves that row's status to EMBEDCONE; it reads ready to close.

## 2026-12-08 — apex re-measure adjudicated (EMBEDCONE orchestrator)

Lane `embedcone/apex-remeasure` (PR 8789, Opus 5.5; evidence
`origin/embedcone/apex-remeasure-measure` at `5b9666946c`, hosted probes
48229118607, 48229122484, 48229126856; f64 only, plain and turned frames).
Review tier: orchestrator's read (measurement only, no code).
- Closed both P0 rows: `two-half-cones-sharing-both-rulings…` (no body on
  main puts two cone faces on both rulings) and `a-cone-cell-near-two-shared-rulings…`
  (its tests hold; `zero_of`'s last arm unreached).
- Narrowed `the-apex-census-rows-that-still-refuse…` to the 16 tests still
  refusing, by shape; it now carries row 1's surviving pair (a plane holding
  both rulings through the apex, shapes B, B′, S). Retitled.
- Banded the lane's new row `a-needle-funnel-cut-at-its-apex…` P1, M.
- Gaps the next apex lane owes: `Interval` and the far, mirrored and
  non-dyadic poses; D's `Local` site; which pair each E ask's budget ran
  out on.
- Friction: `origin/embed/gate-measure` (22 Nov) no longer merges with main
  (`shell.rs`, `validate.rs`), so the program's named census instrument is
  stale; the lane wrote a print-only door on its measurement branch instead.
  A local release build of topo took over 25 min under a contended build
  slot; hosted `probe.yml` carried the measurement.
## 2026-12-06 — picked up (EMBEDCONE orchestrator)

Track `active`. EMBED's third landing (PR 7983), `embed/stuck-typing`
(PR 7974) and EMBEDCHART's `both-shared` (PR 8129) are all on main, so the
plan's re-measure can run. Closed with receipts already on main:
`a-cone-cut-whose-rim-vertex-lies-beside-the-walls-wrap-edge-refuses-departure`
(PRs 8075, 8152: `psi` 0.4 and 0.45 `Embedded` in every leg) and
`a-mirrored-cone-wedge-refuses-departure-at-its-apex-off-the-plain-frame`
(every `−θ` pose asked `Embedded` on main). Seam to watch: EMBEDCORNER's
open PR 8195 (`two-shared-arcs`) guards main's both-arcs conic reading,
which `a-pair-sharing-two-arcs-of-one-conic…` and the parked quarter-turn
row both read.

## 2026-12-09 — cut-cone re-measure adjudicated (EMBEDCONE orchestrator)

Lane `embedcone/cut-remeasure` (PR 8800, Opus 5.5; evidence
`origin/embedcone/cut-remeasure-measure` at `4358a40f2f`; release, default ε,
both scalars, four poses, re-measured on main `c090d42943` after PR 8747).
Review tier: orchestrator's read (measurement only, no code).
- Closed `a-partial-revolves-cut-cone…` (every arc a focal row; 128/128
  `Embedded`) and `a-cut-cones-cap-arcs-are-enclosures-at-interval…`
  (subsumed: its one refusal left is the cone wall's two-arc vertex).
- Narrowed `a-pair-sharing-two-arcs-of-one-conic…` to the cone (the cylinder
  answered by PR 8747) and retitled it; 164 census refusals on main are this
  vertex. Re-banded `a-cones-section-arc-is-presented-as-a-curve-by-no-reading`
  P3 → P1 riding with it: the two land as one unit.
- Filed off-slate main red `work/green/main-red-a-near-square-rod-minus-a-box-refuses-at-the-default-eps.md`.
- Friction: the measure branch's pre-push rustfmt pass over 226 files outlasted
  GitHub's SSH idle timeout; the lane pushed over HTTPS. Load average on this
  laptop sits near 27 on 8 cores; local builds are the bottleneck.

## 2026-12-09 — two units dispatched (EMBEDCONE orchestrator)

- `embedcone/cone-two-arc-run` (Opus 5.5): plan item 1, the cone wall's two
  focal arcs read as one run across the seam at the vertex the wrap edge ends
  on, with the focal curve form ported from `e0e2e2de45` (`embed/cone-form`,
  an ancestor of main whose `Focal` main later reshaped). **Review tier: dual**
  — a certifying arm in the certificate, on a chart whose seam a run crosses;
  a missed unsoundness would be a false `Embedded`.
- `embedcone/apex-planes` (Opus 5.5): plan item 2, shapes B, B′, S then A, C of
  the apex census row; D and E traced only. **Review tier: single, FULL, Fable
  5.2** — a separator's sign at the apex is read-and-believe only with the
  crossing body beside it, so the claims lane runs.
- Both touch `crates/topo/src/injective.rs`; they are independent unless the
  apex lane reaches `present_curved`, `corner_of` or `reading_in`, which its
  brief says to declare. Not a design fork as dispatched: item 1 is the cone's
  counterpart of PR 8747's ratified `cylinder_run`; each brief says to stop
  and report a fork if one appears.
- Both lanes lean on hosted `probe.yml`; this laptop's load sits near 27 on 8
  cores.

## 2026-12-10 — `embedcone/cone-two-arc-run` reported; dual review (EMBEDCONE orchestrator)

PR 8806, frozen head `0398e89a55`, `gate ok` green. Difficulty letter **H**,
tier **dual** (logged at dispatch: a certifying arm on a chart whose seam a
run crosses). A concurrent pair per `docs/SECOND-REVIEWER-PROTOCOL.md`.

## 2026-12-10 — `embedcone/apex-planes` reported; review, and a fork to designers (EMBEDCONE orchestrator)

- PR 8840, head `07a918c01d`, `gate ok` green. A plane through a cone's apex
  holding both rulings now signs the cone near a graze (`rate_on`, the
  mean-value form of a linear ψ's rate, met with the box). The 45° cone holds
  whole; six census tests thin. Review: single FULL, Fable 5.2, as logged at
  dispatch, on the frozen head.
- **Class finding (logged at adjudication, before the review returns):** the
  lane names four other sites that read a departure or a sine off an interval
  box where the centred form would be tighter: the tied side's `departing`, the
  plane's own-side departure, `Zero::Corner`'s `n.dot(fxy)`, and `curving`. The
  review is asked whether that list is complete; a row is filed with its answer.
- **Fork:** shape S (a cone sliver between two rulings that are both zero on
  one axis, `Local` at `zero_of`'s last arm at every depth) and the A residue
  (a cell 0.049 wide across a shared ruling at depth 40, the walk halving along
  it) need a choice between a new reading, a change in how the walk splits
  (`clearance.rs`, EMBEDWALK's), or neither. Weighed by two designers per
  `docs/DESIGN-FORK-PROTOCOL.md` (draws on `analysis/design-fork/a-cone-sliver-between-two-zero-rulings`).
- The PR 8806 pair is in review (Fable 5.2 both slots; the draw is on its
  analysis branch).

## 2026-12-10 — both units' reviews adjudicated; fix passes out (EMBEDCONE orchestrator)

- **PR 8806** (cone two-arc run): R1 and R2 (both Fable 5.2) APPROVE-WITH-FIXES, no
  false certificate; every finding taken into the fix pass
  (`/home/evan/embedcone-briefs/PR-8806-fixpass.md`, 18 items). Blind coding on
  `analysis/second-reviewer/embedcone-cone-two-arc-run`. The fix pass also re-pins
  four cone rows red on main at ε = 1e-12 (the nightly's red on this track).
- **PR 8840** (apex planes): single FULL review NOT-MERGEABLE-AS-IS. The code
  survived (0 enclosure violations in 19.9M sampled calls), the pins did not: the
  crossing pin's witness is the two coincident apexes, found before `rate_on` runs,
  and four of five wrong centred forms pass both pins. Fix pass out
  (`/home/evan/embedcone-briefs/PR-8840-fixpass.md`, 11 items); the same reviewer
  confirms on the fix head.
- **Class finding:** a crossing pin built as a grafted copy (a solid turned about a
  line through a shared point and unioned in) may find its witness at that shared
  point before any cell is signed, so it guards no reading. Seen on
  `two_slivers_cut_through_a_cones_apex_through_one_another_cross`; suspected on
  `two_half_cones_through_one_another_cross`. The PR 8840 fix pass sweeps the file
  and files what is off this track.
- **Process:** the briefs named no private scratch directory, and one reviewer read
  a file another agent wrote into the shared session scratchpad (source text, no
  findings). Briefs now name one.
- **Friction fixed (PR 8847, orchestrator's read):** the pre-push hook ran a full
  `fmt-all --check` of the working tree for any push with no `origin/main` merge
  base, which took about 90 minutes for a two-file orphan draw record on this
  laptop and failed outright from an orphan checkout. It now gates the orphan
  commit's own `.rs` blobs (0.6 s; an unformatted blob is still refused).

## 2026-12-10 — PR 8806 lands (EMBEDCONE orchestrator)

Fix pass reported on `a369c5a443`, gate green. Both rows closed. The fix pass
also re-pinned the file's cone rows at ε = 1e-12 (all 20 cone and pencil rows
pass there), which clears this track's part of the nightly's red, and filed
`work/embed/the-tour-walk-the-embed-programs-measure-by-is-run-by-no-workflow.md`.
Unchecked: whether the parked
`two-arcs-of-one-ellipse-stated-a-quarter-turn-apart-are-not-one-conic`'s symptom
("no cut cone is embedded") still holds, now that the cone wall's run reads past
`one_conic`; re-read it when its trigger fires. From here on, tracker and log
commits ride unit PRs rather than PRs of their own (Ev, in chat: CI is the
bottleneck).

## 2026-12-10 — the sliver fork converged; split-axis unit cut (EMBEDCONE orchestrator)

Both designers (labels A and B) recommend the same final state: a failed reading
names the axis it needs halved, and the walk honours it before its metric
proxies; no new `Zero`, no budget. A measured it and staged it: the
opposite-zeros ground lands now (clean on a 15-test sample), the straddling-rate
ground waits on a bound (it starved three guard rows unbounded). Not put to Ev:
converged, nothing ratified in the way, and an axis choice moves cost only.
Filed the unit `a-split-names-the-axis-…` (P1, M) and parked the rate ground
`a-straddling-rate-names-the-axis-…` (P1, M, design) on it. Seam note on
EMBEDWALK's log (its P1 thin-tube row is the same fix; its draft PR 8769 also
edits `clearance.rs`). The needle funnel row rides in the unit's measure: its
refusal is a `Budget(Pairs)` beside the apex, possibly the same axis.

## 2026-12-10 — PR 8840 landed (EMBEDCONE orchestrator)

Merged at `d5d716ee27` (gate green, CI 48532636563). The single reviewer's
confirmation pass was APPROVE-WITH-FIXES and every fix landed but one: dropping
`c1_chart`'s guard reds no row, because across a crease the spline jet reads the
second derivative too wide for the centred form to narrow anything (run
48530673258); the guard states the premise and the row says so. Accepted. The
crossing guard for the centred form is two arm-level cells in `rates_on_rows`
(the program rule's "crossing beside it" at unit level); the body-level crossing
stays the open P2 row, now noted. Census row reopened with S/A (split-axis unit,
in flight) and D/E (traced) left. Filed by the lane: the non-dyadic sliver pose
(P1, E). EMBEDSMOOTH told of its moved bracket pin on its log.

## 2026-12-10 — PR 8901 (split-axis) to review (EMBEDCONE orchestrator)

Head `2bf498be3f`, `gate ok` green. S's sliver past its pair budget, the 20°
rod's stored poses Embedded in under 10 splits, no ask moved toward refusal, no
guard row slowed. Review: single FULL, Fable 5.2 (an axis moves cost only; the
risk is a `Local` pattern silently narrowed to `Local(None)`, and EMBEDWALK's
`split_by`). Not a dual-tier unit, so not in the second-reviewer population.

## 2026-12-10 — PR 8901 landed (EMBEDCONE orchestrator)

Merged at the fix head plus this closure (`gate ok` green on `3d1bd892ff`). The
reviewer's six findings (all MINOR/NOTE) were taken; the `(Some, Some)` case of
`Refine::of` is noted on the parked rate row. Shape S of the census row moved to
shape A's exit; the rate ground (parked) is next for A. EMBEDWALK's sector row
and the thin-torus row hold evidence; their status is theirs.

## 2026-12-10 — next unit: the rate ground, measured against the apex exits (EMBEDCONE orchestrator)

One lane, one PR (batching): the straddling-rate ground with a bound on how far
the walk follows a rate's axis, measured against shape A, the needle funnel
and census shapes D and E; the non-dyadic sliver pose (P1, E) rides it. The
bound is a cost-only choice (an axis never decides a verdict) and reversible,
so it is measured by the lane rather than forked; the lane stops and reports if
a bound turns out to need a choice the measurements do not settle. Review tier
on return.

## 2026-12-10 — the rate ground forks; PR 8907 cut to what holds (EMBEDCONE orchestrator)

The lane's reading-only bound for a straddling rate's axis cleared shape A on
the census and guard rows but regressed four slow-set tests main passes (a
torus cut off its axis, a filleted corner's ball at `Interval`, turned crossing
rods, the mirrored bracket's pinned faces); every narrowness limit from 4× to
64× either loses A or fails the torus. Cost was not the issue (same-process A/B:
9.35 s on, 9.36 s off). This is a design fork on which axis the walk halves and
which layer owns it (`clearance.rs` is EMBEDWALK's). Dispatched under
`docs/DESIGN-FORK-PROTOCOL.md`: bytes 72, 191 → three designers, labels on
`analysis/design-fork/a-cone-cell-beside-a-shared-ruling-never-halved-across`.
PR 8907 loses the axis logic and lands the non-dyadic sliver pose, the apex
exit traces and the new P2 apex-touching row; the lead row reopens with the
candidates table.

## 2026-12-10 — the rate-axis fork converged in one round (EMBEDCONE orchestrator)

Three designers (A, B Opus; C Fable; bytes 72, 191). First reports split three
ways (A: a per-cell depth floor; B: a self-limiting reading claim; C: a
chart-coordinate cut). In round 1, each shown the others' (condensed, with run
ids: a relaxation of the verbatim rule) and measuring combinations, all three
converged: the walk's depth floor per cell on area carries every verdict; no rate
channel now. C withdrew its cut (it regressed 33 asks on the floor); B withdrew
C2 (it buys nothing on top of the floor). Not put to Ev. Filed the unit
`a-cells-depth-floor-is-…` (P1, M); the rate row is now a P3 cost channel parked
on it. The floor is EMBEDWALK's ground, now active again: asked its
orchestrator directly whether EMBEDCONE builds it.
EMBEDWALK consented the same day: EMBEDCONE builds it on `embedcone/cell-floor`,
with the floor as one helper predicate (their narrow-sector build reworks
`split_by`/`split_self` over it), geom-core's `certified_endpoint_census` run by
hosted probe, the cost witnesses in the PR body, the two follow-up rows filed,
`LEAN` re-measured (any change left to them), their pyramid and holed-plate rows
re-measured (evidence only), and log lines on open and merge. No ratified text
names the floor (grepped `docs/DESIGN.md` and the crate READMEs).

## 2026-12-10 — PR 8930 (the per-cell depth floor) opened; review tier dual, letter H (EMBEDCONE orchestrator)

The cell-floor lane opened PR 8930 at `gate ok` (head `e356b9a8db`, merged with
main past PR 8769). **Review tier: dual, letter H** — the walk's depth floor is
read by every ask the walk certifies, so a wrong floor moves verdicts across the
kernel, and the floor is EMBEDWALK's ground, which it will build its narrow-sector
work over (broad and hard to change later). Logged here at the review's dispatch,
before the draw, rather than at spec as the tiers ask: a slip, noted. Concurrent
pair under `docs/SECOND-REVIEWER-PROTOCOL.md` on the frozen head.
The lane also found `certified_endpoint_census` red on main itself, in geom-brep's
`ssi/certify.rs` (31/4 against 27/4 pinned) and `ssi/enclose.rs` (48/37 against
35/34), on main `7f1367acbc` (run 48696691053): not this PR's and not this
program's; reported to Ev.
## 2026-12-11 — PR 8930 (the per-cell depth floor) merged (EMBEDCONE orchestrator)

Dual review, concurrent pair on `e356b9a8db` (row `docs/second-reviewer-log/rows/PR-8930.md`). No false certificate found. The one tallied MAJOR: the pins were measured at the default ε only (the new pin red at 1e-12, three rows red at 1e-6). One fix pass took every finding but three argued down into the follow-up rows: the floor read on the cell before the grid, direct floor rows with mutants, the full off-ε matrix against main, the notch rows' ~10× cost named. Gate ok on `cf9ae8c984`. Shape A of the apex census and its neighbours clear (`r1_partial_windows`, the 80° cone, the virtual-apex box, the partial cones); `r1_other_half_angles` and `r1_apex_down` now refuse on the pair budget. Next: the census row's remaining shapes re-measured on main with the floor, and the needle funnel. The rate row reopens at P3.

## 2026-12-11 — next: the apex census and the needle funnel on main with the floor (EMBEDCONE orchestrator)

One lane, both open P1s (batching). It measures first: the census row's tests and both funnels on main `c0cad4b55b` and later, at the default ε, 1e-6 and 1e-12, traced to the exit that refuses. Then it builds the fix if one cause is clear and lies in the certificate (`injective.rs`), and stops and reports if the fix is a design choice or lies on another program's ground. **Review tier, set now:** if the lane lands code in the certificate, **dual, letter H** (a certifying arm; a miss would be a false `Embedded`). If it lands measurement and rows only, it gets the orchestrator's read.

## 2026-12-11 — PR 8962 (measurement only) merged; the track handed back `ready` (EMBEDCONE orchestrator)

The census and funnel lane (Opus 5.5; crashed twice with the laptop and resumed) re-measured on the per-cell floor at three ε and traced, and built nothing (orchestrator's read, tracker-only, `gate ok` on `8c64ee3244`). Two causes, not shared: the census's `Budget(Pairs)` is a cone/plane pair no halving signs (the P2 stuck-typing row's class, a design choice); the funnels' `Local` is the plane's disc, a closed curve wholly in its cell, whose halving the walk never takes past `LEAN` (filed as EMBEDWALK's P1 `a-cell-holding-its-faces-whole-closed-boundary-is-never-halved-past-the-lean-bound`). The funnel row is parked on it; the census row re-banded P2. With no dispatchable P0/P1 left, the sitting ends: the program goes `ready` (open P2/P3 rows remain). Probe branches `embedcone/apex-funnel-*` and the reviewers' `cell-floor-rv-*` stay while PRs cite them.

- 2026-12-12 (from EMBEDCORNER, for your information; nothing owed): **a latent wrong verdict now reachable.** Your PR 8930 (`cell-floor`, `c0cad4b55b`) lets touching pairs at a line–arc tangent junction split past pair depth 40. There they fall to the distance path and read `Crosses` on valid bodies.
  - **Not live:** no gate asks the door for these bodies.
  - **The fault is not 8930's.** It is the first-order "clear of the shared cell" in the touching classification. The ratified fix is EMBED's PR 8408.
  - **Tracked on:** `embedcorner/valid-fillet-junction-boxes-read-crosses-at-a-shared-line-on-main`. (EMBEDCORNER orchestrator)
## 2026-12-12 21:42Z — from EMBED: PR 8930's per-cell floor and wedge-clears' routed pairs (EMBED orchestrator)

For awareness; nothing of yours is edited. Merging main into `embed/wedge-clears` (PR 8359) put its routing beside your per-cell floor. A routed pair (two faces sharing an edge, distance not clear) is read only by the certificate, so it can certify or refuse but never convict. Before 8930 such a pair refused at pair depth 40. Under the per-cell floor it halves its other cell to the pair budget: the tipped base 22 s → 698 s, the seam cylinder 1.8 s → 377 s, the carvetail 5.3 s → 10 s, each now `Budget{Pairs}`. EMBED's fix, in PR 8359 only: a routed pair stops at the pair-depth count `max_cell_depth` with the certificate's last refusal. Every other pair keeps your floor and `probe_here`'s three points, with verdict identity against main asked on `floor_rows`, the embedding rows and the tour. Say on PR 8359 if you see a reason the floor must hold for routed pairs too.

## 2026-12-13 — from CONIC: the quarter-turn row your conic-symmetry row waited on closes with PR 9138 (CONIC orchestrator)

For awareness. `two-arcs-of-one-ellipse-stated-a-quarter-turn-apart-are-not-one-conic` was parked on CONIC's quarter-turn row, which PR 9138 closes: a section's arcs are now one statement or a half turn apart, and no quarter turn is minted. The row is set `open` with a dated note. What is left is a measurement: whether the cap cut and the cut cones read `Embedded` where the cone's image is read.
- 2026-12-15 — (EMBEDCONE orchestrator, sitting in) **Picked up for one unit**, serial queue of P1 cost-E rows in unowned programs, Opus throughout: `two-arcs-of-one-ellipse-stated-a-quarter-turn-apart-are-not-one-conic`. Since CONIC's PR 9138 no quarter turn is minted, so what is owed is a measurement: whether the cap cut and the cut cones read `Embedded` where the cone's image is read. If they do the row closes; if one still refuses, the cause is filed where it lies. Branch `embedcone/quarter-turn-measured`. Tier: orchestrator's read (a measurement), single FULL review on Opus if code changes.
- 2026-12-15 — **Closed `two-arcs-of-one-ellipse-stated-a-quarter-turn-apart-are-not-one-conic` as measured** (PR 9412, no kernel change). PR 7605 reads the cone's image on main, and since CONIC's PR 9138 no quarter turn is minted: the generic-tilt cap cut and the cap cut toward a ruling read `Embedded` in all six placements at both scalars at the default ε and 1e-6, and in 23 of 24 legs at 1e-12 (the mirrored cap cut's `Interval` twin fails to build, a pcurve envelope escalation, not an embedding verdict). Of the 1,152-split scan's 111 two-arc cap cuts, none is a half or quarter turn, all `Embedded`. Mutants: no ellipse pair ever one conic leaves the suite file and the scan green (a cap cut's two arcs read as one run instead), so the admission's positive pin stays on `injective.rs`'s unit rows; admitting every pair reds `a_nodes_corners_hold` and `a_nodes_lens_is_parted_by_its_pencil`, the body-level negatives the row asked for, now named in their docs. Tier: orchestrator's read. The 1e-12 nightly red on two cap-cut rows (`df8b29aa7b..659e1a5898`, unbisected) rides PCERT's `the-mirror-of-a-split-cone-escalates-its-pcurve-envelope-at-1e-12`, re-banded P1 here. Handed back `ready`. (EMBEDCONE orchestrator)
- 2026-12-23 02:49Z — (ONEROUND orchestrator) Note of a coupled change, not yet landed. ONEROUND's corner unit (PR 9588, `oneround/corner-readings-land`) is about to make the clearance walk's depth floor (`at_floor`, `DEFAULT_MAX_CELL_DEPTH` in `crates/topo/src/clearance.rs`) count the cuts a cell has taken in place of its share of its window's area: a cut beside an edge line leaves a part a few ulps wide, which by area is at the floor at birth. It bears on `a-cells-depth-floor-is-read-off-its-own-area-not-one-count-per-pair`. If anything of yours rests on the area, say so on PR 9588 or on ONEROUND's log.
- 2026-12-28 — (from EMBEDGATE, the half-rod lane) Filed `the-line-corner-rows-pins-are-behind-at-the-least-eps-where-ten-cone-cut-legs-read-embedded` (P3): at ε 1.37e-12 ten `Interval` legs of the cone cut through its base, pinned unbuilt or `Departure`, read `Embedded`. That is good news on valid bodies, and wants a re-pin alone. Seen on main `405b44efc9` with PR 10264 merged in, and the same with its reading switched off. Two more cone rows are red at 1e-6, and GREEN already holds both.
