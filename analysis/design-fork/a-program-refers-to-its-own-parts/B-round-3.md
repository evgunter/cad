**I change to (i): a tangent seam is said by a mark, and a read of the entry's direction declares nothing.** No disagreement remains.

## The tangent seam

- **The joint inside a loop decides it.** `arc_onto(p, d)` then `.angle(d)`, both reading one `d`, is a zero-turn joint that nobody declared. Ratified text refuses it and offers `.tangent()` ("`.angle` and `.toward` at a leg end make a corner too"; "a smooth joint is said, and never inferred"). Under (ii) the same shared read would declare the joint at the seam and not inside the loop: two rules for one question. Extending (ii) inside the loop would make `.angle(d)` a second spelling of `.tangent()`.
- **§4.** Rule 2 lists what declares: `.tangent()`, `.cusp()`, `Start.arrives_tangent()`, a fillet's own construction. All are marks in the program. Under (ii), redefining a variable would turn a smooth joint into a corner. That is the structural change by a value edit which "a parameter sweeping through 0 never changes the loop's structure" exists to prevent. Under (i) the joint's kind is read from the program alone.
- **The seam fillet.** `ends_at(entry, mark)`: the mark supplies the entry's direction, so the run out is tangent at the entry by the fillet's construction, as §2 *Closure* says of the seam fillet today. `ends_at(entry, d)` with a written `d` is a corner at the seam, judged like any joint. `ends_at(entry, Heading { entry })` is a zero turn that nobody declared: it refuses `SeamTurnWithinTolerance` and offers the mark, as `.turn(0)` offers `.tangent()`. `along` takes no mark, since it never ends at the entry.
- **Ev's words.** The longer text gives "every zero-turn joint is a declared tangent joint (Ev, in-chat, 2026-09-02)" as the reason `arrives_tangent` is "the ONE arrival declaration", and says that where the target carries its direction the token is written "in place of `Start(dir)`" and supplies it. That is (i), word for word. I read it in `git show 91c30c8bf1^1:docs/PATHS-DESIGN.md`. It is quoted there as in-chat, and I found no PR comment that holds it.
- **My round-2 argument is answered.** I said that reading the entry's direction "both says it and constructs it". It constructs the geometry, but it does not say it: the same read says nothing at the joint inside a loop.

## Does it need deciding with the rest? No

Today's ratified behaviour stands, with `Start` re-spelled:

| Today | Stored after the change |
|---|---|
| `Start.arrives_tangent()` on a leg whose data fix its arrival | the entry's point as target, and the mark on the leg, which the kernel checks |
| `StartArrivesTangent` (`arc_onto`, `Via`'s arrival) | the entry's point, and the mark in the direction slot, which supplies the direction |
| `Start(dir)` | the entry's point, and a written direction |
| `Line::along(Start)` | `Line::ends_at(entry, mark)` |

Only the last row is new, and it follows from the `ends_at` question already being put to Ev. It can be one line under "unchanged" in the PR body.

## The rounded ring

**A's is confirmed and is the form to show. Mine, as I wrote it in round 2, refuses under (i).**

- **A's**: `along` in the run, then `.tangent().line_to(entry, arriving tangent)` after it. It has one vertex on a straight side, at the entry, as the ruled ring has. The mark is required, as A says: my round-1 "can be declared" was too weak.
- **Mine**: `ends_at(Pt[(k+2) mod N], …)` in the run, the last copy closing. It has a vertex on every side at `Pt[k]`, and nothing after the run.
  - Its direction slot holds `D[(k+2) mod N]` in every copy, so the last copy arrives at the entry with a zero turn that nothing declares. Under (i) it refuses, and a mark in that slot would make the copies differ.
  - So mine stays valid only for a ring whose seam is a corner.
- A is right that `P`'s index (`0..N`) is not the run's (`0..N−1`), and that my report left it unsaid.

**Other remaining disagreement: none.** I agree with A's two additions to the build: the door must refuse a bare `P` read whole outside the braces, and one sentence should say that a block is a use of its index, so that "a binder with no yield is refused" does not catch it. I read neither `Doc::read_fault` nor `chains_of` myself.
