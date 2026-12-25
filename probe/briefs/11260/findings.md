# Review of PR 11260 at ca3c780c67

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. The new bound held everywhere I hunted inside the kernel's regime, and no whole Boolean answered differently from main. The one thing I would change is `Pose::meets`: the change to it is not needed, no geom-brep row I ran holds it, and it leaves a question open that main closes.

Probes, oracle and mutants: branch `review/arc-off-a-plane`, commit 8949c79202, under `probe/review-11260` (its README has the commands). The branch also adds two thread-local switches to `pose.rs`, so one build reads as main or as head.

## MINOR

**M1. The change to `Pose::meets` costs a closed box and buys nothing that I can find.** `pose.rs`, `Pose::meets`. DEMONSTRATED (the cost), BY-INSPECTION plus a hunt (that it is not needed). Confidence: sure of the cost, likely on the second.
- *Cost.* Bare `pose()` over `Sym<Interval>`: an arc that touches a plane at its middle, radius and touch direction both boxed. At half-widths 1e-5, 3e-5, 1e-4 and 3e-4 main reads `Tangent` with nothing open. Head reads `Tangent` with `Clearance` open, on all 5 runs tried at each width. At 1e-6 both close. With head's bound and main's `meets`, all 20 close again.
- *Why it is not needed.* `reaches` returns a `Tangent` only where the touch is on the run, or where its `Kε` reach overlaps the run by a decided positive amount. So every member has a point of the run within `Kε`, and none can be shown clear. "The touch may lie past the run" is true, but it does not let a member read clear.
- *Hunt.* Touches placed from one reach inside the run's end to three past it, with radius, depth and start boxed: about 335,000 member readings under each `meets`, by `pose` and by `cross`. None parted from its closed box under either.
- *Reach.* `cross` is not affected in those poses, because it found the meeting. Readers of bare `pose` are: topo's `slit::carrier_pose`, and `offset_derive::touches_about`, which keeps the record exactly where the pose is a touch. I did not see a whole Boolean that shows it.

**M2. Bare `pose()` also opens a clearance for a run that meets the plane at its end.** `pose` answers `Isolated` as `Unsaid`, since the roots are not placed there. DEMONSTRATED, sure.
- `Sym`, the start on the plane at every member: with the start turned or the plane leaning about it, main has 0 open and head 1, at half-width 3e-5 and wider. At 1e-5 and below they agree. Restoring main's `meets` does not cure this one.
- `slit::holding` asks this of an edge whose two ends lie on a face, so it is a real caller. 18 boxed cap-on-block Booleans of that shape closed on main and on head alike, each with its member's record. So I rate it as extra splits, not a lost certificate. The body should say it: it speaks only of `cross`.

**M3. Two mutants survive the geom-brep rows that I ran** (`clear_run_rows`, `window_rows`, `plane_crossing`; 69 rows). DEMONSTRATED, sure.
- *A reversed run read as if it rose*: all green. `ArcAndPlane::draw` only draws `(from, from + run)`. My hunt drew a third of its runs reversed and found nothing wrong, so this is a missing row and not a bug.
- *Main's `Pose::meets` put back*: all green. This is the first item of the body's "What to attack first".

**M4. The body closes `a-quarter-ball-on-a-rod-…` before its own condition is met.** The row closes when the document leaves none open **and certifies a leaf of positive width**, or when the reading is shown to be needed. The body says that whether it certifies "is not known yet". Bring that measurement or leave the row open. BY-INSPECTION, sure.

## NOTE

- **N1. Some f64 readings do turn, and head is the right one.** For ellipses held on their arc with a very long semi-axis, main gave one end meeting to runs that stand 10 to 94 ε off, and head says `Apart`. That is 170 of 45,000 slanted-section arcs at ε 1e-9, and 6 of 50,000 with semi-axes up to 1e6 m. "None was seen" holds for whole Booleans, not for readings. DEMONSTRATED, sure.
- **N2. Wrong clears exist far outside the session box.** At ε 1.37e-12, held ellipses with semi-axes up to 1e6 m, 69 of 20,000 read clear at or inside ε, and main has 13 there. The ones I looked at run kilometres from their anchor, which a body's edge cannot. DEMONSTRATED; likely out of regime.
- **N3. The start's height.** It is posed to the digits of the *rounded* start. What makes it sound off a centre 1e6 m out is that the cover is read from that same rounded start, so its error cancels. `span_over`'s doc gives only the first half. BY-INSPECTION, likely.
- **N4. `leaves_a_rim`: "a face's carrier is nowhere on the far side of the partner's" is false of a whole cone.** Ring torus R 2, r 0.5, and a cone with its apex on the axis 0.2 up, touching the tube along a parallel (slope about 0.151): the other nappe passes 0.10 from the tube's centre circle, so inside the torus. True of the nappe that was glued. I found no edge that this breaks. By hand, likely; unsure that it matters.
- **N5. One box parted from its members, and it does on main too.** Quarter-disc prism of boxed length, united with a block: the records differ at `PlaneEqRead::Parallel` against `ContactVerifyRead::Opposed`. Not this PR's. My members are plain `f64`, so check it against the driver's witness before filing. Reproduce with `high poses 42 85`.

