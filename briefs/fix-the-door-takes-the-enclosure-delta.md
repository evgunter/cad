# Fix list: PR 9200's delta re-review (SCALAR, the solved-value door)

The delta re-review read `ca937706df`, then confirmed `7cb76104f7`. Its verdict is **APPROVE-WITH-FIXES**: both MAJORs are fixed, and finding A is settled at `7cb7610`. The rulings follow, then the review verbatim.

## Rulings

1. **Finding A (non-finite margin with a reach).** Fixed at `7cb7610` and confirmed there. Nothing owed.

2. **Finding B (a band reading at the corner escalates before the derived check). TAKEN: a behaviour move, ruled per layer.**
   - **Measure first.** Build the reviewer's shapes as rows, run at `origin/main` and at this head:
     - a tangent touch (a parabola on the plane);
     - two real roots 10ε below a tangency;
     - a carrier 5ε off the plane along its length.

     For each, give `corner_of_root`'s answer on a derived section and on a non-derived one. Then say which change moved the reading from base's `Ssi(BoundaryGraze)`: this PR's door, or 9147's F1 composite merged in.
   - **`replace_face`, ruled.** Read `derived` before an escalation is mapped out. On a DERIVED section, an escalated root reading contributes no root, as every non-fault lane verdict does there. The reason is the function's own doc: `read_ends` holds the section to each corner within ε whatever roots it. On any other section it escalates. List the non-derived move (base `BoundaryGraze`, now `Escalated`) under "What moved", with the readers that match on either kind.
   - **`step-import`'s `rooted`. A stop, not a ruling.** If a spline edge tangent to a third plane face at a vertex imports on main and fails at this head:
     - build that file or a unit row for it;
     - report what each candidate answer does to the vertex and to the rest of the corpus;
     - then wait for my ruling.

     Do not change `rooted`'s escalation rule on your own. Importing a valid file is a normal verb on normal geometry. If no shape you can build reaches it, say so, with what you tried.

3. **Finding C (the carried root is kept by window value). TAKEN.** The ruling was that the root is carried only if its window is unmerged and unwidened, and that is what the code must check.
   - Track what happened to the window itself: `finish`'s widening to `t ± reach`, and `merged`. Comparing the window's two values is not enough.
   - A window that took in a found meeting, or was merged, drops its `BesideEnd`.
   - Add a row for each case, even at the scale of a few tens of nanometres, or a unit row on the window type if no fixture reaches it.

4. **Finding D (the new arms have no row). TAKEN.**
   - Rows for:
     - `CornerVerdict::Fault` never passed over on a derived section;
     - step-import's `Rooted::Fault`;
     - `Unread` and `Unstored` no longer counting as decided.
   - Where no fixture builds a fault, use a unit row that hands `corner_of_root` and `rooted`'s match the verdict.
   - The k = 3 "another reader still refuses" check reads a second reader, not `cross` again.

