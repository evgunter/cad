Review report

**Verdict: APPROVE-WITH-FIXES.** I found no false certificate. One claim is false: some pairs on a cone that passed the embedding question are now refused.

Method: one build with my mutants behind an env switch, including "facts off" (`along_of_end` empty), which stands in for the base. Bodies are hand-written STEP blades over a plane, a convex cylinder, a cylindrical trough and a cone. All at 1e-9.

## Findings

**MAJOR 1. Claim 7 is false on a cone: an edge with a tie AND a side was held by its tie, and is now refused.** `injective.rs:22457` (sure, demonstrated)
- `outside` is `None` on a cone, so `along.all(..)` is false as soon as any fact exists, even where a tie holds the edge.
- Tier 3 keeps both when an edge leaves along the corner's rim and curves into the corner (`edge_in_corner.rs:32`), cones included.
- `held_to_ties`, same poses: plane gives tie / side / both = true/true/true. Cone gives true/false/**false**.
- Body: a blade tied to a cone's ruling, curving in and up. Facts off: the question passes, and only tier 3′'s `UnrecordedContact{EdgeEdgeCross}` is left (the tracked census row). Head: `EmbeddingUncertified{Uncertified, Departure}` at the vertex. Two shapes, same result; a cylinder in the same shape is unchanged.
- It is fail-closed, and I found no finished body lost: tier 3′ refuses my witness anyway, and no sweep test I ran logged the case.
- "Its pairs refuse as before" (PR body; the tracker's Fixed section) and "left unread, and its pair refused" (`outside`'s doc) are wrong for a tied edge. No row covers cone + tie + side.

**MINOR 2. The user-facing refusal is now untrue.** `clearance.rs:1930`, `shell.rs:922`, pinned at `clearance_refusals_say_what_they_found.rs:122,135` (sure, inspection). It says "the validity check does not read how an edge parts from a face there". It does read that now. The variant's rustdoc was corrected and its message was not.

**MINOR 3. The in-band dip rows accept almost any refusal.** `an_edge_back_within_the_band_of_a_face_it_left.rs:293-299`, `a_blade_over_a_floor.rs:696` (sure, inspection). They ask for any `EmbeddingUncertified` that is not `TangencyUnread`. The horn row at `:235` in the same file pins depth floor or pair budget, which is what the tracker claims for these.

**NOTE 4. Stale docs in `injective.rs`** (sure, inspection)
- `:1179` calls `held_to_ties` the facts' "one reader"; `unread_tangency` reads them too.
- `:23054`, "the one place they are listed", still says "held to tier 3's ties" alone.
- `outside` says `None` "for a separator that is no face's carrier", but `Psi::Carrier` can be a sphere through a circle (`:20561`) and would get a side. Latent: its one caller passes `sep`'s carrier.

**NOTE 5.** The row asked for certified blades "at `f64` and `Interval`". I saw only `f64` import rows, and the Fixed section does not say Interval was dropped. (likely)

**NOTE 6.** An in-band dip on a plane floor used to refuse at once; it now walks to the budget: 43 to 84 s at opt 1, four at a time. Correct, but a cost the body does not state. A curved floor was never refused at once. (sure for the times)

## The claims
1. **Sign: holds.** On the plane, the convex cylinder and the trough, the right sign builds; flipping the sign for that surface kind, or in `Facts::of`, never certified (refused, or no verdict in 25 s). Edges bent through the face were refused in every mode. Sphere and torus: the PR's unit row, my mutants of it, and the formulas only; no body.
2. **Kinds: holds.** Spindle/horn, NURBS and `Approx` get no carrier (`implicit_of`), so are never asked. A surface of revolution has no variant of its own. Cone: MAJOR 1.
3. **Keys: hold.** End, edge and face mutants all go red. A closed edge is told apart by its end. Where a face is met twice, both corners share one carrier, so a side is still true (inspection). A tied class name can stand for several edges, as for ties already.
4. **Tie and side: holds** on plane and cylinder; disagreement refuses.
5. **Dips: holds.** Dips of −100, −3, −0.5, 0.3, 0.9, 1.5, 3 and 10 ε at 3 m, 0.3 m and 3 cm, on plane and convex cylinder, never certified; 100 ε builds. −100, −3, −0.5, 0.9 and 3 ε in the trough at 0.3 m refuse too. At 3 mm, 0.9 and 3 ε on a plane build, rightly: that curve only rises. Edges that go through after bending out, or come back after bending in, 0.5 to 100 ε, all refused.
   So a valid 10 ε blade still refuses; the body gives only 3 ε and 30 ε.
6. **`unread_tangency`: holds.**
7. **False**, MAJOR 1. No `Crosses` was lost in what I ran.
8. **Mutants: hold.** 14 on the reading, all red in the unit rows. Flipping the side or the end in `Facts::of` passes the unit rows I ran; the blade row catches it.
9. **Freed and not reached:** the V-TANGENT blocker passes on head and fails with facts off. The refusal counts I could check match the table (2 of 2, 8+32, 16 of 48).

**Regression run:** 567 sweep tests by name (tangent, cusp, cone, wrap edge and others), 45 s cap. 477 pass, 33 fail, 57 gave no verdict. All 33 are in `reds.tsv`; 32 also fail with facts off, and the other timed out there. Two topo reds are the same with facts off; one more failed once in a loaded run and passes alone.

## Ratings
- **Idiom and structure: 4.** Small, keyed, fail-closed; `None` means both "cannot read" and "contradicts", which is MAJOR 1.
- **Test quality: 4.** The unit rows kill every reading mutant; the dip rows are loose and cone + tie is missing.
- **Honesty of docs and comments: 3.** The body is candid about what had not run, but "as before" is false and the shipped message is stale.

## Style
- **(matters most, sure)** `KeptAlong` (`injective.rs:1261`) is nearly `EdgeAlongFace` again: that type holds no scalar and is `Copy`, so it needs no crossing. Only `from_start` to `End` differs.
- **(sure)** `turned` in the sign row (`:37878`) rewrites `flip` (`:4175`), in scope through `super::*`.
- **(likely)** `held_to_ties` now holds edges to two kinds of fact; its name and first lines still say ties. Same class as NOTE 4: grep for "tie" where "fact" is meant.
- **(likely)** Two files now each build the same 0.2 quartic blade through their own STEP emitter; the older header already asks for them to be folded.
- **(unsure)** The sign row builds its cone `ψ` by hand, so the real `implicit_of` nappe is never set against `outside`.

Exercised: Q1, Q2, Q3, Q4, Q5, Q7. Q6 and Q8 lightly.

## Not checked
1e-6 and 1e-12; Interval bodies; sphere and torus bodies; the body's 953-test set; clippy, the doc pass and the gate scripts. Topo's fast set was not completed: about 680 of 5,062 lib tests plus 583 in the touched modules, which pass. I did not trace the table's corner angles. Nothing was pushed or posted.
