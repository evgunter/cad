# Fix list: the read of PR 9200's second fix pass (SCALAR, the solved-value door)

The reviewer read `5a1b0634a2` on items B and C and the merge of `ad27299cd`. Its verdict is **NOT-MERGEABLE-AS-IS** on one item: ruling (b) is not wired on the path an import takes. The rulings follow, then the read verbatim. `docs/prompts/implementer-discipline.md` binds, foreground rule included.

## Rulings

1. **Finding 1 (MAJOR, demonstrated): step-import never sees `Undecided`. TAKEN; wire (b) where the import reads the root.**
   - `topo::root_along` (or `root_on`) turns the spline lane's band reading into the verdict `CornerVerdict::Undecided`, and `rooted` takes it to `RootRead::Decided`. Only the band reading moves. A fault, or any other `Err`, stays `Unsettled`. If the band reading cannot be told from other errors at that layer, make it a type that can, and say what you did.
   - **Rows through the real path.** Run `root_read(root_on(..))` on the reviewer's four shapes: the touch, two roots 10ε below, a line 5ε off the plane, and a transverse crossing. The first three read `Decided`; the transverse one reads `At`.
   - **A mutant.** Give a mutant that drops the band-reading arm, and show it turns those rows red. The existing row `a_root_answer_is_read_by_what_it_is` hands `root_read` a verdict it built itself, so it cannot see this path; keep it, but it is not the pin.
   - **The import itself.** If your STOP report built a STEP file, or a unit row for the spline edge tangent to a third plane face at a vertex, show it imports at this head with the vertex free and footed. Otherwise build the smallest such file you can. If none reaches, say what you tried.
   - **Correct the PR body's sentence** "the touch shape and the two-roots shape import as on main" so that it says what holds at the new head, and on which row.

2. **The backstop, from claim 2. Confirm it.**
   - Cite where step-import's at-rest gate runs check 3 (`PlanarFaceResidual`) on every imported body.
   - Give its tolerance against the band, so that a vertex left free by (b) beside a tangent plane is caught there if it is off the plane.
   - If it does not run on every imported body, STOP and report.

3. **Finding 2 (MINOR): the moves table misses `ReplaceFaceError::refusal()` and `topo::shell::offending_face`. TAKEN, ruled.**
   - **The class move stays.** A band reading at a non-derived corner is a margin question: the reading is undecided at this ε, so it is the margin ladder's (`Refusal::Margin`), not an abort. A tighter ε decides the two-roots and offset shapes.
   - **The face must not be lost.** The refusal at a non-derived corner keeps naming the vertex's face for `offending_face`, whatever representation you choose: a face on the escalation, or a corner variant whose `refusal()` reads Margin when its cause is a band reading.
   - Add a row that the simultaneous door names the face on this shape.
   - List both readers under "What moved", with every test that matches on either kind.

4. **Note 3: no row exercises the index join. TAKEN.** That is `beside_ends(.., first = windows.len())` against `finish_tracked`'s enumeration when the walk also left windows (`first > 0`), and a window split by `on_span` on a periodic carrier. Add one row for each case, a unit row on the window list if no fixture reaches it.

5. **Off the item, from claim 2: a decided `Graze` from `analytic_root` against a cylinder or cone leaves the vertex free, and check 3 reads no curved face.** The reviewer did not verify this, and it is main's own.
   - Check it: name which at-rest check, if any, catches a free vertex off a curved third face.
   - If none does, file an issue on the slate of the program that owns the at-rest gate (`python3 scripts/work.py territory --files -`), with its citations, in this PR.
   - Say in the report which way it came out.

6. **The PR's own claims stand otherwise.** C held, the merge of `ad27299cd` held, and item B's corner held with the table fixed.
   - After this pass, the same reviewer re-reads ruling 1's wiring and rows, and ruling 3's face; nothing else.
   - Push, report on the PR as before, and tell me by `send_message`.

## The read, verbatim

# Read of PR 9200's second fix pass at `5a1b0634a2`

**Verdict: NOT-MERGEABLE-AS-IS, on one item.** Ruling (b) for step-import is not built on the path an import takes: the touch shape still escalates. Everything else I was asked to read holds, with two readers missing from the moves table.

## Findings

