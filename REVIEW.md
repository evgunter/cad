# Review of PR 9980 at `ae2d3b0f44` (base `04322c2d1e`) — reviewer one

**Verdict: APPROVE-WITH-FIXES.** No document-level unsoundness found; the
door holds the *real* under every attack I ran. M1 wants a fix or a ruling.

## Findings

**M1 — MAJOR (narrow: sure of the fact, unsure of its reach). At a step,
the door's ends leave out `f64` members that the base's ends held.** `sym/read.rs` `node` (`Floor`, `Atan2`, `Select`, checked `Sqrt`), read by
`Sym::door_ends`. Where an argument sits exactly on a discontinuity
because its expression cancels,
the door answers the real's side and an `f64` member's rounded argument
lands on the other. Over `x ∈ [0, 1]`
with `h = (x + ½) − x`: `floor(h + h)` has ends `[1, 1]` and 223 of 1001
`f64` members compute `0`; `atan2(h − ½, −h)` has ends `[π⁻, π⁺]` and 223
members compute `−π`; `select_le_zero(h − ½, 10, 20)` has ends `[10, 10]`
and 124 members take `20`; `√(h − ½)` has ends `[0, 0]`, `is_poison`
false, a certified `bracket_read`, and 223 members are NaN. On the base
each of these read the own number (`[−1, 3]`, `[−π, π]` uncertified,
`[10, 20]`, uncertified), which holds every member. It needs an exactly
cancelling first-order form (dyadic brackets and constants): over 12,000
random programs with the PR's own generator, 73 upgraded values, 2,841
members, none NaN and none outside. The docs say "contains every member"
without saying *the real at* a member; `point_value` was kept on the
number for this reason and the bracket reads were not. sure /
DEMONSTRATED (`g1`, `g2`, `g7`, `g8`). Class: every op whose walk arm is
the image of a discontinuous function; `locate_spans` at a knot not probed.

**M2 — MINOR. With PR 10148 applied the pocket row is still red, at its
door-shut pin; check it once 10148 lands.** `a_tilted_cut_with_a_pocket_…::the_leaves_that_differ_…`:
the door-open half passes (members and all), then
`(certified, parted, budget)` door-shut reads `(18, 31, 15)` against the
pinned `(18, 33, 13)`; the receipt `(18, 46, 63)` holds. The body says the
pocket "again reads 20 certified and 25 parted" with the repair and that
the rows "stay red here until the repair lands"; this one stays red after
it in my scratch tree. Base + 10148 reads the same `(18, 31, 15)`, so it
is not this PR's reading: either 10148 moves the pin (it does not re-pin
it) or my transplant does (its `crates/` diff at `a867b7f9e`, onto a base
997 commits behind its own). Fact sure, cause not settled / DEMONSTRATED.

**M3 — MINOR. `Real::same_number` says "yes" for two reals, and for two
NaNs.** `real.rs` `same_number`, `sym.rs` `Sym::same_number`. Two
parameters over one bracket are one number (`g3`: `true`, equal ends), so
`same_frame`, `close_gap` and `vertex_rings` still take `x` and `y` for
one point at `Sym`, where the node would tell them apart. Disclosed, filed
(`equal-wide-enclosures-…`), P2. Not disclosed: the default compares
`told::Reading`s, and `Unreadable == Unreadable`, `0.0 == −0.0`, and a
`Trv` enclosure equals a `Com` one with the same ends, so two NaN points
pass `extent.rs` `same_point` (as before this PR), and the contract's
"one computed number" does not say so. sure / BY-INSPECTION (`told.rs`
`Read` derives `PartialEq`), `g3` DEMONSTRATED.

**M4 — MINOR (cost). The door's cost per node grows with the number of
moving parameters, and a bracket recorded late re-walks everything.**
`read.rs` `Affine.k`, `Memo::forget`. A 20,000-node chain, ends asked at
every node, against the same with the door shut by rule (debug build,
shared box): 9× at 16 axes, 17× at 64, 74× at 256 (0.16 s → 11.7 s). 2,000
nodes with brackets recorded in turn, one read after each: 8.6 s for 50,
113 s for 200. The body's two timings have few axes. Before this PR the
walk ran for unsettled margins only; now for every value a lane reads. No
register re-takes either figure (`read_door_cost_interval.rs` counts asks
for the documents it has). sure / DEMONSTRATED (`g6`). Whether a shipped
document records brackets late: not checked.

