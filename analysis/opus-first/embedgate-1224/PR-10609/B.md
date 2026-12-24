

**Verdict: APPROVE-WITH-FIXES.** I found no body or cell pair that passes with material overlapping past ε. The fixes are one unguarded term in the reading, and text that says more than the tree does. No MAJOR.

Unless noted, runs are the default ε, topo and sweep test builds.

## What I ran for soundness
- **`touch_clears`:** 36,000 random cells per run, two runs. The carriers were a plane, rods outside, bores, and a rod nested in a rod. Sink and lean went to 30 ε, yaw to 0.2, poses were turned, offsets reached about 760 m, and the named point was up to 1e-2 off the line. Each order was compared with a sampled oracle. No certified cell was deeper than 1 ε (deepest 0.9996 ε), so the sign, the seam, `part_across` and the single concession hold.
- **The link's open end:** 7,941 two-body and 12,960 three-body links, plus 3,174 with material between the walls, each as written and turned, against a cross-section oracle.
  - No invalid or touching link rested, and no valid one read as a crossing.
  - Of 3,441 valid two-body links, 339 are unread: 165 are flush ends on two surfaces, and the samples I read of the rest are feet lying in one plane.
- **Whole bodies that build:** a rod between two plates, a mirrored body (also turned), a rod on a rod turned, rods in bores, and rods sunk 0.3 and 0.9 ε.
- **Whole bodies that refuse:** rods sunk 1.1 ε or more, or leaning 0.9 ε or more. They refuse in the Boolean, before the gate. Sunk, leaning, mirrored and rod-on-rod bodies gave the same split at 1e-6 and 1e-12.

## Findings

