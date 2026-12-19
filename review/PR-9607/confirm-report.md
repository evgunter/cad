# PR 9607 — confirming read of fix pass 2

Frozen head `0208495e301a35d1d6dcc2dc8be0918f006d7444` (three commits on
`d13de378e8`), per `march-state-confirm-2.md` (`oneround/briefs` @ `968a903091`).
The main merge on top (`70def9a087`) was not read.

## Verdict: APPROVE-WITH-FIXES

Every one of the brief's seven items is confirmed by a run, except the first
half of item 6: **one typed refusal became a panic** (MAJOR 1, narrow, a
one-condition fix). Nothing else moved.

| # | Claim | Result |
|---|---|---|
| 1 | Both delta reads' fixtures are rows, green unmutated, red under `world-coordinates` at the least admitted ε; the grazing row's 2e-12 case is red too | **Confirmed** by runs |
| 2 | Item 8's disclosure is now true | **Confirmed** (the named hazard reproduces; no stale sentence found) |
| 3 | The slab cliff is off the midpoint; `r-slab-certain-inside` is red | **Confirmed** at three ε |
| 4 | The partner is checked at the doors; the new row is red under `door-no-partner` and each per-door switch, at three ε; a door the row does not reach | **Confirmed**; curved partners are caught too. The check itself over-fires on a non-finite origin (MAJOR 1) |
| 5 | The keep probe sits at 1.05ε, `keep-1.1eps` is red; the three unit rows take the run's band | **Confirmed** at three ε |
| 6 | Nothing newly refuses; nothing at f64 holds a rounding bound | Battery: 0 of 144 rows differ from the previous head, no rounding bound added. **Refuted in one case**: MAJOR 1 |
| 7 | The seven-row list has one home; topo's copy says where it comes from | **Confirmed** by reading |

## MAJOR

### MAJOR 1 — a far plane with one non-finite origin coordinate now panics at two public doors, where it refused `OperandNotFinite` (DEMONSTRATED, sure)

`crates/geom-brep/src/ssi/pose.rs:319` (the pass's new assert in
`Anchor::partner`). `Anchor::of` leaves an axis at zero when a coordinate on it
is not finite, and anchors the other axes as usual. `partner` returns early only
when *all three* are zero, then asserts `exact(origin, o)` on every axis.
`exact(NaN, 0.0)` and `exact(inf, 0.0)` are false (`d.is_finite()`), so the
assert fires with "a partner's origin is re-posed exactly about its anchor",
a message that blames a kernel bug for a poisoned operand.

