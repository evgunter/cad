# Delta read 1 of PR 9767 — the face-pair door's fix pass

Head read: `88cccd8c0fde561b15f408838fb9eee75b9c0fa4` (frozen; still the PR's
head when this was written), into `oneround/ev-definite-sign` @
`767422686f`. Brief: `briefs/face-pair-delta-1.md` @ `454b32715f`; the fix
list `briefs/face-pair-fix-list.md`. First report:
`review/PR-9767/report.md`. The PR's thread held no comment, review comment
or review when read.

No other review of this PR, and no other report on this delta, was fetched,
checked out, read or glimpsed.

## VERDICT

**MERGEABLE once the body's class list is corrected (m1); nothing in the
code stops it.**

I could not falsify claims 1 to 8 on anything that changes an answer:

- no `Two` or `One` rested on a point outside its face, and no valid face
  refused `InsideDisagrees` (149 valid faces at each of three ε, 0 bad points,
  0 refusals; the suite reaches the refusal 4 times, all in the row that
  builds the body inside out on purpose);
- `read` did not panic on 303,864 door calls at band edges, at three ε,
  two scalars, three kinds of carrier, at the origin and 900 m from it;
- no body my probes found refused on the base is accepted on the head; the
  only bodies they found accepted on the base and refused on the head are
  the body's class F, re-measured below;
- every finding of my first report is fixed as the list says, or was ruled
  otherwise, and the local equivalents of the hosted checks are green.

What I found is in the words and the rows, not the door: the body's class
list misses two moves at the declared-contact door (m1), and four of the
arms this pass added have no row that sees them (m2, m3, n1, n2).
Nothing found needs Ev: no class of valid bodies that someone would
naturally draw newly refuses beyond what the body already classes.

## MINOR

### m1. Two moves at the declared-contact door are missing from the body's classes, one of them filed as "renamed, not moved" — DEMONSTRATED

Claim 9 says classes A to F say what moves for a user, none missing. The
lane's own door meter, run by me on the base `767422686f` and on the head
(topo, ε = 1e-9, per test), shows two rows of
`crates/topo/tests/contact9_side_codes.rs` whose answer at
`rest_pair_door`, a door a user's declared contact reaches, changed:

| row | base | head | what a user sees |
|---|---|---|---|
| `a_wedge_sweep_bridges_then_escalates_then_contradicts` | `Two` 172, `Escalated` 3 | `Two` 146, `InBand` 4 | a wedge tilted so its far corner stands `0.75·Kε` or `0.9·Kε` off the top was ruled two carriers (the declared rest **contradicted**); it now **escalates**. The diff changes `(0.75, "apart")` and `(0.9, "apart")` to `"escalated"` and drops the `0.4` sample. |
| `a_declared_offset_and_tilt_each_in_band_do_not_bridge_their_sum`, renamed `…_are_two_carriers_at_a_corner_past_the_band` | `Escalated` 1, `Two` 24 | `Two` 25 | an offset and a tilt each in band **escalated**; the pair is now **ruled two carriers** (`RestRow::TwoCarriers`), on the far corner `1.3·Kε` off. |

Both answers are right by the door's rule (the first has no point past the
band; the second has one), and neither is a valid body newly refused, since
both ends of each move refuse the declared rest. But:

- the first is a class C move (two carriers on the base, in band on the
  head), and the body lists that row only under "Renamed, not moved, for the
  refusal a user sees". Class C's text says its instances are "the probes,
  plus" the rod row;
- the second is a class D move (escalated to two carriers); class D's list
  does not hold it, and the row's new name appears nowhere in the body.

The same pass renamed the door's own twin of the second row
(`lever_rows::an_offset_and_a_tilt_in_band_each_do_not_bridge_their_sum`
to `…are_two_carriers_at_a_rim_past_the_band`), which the body covers only
as "the straddle rows renamed to what they now answer".

Both rows were already so at the first head; I did not catch them then.
The fix is words: name the wedge-sweep row in class C with its two samples,
and the declared offset-and-tilt row in class D.

