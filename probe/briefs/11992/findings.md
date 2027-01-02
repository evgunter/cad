# PR 11992: what becomes of each finding

Reviewed at 4bae5bf7c9a (one FULL review), APPROVE-WITH-FIXES, no MAJOR. The report is below, whole. Its probes and mutants are on `boxfinish/probe-11992-review` (`probe/rv-11992/`).

| Finding | Decision |
|---|---|
| MINOR 1, a round body turned and then cut keeps the proof and does not read it at the rim's vertex | **A row of its own**, P1, in `work/boxwidth/`, with the trace (2,297 pieces that list a proved edge with `Along::on_edges` false) and the three-line table. The body's Limits name it beside the two walls. Not cured here, unless reading `proved_on_its_surface` shows a cure of a few lines that no claim of this review bears on. Then propose it first. |
| MINOR 2, no row sees `t` held | **Fix**: the unit row asks the plane `x = 1/2` as well, red under the reviewer's mutant. |
| MINOR 3, the door proves over data that is no real number | **Fix, in the code if it can be**: its margin is a number that the reading itself put out, as `free_residual`'s rule asks, so that `sqrt(p)` over [-1, 1] and `1/p` over a box holding zero answer `false`. Both are rows. If the reading has no such number, the function's doc, the allowlist entry and the ledger row (F111) name the two things that hold it today, and say why this door may do what its neighbour's doc forbids. |
| MINOR 4, a row's doc claims a turn | **Fix by the turn**: 1.1 rad about a skew axis, as the claim holds there and nothing guards it. If it costs too much, the sentence goes. |
| NOTE 5, the cone's slant | Into the open row, as the trace. |
| NOTE 6, a curve over two shared arcs | **Fix**: one arc's proof speaks for that arc. Such a curve is read by its distance, as the doc says. If that loses a body, tell me which. |
| NOTE 7, a red row takes the machine's memory | **Fix**: the rows that shell get a budget that ends them in seconds when red. |
| NOTE 8, a dome whose wall moves near its critical thickness, over 9 GB | **Run it once on main**, the same box. The same there: a line in the open row. Not there: it is ours, and comes to me at once. |
| Style Q6 (the remainder stated as complete), Q1 (two doors), Q5 (`first_order`'s doc), Q1 (the near names) | **Fix.** With main's `on_surface` merged in, the two names are one fact now: say in its doc what each source promises. |
| Style Q4, who else measures a proved rim | A line in the open row. No search. |
| Claim 1, no `Curve` ever fired | **A row or a word**: a scene in which that arm answers, or the body says that it rests on reading. |
| Claim 7, a proof taken for a neighbouring edge is green in sweep | The topo row holds it: see it red once under that fault. |

**The merge with PR 10438** goes to the delta review, with two claims: every reader of main's map takes a distance of nothing for what it is, and asking every `Intersection` edge with two faces, and no longer creases alone, costs nothing and answers nothing falsely.

---

# Review of PR 11992 at 4bae5bf7c9a871b0a266bb74d65df2d65082408f

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. I found no false `Embedded` and no place where a carried fact differs from a fresh one. Records and answers at `f64` and `Interval` are the same as main's. The fixes are two gaps in the rows or docs (MINOR 2, 3), one class of body left over that the PR does not name (MINOR 1), and one wrong row doc (MINOR 4).

Everything was compared against merge-base 11119de2ea3, not today's main.

## Findings

**MINOR 1. A third kind of body still does not certify: a round body cut by a Boolean after it was turned. DEMONSTRATED, sure.**
- Case: the rod (height `0.9+s`) minus a square prism through its top cap. Both operands are turned first, 1.1 rad about the skew axis (1,2,3).

| order | member | box ±1e-9 | ±1e-8 | ±1e-7 |
|---|---|---|---|---|
| cut, then turned | 57 splits | 75 | 83 | 83, `Embedded` |
| turned, then cut | 57 splits | 75 | `Refused(Uncertified)`, 2,784 splits | the same refusal |
| turned, then cut, on main | 57 splits | `Budget` at 4,000 pairs | `Budget` | `Budget` |

- The refusal is the end disc against the round wall at rim `EdgeKey(5v1)`, which the PR's fact covers (4 proofs kept, 4 fresh).
- Cause, traced: 2,297 wall pieces list a proved rim edge with `Along::on_edges` false. So `proved_on_its_surface` (`/home/user/rv-11992/crates/topo/src/injective.rs:26256`) returns `None`, and the search runs to the floor. The pieces at the end are 3.75e-7 x 2.15e-7, the size of the box.
- I infer (likely) that these are pieces at the rim's vertex, where the vertex's angle is as wide as the box.
- It fails closed. But the P1 row says "Two walls keep no proof" and names only the cone and the scaled torus. The body's Limits do not name this either.

**MINOR 2. No row fails when `t` stops being free. DEMONSTRATED for the sweep rows; the unit row's assertions were replayed, not run; sure.**
- Mutant: `image_is_on` evaluates the image at `at` and not at `free(at)` (`/home/user/rv-11992/crates/geom-brep/src/edge_nurbs.rs:3398`).
- All five sweep rows pass under it. So do the assertions I replayed from `an_image_is_proved_on_a_surface_only_where_it_is_on_it_at_every_member`, because the only image that row asks about, a rim at constant height, does not depend on `t`.
- The plane `x = 1/2`, touched by the rim at `t = 0` alone, separates them: head answers `false`, the mutant `true`.
- "At every parameter" is the function's main promise. Its caller passes the edge's start, a point that always lies on both faces.

**MINOR 3. The public door proves identities over data that is no real number, and nothing says what rules that out. DEMONSTRATED at the door, sure; unreachable through a body as far as I found, likely.**
- `image_is_on` answers `true` for a rim and a plane both at height `sqrt(p)`, `p` over [-1,1]. It also does so at height `1/p` over a box that holds zero.
- `free_residual`'s doc, in the same file, states the rule: an identity rides only a margin whose number is the reading's own output, which refuses such data first. `image_is_on`'s margin is a constant (0 to 4 x `SESSION_BOX_EXTENT`) and certifies nothing.
- Two other things hold it today: minting refuses such a row (`chart_pcurve` gave `Undecided`, margin `Invalid`), and check 8 re-certifies stored rows later in the same battery, where any error drops the facts.
- Neither is named in the function's doc, the allowlist entry (`scripts/gates/free-identity-allowlist.sh`), ledger row F104 or the PR body.

**MINOR 4. A row's doc claims a turn that it does not make. BY-INSPECTION, sure.**
- `/home/user/rv-11992/crates/sweep/tests/a_moving_rim_is_zero_on_the_face_across_it.rs:189` says "Slid, turned a quarter and mirrored". The row slides and mirrors only. The PR body's own bullet is right.
- The claim itself holds (claim 3 below), but no row guards it.

**NOTE 5. The cone: partly traced. DEMONSTRATED for what proves; the cause is likely.**
- For a frustum at ±1e-7, `chart height = v cos` proves, and so do `s = t c` and `s² + c² = 1`. `v cos = plane's height` does not.
- So the missing part is the row's own slant. `rim_slant` builds it from the rim's measured radius (`a_r.norm()`, `pcurve_cache.rs:14910`), and that equals height/cos only if the rim's radius is the cone's own there.
- The stored slope does not prove `t (8/64 - m) = 2/64` either, though the values agree.
- This is not MINOR 1's fault in another dress. Here no proof is kept at all.

**NOTE 6. "Nothing is conceded by it" is too strong for a curve over two shared arcs. BY-INSPECTION, likely.**
- Under `OnShared::Both`, `past` and `run` are `None` and `Along` lists the read arc alone (its `params` doc says so). One edge's proof then speaks for the second arc too.
- That arc is on the same conic by a decision inside the band, not by the proof. The doc says such a curve "is read by its distance alone".

**NOTE 7. When the sweep rows go red they can take the machine's memory. DEMONSTRATED, sure.**
- With the fact kept for the wrong face, or never asked, two rows fail. The binary then aborts at my 9 GB limit on a 2.7 GB allocation. The rows that shell run at the full 65,536 pairs.

**NOTE 8. A dome whose wall moves near its critical thickness passed 9 GB on head. Observed once, not compared with main, unsure whether it is this PR's.**
- At the ordinary wall (1/256 m) it certifies in 4.9 s at ±1e-7. The body's table has no line for a dome whose wall moves.

## The brief's claims

1. **Zero holds at every member: stands.**
   - I drove three families that come back through the face sharing the moving rim: disc/torus, cylinder/sphere, cylinder/torus. Scales ran from 1 to 1/128, and boxes from 1e-9 to 1e-2.
   - Such bodies cannot be built through the doors, so the profile's simplicity check was switched off in a copy. Boxes of 1e-5 and wider mostly refused in the revolve before the question was asked.
   - No box holding a failing member was `Embedded`.
   - A trace of about 2,900 firings of the new arm found the edge's stored image inside the rectangle, and the measured value holding zero, every time. All were `Side`; no `Curve` fired, so that arm rests on reading.
2. **Own edges alone: stands**, apart from NOTE 6. Seams and slits are excluded in `images_on_surfaces`.
3. **A turned body: stands.**
   - Turned by a quarter, 0.3 rad, 1.1 rad skew and a box angle; about a far axis; and twice; for rod, pot, dome and torus. Carried equals fresh everywhere reached. Some pot, dome and torus runs hit my time or memory limits before the last moves.
   - 46 later Booleans (union and both subtractions, either operand order, still and turned): kept equals fresh in every one. MINOR 1 is about what the certificate does with the fact.
4. **Identity read of real data:** MINOR 3. The cone's other nappe is held by the edge's own certification. A torus's radii are signed, so its sheets differ.
5. **Nothing moves at `f64` or `Interval`: stands.** Finish records (verdicts, escalations, marks) are the same as main's for box, rod, dome, torus, frustum, 25-hole plate and filleted block, and at `f64` for the lofted prism. So are embedding receipts (not asked of the plate or the loft, and at `f64` only for the fillet), and the shells of rod and dome.
6. **Cost: small.** The body gives no number. Finish time, main to head:

| body | `f64` | `Interval` | one leaf, ±1e-9 |
|---|---|---|---|
| plate, 100 holes | 107 to 117 ms | 884 to 574 ms | not done in 100 s on either |
| plate, 25 holes | 27 to 39 ms | 147 to 202 ms | 2.38 to 2.59 s |
| filleted block | 46 to 48 ms | 140 to 144 ms | not done in 100 s on either |
| lofted prism | 7.8 to 6.8 ms | not run | not run |
| torus wall | 2.5 to 3.3 ms | 16 to 12 ms | 87 to 98 ms |

   - Timings are noisy (`Interval` moves both ways). Symbolic answers rise by 100 per finish on the 25-hole plate and not at all on a plain box. `kitchen_sink` was not run.
7. **Rows can fail: partly.**
   - Author's faults: wrong face, unproved and never asked are each red in two rows. Asked past the edge's end is green in sweep, as the body says.
   - Mine: wrong key after a gathering is red. The fact dropped on a move is red. A proof taken for a neighbouring edge is green in sweep, and the topo unit row asserts against it (by reading). `t` not free is green (MINOR 2).
8. **What is left:** NOTE 5 and MINOR 1. The scaled torus was not traced.

**Correction to the brief:** merging main for an elliptic cylinder is not needed. PR 10976 is already in the head. `clearance::window_of` refuses that wall, and its `max` form never proves. By reading.

## Style
Questions exercised: Q1, Q4, Q5, Q6. The first two matter most.

- **Q6, what the PR leaves (sure).** `work/boxfinish/a-round-shell-whose-end-moves-spends-...md`, "What is left", lists two walls as the whole remainder. MINOR 1 is a third, with its own cause. A reader who picks the row up would look for missing proofs and not for a proof that is held and not consulted. Class: a remainder stated as complete.
- **Q1, two identity doors with opposite rules (sure).** `edge_nurbs.rs:3386` `image_is_on` sits about fifty lines below `free_residual`, whose doc forbids a margin that certifies nothing. The new door does that and does not say why it may. Class: a neighbour's stated rule broken in silence.
- **Q5, docs (likely).** `injective.rs:26268` still describes `first_order` in one line, "separators, before a tied vertex is read". The function now has three sources for a zero in its carrier arm, and only an inner comment says so. Class: a doc that lags its function.
- **Q1, near names (unsure).** `rest_facts.rs:232` and `:242`: `on_plane` is "within ε, with a residual", and `on_surface` is "by nothing, as an identity". The names suggest that one generalises the other, and they make different promises. The field docs do say it. The body also warns that PR 10438 has a fact of the same name with another source.
- **Q4, who else measures a proved rim (unsure).** Only the carrier arm reads the fact. `wall_row::departs` and the later arms still measure the same rims. I did not find a body where that costs anything.

## Ran, and only read
- **Ran:** my probes on head, main and a mutated copy; the author's five sweep rows, green on the copy with no fault on (15 s).
- **Only read:** the topo unit row (its binary was not built), ledger row F104, the allowlist, `rest_facts.rs`, the tracker rows.
- **Not run:** whole suites, the editor-core rows, the geom-brep unit row itself (its build timed out).

Probes and the mutants' diff are two commits in my worktree, not pushed: `7a7ec2f4b10`, `fb5c9dfaba6`, under `/home/user/rv-11992/probe/rv-11992/`. `trim.rs` there shows MINOR 1 and `ident.rs` shows MINOR 2 and 3. Nothing else in the worktree changed, and I have no build running.
