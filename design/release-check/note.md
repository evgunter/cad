# Does a body release along a pull? What is certified, and where it is said

For `work/newverbs/a-body-is-certified-to-release-along-a-pull-direction.md`
(DRAFT-DESIGN DR6). `p` is the pull, `n` a face's outward normal, `s = n·p`.
The arguments are by hand, and nothing was run on the kernel.

## 1. What is certified

**Release (R).** A two-part mould opens along `±p` exactly when every line
along `p` meets the material in one stretch: each point of the mould then has
a clear way out, up or down its own line. This is DR6's "one-to-one".

**What normals say.** A line in general position enters the body through a
face with `s < 0` and leaves through one with `s > 0`. So R holds exactly when
the *shadows* (projections along `p`) of what leans against `p` nowhere
double, and equally for what leans with it. Upright faces cast none. Normals
sort the faces, and position decides:

| Body | Its normals | Releases? |
|---|---|---|
| a box; that box with a level slot in one side | the same set for both | yes; no |
| a mushroom, pulled along its stem | the cap's underside leans against | **yes** |
| two towers on a base, one overhanging the other | the same set as a box's | no |
| a spiral ramp of over one turn; two boxes, one above the other | nothing unusual | no |

So leaning against `p` is no undercut by itself, and in the last row no face,
edge or neighbourhood shows the fault: in general, normals alone do not settle
R, however tight their bounds. **Three clean arguments do connect them:**

1. **One face leaning against proves R**, if it is on a plane, a cylinder, a
   sphere or one nappe of a cone: each bounds a convex region, so a line
   enters there at most once. (Or one face leaning with.) This proves a prism
   along `p`, a box drafted by a positive angle, and open pockets over a flat
   base, but not a box drafted both ways from a parting plane.
2. **A concave fold refutes R.** Where a face leaning with meets one leaning
   against at a reflex edge, a line beside the edge runs material, air,
   material. The same holds on one cylinder, cone or sphere face that leans
   both ways with its material outside: a round side hole.
3. **In general, the outline decides.** The number of stretches on a line is
   the winding number about it of the projected boundary of all that leans
   with `p`, since each crossing counts +1. R is that it is never 2 or more.

All three take the body as embedded, which the gate does not ask yet
(`docs/DESIGN.md:993`), and overlapping pieces of a `⊔` as one material.

**Upright walls** pass R. What is decided is a length: how far sideways the
doubled shadow reaches (`[intrinsic.epsilon]`, `docs/DESIGN.md:153`). A wall
within ε of upright doubles no more than that, but ten stacked can add up to
ten ε (`[verdicts.closeness]`, `:525`), and how runs are summed is owed. A
wall of undecided lean need not leave R undecided: a box releases either way.

**A minimum angle (D)**, `|s| ≥ sin α` over each face, is a second question.
An upright box has R and not D, and a slotted box with every face tilted has D
and not R. "At its own angle" (DR6) is R and D, with `≥` holding at equality
(`[verdicts.bound]`, `:489`). Nothing ratified says what D means at a
silhouette: read strictly, a ball fails every `α > 0` at its equator.

## 2. What it answers

- **Proven**: no doubled shadow reaches past ε.
- **Refuted**, with a witness: a line, the faces it leaves and re-enters by,
  the points, the gap. The gap, and the line's distance from the doubled
  shadow's rim, are each past K·ε. For D: a face, a point on it, its angle.
- **Not decided**, and why: the reach is in the band, a face is unread
  (`LeanUnread`), a bound is too loose, or work ran out (`[failure]`, `:2187`).

## 3. Where it sits

**Settled:**
- *It starts as a kernel question*, asked of a body, a pull and a band: DR6
  includes imported bodies, which no document holds (`docs/DRAFT-DESIGN.md:17`).
- *It changes no body and refuses no build*, as an assertion
  (`docs/DESIGN.md:2021`) or a check (`crates/editor-core/CHECKS.md:11`).
- *`[open.lint-output]` is not in the way.* A report is already a second pure
  function, never persisted (`docs/DESIGN.md:2534`). What is open is the
  evidence that evaluation carries for checks, and this needs none.
- *The pull is read off geometry*: GS-Q6 rules it for selectors
  (`docs/SELECT-DESIGN.md:32`), and `Node::Draft` reads a pose.

**Open, because the texts point two ways:**
- *A resident of the checks registry*: CHECKS DS8 names this checker as a
  candidate that becomes one "with Ev's sign-off" (`CHECKS.md:131`).
- *A statement in the document*: what a document means "is not configuration:
  it is said by its assertions" (`CHECKS.md:22`), and intent is stated one way
  per kind of statement (`docs/DESIGN.md:82`). Only the author knows the pull
  and the angle, and a check's configuration is not stored (`CHECKS.md:21`).

| | In Python | In the viewer | Its cost |
|---|---|---|---|
| **Check, pull given per run** | `run_checks` | a row in the Checks window | the document does not say it; two pulls are not a looser and a stricter knob (DS3) |
| **Check, pull read off each `Draft`** | the same | the same | silent on a part with no draft; can only warn unless something in the document can say "I meant that" (DS6) |
| **Assertion** | a node, as `Node.clearance` | an assertion's node and tool | warns nobody who did not ask; needs a new form |

That form could be a count (`stretches(x, p) = 1`, like `solids(x)`), or a
claim with no value, like a clearance (`editor_core::Claim`, ERROR-DESIGN E3).
An assertion is also asked over a tolerance box, a check of one evaluation.

## 4. How it uses the lean's bounds

It sorts faces by `topo::query::face_lean` and reads no normal again:
*leans nowhere against* is `against.above` within ε (argument 1), and *leans
both ways* is `with.below` and `against.below` past K·ε (argument 2). A face
between, or unread, matters only where its shadow does.

The lean does not say where a face turns (its silhouette), its shadow, or its
least angle. Shadows come off `face_cover`, read square to `p`. For D, `lean.rs`
has the reading in private: `greatest` along `−p` bounds the least `s` from
below, to be shared. But `greatest_on_edges` counts a negative reading on a
curved edge as zero, so a tapered round boss would read as having no draft.

## 5. One decision, or a fork?

The kernel half of R has a clear answer: sections 1 and 2, "not decided" past
arguments 1 and 2 until 3 is built. The document half is a fork, and DS8
reserves it for Ev. The question:

> **Is "this part releases along this pull, at this angle" stated in the
> document (an assertion), or asked of a run (a resident check)?**

What `α` means at a silhouette hangs on neither answer, and needs its own.