The rest of the per-test list (57 lines) I checked against the body row by
row; every other move is in a class the body names. step-import, where the
body's table shows `InBand 0→3`, has **no** door move against the current
base (`One` 204, `Two` 11231, `TwoKinds` 3428, `InBand` 3, `Outside` 245 on
both sides): the table's base is `a147c6195c`, so main's own rows show there
as moves. One sentence in the body would stop a reader counting them as the
door's.

### m2. The knife-edge refusal (A4) has no row that sees it — DEMONSTRATED (survivor)

With the new arm turned back into the panic it replaced
(`verdict.rs`, `None => first_in_band(&held, band).filter(|_| false).unwrap_or_else(…)`),
no row turns red: not the door's rows, and not all of
`-p geom-brep -p topo` (8,947 run, 8,947 passed). The row written for it,
`two_parallel_faces_at_the_escalation_edge_are_answered_or_refused_never_a_panic`,
passes either way: its faces are planes, where the All door's range and the
Some door's readings are one computation at the same corners, so they cannot
fall on opposite sides of the edge. The fix list asked for exactly this row,
so the lane did what it was told; the row does not pin the fix.

I then ran my own knife-edge fuzz with that mutant planted, at ε = 1e-9:
101,288 calls over planes at both scalars, cylinders, cones and cylinders
900 m out, and no panic. So none of them reaches the arm either, and I
cannot show that anything does. Either the arm is dead on every carrier the
door reads, and its comment should say why it is kept, or it wants a
constructed pair (a tilt bound that decides past the band where the point's
own reading falls in it). As it stands the fix is unexercised code.

### m3. "Unread where the face it quotes has none" (B2) is pinned only against its own negation — DEMONSTRATED (survivor)

`quoted_known` restored to the old rule (any face of either seat holds an
inside point) turns no row red, on the door's rows or on all of
`-p geom-brep -p topo`. The lane's mutant `unread_swapped`
negates the test, which every in-band row sees; no row holds a pair where
one face has an inside point and the quoted face has none, which is the
only case the per-face rule changes.

## NOTE