5. **Finding E (`Along::metres`'s outward step is unpinned). TAKEN.** Add a row that goes red when `next_up` is removed.

6. **Note F.**
   - **(i) `BesideEnd::value()` and `Place::value()` read the proposal outside the door. TAKEN where this PR owns the type.** If nothing in production reads `BesideEnd::value()`, remove it or make it test-only. Otherwise name the reader and why it may read an unadmitted value. `Place::value()` is the same question; answer it if this PR owns `Place`, and otherwise file a row on its owner. `Debug` printing it is fine.
   - **(ii) The roster names `Held` once. TAKEN if cheap.** Make a new `Held` variant red the roster at compile time (an exhaustive match), or say why it cannot.
   - **(iii) "The edge lies in the moved plane" is inferred from a whole-carrier `Unsettled(Tangency)` window. TAKEN as wording.** The message says what was read: the edge lies within the band of the moved plane along its whole carrier. Base's `BoundarySection::On` decided more than that.

7. **Afterwards.**
   - List every move in the PR body.
   - Run the fast sets of geom-core, geom-brep, topo and step-import, plus `corner_rows`, `spline_corner` and the new rows at 1e-6 and 1e-12.
   - Push, and report the head with a one-line answer per item.
   - The same reviewer then reads items 2 and 3.

## The review, verbatim

# Delta re-review: PR 9200 at `ca937706df` (reviewed `d46e362660`)

**Verdict: APPROVE-WITH-FIXES.** Both MAJORs are fixed and their rows are green; the mutants I asked for now go red. What is left is one demonstrated MINOR in the shared along-allowance, two behaviour moves the body does not list, and three unpinned or by-value guards.

## My findings' fixes

| # | Fix | Result |
|---|---|---|
| 1 | Carried root beside an end window | **Confirmed.** k = 1.1 to 10 store the root at 1 − kε with a one-step reach; k ≤ 0.9 is the end, k = 1.0 and k ≥ 10.9 are inside. Start end likewise. Dropping the carried root reds both corner rows. |
| 2 | Edge in the plane | **Confirmed.** In-plane and within-band-everywhere both read `Unsupported("the edge lies in the moved plane")`. |
| 3 | Composite length pinned | **Confirmed.** Halving it reds `a_composite_crossings_reach_is_the_carriers_arc_over_its_bracket` and the corner row. |
| 4 | Reach in `corner_apart` | **Confirmed, with finding A.** Ignoring the reach reds `a_pair_is_read_for_every_candidate_within_its_reach`. |
| 5 | Roster | **Confirmed by reading**; the evasion row is in. See note F. |
| 6 | Level row | Owed and recorded, as the brief allowed. Not re-examined. |
| 7 | Faults fail loud | **Confirmed by reading.** No row pins it (finding D). |
| 8–9 | Notes, style | Confirmed by reading: one `Encloses` impl on `Held`, `roots::unadmitted` restored, `Isolated::meeting_box`. |

## New findings

**A. MINOR, DEMONSTRATED. `within_eps_along` skips the non-finite rule when the reach is not zero.** 9203's lane is right.
- `within_eps_along(∞, 1e-16)` and `(∞, 5e-324)` return `Ok(false)`: definitely past ε. `gap_within_eps_along(∞, 0.0)` escalates with an invalid margin, as `ladder::decided` does.
- `corner_apart` with one infinite point: every reach zero → escalates; one reach of 1e-16 → `Ok(Some(inf))`, a disagreement.
- NaN escalates on both paths.
- `within_eps_along`'s doc ("With no reach it is `gap_within_eps`'s reading") is false for `(∞, 0.0)`, which returns `Ok(false)`; `gap_within_eps_along` hides that by branching on `along == 0.0`.
- Almost every stored crossing now has a reach of one float step, so the unguarded path is the normal one.

**B. MINOR, DEMONSTRATED at unit level. A band reading at the corner now escalates before the derived check; the body does not list this move.**
- A tangent touch (parabola on the plane): base `Ok(Err(Ssi(BoundaryGraze)))`, passed over on a derived section; reviewed head `Unread`, passed over; now `Err(Escalated(spline_composite_past_the_band))`, derived or not (`corner_of_root` maps the escalation out before it reads `derived`).
- The same holds for two real roots 10ε below a tangency, and for a carrier 5ε off the plane along its length.
- In step-import, `root_along` now returns that escalation, so `rooted` returns `Err` and the import fails, where base and the reviewed head counted it decided and went on to foot the vertex. A spline edge tangent to a third plane face at a vertex is the shape; I did not build a file.
- This may be the right answer (`analytic_root` escalates the same way). It needs a line under "What moved" and a row.

**C. MINOR, BY-INSPECTION (not built). The carried root is kept by window value, not by what happened to the window.** `carrying` keeps a `BesideEnd` when the refusal holds a window with the same two values. Two cases leave the values unchanged while the window now holds something else:
- `finish` takes a found meeting into a window and widens it to `t ± reach` clipped to the span; a meeting between the carried root and the end changes neither bound, and leaves `found`.
- `merged` with a window that lies inside it.
The corner then stores the carried root over a window that holds a second root or an unread stretch. Both need two crossings, or a knot, within about 10ε of an end, which is a hook of a few tens of nanometres. Ruled condition "unmerged, unwidened" is therefore not what the code checks.

**D. MINOR, BY-INSPECTION. The new arms have no row.** No test builds `CornerVerdict::Fault`, so "a fault is never passed over on a derived section", step-import's `Rooted::Fault`, and `Unread` / `Unstored` no longer counting as decided are all unpinned. The k = 3 "another reader still refuses" check reads `cross` itself, not a second reader.

**E. NOTE, DEMONSTRATED. The outward step in `Along::metres` is unpinned** in the 58 geom-brep and 240 topo rows I ran: removing `next_up` left them green.

**F. NOTE, BY-INSPECTION.**
- `BesideEnd::value()` returns `T::Value`, which is `T` at `f64`, and `Debug` prints the proposal. The door is the only way to a `Stored`, not to the number. `Place::value()` is the same.
- The roster now names `Held` once; a new `Held` variant is a new mint it cannot see.
- "The edge lies in the moved plane" is inferred from a whole-carrier `Unsettled(Tangency)` window, not decided as base's `BoundarySection::On` was.

## The orchestrator's four points

1. **Option (a).** Refusal kind, `found` and `windows` unchanged: held. The corner is the only reader of `beside_ends` (grep; `reduce.rs`'s `..refusal` copies it and reads nothing). Rows at k = 1.5, 3, 10, 0.5, 12: held. Mutant: held. Proposal without the door: note F. Unmerged and unwidened: finding C.
2. **`within_eps_along`.** It does skip the rule: finding A.
3. **Behaviour moves.** As listed, plus finding B. A crossing's reach is one step larger: seen (an exact root at 0.25 now has reach 1.1e-16 over two adjacent scalars; it was 0). `corner_apart` straddles as described.
4. **The loft row.** The claim holds. `origin/main` at `ad65d6d70` refuses d = −0.5ε to −8ε with `DescriptionUncertified { StatedImage }`, margins 1.0857e-9, −1.6285e-9, −3.2570e-9, −5.4283e-9, −8.6853e-9. The fix head gives the same five, bit for bit, and both build from −10.5ε inward. My base `4c9c76dfdd` built all five, so main moved it, not this PR.

## Executed

- Build of `ca937706df` (geom-core, geom-brep, topo; sweep's test binary for the loft).
- Corner probe: about 45 fixtures through `cross`, `plane_spline_root` and `corner_of_root`; `within_eps_along`, `gap_within_eps_along` and `corner_apart` on finite, infinite and NaN gaps.
- Mutants: carried root dropped; reach ignored; composite length halved; outward step removed. Rows under each: geom-brep composite, `door_reach`, `store_rows`, `enclosure_rows` (58, slow ones included); topo `spline_corner`, reach, face-reading, `rational_carriers` (240).
- Loft probe, cap offset ±{0.5 … 1e6}ε, at `origin/main` and at the fix head.

**Not executed:** the full fast sets, editor-core, step-import's suite, clippy, the gates, the ε 1e-6 and 1e-12 rows, the roster rows, and a mutant for finding D. Findings C and D were not built. The merges of 9147's heads and main were set aside as asked.

## Addendum at `7cb76104f7` (the reviewer, after the fix for finding A)

Reviewed through `7cb76104f7`; finding A is settled there, the verdict stays APPROVE-WITH-FIXES on findings B to D. `within_eps_along` and `gap_within_eps_along` escalate for ∞, −∞ and NaN at reach 0, 5e-324 and 1e-16; `corner_apart` with an infinite or NaN point escalates with a reach of 1e-16 as with none; finite gaps read as before (1e308 past, 0.5ε within, 1.5ε with reach ε straddles). `corner_rows` and `spline_corner` (15 rows, the new row among them) pass. One thing to know, not a defect: an `Interval` gap `[5e-8, ∞]` with a reach reads `Ok(false)`, which is true of every member since its lower bound is past ε + Kε. The new row's mutant and anything outside those 15 rows were not re-run.