`plane_nurbs_ssi` (`ssi.rs:4430–4441`) and `ImplicitSection::read_about`
(`ssi/implicit_chart.rs:504–509`, the door topo's `offset_derive` uses) pose the
pair before any finiteness check, so both reach it. `Anchor::of`'s own doc says
such a piece "is read about zero and refused by its door".

Run (probes `rv_poisoned_partner`, `rv_poisoned_read_about`; the folded strip
moved by (300.1, −520.7, 700.3), plane z = 0.35 with its frame origin's `y`
replaced; ε 1e-9; `partner-no-assert` skips only the new assert, which is the
door's behaviour before this pass):

| plane origin | `plane_nurbs_ssi`, head | `read_about`, head | both, assert skipped |
|---|---|---|---|
| finite | 2 branches | ok | same |
| `y` = NaN | **panic** | **panic** | `OperandNotFinite` |
| `y` = inf | **panic** | **panic** | `OperandNotFinite` |
| `x` = NaN | **panic** | — | `OperandNotFinite` |
| all NaN | `OperandNotFinite` | — | `OperandNotFinite` |
| `y` = 1e300 | `UnsupportedCertificate` | — | same |

`ImplicitSection::of(..).all()` and `pair_section` refuse typed on every row
(they check finiteness first, or anchor inside a guarded path). The pass's
suites do not see it: every row there has a finite origin. It needs the pair
far on at least one axis and the origin poisoned on another, so it is narrow;
it is still a typed refusal turned into a panic by this pass, which is what
item 6 asks about.

## MINOR

None.

## NIT

1. **The "least admitted ε and twice it" pair is still written in several
   places** (sure). `FAR_ROWS` is the one home of the seven rows, and
   `m5_pr7_ssi.rs:6369`, `nurbs_nurbs_section.rs:492` read it. The literal
   `[1.4e-12, 2.0e-12]` is also at `m5_pr7_ssi.rs:3120`, `m5_pr7_ssi.rs:6452`
   and `implicit_chart_section.rs:406`, and the seven values are restated in
   prose at `tests/shared/tol.rs:60–61` and topo's header lines 3–4. The body
   says the move to `EPS_MIN` is "two edits"; it is at least five sites plus two
   prose restatements.
2. **`Anchor::partner`'s doc and `Anchor::of`'s doc disagree** on a non-finite
   coordinate (`pose.rs:299–305` against `pose.rs:73–75`): one says panic, the
   other says read about zero and refused by its door (sure). This is MAJOR 1
   seen from the prose.
3. **The frozen head's only hosted check is `merge ref: failure`** with no
   summary (sure of the reading, unsure of the cause). No lint or kernel job
   ran on `0208495e30`, so the gates below are local only. The brief says a
   main merge lands on top; I did not read it.
4. **`.config/nextest.toml`'s timings for the three new rows are several times
   what they cost here** (likely harmless): listed 25.5 s, 8.8 s, 3.9 s; here,
   run with the other far rows at 1e-9, 3.1 s, 1.2 s, 0.6 s. All three still
   clear the 0.25 s line, so their place in the slow set is right.

## What was run

All on this box, release, one target dir per worktree. Switches are runtime
(`REVIEW_MUTANT`), planted in a scratch worktree of the frozen head and never
committed; the full scratch diff is `probes-confirm.patch` beside this report.
`world` is the runtime twin of `SSI_MARCH_MUTANT=world-coordinates` (the same
early return in `Anchor::of`).

**Item 1.** The eight far rows unmutated: 8 of 8 at 1e-9, 1e-12 and 1e-6.
Under `world`, red at each of the three run ε:
`a_far_plane_across_the_folded_strip…` (`plane_nurbs_ssi`: `TubeNotOneArc`,
undecided, at ε 1.4e-12), `a_plane_grazing_a_far_wall…` (`TubeNotOneArc`,
undecided, ε 1.4e-12 at 900 m), `a_far_plane_wall_pair_certifies_wherever…`,
and the spline-pair seven rows; at 1e-12 also the origin row. The two plane ×
wall seven-row tests and the wall row stay green under `world`, as the body
says. The grazing row's cases run one at a time (probe `rv_grazing_one_case`):

| case | unmutated | under `world` |
|---|---|---|
| ε 1.4e-12 at 900 m | certifies, 1.7 s | `TubeNotOneArc` undecided, 25.0 s |
| ε 2e-12 at 990 m | certifies, 1.5 s | `TubeNotOneArc` undecided, 22.7 s |

So the 2e-12 case is red on its own.

**Item 2.** The hazard as the lane words it reproduces (rows above; the strip's
2e-12 case was measured in my delta read). Sweep for the retired premise
("for uniformity", "no measured hazard", "instant refusal", the old 1e-12
figures) over `crates/geom-brep`, `crates/topo/tests`, `work/oneround` and
`docs`: no hit that is this PR's. `SEVEN_ROWS`' doc, topo's header, the unit
row and body items 8 and 11 all carry the corrected statement.

**Items 3, 5.** The three march unit rows and the origin row, 13 switches × 3 ε:

| switch | 1e-9 / 1e-12 / 1e-6 | row |
|---|---|---|
| none | green ×3 | |
| `keep-1.1eps` | red ×3 | `a_state_just_past_eps_is_not_kept` |
| `slab-certain-inside` (a sign-certain stall read as inside) | red ×3 | the slab row |
| `slab-any-outside`, `slab-certain-refuses` | red ×3 each | the slab row |
| `keep-strict` (`<` for `≤`) | green ×3 | survives, as in both earlier reads: no row sits on residual = ε exactly |

**Item 4.** `Anchor::partner` asserts `exact` (a two-sum with zero residual) on
each axis, read at `pose.rs:306–330`; the five callers each build their anchor
by `of_net` over that same partner's origin in the same function (read).
The origin row: red ×3 ε under `door-no-partner`, under each of
`door-no-partner-{ssi,system,chart,boundary,pair}`, and under
`anchor-no-partner`; each panics at `pose.rs:320` with the operands the body
quotes (`ssi`, `chart`, `pair` on the world origin; `system`, `boundary` on the
already re-posed one).

*A door the row does not reach.* The row uses a plane. My far-pose battery
(14 fixtures × 6 offsets × 2 ε, three doors, panics caught) under
`door-no-partner`: 6 of 168 rows panic at the assert, among them a sphere of
radius 800 and a cylinder of radius 600 through `ImplicitSection::of(..).all()`
and `pair_section`, doors and partner kinds the row never touches. The other
162 rows are unchanged from the inert run: their origins happen to subtract
exactly about the wall's own anchor, where the mutant is equivalent. Unmutated,
the battery raises no panic. The door where the check goes wrong is the
poisoned origin (MAJOR 1).

**Item 6.** The battery inert on this head against the previous head's log:
0 of 144 common rows differ (verdicts and counts; timings aside). geom-brep
fast set: 3,155 of 3,155 at 1e-9, 1e-12 and 1e-6. Slow set: 558 of 558 at 1e-9;
553 of 555 at 1e-12, the two reds being main's
(`review_r1_rational_probes::probe_scale_extremes`, `…::probe_sphere_octant`),
the three node rows excluded as before. Rounding bounds: the pass's only
production change is the assert, an exactness check with no tolerance; the new
test assertions compare against 2ε of the row's band or check a two-sum residual
against zero. Nothing charges rounding.

**Item 7.** Read: `tests/shared/tol.rs:65` is the only seven-row array in
geom-brep; `SEVEN_ROWS` is an alias of it; topo's `ROWS` is a copy whose header
names `tests/shared/tol.rs`, `FAR_ROWS` and why it cannot be reached.

**Gates.** `scripts/doc-gate.sh --workspace-pass --skip-viewer-toolkit` on the
unpatched head: "doc-gate OK". The three new rows are in the slow-set filter
(`.config/nextest.toml:1966`).

**Not run.** topo was not built (as in both earlier reads), so topo's two rows
and its header's claims about them rest on reading. clippy, fmt and
`run-gates.sh` were not re-run. The 1e-6 slow set was not re-run on this head.
The round-1 stall probe was not re-run: the pass does not touch `settle_with`.

## Style

Scope `d13de378e8..0208495e30`. Exercised: Q1 (constants grep for the ε pair
and the row list, the sampling loop), Q2 (the assert's doc against the code),
Q3 (every new or edited row run under a switch that should redden it), Q4
(prose sweep for the retired premise), Q5 (`Anchor::of`'s doc against
`partner`), Q6 (the body's measured claims re-measured). Q7 in passing. Q8 not
exercised this round: I read `pose.rs` and `march.rs` end to end in round 1 and
only their diffs here.

1. **The fix that gave the row list one home minted fresh copies of its ε
   pair** (Q1; sure). NIT 1. This is the "fix mints the defect it closes" shape
   in a mild form: three new literal `[1.4e-12, 2.0e-12]` lists arrived in the
   same pass that centralised the seven.
2. **A third copy of the "carrier lies on both surfaces within 2ε" loop**
   (Q1; sure). `m5_pr7_ssi.rs:6346` (`on_the_moved_pair`, older) samples at
   0.1, 0.5, 0.9 and checks plane residual and wall foot against 2ε. The
   grazing row repeats it inline at `m5_pr7_ssi.rs:6468`, in the same file, and
   the strip row again at `implicit_chart_section.rs:418`. The helper is tied
   to `moved_plane_wall(d)`, which is why the new rows could not call it.
3. **The grazing and strip rows stop at their first ε** (Q3; sure). Under the
   switch each shows only its 1.4e-12 case red; the 2e-12 case is real (run
   above) but no committed run shows it. Both rows' docs say "these rows
   refuse", plural.
4. **The origin row proves its own precondition, which is good, and proves it
   only on `x`** (Q3; likely fine). `two_sum(origin_x, -x0).1 != 0` guards the
   fixture against a future edit that makes the subtraction exact. The same
   battery shows how easily a fixture is silently equivalent: 162 of 168 far
   poses subtract exactly without the partner in the anchor.
5. **An assert whose message names one cause for two** (Q2, Q5; sure).
   "a partner's origin is re-posed exactly about its anchor" fires for a door
   that forgot the partner and for a non-finite origin alike. See MAJOR 1.
6. **The mutant table's `world` row lists "three pose unit rows"** without
   naming them (Q6; unsure it matters). I did not re-run the pose unit rows
   under `world` separately this round; the fast set ran only inert.

## Isolation

I have not fetched or read the other reviewer's branch, reports or scratch
files. "R2's MINOR 1, the tilted plane at 900–990 m" is known to me only through
the briefs and the PR body. I read the PR body's "Fix pass 2" section and no PR
comments.
