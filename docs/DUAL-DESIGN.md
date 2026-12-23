# The Dual contract — what a `Dual` actually has to do (M10-D)

**Status: RATIFIED (Ev, PR #1146, 2026-08-29 — in-conversation
sign-off on the draft as written).**
This is the design pass the DESIGN.md M10 roadmap entry reserved:
it answers the collected question (*what does a `Dual` actually
have to do*), cleans up the `Bounds` / `CertifiedEnclosure` split
on that answer, and unblocks M10-4. Decisions DL1–DL6; each with
the proposal, the evidence, and what it forecloses. Grounding: the
D1 ruling (Ev, 2026-08-19: *a `Dual` may not certify — at least
for now — but it may have `Bounds`*), ERROR-DESIGN E4/E5/E9, the
`real.rs` ratification ledger, issues 687 and 701, and the
substrate survey of 2026-08-29 (facts cited inline). No code rides
this PR; the implementing unit dispatches after ratification.

## DL1 — The charter answer: a Dual is tangent transport; it never
## certifies, and the hedge closes

**Proposal**: a `Dual<T>` is the tangent bundle of the `T` build —
its value channel IS the plain-`T` run bit-identically (the
ratified dual contract), and its tangent channel transports
derivative data alongside, in a count of slots per number fixed when
the kernel is compiled, consumed by exactly three uses: E4/E5
sensitivities (`Dual<f64>`), derivative *enclosures* for E7
monotonicity pruning and E5 contribution bounds (`Dual<Interval>`),
and nothing else. **A Dual never certifies — permanently.** D1's
*"at least for now"* closes: ERROR-DESIGN never needs a dual to
certify (E4's certified tier consumes `Dual<Interval>` enclosures
for pruning and advisory bounds, never for refusal — E9), and a
future need would be a new design conversation on its own
evidence, not a door left ajar. `CertifiedEnclosure` keeps no
`Dual` impl; the compile-fail pins stay. What is certified in a dual
build is the base body each finish copies out of the dual body (DL3),
at the base scalar, by that scalar's own gate.

- Why close it rather than keep the hedge: a hedge with no expiry
  is the state the smell scan's closing rule refuses, and every
  audit since D1 (the fillet seam, the lane splits) has had to
  re-derive "but could a dual certify someday?" as live
  uncertainty. Naming the answer NO converts four standing
  hesitations into one revisitable decision.
- Forecloses: any future `impl CertifiedEnclosure for Dual`
  without a ratified reversal of this decision.

## DL2 — `ContentBits for Dual<T, D>`: feed BOTH channels; the seed
## rides the tangent bits (closes issue 687)

**Proposal**: `impl<T: ContentBits, D: Tangent<T>> ContentBits for
Dual<T, D>` feeds the value channel's exact representation, then the
tangent channel's, every slot in slot order, through the base
scalar's own `feed` (domain-separated
by position exactly as every other multi-field feed). No explicit
seed identifier enters the key, because none is needed: the memo
principle is *"same key ⇒ same input bits ⇒ (D9) same output —
the key IS the correctness proof"* (`eval/memo.rs:1-7`), and
feeding both channels extends it verbatim. Under seed pᵢ vs. pⱼ:

- a node not downstream of either seed carries identical
  value+tangent bits in both passes → same key → reuse, and reuse
  is SOUND (bit-equal inputs, deterministic dual ops);
- a node downstream of the seeded parameter differs in tangent
  bits → distinct keys → no cross-pass contamination.

So the failure #687 names (a memo serving one parameter's pass
from another's) is unrepresentable, and a document with more
parameters n than the largest compiled slot count K, built ⌈n/K⌉
times, reuses the parameter-independent subgraph across those builds
the same way.

- **Rejected — value-channel-only feed**: two seeds collide on
  every node; the memo becomes unsound the day a prior is passed.
  **Rejected — an explicit seed id in the key**: a second
  mechanism restating what the tangent bits already say, and wrong
  where one number carries several seeded slots (DL3).
- Recorded interaction, not a blocker: content keys also hash
  f64 recipe payload directly (placement frames, profile steps —
  `eval/mod.rs:1583-1592, 1721`). Placements are authored
  document data no parameter drives; profile steps are the C6
  pin, whose lift is M10-P's design and carries its own key
  story. Neither changes this impl.
- The `e4_dual_door` suite and `memo.rs`'s compile-fail row flip
  to their successor laws in the implementing unit, as both texts
  anticipate.

## DL3 — A dual never passes a gate: each finish copies the base out
## and gates that

**The measured problem**: if `evaluate::<Dual64>` compiled today, a
corpus document with an ellipse-trimmed or spline face would FAIL
the product gather's tier-3 (+V through the quadrature door
`topo::QuadLane`, which a `Dual` cannot construct, so the walk holds
none and check 7's closed form refuses) with `VolumeUncomputable`;
`Approx` faces
report `ApproxLaneUnsupported`; curved coincident pairs
`CensusUnsupported`. Those refusals are the system correctly
saying *a dual may not certify* — asking a dual evaluation to
validate IS asking it to certify.

