## For Ev

**Position: I have moved to the other report's position (likely).** A join has two parts.

- **The move.** Two vertices that sit on two point keys (two stored points) are a coincidence. The kernel decides it by its margin, whatever their bits are. Joining them moves one vertex onto the other's point key, and every edge ending at the moved vertex is then certified again at the survivor's point.
- **The null joint.** This is the edge that is minted and then killed to make the merge an Euler step. It always sits on one point key. It decides nothing, carries nothing, and its kill moves nothing.

`fuse` does the move first and then the null joint.

**What moved me.** The other report's sentence: "A read of 'do the bits differ' is the bit-identity check the project retired from production." I checked it against the tree, and it holds:
- `scripts/gates/bit-identity-consumer.sh` says bit-identity coincidence checking is retired (Ev, #53): "a coincidence is its margin's to decide".
- The re-basing gate's docs (`Body::certify_rebased_run`, `euler.rs`) take up exactly my key and decline it: "a point within band of the old one is still a move", and the bitwise question "is not asked" by any kernel gate.

My round-1 state keyed the kill's re-certification on "the two points differ by a bit". I called that derived from the data. In fact it is a coincidence decision made on bits, which is the retired check under another name. A point key is structure: one stored point, which no comparison decides. So "one act, with nothing to move at the same bits" does not survive. The one-act part of my argument that does survive (the debt belongs to the move, not to whether a carrier is stored) is already in the other report's state, placed on the move.

**The final state.**
- Null joint: `mef`/`mekr` null forms on one point key. A joint across two keys is refused with a typed error.
- `fuse`: decide the distance between the two points in the band (zero → move; definitely apart → refused, typed; in the band → escalates). Move the dying vertex onto the survivor's key and re-certify its fan, with every check run. Then the null joint and its kill.
- The Boolean's post-zip `share_points` makes the same kind of move and goes through the same door (below).
- Full revolve: shares the key where it copies the point, so nothing is decided and nothing moves.
- Unchanged from round 1: the circle is retired, the blend states its real trim circle, the chord sugar's and `step-import`'s self-loops are carrier-less until described, and the box clause is unchanged.

**Left between us: nothing.** The one remaining choice is not a design fork: whether the move is a door of its own that `fuse` and `share_points` both call. I say yes. The other report leans the same way ("one move door for both").

## For the orchestrator

**Item 2, checked in the tree (read only).**

- **A carrier-less edge across two point keys.** `mev_null` mints its copy on the old vertex's point key: `remove_point_if_orphaned`'s docs say "an op's copies of one vertex share its point". The re-basing gate refuses a run that moves one end of a null edge (`RebasedNullEdge`).
  - I found no production path that leaves a `NullScaffold` on two keys, and did not trace `move_vertices` or `share_point` against null edges.
  - What would read such an edge: `null::is_placeholder` compares the two ends' point keys and reads a pair on two keys as "a gap in the boundary, not a placeholder". Boundary readers then refuse it as an edge with no carrier. `kev_merge_moves` treats any killed `NullScaffold` as moving nothing, and that would be silently wrong on two keys. So the mint must refuse two keys. That refusal is structural, not a tolerance read.
- **What keys the re-certification.**
  - Today: a stored type (`Certified` vs `NullScaffold`). That is incidental: it saves work, and it is wrong for a carrier-less edge on two keys.
  - My round-1 state: the bits. That is a coincidence decision by bits, which is retired.
  - The final state: the band verdict on the distance, taken in the move step. That is the decision. The null joint's kill needs no key because by construction it moves nothing.
- **`Body::share_point`** (`body.rs`) rebinds vertices onto another key. It reads and writes no coordinate and re-certifies nothing.
- **`zip::share_points`** calls it after the zips and at the output stage, for classes whose points "may differ inside the band". Its premise for doing that unasked is the circle's certification of the zip pairs.
  - Both are the move half of the final state, done today without its decision and without its debt.
  - With the circle gone, that premise has no owner. `share_points` should call the same move door as `fuse`: decide the distance, then rebind, then re-certify the fan.
  - Probe before cutting: count `share_point` rebinds whose two points differ, and whether any edge ending at a rebound vertex is not re-certified afterwards.
- **To re-measure.** The 0.99999 ε row (`g_family_review_rows::a_far_near_tangent_row_builds_one_body_or_three`). The circle's pins read each end against `c(0)`, while the move reads the distance between the two points, and the two differ by rounding near the band's edge. If it escalates, it is a class to report under PR 7140's condition.
- **Correction to my round-1 text.** "Whenever the two points differ by even one bit" and "derived from the points" are withdrawn: they are the retired check.