- **n1. The inside-point step of `faces_parted` cannot matter to its one
  reader, and no row reaches it** (`verdict.rs:778-786`; survivor: the step
  skipped, no row red on the door's rows). The planar arm is the only caller. A
  plane's stand-off from another plane is affine, so it is farthest at a
  corner, and a face with no corner past the band has no inside point past
  it either. What the step does do there is run the placement door on every
  unparted face, and open a second path to `InsideDisagrees`, which the arm
  then drops (`Err(_) => continue`). By inspection for the cost; I did not
  measure it.
- **n2. "A gap that is not a number still refuses" has no row** (survivor:
  `Err(diag) if diag.margin.is_invalid()` disabled in `with_inside`, no row
  red on the door's rows). The point's own non-finite case is pinned; the gap's is
  not. I could not construct a finite point with a non-finite gap, so the
  arm may be unreachable.
- **n3. `InsideDisagrees` rests on a decision that is neither logged nor
  quoted.** Claim 7 holds for the zero and in-band outcomes: nothing is
  concluded from them, and the row shows the log empty. The outcome past
  the band is different: the refusal *is* that decision. `InsideRefused::OffCover`
  carries the gap's margin and the point with its record, and
  `InsideGap::of` (`carrier_pair.rs:107-113`) reduces all of it to
  `Past`. So the refusal a user gets says "the gap is decided past the
  band" with no number, no point and no log line, and the inside point's
  record (`how()`, `margin()`), now true (A3), still has no reader outside
  rows. By inspection.
- **n4. `Tilt`'s proof is right; its first cylinder sentence states the
  inequality the wrong way round** (`claim.rs:120-128`). I checked both
  directions by hand. With `p₂ = site + t·a₂` the foot of `q` on the second
  axis, the triangle inequality through `p₂` gives
  `d(q, L₁) ≤ d(q, L₂) + d(p₂, L₁)`: the *first* axis's stand-off bounded by
  the second's, which is the lower bound on `d(q, L₂)`. The doc words it as
  `q`'s distance from the second axis being "at most its distance from the
  first plus the first axis's distance from `site + t·a₂`", which does not
  follow through one point. The second half ("the other way round", through
  `foot + s·a₁`) is the upper bound and is stated correctly; `s = (q − site)·a₁`
  holds because the foot is the site's projection. For cones the chord
  bounds the sine and the sines add, as written. The double-napped
  stand-off in `Cover::stand_off_range` agrees with the sign-free rate.
  So the bound `width + rate·|q − site|` holds both ways for both kinds.
- **n5. Class C's sided cylinders newly refuse from k = 9, not 10.** The
  body says k = 9 "was not sampled at base". Sampled: `Two` on the base,
  in band on the head, at each ε (`cyl_wall_sheet` sided by
  `set_sheet_sense`, half-turn, length 1). At length 10 the same pair is
  in band on the head only for k ≤ 1.5 and `Two` from k = 2, so where the
  class begins depends on the face's length, not on k alone.
- **n6. Class F, re-measured** (the body says it was not): a prism whose
  top has a ridge `d` high at its middle, 100 long. Base: finished for
  every `d` tried. Head, at each of the three ε: `MergeableFacesAtRest`
  for `d = 0.2ε, 0.45ε`; `MergeUndecidedAtRest` for `d = 0.6ε, 1.5ε, 3ε`;
  finished from `d = 6ε`. The threshold is the far corners' stand-off,
  `2d`, against the band, which is the door's rule. At length 1 the base
  refuses these too. A ridge under `5ε` is no body someone draws on
  purpose; I would not send it to Ev. It still has no suite row; one is
  under "Liftable rows".
- **n7. The row's doc in `extent.rs:3059-3060` still says a gap "in band"
  is refused**; the row's body, eight lines down, asserts the opposite.
- **n8. The engine-leaves citation covers `merge_faces.rs` by its own
  "Done when" and `census.rs` only by naming it as a reader.** The cited
  row closes when `merge_faces.rs`'s pin falls; nothing in it retires
  `census.rs`'s 184 → 202. The sites are what the row describes (the
  census reading the door's verdict types through the engine), so the
  citation is fair; the row's "Done when" should name the census's pin
  too, or the 18 stay cited by a row that can close without them.
- **n9. No hosted run tested this head.** Every job of the run on
  `88cccd8c0f` is `skipped` behind `gate ok` (the base is not main). What
  stands in for it is local: the lane's runs, and mine below.

## The claims

1. **A1.** Held. Inside-point oracle (each minted point checked against an
   analytic description of its face, not the placement door): 149 valid
   faces (convex and non-convex prisms, holed tops, sphere caps and their
   discs, cylinder sheets across the seam, sided) at each ε: 0 points
   outside their face, 0 refusals. The mis-sided sheet refuses
   `InsideDisagrees { gap: Past }` on all six windows tried, and the
   mis-sided pair of the body's old paragraph now refuses over k = 2 to 19
   where it answered `Two`. Meter, topo at 1e-9: `InsideDisagrees` 4, all in
   `node_probe_rows::the_bicylinder_built_by_hand_is_a_finished_body`.
2. **A2/A3.** Held, by reading and by the lane's rows. `inside_points` and
   `inside_point` are private to `face_reach.rs`; the token reaches only
   `Reach::with_inside` on the region of the face it was minted for
   (`face_region_inside`, called with that face's own reach at both sites,
   `verdict.rs:626` and `:778`). The record is the placement door's own
   (`face_placement_passed`): `PlaneTrim` with the on-plane margin, or
   `CurvedInterior` with none; the boundary pass mints nothing.
3. **A4.** Not falsified: no panic. See m2 for what pins it.
4. **A8.** Held on what I ran. 51 census bodies (a cube nested in an L,
   turned, offset and tilted across the band) at three ε, base against
   head. None carries a contact record, so every one is refused on both
   sides at least for its unrecorded rest, and what the probe compares is
   the findings: they differ on 18 of the 51 at 1e-9 and 1e-12 and on 16
   at 1e-6, each time within refusal (a `MayOverlap` becomes `ThinInBand`;
   at a lean of 0.9ε the head finds the rest where the base found four
   overlapping contacts). So it shows no body newly accepted; it cannot
   show that no accepted body gains a finding, for which I have only the
   lane's row of four good bodies and its mutant. The nested cube turned `0.9ε` reads the
   same four findings on both. The mutant that leaves every unparted `Two`
   to the sweeps is red on two rows. The beam row's new assertions are
   stronger than the old: exact counts (two thin face pairs, two touching
   solid pairs) and the gate's refusal, where the old asked for any
   escalation. The corner row's `f64` member trades the pair's `MayOverlap`
   for the decided findings (two pierces and an interference), which is
   stronger, and asserts that the pair itself leaves no unread finding.
5. **C3.** Right for both kinds; n4.
6. **B1.** Read, and the three rows of `census::in_band_readers` say what
   each reader gives. The in-band row asserts `any` escalation on
   `carrier_pair_every_point` and no stale or contradicted record, which is
   enough to tell the arm apart.
7. **F58.** n3 and n8. The counts match the gate (`run-gates.sh` exit 0).
8. **My findings.** Next section.
9. **The classes.** m1, n5, n6. The body's one natural row of class C,
   the rod turned 1e-8 about x, I ran on the base: it refuses there
   (`Escalated` on an edge-on-plane coincidence, both orders), and the head
   gives the same refusal with the same margin (`curve_face_pose_belly_graze`).
   So for a user that row did not move; only the door's four calls inside
   it did. Nothing goes to Ev from me.

## My first report's findings, each as it now stands

| first report | now |
|---|---|
| M1 the cylinder outcome was an artifact | fixed: body rewritten, the classes row holds sided cylinders at each ε; my sided probe agrees with it at every k (n5 for k = 9) |
| M2 the radii row red at 1e-12 | fixed: green at 1e-12, run by me with the classes row and the door's rows (46 run, 46 passed) |
| M3 ruff, rustdoc link, lint never ran | `ruff check analysis/oneround/face-pair-door`: clean. On a pristine head, run by me: `cargo fmt --all --check`, `cargo clippy -p geom-brep -p topo --all-targets --all-features -- -D warnings` and `scripts/doc-gate.sh --workspace-pass --skip-viewer-toolkit` each exit 0 |
| m1 the census receives other pairs, unsaid | fixed: the reader list, three rows, A8 |
| m2 the hull without asking | fixed as ruled (A1): past the band refuses, else hull; pinned both ways by the lane's mutants |
| m3 the fence | fixed: the new selftest passes on the head, and fails on the first head's script at `plant_turbofish_call` (run by me) |
| m4 the empty record | the record is true now; it still has no reader outside rows (n3) |
| m5 the wedge row over its bar | moved to the slow set, as the list allows |
| m6 the tour's wall 3 | the body reports the tour walk at 1e-12 green at `b2a988f01e`; not re-walked by me |
| m7 sphere and cone tilt survivors | fixed: three mutants in `mutants.py`, one per arm; not re-planted by me |
| R11 far distance from the site alone | proved in the doc (n4); the second point is gone |
| R8b no window middle | the classes row and the lune rows cover the candidates; not re-planted |

No new instance of M1's kind (a measurement taken on a mis-sided fixture):
`fpd_probe.rs` sides its sheets. One new instance of M1's other half, a
body paragraph that is not what the tree does: m1.

## Mutants planted on this head

Each planted, the claim rows of geom-brep and the door's topo rows run (918
tests), the file restored. D3 and D4 were then run against all of
`-p geom-brep -p topo` (8,947 tests) and survive there too; D5 and D6 were
run against the door's rows only.

| mutant | where | result |
|---|---|---|
| D3 the knife-edge refusal panics again | `verdict.rs`, `first_in_band(...)` | **survives** (m2) |
| D4 unread by any face's inside point | `verdict.rs`, `quoted_known` | **survives** (m3) |
| D5 `faces_parted` reads the boundary only | `verdict.rs:784` | **survives** (n1) |
| D6 a not-a-number gap hulls | `extent.rs`, `with_inside` | **survives** (n2) |
| D7 the census leaves an unparted `Two` to the sweeps | `census.rs`, `Unparted { relation: Ok }` arm | red: `a_face_inside_the_band_reads_thin_beside_one_sunk_past_it`, `a_beam_tilted_in_band_reads_thin_on_its_supports` |

## What was executed, and what was only read

Executed (own target dirs outside the worktrees, one build at a time):

- head, `cargo nextest run --profile ci -p geom-brep -p topo` at the
  default ε: 8947 run, 8947 passed, 1256 skipped;
- `scripts/run-gates.sh` on a pristine head with `GATE_BASE=767422686f`:
  exit 0; the fence selftest on the head (OK) and with the first head's
  script (fails, as it should);
- probes, base `767422686f` against head, two worktrees, at ε = 1e-9,
  1e-12, 1e-6: 186 lines per tree per ε (cubes, cylinders mis-sided and
  sided at two lengths, thin bricks, chamfers, ridges, tiny-beside-large,
  51 census bodies);
- head only, at each ε: the inside-point oracle (155 faces, 6 of them
  mis-sided on purpose); knife-edge fuzz of `carrier_pair_decided` in both
  orders: planes at `f64` and at `Interval` (3,528 calls), cylinders
  (8,788), cones (14,884), cylinders far from the origin (74,088);
- the lane's door meter (`apply_meter.py`, `door_meter.py`, `run.sh`,
  `door_tally.py --tests`) on base and head: topo (5,652 and 5,667 tests)
  and step-import (450 each) at 1e-9;