**Proposal**: a sensitivity request is one build at a dual whose
numbers carry the derivatives along the document's toleranced
parameters. No number carrying a derivative enters certifying code: a
dual meets no certifying bound, and a dual's edge carries no
certificate. A finding the base scalar's build makes at a door and its
finish does not repeat (a proposed number's admission) is made at that
door in a dual build too, once, by the base scalar's side of the door
on the door's value channel; the dual side lifts what that side
admits. Where the base scalar's side cannot be run on what the door
holds on the value channel, the door refuses at a dual. At each finish
the body's base values are copied out as a body at the base scalar, by
the one scalar map every stored record derives. No certificate is
copied from the dual body: each is earned at the base, or read from a
finished base operand where its support is bit-identical, as at any
finish. Then the base scalar's own finish, or its leaf at a door that
returns one, runs on that body. What a door at a dual takes and
returns is the pair: the base body, finished (or the base scalar's
leaf, where its door returns one), and the dual body it was copied
from, which claims nothing and is never itself finished. A reading of
a verdict, a certificate or a tier-3 fact takes the base body; a
door's arithmetic reads the dual body. The base is the dual body's
value channel by copying, in the same build, so nothing is executed
twice and nothing is paired, compared or looked up: there is no second
evaluation, no build identity and no per-node refusal. An edge that
fails certification is refused at its node's finish, where a
base-scalar build refuses it at the door that attached it. The measure
reads its value and its derivatives off one number. What may enter a
dual from outside the scalar, and with what tangent, is DL5.2's: a
number the model determines enters with the tangent of what determines
it, or the dual build refuses there. A request reads an evaluation
built at a dual, which states which parameter each derivative slot
carries, and builds one where it is handed none that carries its
parameters; it reuses no base-scalar evaluation. A body without
derivatives is the base-scalar build.

- Not a weakening: every body a door at a dual reads was gated at the
  base scalar in the same build, where today a dual's operands are
  gated only in another evaluation; and every finding a base-scalar
  build makes at a door is made in the same build, at that door or at
  the finish that repeats it, or the door refuses at a dual.
- Foreclosed by this shape: a dual body held alone as a door's
  operand; a certificate made at a dual, or copied from one; a base
  matched to a dual body by comparison; a finding left to another
  build.

## DL4 — `…Enclosure` names ride the allowlist gate (closes issue 701)

**Proposal**: `bounds-allowlist.sh` reads an identifier ending in
`Enclosure` exactly as it reads one ending in `Bounds`, against the
same file allowlist, so a compound bound naming `CertifiedEnclosure`
beside a deciding term is counted and gated like a `Bounds`
compound, and an `…Enclosure` bracket door written later is gated
the day it is written. There is one bracket-reading trait, `Bounds`
— certification values are `Interval`, which carries it — so the
issue-701 hole (a bracket bound on certifying code under a name the
gate does not read, with no CI row saying so) stays closed. The
known alias gap (#279's class) is unchanged in scope — this is a
name-shaped reading of the existing instrument, not a new
instrument.

## DL5 — The fillet seam's lapsed justification: discharge by
## ratifying the delegation rule, not by building an empty lane

**The obligation** (`real.rs:431-489`): `sweep::fillet::{battery,
build,surgery}` is the one allowlisted `Decide + Bounds` seam with
no refusing lane, ratified when `Bounds` had no `Dual` impl; that
guard lapsed at D1, and what is owed is "a lane, or a written
reason it needs none," on the public surface.

**Proposal — the written reason, as a ratified general rule**: the
delegation rule, whose text is `crates/geom-core/README.md`,
"Reading a bracket where nothing certifies": a bracket read whose
`f64` leaves or is only compared needs no lane (DL5.1), a computed
`f64` that re-enters the scalar answers to DL5.2, and a read that
mints a certificate object or feeds a `CertifiedEnclosure` consumer
is never exempt. The fillet seam's fourteen reads were enumerated
twice under exactly this test (ten payloads, four selections, the
two consequential ones delegation-sound; PR 682's body); the rule
generalizes the audit into the standing criterion, recorded on the
`Bounds` ledger, and the seam's obligation line retires. Building
a `FilletLane` whose refusing side would be empty is the dead-code
pattern the M5 reviews punished.

## DL6 — Poison never masquerades as ill-posedness in certified
## lanes (the class PCURVE's datum names)

**The datum** (PCURVE, on the M10 plan PR, A/B-controlled): a
chart residual provably exact at f64 (`0e0`) reaches the caller as
`margin: Invalid` — the poison outcome, documented as "the
question was never validly posed" — at `Interval` with a
conversion present. A second member with the same signature (the
`f64::INFINITY` sentinel embedding as NaI and absorbing through
`min`) is recorded in the same fixture's header.

**Proposal (the contract, not the instance)**: in a certified
lane, `Invalid`/NaI is a legal OUTCOME only when the inputs
themselves pose no real question; an operation pipeline that turns
a well-posed exact quantity into a non-real has a DEFECT at the
site that minted the non-real, and the refusal text must never
claim ill-posedness for it. Concretely: (i) enclosure-lane code
takes the widening path, never an absorbing one, wherever both
exist (`min`/`max`/hulls over possibly-NaI operands are the known
absorbers); (ii) a certified lane's refusal distinguishes
"too wide at this ε" (escalate; recourse = refine/bisect) from
"non-real entered" (a bug-shaped refusal naming the minting site).
E9 already settled the tangent side (tangent poison forfeits its
uses, never refuses); this is its value-lane counterpart, scoped
to certified lanes. The instance's root cause stays with PCURVE
P-1b; the class issue they file collects members; audit of
existing absorbers is that issue's schedule, not this PR's.

## The implementing unit (dispatches after ratification)

One PR-sized unit: DL2's impl + the door-suite successor flips;
DL3's scalar-policy seam in the evaluation service; DL4's gate
line; DL5's ledger text + obligation retirement. DL6 lands as
contract text here and in the class issue. `Dual<Interval>` gets
`ContentBits` by the same impl (both channels via `repr_bits`).