**N1 — NOTE. No document-level row goes red when every moving value's
ends are narrowed by 2 % a side.** `REV9980=2` in the scratch tree: the
gather row, the narrow and later-aim tilted cuts, the certified-set row
and the ten `a_faces_loop_…` rows stay green; they pin
leaf counts and hold members to the witness's *part*, not to a leaf's
enclosures. geom-core's own rows catch it (2 red), and catch each other
fault I planted (door off 7 red, domain check dropped 8, moved guard
dropped 2, identity off the ends 1). sure / DEMONSTRATED.

**N2 — NOTE. A parameter minted before its session is met across two
boxes.** `Sym::param` records `bare` only inside a session. `x₀` minted
over `[0, 1]` outside, bracketed `[0.4, 0.6]` inside: `(x₀ − x₀/2).ends()`
is `[0.2, 0.3]`; the in-session twin is guarded and reads `[−0.5, 1]`.
No shipped caller found that mints outside a session. sure / DEMONSTRATED
(`g5`).

**N3 — NOTE. `E12` says a "choice of arm" goes through the door; the code
does not, and the rule has no *Not yet* beside it.** `docs/ERROR-DESIGN.md`
"How a value is read" against the open row
`a-values-validity-and-a-selections-arm-…` (CLAUDE.md, "marked beside the
rule"). sure / BY-INSPECTION.

## Spec deviations

Reported in the body: the opaque exception; lanes handed a bracket
(interim, owed); the pocket's members held to the body and not the
record; `pair_chart` at every enclosing scalar; `is_bounded` on an
uncertified number. Silent: "No reading site was edited" (the body's
lead) beside nine edited readers it then lists; `Dual::same_number`
ignores the tangent; the door's ends at a step (M1); the pocket's
door-shut pin (M2); the rim row's "2 %" exists on no commit of the base
(the base asserted that the chord reaches zero).

## The claims

1. **Containment — held for the real, fell for `f64` members at a step
   (M1).** The PR's fuzz under five planted faults; my probes of meets,
   invalid operands (`g7`), bare and pre-session parameters (`g5`).
   Nested sessions and cross-thread reads: by inspection only.
2. **Validity — held, with M1.** `asin`, `acos`, `1/x`, `x⁻¹`, `tan` at a
   pole, `atan2` at the origin, `0·√(−½)`, a cancelling pair of invalid
   roots, `min` with an invalid operand and an opaque radicand all refuse;
   `is_poison` is `false` for every `Trv` enclosure, before and after.
   Callers of `is_bounded` that then read the own number: not swept.
3. **Signs and ends — held.** By inspection of `read_in`/`first_view`, and
   the PR's fuzz row asserts it per program.
4. **Identity — no sixth reader found; `same_number`'s "yes" is M3.** A
   second sweep by other shapes (`to_bits` on ends, `ends() ==`, `Ends`
   equality, dedup calls, thread-local memos): every shipped hit is one of
   the PR's, or keys a memo whose compute is arithmetic on the key. "Not
   the same" at the four callers: agree with the body by inspection.
5. **The cache — held.** `Session::bracket` is the one `params.insert`;
   `reads` is not in what a leaf hands back to the drive (`memo::Warm`);
   first-order forms depend on nodes and brackets only, `opens` reads the
   rule each ask.
6. **One topology — held where I tried.** The pocket's pair walk is a
   broad-phase prune (the wall's box leaves `y = 0` once `lift > 0`), a
   route. Two documents that do change inside their box, driven with the shipped door (64 leaves, 17 `f64`
   members rebuilt in each certified leaf): the pocket with its roof at
   0.3 changes at offset −0.125 (cells 13/27/18 below, 10/24/16 above),
   and 12 leaves certify over `[−0.1234, 0.0984]`, 34 beyond refuse as
   `flip_crossing point_in_loop_read`; the cut alone about lift −0.4
   changes at −0.05, and 27 leaves certify over `[−0.0497, 0.2]`, 30
   refuse as `flip_crossing bool_vertex_face_side`. No certified leaf held
   a member of other cells; nor did the pocket as shipped (20 certified).
   No document built that reaches M1.
7. **Lifts — held by inspection.** Each lift is an enclosure of the real at
   every member (`at_most_defined` of the door's ends), and two lifts of
   one node agree unless a bracket is recorded between them, when both
   are the own number.
8. **Re-cut rows.** Pocket: catches a member of another cell count or
   volume; not an unsound enclosure (N1). Gather and tilted cut: red with
   the door's ends off (demonstrated), green under N1. Drum and curved
   walk (`sweep`): read, not run; both hold members. Rim (`topo`): read,
   not run; it holds the one true chord and a width bound.
9. **Reds — held for the three compared.** The narrow and the later-aim
   tilted-cut rows fail on the base and on the head with byte-identical
   messages (13 KB each: every leaf `Budget … node 57 … Undecided`), and
   pass on head + 10148. The gather's door-shut pin reads 8 on the base
   against its 16, as the body says; the head re-pins it and passes with
   no repair. Of the body's table, ±0.05 (1/0), ±0.2 (5/0) and the pocket
   (20/27: 25 parted, 2 at depth) reproduce with the repair; ±0.1 and
   ±0.4 were not run. But see M2.
10. **Cost — fell for many axes (M4).**
11. **Docs — hold, but N3;** the opaque exception is in E12 and in
    `door_ends`' docs.

## Style

Exercised Q1, Q3–Q5, Q8. The three that matter most are marked ★.

- ★ **Q1, `sweep/blend/reach.rs` `same_frame`, `topo/spline_trim.rs`
  `close_gap`, `topo/props.rs` `vertex_rings`, `geom-brep/extent.rs`
  `same_point`.** Three hand-written copies of "`same_number` and equal
  ends", each over a different ends read (`ends`, `structure_ends`, the
  lane's lift), and a fourth that asks `same_number` alone. One question
  with no home; the next reader will write a fifth. sure.
- ★ **Q1/Q5, `real.rs`.** "Is this the same" is now `same_number`,
  `same_value`, `same_structure`, `eq_bits`, a `told_reading` comparison,
  and `editor-core`'s unrelated `seat::same_number` (within a band). The
  new contract spends a paragraph telling three neighbours apart, which is
  the sign. `told_reading`'s doc still says "nothing decides on it" while
  `same_number`'s default decides on it. sure.
- ★ **Q3, `read_ends_rows.rs` `random_programs_ends_hold_every_member`.**
  A member whose point enclosure does not certify is skipped, so for an
  upgraded value the row never asks the validity claim of a member; the
  dedicated root row carries it alone (it does go red under the planted
  fault). likely.
- Q3, the pocket row: 180 `f64` bodies compared to the witness by cell
  counts and a closed-form volume; nothing reads the certified leaf's own
  enclosures. The slow-set timing comment (137 s) predates them. likely.
- Q4, `read.rs` module docs cite `Sym::lifted`, which does not exist. sure.
- Q5/Q8, `real.rs` `is_bounded` is true of `√(−½)` (`g7`); `limb2_memo`'s
  key lists by hand what the round forms in the scalar. unsure.

## Rubric

- Idiom and structure: 4 — one function answers every read, 453 lines
  deleted; the identity question is spread over four sites.
- Test quality: 4 — unit rows caught all five planted faults; the
  document rows pin routes more than enclosures.
- Doc and comment honesty: 3 — careful, but "every member" is the real
  and never says so; the body's lead says no reading site was edited.

## What ran, on which head

Frozen head `ae2d3b0f44`, detached. `geom-core` probes on it. A scratch
tree = head + PR 10148's `crates/` diff (`stretch.rs` taken whole from
that branch) + runtime switches `REV9980=1..5`. Base `04322c2d1e` and the
bare head built for the three red rows. Debug builds, several at once
(the brief asked for one at a time; M4's timings are therefore loose). Not run: `topo` and `sweep` test binaries, any ε
row but the default, the body's suites, the body's leaf table beyond the
rows named, hosted CI (the PR is a draft). I saw the subject line of one
later commit on the PR's branch (`d96779598`, my branch's starting point)
and the PR's current head sha; nothing else outside the fence.

Probes: `crates/geom-core/src/sym/read_review9980_rows.rs`, and
`review-9980/` (the two patches of the scratch tree, the run logs).