- sweep's `two_rods_one_tilted_union` rows (4) on base and head at 1e-9;
- five mutants, above, two of them again on the whole of both crates; the
  knife-edge fuzz once more at 1e-9 with D3 planted;
- on a pristine head: `cargo fmt --all --check`, clippy on geom-brep and
  topo as CI's lint job spells it, the rustdoc gate, `ruff check` on the
  analysis directory, and at ε = 1e-12 the radii row, the classes row and
  the door's rows (46 tests).

Only read: the tour walk, the slow sets and the suites at 1e-12 and 1e-6
(the brief leaves them to the lane); sweep and editor-core under the meter;
the merge commits, where they touch the unit's files; `merge_faces.rs`'s
refusal words; the lane's 18 mutants (I did not re-plant them).

Probe sources are beside this file: `probes-d1/review_probe.rs` (both
trees), `probes-d1/review_probe_d1.rs` (head), `probes-d1/run_d1.py`
(mutants), with the scripts that install and run them.

## Liftable rows

**The knife edge on curved pairs (for m2).** From
`probes-d1/review_probe_d1.rs`, `rpd_knife_cylinders`: a half-turn wall of
radius 1 against one of radius `1 + dr`, its axis moved `dx` and tilted
`th`, each of `dr`, `dx`, `th` over `{0, ±ε, ±Kε}` and one ulp either side,
both orders; assert no panic and tally the outcomes.
It passes on the head and, with D3 planted, still does not panic: a no-panic
guard over curved pairs, which the lane's row lacks, not a pin on the arm.

