# The Dual contract (DUAL-DESIGN DL1–DL6)

Ratified (Ev, PR 1146). What a `Dual` has to do. Which numbers may enter
or leave a scalar, a dual included, is DL5 of
`crates/geom-core/README.md`.

A `Dual<T>` is the `T` build with derivatives carried beside it. DL1 to
DL3 follow from two facts: its value channel **is** the plain `T` run,
bit for bit; and a derivative is no evidence about a body. DL4 to DL6
are rules of the certified lanes that a dual is kept out of.

*Not yet:* the area of a spheroid's face cut aslant is the certified
quadrature's at the base scalar and another rule's at a dual, so the two agree
and not bit for bit
(`work/ovoid/a-dual-reads-a-spheroid-face-cut-aslant-by-another-rule-than-its-base.md`).

## DL1 — A dual never certifies

Permanently, not until someone needs it. It transports tangents, in a
number of slots fixed when the kernel is compiled, for two uses:
sensitivities (`Dual<f64>`, ERROR-DESIGN E4 and E5) and enclosures of
derivatives (`Dual<Interval>`, E5's bounds and E7's pruning). Neither
asks it to prove anything, so `CertifiedEnclosure` has no `Dual` impl.
What is certified in a dual build is the base body each finish copies
out (DL3), by the base scalar's own gate.

*Not yet:* an enclosure of a derivative leaves out what the rule over a
spheroid face's edges misses
(`work/ovoid/a-dual-enclosure-leaves-out-what-the-spheroids-edge-rule-misses.md`),
what an edge off its sphere moves a sphere face's rates by
(`work/nearpoint/a-sphere-face-whose-boundary-stands-off-its-sphere-has-two-readings.md`),
and what corners that part move either's by
(`work/nearpoint/a-loop-whose-corners-part-has-a-rate-that-its-enclosure-misses.md`).

## DL2 — A content key feeds both channels

The memo's rule is that one key means the same input bits, hence the
same output, so a dual's key feeds its value and then every tangent
slot, in order. No separate name for the seed is needed, because the
tangent bits are the seed: a node downstream of a seeded parameter has
its own key in each pass, and a node that depends on none is reused
across passes, soundly. A key over the value alone would serve one
parameter's pass from another's.

## DL3 — A dual never passes a gate: each finish copies the base out and gates that

To validate a body at a dual would be to ask the dual to certify (DL1).
So a sensitivity request is one build, at a dual whose numbers carry the
derivatives along the document's toleranced parameters, and at each
finish the body's base values are copied out as a body at the base
scalar and finished there.

- **What a door takes and returns is the pair**: the base body, finished
  (or the base scalar's leaf, where the door returns one), and the dual
  body it was copied from, which claims nothing and is never finished
  itself. A verdict, a certificate or a tier-3 fact is read off the
  base; arithmetic reads the dual.
- **No certificate crosses from the dual.** Each is earned at the base,
  or read from a finished base operand whose support is bit-identical,
  as at any finish. So an edge that fails certification is refused at
  its node's finish, where a base build refuses it at the door that
  attached it.
- **No finding is left to another build.** One a base build makes at a
  door, and its finish does not repeat (admitting a proposed number), is
  made at that door in a dual build too, once, by the base scalar's side
  of the door on the value channel. The dual's side lifts what that
  admits. Where the base's side cannot run on what the door holds, the
  door refuses at a dual.
- **The base is the dual body's value channel by copying, in the same
  build.** So nothing runs twice, and nothing is paired, compared or
  looked up. The measure reads its value and its derivatives off one
  number.
- **A request reads an evaluation built at a dual**, which states which
  parameter each slot carries, and builds one where it is handed none
  that carries its parameters. It reuses no base-scalar evaluation. A
  body without derivatives is the base-scalar build.

What may enter a dual from outside the scalar, and with what tangent, is
DL5.2's.

*Not yet:* a dual evaluation is still bound to a separate base-scalar
evaluation of record, which refuses the nodes that one refused
(`eval::evaluate_recorded`;
`work/dualfinish/a-sensitivity-request-is-one-gated-build-and-the-record-goes.md`).

## DL4 — A bracket bound is gated under either of its names

`scripts/gates/bounds-allowlist.sh` reads an identifier ending in
`Enclosure` as it reads one ending in `Bounds`. Both let certifying code
read a bracket, and a gate that knew one name would leave the other a
way around it. It reads names, so an alias still escapes it.

## DL5 — When a bracket read needs a lane

A lane keeps a dual out of code that certifies. A read whose `f64`
leaves the scalar, or is only compared, certifies nothing and needs
none; building one would add a refusing side with nothing to refuse. One
that mints a certificate or feeds a `CertifiedEnclosure` consumer always
takes a lane. The rule is `crates/geom-core/README.md` DL5.1–DL5.3.

## DL6 — A non-real is never reported as an ill-posed question

In a certified lane, `Invalid` or NaI is a legal outcome only where the
inputs themselves pose no real question. A pipeline that turns a
well-posed quantity into a non-real has a defect at the site that minted
it, so:

- code in an enclosure lane takes the widening path over the absorbing
  one wherever both exist (`min`, `max` and hulls over operands that may
  be NaI are the known absorbers);
- its refusal tells "too wide at this ε", whose recourse is to refine,
  from "a non-real entered", which is a bug and names the site.

A tangent that goes non-real forfeits its uses and refuses nothing
(ERROR-DESIGN E9).