**1. MAJOR against the ruling, DEMONSTRATED at unit level (no STEP file built). Step-import never sees `CornerVerdict::Undecided`; a band reading at a tangency still fails the import.**
- The only producer of `Undecided` is `corner_of_root` on a derived section (`replace_face.rs:4804`). Step-import does not call it. It calls `topo::root_along`, which still does `SectionLane::f64().root(...)?` and so returns the band reading as `Err(Indeterminate)`.
- `root_read` maps `Err` to `Unsettled`, and `rooted` returns it as the build's escalation. The arm `C::Undecided → Decided` cannot be reached from `rooted`.
- Probe through the real path, `root_read(root_on(plane, carrier, printed, edge, band))`, plane `y = 0`, ε 1e-9:
  - quadratic touching the plane: `root_along = Err(spline_composite_past_the_band)`, `root_read = Unsettled`;
  - touch moved 10ε below (two roots): the same;
  - a line 5ε off the plane: the same;
  - a transverse crossing: `At`, as expected.
- The body's "the touch shape and the two-roots shape import as on main, with the vertex free and footed" is false at this head. The row `a_root_answer_is_read_by_what_it_is` hands `root_read` an `Undecided` it built itself, so it cannot see this; its mutant only tests the dead arm.
- What it needs: `root_along` (or `root_on`) must turn the spline lane's band reading into the verdict, and a row must go through `root_on`, not a hand-built verdict.

**2. MINOR, BY-INSPECTION. The moves table misses two readers that tell `CornerSection` from `Escalated`.**
- `ReplaceFaceError::refusal()` (`replace_face.rs` ~960–1037): `CornerSection` is `Err(ladder::Aborts)`; `Escalated { source }` is `Ok(Refusal::Margin(source))`. The non-derived move changes the ladder's class from an abort to a margin refusal.
- `topo::shell::offending_face` (`shell.rs:4322`, `:4351`): `CornerSection` names the vertex's face; `Escalated` names none. The simultaneous door loses the offending face.

**3. NOTE, BY-INSPECTION. The window-source row does not reach `carrying`.** It calls the real `finish_tracked`, so it reaches both the widen path and the merge path, not a stand-in. What no row exercises is the index join: `beside_ends(…, first = windows.len())` against `finish_tracked`'s enumeration when the walk also left windows (`first > 0`), and a window split by `on_span` on a periodic carrier. I read the indices as consistent: `refused` keeps its order into `read_charted`, and the walk's windows are chained first.

## Claims

1. **Item B, the corner: held; table incomplete.** `corner_of_root` reads `derived` before it maps the escalation. Finding 2 lists the missed readers. I did not re-run the row.
2. **Item B, step-import: falsified as built** (finding 1). On the backstop, by inspection only:
   - A band reading of this kind can only come from a plane. `plane_spline_root` answers `Unsupported` for any other surface, and `analytic_root`'s band readings are `Err`, which stay unsettled. So once (b) is wired, the tangent third face is always a plane and check 3 is the right backstop in kind.
   - I did not open check 3 to confirm its tolerance or that step-import's at-rest gate runs it on every imported body; unsure.
   - Separate and main's own: a decided `Graze` from `analytic_root` against a cylinder or cone also leaves the vertex free, and check 3 does not read a curved face. I found no other check named for that case; not verified.
3. **Item C: held.** A split, widened or merged window keeps no source. The row reaches the real widen and merge code (note 3). A `BesideEnd` cannot survive on a window that left its end: I probed a carrier slow at its start (speed 0.2 against a top speed of 1.8), k = 1.5, 3, 8: each window still runs from the end `(0.0, …)` and carries its root, because the window's reach is taken at the span's least speed.
4. **The merge of `ad27299cd`: held.** Diffing `admit_stored` at `ad27299cd` against the merged tree shows only `inside()` and the stated `reach` removed and the enclosure passed to `decide_admit`. The `changes_sign` calls and the brackets they read are untouched. The order differs as already disclosed: the re-read now runs before containment.

## Executed

- Build of `5a1b0634a2` (geom-brep, topo, step-import).
- Step-import probe: four shapes through `topo::root_along` and `root_read(root_on(…))`; `a_root_answer_is_read_by_what_it_is` passes beside it.
- Topo probe: the slow-start carrier, k = 0.5 to 30, through `cross` and `plane_spline_root`.
- `diff` of `admit_stored` between `ad27299cd` and the head.

**Not executed:** the new topo rows and their mutants (`a_root_read_in_the_band_…`, `a_window_widened_…`, `a_reach_in_metres_…`, the roster's `Held` row), any fast set, the ε rows, clippy, the gates. No STEP file was built for finding 1, and check 3 was not run. Items D to F were not in what I was asked to read.
