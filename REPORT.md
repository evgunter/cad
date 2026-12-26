# Review of PR 11443 at a86c3d2c, `shell/review-11443-r1`

**Verdict: NOT-MERGEABLE-AS-IS.**

The idea holds, and where the recut works the bodies are right: I found no wrong
body. But the head aborts the process on ordinary round bodies, one of which
main shells, and it refuses read-back bodies that main shells. Both come from
`crates/topo/src/cuts.rs`.

Probes: `crates/step-import/examples/r1p.rs` (`r1p specs < file`), with spec
generators in `review-11443/`. Each shelled body was held to the volume and the
cell counts of the body cut directly at the inset sizes, to tier 3, to a closed
mesh, to 120 winding points and to its records. "Main" is the merge base,
4e3bb727fd. Lengths are in mm, t = 1 unless said.

## Findings

### MAJOR 1. `topo::shell` panics where two lines of one wall come off. DEMONSTRATED, sure
`cuts.rs:391` (`extent`, called by `TakenOff::lay`): "entered unreachable code:
face 8v1 ... does not resolve". The lines come off nested. The inner line's
`kef` kills a face that the outer line's `standing_for` points at. The inner
`lay` mints that face again under a new key and tells the trace. The outer `lay`
then uses its old key without asking the trace.

- **A body that main shells** (`d.py`, `mixA`): a rod r 10, half length 35,
  drawn as three arcs (rulings at 0, 120 and 240 deg), with branches r 6 at
  144.8 deg (z -17) and 335.2 deg (z +17). Main: OK, F22 E54 V36, right by every
  check, closed, opened and read back. Head: panic in all three. No ruling of
  this cavity changes what it meets: both lines are taken off for nothing
  (MAJOR 2).
- **Plain bodies that main refuses with a typed error** (`c.py`): the same rod,
  half length 30, with one through hole r 4.5 at 30 or 32 deg. Head: panic. Read
  back from STEP, the 30 deg body shells right (F14 E36 V24), so it can be built.
  A four-arc rod with branches r 5.5 at -32 and 122 deg panics native and read
  back. So does a six-arc rod spun 30 deg with one branch r 5.3 (native).
- Random draws hit it too: `swap 21 2` (native and opened), `swap 31 1` (read back).

It needs a wall of three or more faces and two adjacent rulings coming off. No
committed row has such a wall.

### MAJOR 2. Bodies that main shells and the head refuses. DEMONSTRATED, sure
The PR says "No body that main shells is known to refuse now". `cuts::displaced`
counts where the cut's line meets the *whole infinite surface* of each wall
beside its faces. A branch that leaves the **back** of the rod therefore changes
the count of a seam on the front that it never touches. The seam comes off for
nothing. On a read-back body, the arcs that it parted on another branch's loop
then do not join, and the shell refuses.

`b.py`, `farA*`: a rod r 10 with one seam at 0 deg, branch A r 6 at 0 deg
(z -13), branch B r 6 at 180 + d deg (z +13), d between asin(5/9) and asin(.6),
through STEP and back. Main: OK, F18 E36 V24, 4 poses of 4. Head: refused, 4 of
4, with `Escalated`: "whether the offset face and its edges land where they
should is undecided: margin 1.049e-9 ... Recourse: move the geometry, or tighten
the tolerance". Nothing of the solid is in the band, so that sentence misleads.
With a hole r 2.5 in place of A (`farH2.0`), head refuses 2 poses of 2 and main
shells them. Turning B well away makes the head shell again.

The same false choice reaches MAJOR 1 through `mixA`. The PR says of it "a cut
that it takes off for nothing is laid as it was", and ledger row F98 says it
"gets the cells it had". Neither holds.

### MAJOR 3. Names change on a cavity where nothing changed. DEMONSTRATED, sure
The native `farA` bodies build right on both sides, with the same cells. Main's
record is all `Inner(edge)`. The head gives branch A's four loop arcs `PartOf`
origins, so they are named as `Merged` sets with fragments. `d.py` `back2` and
`mir2` do the same to two arcs. `moved_cells.rs` (`Trace::edges`) matches old
arcs to new ones by their pair of faces, and on these walls both arcs of a loop
have the same pair. The PR says "A cavity whose seams all stay as they were keeps
every name". A reference to such an edge in a saved document would be lost on
this change. That last step is BY-INSPECTION (likely): I did not run it through
editor-core.

### MINOR 4. `OtherFaces` is common, and its sentence replaces a better one. DEMONSTRATED, sure
The PR and
`work/shell/a-wall-face-that-an-inset-uses-up-beside-a-cut-refuses.md` say that
no body is known to reach it. These do: a four-arc rod r 10 with seams at 40 or
45 deg to a hole r 6; `swap 21 5`; `swap 31 1` and `31 2`; `peanut 31 0`.
On `peanut 31 0` main says "a wall this thick leaves the cylindrical face,
0.0012078382 m across, no width ... Recourse: use a thinner wall", which is true
and enough. The head says to turn the wall "or use a thinner or thicker wall".
By inspection, neither turning it nor thickening it helps there.

### MINOR 5. Poses that still refuse and are not listed. DEMONSTRATED, sure
"A pipe tee or a cross-drilled rod now shells wherever its seams are" is too
strong. `slant 11 2` (a four-arc rod with a slanted hole r 1.517, t 1.81) refuses
`MovedCornersPass { cause: Seam }` native, opened and read back. It is a
cross-drilled rod, and the inset builds as (8, 24, 16).

### NOTES
- **6.** A seam 20 eps inside the moved hole refuses `Touches`, "without crossing
  it", at both eps. It crosses, and the inset builds. (`thr.py`; DEMONSTRATED, sure)
- **7.** At +20 eps past a passing pair of seams the refusal is a raw
  `Op { DescriptionUncertified }`. (`thr.py`; DEMONSTRATED, sure)
- **8.** Within 0.5 eps of two seams passing, two corners become one and an arc
  goes. `VertexOrigin` has no merged form, so the record names one old corner and
  drops the other in silence. (DEMONSTRATED, sure)
- **9.** `cuts.rs` `landings` refuses `MovedEdgesUnread { edge, other: edge }`, so
  a two-edge sentence names one edge twice. (BY-INSPECTION, sure)
- **10.** `MovedCells::state` states an edge made whole from several as
  `Divided` with one piece. `lineage.rs` gives `Held` for a cell that a join took
  in. (BY-INSPECTION, likely)

