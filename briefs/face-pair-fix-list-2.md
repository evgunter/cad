# PR 9767: the last list, from both delta reads

The reports are `delta-1.md` at `85bc980797` (`oneround/review-face-pair-door-49d453fe`, called X here) and `delta-1.md` at `a44d8b1640` (`oneround/review-face-pair-door-68a6fb02`, called Y), both under `review/PR-9767/`. Neither found a wrong answer, a panic, or a good body lost beyond the classes the body names. Nothing goes to Ev. After this the orchestrator reads the delta and merges; there is no further review.

## Code

1. **`faces_parted` reads the boundary only** (Y n1). Its one caller is the planar arm, and a plane's stand-off from a plane is farthest at a corner, so the inside-point step cannot change its answer. Delete the step, and say that reason in one sentence at the function. If the function's signature admits carriers for which the reason fails, narrow it to planes.
2. **`InsideDisagrees` carries what it was decided on** (Y n3): the gap's margin and the point with its record, in place of `Past`. The refusal is that decision, so it must be readable from it. That also gives the point's record its first reader outside rows; if some part of the record still has none after this, delete that part.
3. **Its words name both causes** (X NOTE-3): a face sided against its loop, and a boundary that stands off its own carrier.
4. **The fence** (X MINOR-1): it reports a type's turbofish (`Reach::<T>::of_face_region(`) as unread, while its doc and the body say it reads one. Read it if that is a small change to the matcher; otherwise say in both that it is reported unread. Either way a selftest case whose expected reason tells "read" from "unread".
5. **`census.rs`'s three citations** (X MINOR-2; around lines 27030, 27032 and 27142) cite a row that does not move what they name. Spell them so that they name no engine door, or cite a row that moves them. **The engine-leaves row's "Done when"** (Y n8) names the census's pin as well as `merge_faces.rs`'s.

## Rows

6. **Ruled: the knife-edge refusal stays, and its comment says that no known pair reaches it.** Two readers fuzzed 100,000 calls each way and did not. It stands between two computations whose roundings may fall on different sides of the edge, so a refusal is right there and a panic is not. No row can pin it, so none claims to: the planes' row is a no-panic guard, and its name and doc say so. Widen it by Y's `rpd_knife_cylinders` table.
7. **X's coaxial walls** (NOTE-2), a carrier shifted off its face's boundary, at `f64` and `Interval`: assert the answers (one carrier to 0.99ε, `InsideDisagrees` from 1.01ε to 9.99ε, two carriers from 10.01ε), not only that nothing panics.
8. **"Unread" is per face** (Y m3). Build the mixed pair: one face with an inside point, one strip too thin to hold any, tilted in band; `Unread` when the strip is quoted, `Undecided` when the other is. It must go red when `quoted_known` is restored to any-face.
9. **The ridge** (Y n6), as Y's report spells it, beside `face_pair_door_classes.rs`.

A row costs under 0.25 s or goes in the `ci` filter.

## Words

10. `Tilt`'s doc states the cylinders' first inequality backwards (X NOTE-1, Y n4): through `p₂` it is `d(q, L₁) ≤ d(q, L₂) + d(p₂, L₁)`. The bound does not change.
11. The beam row's doc says that no escalation is left (X NOTE-4). `extent.rs`'s row doc no longer says that a gap in band is refused (Y n7).

## The PR body

12. **Y m1.** Class C gains `a_wedge_sweep_bridges_then_escalates_then_contradicts` with its two samples (far corner at 0.75 and 0.9 of Kε: contradicted before, escalated now), and it leaves "Renamed, not moved". Class D gains the declared offset-and-tilt row under its new name. Class C's rod row says that the user's refusal is the same before and after, and only the door's calls inside it moved.
13. Class C's sided cylinders: `Two` on the base at k = 9, in band on the head, at length 1; at length 10 in band only to k ≤ 1.5. The class begins where the face's far points fall in band, so state it that way and not by k.
14. Class F says which way it moved, with the ridge's measurement: under 0.5ε high on a face 100 long, two carriers before and one now, so the halves must merge; to 5ε undecided; two carriers past it.
15. The meter's table says that its base is `a147c6195c`, and that step-import has no move against `767422686f`.
16. No hosted run is cited as a pass.

**No change:** Y n2 (the arm for a gap that is not a number stays, unpinned: it fails loudly on what should not happen), Y n9, X NOTE-6.

## Runs

On the final head: `cargo nextest run --profile ci -p geom-brep -p topo` at the default ε; the door's rows, the classes and the new rows at 1e-6 and 1e-12; fmt, clippy with all features on both crates, `scripts/run-gates.sh`, the rustdoc gate, `ruff`, `work.py lint`. Do not merge main; the branch it lands on has not moved.

Push once, list the runs in the body with the head, and send the head with at most 20 lines. End the turn there.
