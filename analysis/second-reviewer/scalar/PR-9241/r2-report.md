# Review — PR 9241 at 7c3afa6d (base 7a3fd5cd): a kept crossing is placed along a leg with its reach

(Received 2026-12-14 06:22:51Z from session_013mPGJ4EVVTKzkn3XTYTNQM, verbatim.)

**Verdict: NOT-MERGEABLE-AS-IS.** The design is sound where it reaches and every reader the body names does read the reach, but one kept searched crossing still leaves `meet` with a reach of zero (finding 1, the unit's own subject), and three of the six readers are not pinned where they are read (finding 4). The fix set is small.

Probes are on `scalar/review-kept-crossing-r2` (`841ff421`, two commits on the frozen head, no trailers). Run:
`cargo nextest run -p topo --no-capture -E 'test(/r2_probe/) & (test(/^region::/) | test(/ruled_region/))'`

## Findings

1. **MAJOR · DEMONSTRATED (measured wrong value) — a shallow crossing the composite reads as the edge's own end is handed on with `reach: Some(0.0)`, and is dropped past a corner the model's crossing is short of.** `near_end` (`crates/geom-brep/src/curve_face/composite/walk.rs:1032`) returns `Meeting::End(end)` when the bracket cannot close (`BRACKET_SIDE | BRACKET_BAND`) and the end's point reads ON; `Bracket::End` has length zero (`walk.rs:966`), so `reach_of` (`on_surface.rs:1238`) gives `Some(0)`. The crossing then stands up to `zero ÷ sine` from the end's point. Probe `r2_probe_an_end_read_crossing_has_no_reach`, default band `(1e-9, 1e-8)`, an edge running along a ruling:
   - sine `1e-4`, edge end `8e-10` off the plane, `8e-6` m past the model's crossing: landing `reach: Some(0.0)` at the end's point; with a closed corner `4e-6` past the model's crossing, `Leg::place` answers `Ok(None)` (off the leg) where the model's crossing alone answers `Ok(Some(0.5))`.
   - sine `1e-5`: the same, `5e-5` m apart, corner `2.5e-5` on.
   - sine `1e-3`: the same, `8e-7` m.
   This is claim 2's "a reach shorter than the arc it stands for", and the candidate-alone reading the unit closes, on the one arm `reach_of` treats as "an edge's own end". The landing is sideless, so where it is kept and closest it grazes; dropped, the path reads on without it. I did not carry it through a whole face to a wrong inside/outside answer. Base behaves the same (not a regression).

2. **MINOR · DEMONSTRATED (unit probe) — the window's chord is not a reach.** `window_middle` (`region.rs:555`) rests on "a window being a piece of the edge a band wide, which turns far less than a third of a turn". A window is a band wide across the leg's plane, not along the edge; an edge within the band of a parallel's plane follows that parallel. Probe `r2_probe_a_window_round_most_of_a_turn`: a window over `5°..355°` of the unit circle has chord `0.174`, its middle half a turn away; on a leg ending at `1 rad`, `off_leg` is `true` while the window's point at `0.5 rad` alone places `Ok(Some(0.5))`. I found no built reading that produces such an `Escalated` window (probe `r2_probe_a_rim_beside_a_parallel…`: the pose's offset row refuses first, `InBand`), and base read the middle alone, so this narrows an existing skip; the stated argument is what is false. `cross.rs:965-987` widens a touch's window by its in-band arc, which is where I would look next.

3. **MINOR · DEMONSTRATED (unit probe) — the circle spread is understated across the half turn.** `arc` (`region.rs:1331`) picks the shorter or the longer way by the sign of `y·v_ref`, and `swept` reads a 3D angle. A candidate on one side of the start's antipode, off the leg's plane, whose true point is on the other side, differs in place by up to `√2·a`, past `R·a/(R − a)`. Probe `r2_probe_a_candidate_across_the_antipode`: reach `1.414e-6`, place `π − 1e-6`, image `1.414e-6`; a leg ending `2e-8` short of the true point answers `Ok(Some)` (short of the end) where the true point alone answers `Ok(None)`. Claim 5's bound fails there; the start's wrap holds.

4. **MINOR · DEMONSTRATED (mutants, green) — three readers are pinned at their helpers, not where `landings` and `offer` read.** Each mutant re-reads the candidate alone at one site; the 130 touched rows stay green:
   - `m1`: the window arm in `landings` (`region.rs:464`) passes `None` for the reach;
   - `m2`: the unsided meeting's `off_leg(point, reach)` (`region.rs:523`) passes `None`;
   - `m8`: `offer` (`region.rs:1275`) pushes `None` for `spread.image`.
   `a_windows_middle_is_read_with_its_reach`, `a_point_is_off_the_leg_only_where_its_reach_is` and `two_crossings_are_ordered_on_their_spans` call `window_middle`, `off_leg` and `Crossings` directly. Also green: `m4` (the order's allowance takes one reach, not both) and `m11` (the circle image is the bare reach). No row holds a reach not short of the radius, or an image that wraps the start.

5. **MINOR · DEMONSTRATED (probe) — `CrossingUnread` is narrowed in words to one producer while the other still files it, and that other is moved by the band.** Probe `r2_probe_a_crossing_whose_reach_holds_the_edges_end`: a sine-`1e-3` crossing `1e-5..2e-5` m short of its edge's end is `Blocked(CrossingUnread)` at `(1e-9, 1e-8)`, a sideless landing at `(1e-7, 1e-6)`, and an inside landing with reach `2e-6` at `(1e-10, 1e-9)`. Its reach is bounded (`2e-5`). The variant doc (`region.rs:75`), `Display` and `summary` (`solid_contain.rs:643`, `:791`) and `validate.rs:4723` now say "could bound no reach… No tolerance moves it", `Refusal::Limit`; `Unsettled::Reach::refusal()` in geom-brep says `Refusal::Unsettled` (`roots.rs:242`). The body discloses the producer and files it as evidence; the text it ships is false for it. Claim 10 is falsified for `Reads::Neither`.

6. **MINOR · DEMONSTRATED (unit probe) — `Places::spread` can reach its `unreachable!`.** `region.rs:1393-1396`: with radius and reach both inside the band's zero the door answers `Ok(Zero)`. Probe `r2_probe_a_point_sized_circle_leg_with_a_reach` (radius `3e-10`, reach `2e-10`) panics "a circle leg's radius is positive"; with no reach the same leg grazes. `SurfaceCurve::circle` refuses only a zero or format-small radius (`on_surface.rs:489-510`). Whether a door builds such a leg with a searched crossing on it I did not establish.

7. **NOTE · BY-INSPECTION — `Bracket::End` gives `Some(0.0)`, not `None`**, so it is read twice; the body's "`None` for zero… no doubled K samples" holds for solved roots and joined ends only.

8. **NOTE — CI on the head.** `lint` fails at the `gates` step on `no-extra-real-bounds` alone (`within_band.rs:517`, untouched by this diff); because that step failed, `rustfmt`, `clippy` and `rustdoc` are **skipped** on the head. I ran `cargo fmt --all --check` (clean) and `cargo clippy -p geom-core -p geom-brep -p topo --all-features --all-targets -- -D warnings` (clean). rustdoc did not run on the head, and I did not run it. The body cites runs on `1fd722d3`; the head's own runs are what is below.

9. **NOTE — two local reds that are not this PR's**: `geom-brep curve_face::rows::every_door_name_carries_a_listed_prefix` (`composite/walk.rs: BRACKET_BAND`, base's file) and `geom-core::all bounds_census::every_sole_bracket_bound_door_is_in_the_roster` (`sweep/src/blend/battery.rs`). Neither file is in the diff, and the hosted `test (kernel)` and `slow set` jobs on the head are green.

## Claims

1. **Held.** `Reached`'s fields are private; `into_parts` is the only way out; `CoMeeting` has one consumer outside geom-brep (`region.rs` `landings`). `offer` reads `y` alone for `heading` and `outward_value`, and `Place::value()` gives `t`: claim 8's reading.
2. **Falsified** (finding 1). Otherwise held: `sup_speed` is taken over the piece that holds the bracket; no searched root gets `None`.
3. **Held.** Mutant `m12` (a `Zero` beside a sign read as a decision) is red; the early `Positive` return is monotone. Classes as stated. NaN or infinite reach not probed.
4. **Held, by inspection.** `toward` is `(sin u, cos u)` or `(0, ±1)`; the directions read are `(y, x)`, `−(y, x)`, `(h, ρ − R)`; `Oval.side` is a cross of two frame units; the cone's `h` is a height. No squared or scaled margin.
5. **Ruling: held. Circle: falsified at the half turn** (finding 3). Refusal past the radius and the wrap hold by inspection, unpinned (finding 4).
6. **Held.** The certifying pass reads every other crossing against the closest with the summed reach; `m3` red. `m4` green.
7. **Held for the faults; two more reach sites**: `window_middle`'s chord and `closest`'s sum. The second straddle spelling is finding 5.
8. **Held, by inspection.** `landings` grazes a tangency window before any side is read.
9. **Held.** `short_of_end` has two callers, `Leg::place` and `Leg::along` (another question); `Course::span()` takes no end.
10. **Falsified for `Reads::Neither`** (finding 5); held for `sup_speed`.
11. **Held.** Touched files' rows, 130 tests, green at ε `1e-9`, `1e-6`, `1e-12`, slow-set members included. Hosted on the head: `test (kernel)` (default-eps and the `1e-6`/`1e-12` step), `slow set`, `corrupt input`, `mesh budget`, `closure` all success, by step.
12. **Falsified in part** (finding 4). Red as stated: start (`m6`, `m10`), end (`m7`), order (`m3`), section side (`m5`), reach (`m9`).
13. **Reach type: held** (the dual row pins bit-identity). **Window: falsified** (finding 2).
14. **Held.** Base script reds `closest: 1 -> 0`; `sign_within` is at `sym/scalar.rs:603`. See finding 8 for the skipped steps.
15. **One reader missed**: the end-read meeting (finding 1), which no method-name pattern sees because its reach exists and is zero. My sweep was by type (`Place::Proposed`, `.along()`, `Held`), over `crates/`.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 only in part: I read `region.rs` 218–640, 920–1070, 1250–1480 and its tests, not the whole file.

- **`ray_walk.rs:286-293`, `:367-372`** — `Crossings` keeps `spans` and `reaches`, two stores of one fact; `closest` reads only `reaches`, `first_count_as` only `spans`. A crossing offered through `push_span` and read by `closest` would be ordered at its candidate alone. No caller does today. A fresh instance of the defect closed. *likely*
- **`region.rs:217-236`** — `straddle` and `in_band` have the same body; "the one site" is a name, and a reader of the fault cannot tell them apart. *sure*
- **`region.rs:1360-1420` beside `:1422-1445`** — `Places::spread` re-spells `Placing::place`'s start reading through another door (`decide_reaching_signed` against `apart_as`/`advance_as`). *likely*
- **`geom-core/src/solved/rows.rs`, "zero against a sign"** — the case reads `0.5·zero − 2·escalate`, which is `Negative` against `Positive`; `m12` leaves this row green. The guarantee is pinned only in topo. *sure*
- **`region.rs:1867-1895`** — the `off_leg` and window rows test helpers; see finding 4. Class: look at every "mutant per reader" row for which function it calls. *sure*
- **`region.rs:552-554`** — a comment asserts an invariant nothing enforces. *sure*
- **`region.rs:272-276`** — the reason `offer` may read `y` and `t` alone sits at `side_at_closest_as`, not at `offer` where they are read. *likely*
- **`ladder.rs:77`, `ladder.rs:97`, `ray_walk.rs:109`** — the third in-band kind is written out three times. *likely*
- **`region.rs:1393`** — the signed door is used to compare a radius with a reach, which is none of the margins its doc names. *unsure*
- **`region.rs:1405`** — `Sign::Negative` cannot arise from a nonnegative magnitude and a positive image. *unsure*
- **`.into_parts().0`** appears about twenty times in rows: the point-alone accessor exists by convention. *likely*
- **`work/scalar/landings-files-the-composites-root-on-window-as-blocked.md`** says "Not measured on a fixture". *sure*

## What I executed

- Built the frozen head; the touched files' rows at three ε (130 tests each); twelve mutants over those rows; six probes; `cargo fmt --check`; clippy on three crates; `work.py lint`; `argmin-folds.sh` at head and with base's script; hosted check runs and step conclusions for the head and the base.
- **Not executed:** the five crates' full fast sets locally (stopped at 450 of 10339; the hosted `test (kernel)` on the head is green by step); `sweep` and `editor-core`; rustdoc; a whole-body point-in-solid run; `Interval` or NaN probes of the door.

## Deviations

- Reach as `T::Value` / `Option<T>`: better than the brief; nothing owed.
- `None` for zero: fine, but see finding 7.
- The window's chord: the argument is false (finding 2); owes a fix or a filed row.
- The refusal text: pinned and filed; nothing owed.
- `Leg::place` on `Places` only: fine.
- Silent: none found beyond finding 7.
