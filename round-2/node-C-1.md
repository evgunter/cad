# Designer C: an edge beside a tangent end

**Recommendation (likely).** Keep C2's claim, "every solution within ε of the side", but on a chain that ends at a node read it of the pair *with the node's value taken as the zero it was already decided to be*. The kernel decides φ(node) Zero and then, one box later, divides that same nonzero number by a slope that goes to zero. Subtract it, and residual and slope vanish together, so the quotient is well-posed. Prototyped: every rim edge of klein wall 3 certifies at ε 1e-12, and a wall resting on a curve that joins two separate arcs still refuses.

Terms: φ is the partner's form read on the wall's chart. The row is the wall's side v = 0, which the edge runs along. n is the row's point at the node end, and ρ = φ(n). κ is the rate at which the slope across the row grows with distance d from the node. Depth is how far along the wall the exact section stands from the row.

## 1. Corrections to the premise

Exact rationals on the stored f64 data (60 digits for the root), cylinder, slope 2e-2, ε 1e-12:

| pose | residual by the node | depth at u = 4e-4 | today |
|---|---|---|---|
| unmoved | 5e-24 m | ~1e-6 ε | **refuses** |
| turned 0.7 about (1,2,3) | 1.5e-17 m | 2.7 ε | refuses for another reason (§6) |
| shifted 2 m | 8.3e-17 m | 14.7 ε, off the wall | **certifies** |

- **"Beside this node that is false of the stored data" depends on the pose.** On the unmoved cylinder C2's claim is true and today's code still refuses. My inference: it divides an enclosure of a zero residual, about 1e-16 wide, by the slope.
- **Where the claim is false, the edge can certify today**, through the arm that finds the box clear of the partner.
- **So today's answer forks on a sign.** Partner radius off the rim by k ε, at 1e-12, slopes 2e-2 and 0.2: k = −0.001, −0.5, −0.9 certify; k = +0.001, +0.5, +0.9 refuse. That is the fork Ev retired on PR 9337 ("within ε it is zero, whatever its sign").
- **The general claim "a certified carrier lies within ε of the exact section" is not C2's.** Off a side, a carrier 500 ε from its exact arc (slope 1e-3, residual ½ε) certifies today. PR 4012's body calls this "a separate D4 question for every arm" and leaves it open. My answer does not need it settled.

## 2. The final state

One rule: **a value decided Zero is zero for everything read after it.** This is `[simple.conditioned]` as written: "A quantity that can vanish is a pose decided before anything divides by it, and a formula … that loses digits is re-posed." DESIGN.md does not change.

On a chain with a node end, each side box reads `φ − ρ`, with ρ from the nearer node end:
- |φ| ≤ ε along the stretch is still read on the stored φ, as now.
- The cover is the bound on |φ − ρ| over the slope across, and must be ≤ ε, as now.
- The numerator is held in Bernstein form from n with its coefficient at n exactly zero, so its rounding shrinks with d just as the slope does.
- The "box is clear" arm, which reads a sign, is not read on such a chain.
- Chains with no node end are unchanged.

**C2, limb 3.** After "…or beside which the box reads clear of the plane on the refined hull (`stretch_clear`), holding no solution to stand apart from it." add:

> On a chain that ends at a node, the side's cover is read with the node's value taken as the zero it was decided to be: of `φ − φ(n)`, `n` the row's point at the nearer node end. That is the pair with the partner moved by at most ε, by one amount for the whole row, so it cannot join two arcs. The residual along the row and the slope across it then vanish together at the node, and their quotient is well-posed (today's means: the numerator in Bernstein form from `n`, its coefficient there exactly zero). The stored surfaces' own section may stand off the row by `φ(n)` over that slope, along the wall; the row is within ε of both surfaces there, and the certificate claims no more.

With two node ends the amount is one per half of the chain, so "for the whole row" should then read "for each node's half of the row".

**C2, the structural paragraph.** "by the wall's slope across the row, one-signed with a margin" becomes "by the wall's slope across the row, one-signed with a margin up to an end that is a node, where limb 3's node end reads it". As written it is false at any tangent end.

**Provenance.**
- The cover sentence is `850495a8f2` (PR 4012): agent text, approved whole ("this is good!").
- The structural sentence is `b55ed4616e` (PR 9337): agent text. Ev approved it on the condition that it is "localized enough that we can do it in a way we're sure is right up to eps".
- Both edits change what a ratified clause claims, so they wait for Ev.

## 3. Klein's rim at ε 1e-12