## The claims

1. **Clear is clear: holds.** 311,000 arcs at ε 1e-9 and 1e-6 against a 60-digit oracle, 0 wrong. Circles and ellipses (centre-held and arc-held), 1e-2 to 1e4 m (one family to 1e6), runs of 1e-6 rad to a turn, reversed, up to 50 turns out.
2. **Rounding: holds in regime.** Planes stored 10 to 1,000 km out, centres to 1e6 m, sections of semi-axis up to 1e9 m: 0 wrong at ε 1e-9. At 1.37e-12 only N2.
3. **`Pose::meets`: sound, but see M1.** No closed box parted from a member in the arc hunts.
4. **The planar lane's two ways: hold.** `Isolated` with no root records the two ends and `Apart` does not, so the records would differ. But an undecided clearance stays open there, and a decided one that is not clear has a meeting or refuses. By reading; the box hunt found nothing against it.
5. **No f64 answer lost: holds.** 2,403 pairs of bodies drawn (567 at ε 1e-9, 1,836 at 1e-6): 0 lost, 0 gained, 0 turned. Of 69 random boxes, 29 closed on main and the same number on head, with none closed on main alone. Where head left more clearances open, main was open too.
6. **`meet_readings`: sound.** No disjoint meet fired with debug assertions on, with the normal enclosed up to 1e-3 wide and not renormalized. A reading that is no number poisons the clearance, which then stays open: safe. Dropping the meet turns no row red.
7. **The changed row: right**, and the arm's own refusal is still held by it.
8. **`leaves_a_rim`:** see N4.
9. **Docs:** M1, M2, N3 and N4.
10. **Mutants:** seam 8 red, `low`/`high` swapped 18, one side only 2. Reversed run, `meets` restored and the meet dropped: 0. Unposed start: 0 in geom-brep. The body says a topo row holds that one, and I did not run it.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7.

- **S1 (matters most). Q7, Q2.** `Pose`'s doc takes a paragraph to say when a reader may tell `Apart` from an `Isolated` with no root, and now leans on a rule in `Answers`. A reader added tomorrow has only prose to stop it. `pose.rs`, `Pose`; `reduce.rs`, planar lane. likely
- **S2 (matters). Q3.** `a_conics_run_read_clear_…` and `a_box_and_its_members_say_alike_…` put floors (`clear > 300 && …`, `answered > 100`) on sweeps whose seed varies. `implementer-discipline.md` §8 forbids that mix. `clear_run_rows.rs`. sure
- **S3. Q1.** `span_over`, `lies_in_plane` and `span_in_plane` each build the span's cover and read heights off a plane, from three different points. `geom::conic_arc_extent_along` is a fourth way to a conic's. Only `span_over` poses its start. likely
- **S4. Q7.** `span_over` calls `cover.range_along(origin, n)` twice over a box and drops half of each. sure
- **S5. Q2, Q4.** `Answers::Meets` and `Pose::meets` now argue by which surface it is. If M1 is taken, both go back to one sentence. likely
- **S6. Q5.** `Cover::range_along`'s "Which point" is advice to one caller, with admission rules in it, on a general method. unsure
- **S7. Q6.** `TIMESEC` in `.config/nextest.toml` is disclosed; it must not land. sure

## Ran, and only read

- **Ran:** the arc hunts, the `meets` hunt, whole Booleans main against head, boxes against members, 18 boxed caps, seven mutants, `work.py lint` and `cargo fmt --check` (both clean).
- **Not covered:** whole Booleans on near-axial cuts. The flat itself refuses at leans under 1e-3, so only 154 at leans of 1e-2 to 0.3 ran, all alike. The box count is small, at several seconds a box.
- **Only read:** `leaves_a_rim`, the planar lane, the tracker rows. I did not run the new sweep row, the slow set, the gates or the pin at 1e-6.