**The ridge (class F), in `crates/topo` beside `face_pair_door_classes.rs`:**

```rust
/// **A ridge on a long face is one plane, undecided or two carriers by
/// its far corners' stand-off, `2d`.** A prism 100 long whose top rises
/// `d` at its middle.
#[test]
fn a_low_ridge_on_a_long_face_reads_by_its_far_corners() {
    let tol = Tol::witness();
    let e = Band::linear(tol).unwrap().zero();
    let finish = |d: f64| {
        let body = prism_z::<f64>(
            &[(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (1.0, 1.0 + d * e), (0.0, 1.0)],
            0.0,
            100.0,
            tol,
        )
        .body;
        crate::finish(crate::Built::of(body), tol)
    };
    for d in [0.2, 0.45] {
        // 2d < ε: one plane, so the two halves must merge.
        assert!(matches!(finish(d), Err(e) if format!("{e:?}").contains("MergeableFacesAtRest")));
    }
    for d in [0.6, 1.5, 3.0] {
        // ε < 2d < Kε: undecided.
        assert!(matches!(finish(d), Err(e) if format!("{e:?}").contains("MergeUndecidedAtRest")));
    }
    for d in [6.0, 30.0] {
        // 2d > Kε: two carriers, a finished body.
        assert!(finish(d).is_ok());
    }
}
```

(The finishing call is the one `probes-d1/review_probe.rs`'s `fin` makes; the
readings above are what the head gives at all three ε.)

**The mixed pair (for m3):** a row wants one face with an inside point and
one too thin to hold any (a strip a few band-widths wide), tilted in band,
asserted `Unread` when the strip is quoted and `Undecided` when the other
is. I did not build one.