Edge `59v3` is a quarter of the neck's rim, radius 0.225, slope 0 at one end and 2.17e-2 at the other.
- **Today:** the node's own box is accepted. The next box divides by a slope of order 1e-5, gets more than ε, and the edge refuses `TubeNotOneArc`.
- **Proposed:** that box subtracts ρ. What is left of the residual is proportional to d, and so is the slope. The quotient no longer grows toward the node.
- **Measured on the real union:** `59v3` and every later rim edge certify. The union now stops at its volume: `VolumeUncomputable`, a trim image of more than 1024 knot spans. At 1e-9 it stops at `InteriorLoopGuard`, as today.

Wall 3 therefore still does not build at 1e-12, and its pin moves.

## 4. What is still proved, and what topology loses

**Still proved:** the edge is within ε of both surfaces; the slope across the row is one-signed in every box but the node's; and, for the partner moved by ρ, |ρ| ≤ ε, every solution in those boxes is within ε of the row.

**Lost:** beside a node, the statement that the *stored* pair's section is within ε of the row. It can stand ρ/(κd) off, along the wall. C5 already concedes this when it reads a node whose value is only Zero to ε as arcs that cross; the exact section there is a hyperbola. No reader I found uses the lost statement, but I did not audit `topo` for one.

**Why it cannot hide a wrong edge:** ρ is one constant per node, so it cannot follow a row that waves. Bending the row by 0.01 ε beside a tangent end (depth about 0.14 ε) certifies; by 0.1 ε (about 1.4 ε) refuses, at both signs, at 1e-9 and 1e-12.

## 5. Alternatives

- **Accept any cover that stays inside its box**, as the arm off a side does. I built this first. It fixes the cylinder and sphere rims, unmoved and shifted, but the fold of PR 4012 certifies, a carrier joining two separate arcs, and a *search* then pairs its branches wrongly. Rejected on evidence.
- **Widen the node's box** to where the quotient is under ε. It would have to reach ρ/(κε), which grows as ε shrinks, and its size would be set by rounding.
- **More precision or interval arithmetic.** It cannot help the shifted poses, where the claim is false, and Ev disfavours it (PR 9892).
- **Make the row a structural selector with no limb 3.** Its own second reading, the slope with a margin, fails at the same node. It needs this rule too and is otherwise independent (`a-spline-walls-row-is-certified-as-an-edge-by-the-boundary-pass-not-a-structural-selector-arm`).
- **Refuse, typed.** Coherent only if both signs refuse, and it gives up an ordinary tangent joint.

## 6. What it does not fix

- **Turned poses** refuse before and after, at 1e-9 and 1e-12, on the tube's transversality enclosure (filed: `limb-threes-chart-tube-refuses-a-turned-pair-it-certifies-on-the-axes`). A tangent rim off the axes still needs that.
- **The cone** at slope 2e-2 still refuses at 1e-12; at 0.2 it certifies. **The sphere** at 2e-2 still refuses at 1e-9, on the same transversality enclosure.

## 7. What would prove me wrong

- A row that certifies this way while two exact arcs of the moved pair lie in one chain.
- A reader in `topo` that places a vertex by the stored section beside a node and needs it within ε of the row.
- A node with ρ near ε whose neighbouring edge, certified without the subtraction, disagrees with this one about their shared vertex. I did not build that pose.

## 8. Confidence

- **Measured:** §1's table and sign fork; the 500 ε carrier; klein at 1e-9 and 1e-12; the waves; the rejected alternative. With the final prototype: the `rim_rows` tests pass at 1e-6, 1e-9 and 1e-12; `ssi_limb3_one_arc` passes at 1e-9 and 1e-12, less its slow grid row; 401 `ssi` and `spline_implicit` unit tests pass at 1e-9.
- **Not run:** the `topo` suites, the torus partner, the slow grid row, klein at 1e-6. Klein wall 4 was not reached under the final prototype.
- **Read:** the provenance; that C5 decides a node's value Zero.
- **Inferred:** why the unmoved cylinder refuses; the slope in klein's failing box (I did not extract that edge's stored residuals); that nothing relies on the lost statement.
- **Sure:** the premise corrections, and that the looser cover is wrong. **Likely:** the recommendation. **Unsure:** whether arms off a side should subtract ρ too. They do not divide by the slope, so I left them alone.

An early prototype asked the node's chart point to lie exactly on the side and so refused a second klein edge, `83v1`. A build should project it onto the side.

The prototype is uncommitted in my container; nothing is pushed or posted. I'm available for further rounds.