**1. MINOR, sure, demonstrated. A flush end between two separate undersides refuses even on one stored surface, and the tracker row misdiagnoses it.**
- I ran the body that `a-touch-lines-flush-end-between-two-faces-of-one-plane-refuses` says was not run: plate, rod on the floor, block at z 0.5–1.
- The Boolean puts both undersides on one surface (`SurfaceKey(2v1)`, same sense). The link passes. The question then refuses `EmbeddingUncertified` (`Departure`, at the touch's end) on those two faces, after 7–11 s. A block at z 0.25–0.75 does the same after 14–19 s.
- This is the known gap in `two-faces-tangent-to-a-plane-through-their-vertex-have-no-separator` (P1).
- So the row names the wrong refusal, its "Done when" would not make this body build, and the body's "flush end on two surfaces" understates the limit. In the bodies I built, an open end helps only where one face holds both undersides. The headline "valid bodies of that shape build, in any pose" needs this exception.

**2. MINOR, sure, demonstrated. The row's own fixture is not a valid body.** `census/touch_line_rows.rs:153` and the tracker row say `stand` "refuses though it is valid". At `finish` it refuses `SolidOuterShells { outer: 2 }`. It is good only as a fixture for `self_ties`.

**3. MINOR, sure, demonstrated. No row guards the `ψ′(u₀)²/2b` term** (`injective.rs:25753`).
- With the slope dropped, all 55 rows of the three touch files pass.
- Under the same mutant my oracle finds 1,821 false certificates, the deepest about 1.4e7 ε. They need the named point off the tangent column, or a yawed axis. Every shipped row puts the point exactly on the line and never yaws.
- The confirm should keep such input out, but this function's own proof rests on the term.

**4. MINOR, sure, demonstrated. The new refusal names are often not what the caller sees.**
- `crates/topo/README.md:787` and the PR body say each case refuses under its own name.
- A joined rod whose line crosses a pocket (two stretches) refuses `BoundaryCrossesItselfUndecided … Curved(Unreadable)`, not `FaceFaceNotOneTouch`. The sides are reported first and the uncut link is undecided.
- The PR's own sweep row sees the same with one end's record missing. Say so in the README, or report the tie first.

**5. MINOR, sure, demonstrated. In-band readings are reported as definite facts.**
- `touch_line_at_rest` (`boolean/mod.rs:11221`, `:11230`) maps every error to `FaceFaceNotOneTouch`. Its message says the line "is not one stretch inside both". A cube shifted 1.5, 3 or 8 ε along the line gives it, though the line is one stretch.
- `touch_of` (`census/ties.rs:1188`, by inspection) discards the escalation into `&mut Vec::new()` and then says "no record names an end".
- `self_ties` elsewhere escalates in-band orderings.

**6. MINOR, sure, demonstrated. A row does not go red as documented.** `a_sheet_through_the_line_refuses` (`link/touch_rows.rs:228`) says it is red where the walls are cut at a ray another sector holds. Allowing exactly that (`Place::Inside`) leaves every row green, because the first-order reading refuses anyway. Only the bound case is guarded, by the hollow row.

**7. NOTE, sure, demonstrated. "Costs nothing I can measure" does not hold for close fits.**
- Rod in a unit bore, joined by a key: radius 0.99 builds in 7 s and 0.999 in 29 s.
- Turned 1.1 rad, 0.9 takes 17 s (2 s at 1e-3 rad) and 0.99 takes 488 s (8 s at 1e-3 rad). Another test shared the machine for the first minute or so of the 488 s.
- Turned, the reading certifies the 0.99 fit only to about 0.001 rad from the line. The eight-minute case that the body calls fixed for a plate is still there for a close bore. It wants a tracker row.

**8. NOTE, likely, by inspection. The `strange` exemption is too wide** (`link.rs:6135`). `ours` holds `Along::Touch`, which carries no identity, so any sheet cut by a different touch line is exempt too. I could not build a harmful case, since the edge's other face still refuses. Exclude `Touch`, or name the line.

**9. NOTE, sure, demonstrated on cells. "Tangent from inside" is refused by the sign only for a plane.** For two solid cylinders nested on a ruling, the other order certifies the pair. That is correct for the question (the surfaces do not meet), but refusal then rests on the confirm and the link. The link did refuse both ends (`Degenerate`). The doc of `touch_clears` should say this.

**10. NOTE, sure, by inspection. Stale tracker text.** `the-gate-has-no-tie-reading…md:37` says the line's reading divides cells by which side of the line they are on. The code and README say no cell is cut, and one over the line is read alike.

**Claim 2 (never offered to the crossing search):** by inspection it holds. The tied arm always returns. Only a decided distance or support separation comes before it.

**Mutants:** 14 switched at run time over the 55 rows. Twelve went red: sign, sense, plane part, cylinder part, depth, turn, bound ray, strange sheet, stitch, any surface, open sliver, open for any pair. Two survived: the slope (3) and the inside ray (6).

**Must-refuse rows:** as the PR body says. Sunk, leaning, inside and crossing-further are cell rows, and the open end's are link rows. On a finished body there are only the off-record and wrong-neighbour rows.

## Ratings
- **Idiom and structure: 4.** Small functions, one reading for both orders; docked for the swallowed errors.
- **Test quality: 4.** Twelve of 14 mutants red, every reading row also turned; docked for 3 and 6.
- **Honesty of docs and comments: 3.** Limits are mostly disclosed, but 1, 2, 4 and 10 are untrue as written.

## Style
- **Q1, likely:** `touch_of` takes the first named point within ε. Its sibling `one_overlap` refuses two unjoined names at one bound ("no choice is made between them"). These are two rules for one question. *Matters most.*
- **Q2/Q4, sure:** `clearance.rs:4108`, "tangent along that line alone, so the pair has no other meeting", holds for the plane–cylinder and parallel-cylinder pairs reachable today. A cone and a cylinder sharing a ruling can also meet along a conic. Nothing marks the premise.
- **Q5, sure:** `CertificateArm::SecondOrder` with `SharedCell::Face(x.face)` names a shared cell the pair does not have.
- **Q7, unsure:** `cut_at_touches` takes a `faces` vector parallel to the sectors, kept in step by hand and checked only by length. The face key could sit on the sector.
- **Q8, sure:** the README paragraph after the new bullet was not reflowed.

Exercised: Q1–Q5, Q7, Q8. Q6 only through the tracker rows.

## Not checked
- Whole suites, the base's reds, the 15 census tests, and clippy.
- An overlapping *finished* body at the gate itself: the Boolean refuses each one first.
- Cone, torus and spline carriers, beyond reading that no line is derived for them.
- PR 10294's commits, beyond their use here.
