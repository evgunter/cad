# Round 1, designer B

## Recommendation now: my answer moves

**Both, each for its own sections. Where the section is one square root over an angle, it is stored as that formula, in one curve kind that replaces `Spiric`. Every other section is a fitted curve with as few spans as its certificate allows.** Every certificate stays, before the answer. An ordinary quadric pair is therefore closed-form. My first report put that second, as something to add "if the preview figure is wanted". Confidence: `sure` on the fit; `likely` on the kind, which nobody has built.

## What moved me

1. **I had ranked by a cost.** "84 files match on `Spiric`" is the price of getting there. What it does to the landed code is one arm per reader, and those arms exist already. If the new kind *replaces* `Spiric`, the number of kinds does not grow; each arm covers a class instead of one pose.
2. **One form does cover the class; I checked it, because A had not run it for parallels.** Outside the kernel (`form.py`), a point is `A(θ) ± √D(θ)·B`, with `A` and `D` trigonometric polynomials and `B` a fixed direction. On a torus's parallels it holds against a sphere, a parallel cylinder, and the plane that is today's `Spiric`: worst miss 4e-15 on both surfaces. The one-loop case, which `Spiric` refuses, works too: `D = (cos t − cos w)·Q(t)` and `sin(t/2) = sin(w/2)·sin ψ` give a regular parameter (speed 0.20 to 0.81 over four poses).
3. **I was wrong that a kind "does nothing for torus" sections.** Ball × torus, one of my own slow rows, is in the class.
4. **Against the compact fit it still wins, on more than speed.** The nearest built case costs 0.41–0.77 × 10⁹ against the fit's 2.9–3.6 for ball ∪ rod (whole process), and near tangency the fit rose to 18.6. The larger point is one source of truth: with a fit, `pair_section/ruling.rs` holds the curve as a formula, the edge holds it as a spline, and a tube and a count keep the two in step. The kind removes the second copy, and ε leaves the stored body.

## Ev's rulings, read in full

- **PR 1858** (a kind for the spiric). Ev: "given that the kernel already represents Ellipse as a special case, probably do that?", with the fit "for the cases where it's not something we already have a special case for". This supports both halves.
- **PR 5652** (no hyperbola or parabola kinds). Ev doubted "a zoo of rarely encountered closed-form curves", and closed with "i'm still not totally sure about having special cases for the parabola and hyperbola, but sure". I leaned on this too hard. Two facts carried that case, and both are absent here: a rational spline holds a conic *exactly*, but no spline holds these curves; and those curves were taken to be rare, while an off-axis hole in a ball or pipe is not. The doubt about a zoo still binds the *shape*: one kind for the class, never one per pair.
- That PR's other argument, that a kind writes the closed form again in every reader, holds against a kind per pair. It is weaker against one form whose readers see only `A`, `D` and `B`, never which surfaces they came from.

## The others' main arguments

| Argument | Answered? |
|---|---|
| A, C: the kernel reads this curve in closed form, then discards it | Not by me. It stands, and it decides the quadric pairs. |
| A, C: `Spiric` is the controlled comparison, flat in ε | Accepted. It is a neighbour's cost, not this kind's; 0.1 s stays `likely`. |
| A: a raised step constant halves the work | Superseded. It keeps one spline span per march step. Choosing spans apart from steps gives 7 to 9 times on ball ∪ rod. |
| A: a higher degree is untested | Answered: quintic, measured, 4 to 9 times over four pairs, through the unchanged certificates. |
| C: a quintic needs about a fifth of the spans | Better than that: 48 to 96 spans against about 1,000. |
| C: store only the two-loop regime, and fit the one-loop regime | **I side with A.** Sliding a rod out of a ball's side would switch the edge from formula to spline, and the cost and ε-dependence with it. The folded parameter works. |
| C: certify the spline against the closed form (C's B) | Loses to the kind, as C says: two copies kept in step. |
| C: a later operation pays for the fitted loops again (1.36 s) | Accepted; I missed it. Both answers shrink it; `[operations.local]` is the cure. |

Mine to them: **the fit is needed whichever way the kind goes.** A tilted torus × block (A: 5 s) and every spline section have no such formula.

## What the answers share, buildable now

1. **The compact fit**: following the curve is separate from storing it; degree 5; spans placed by measured miss. I agree with A that it needs no ruling: C3 already says samples go only where the certificate asked, and "cubic" in C1 and C11 is a detail of means. It takes ball ∪ rod from about 2.5 s to about 0.3 s alone.
2. **Each contact read once per arc** (44 readings for 4 arcs today), and the later-operation cost under `[operations.local]`.
3. **The target's principle**: cost is set by the shapes, and hardly by ε. My 5 × 10⁹ instructions is then the mark for *fitted* sections only; closed-form ones are held to the existing kinds, about 0.1 s.

If the kind is approved, it must land with: its edges as operands (`curve_face`'s `Door::Spiric` refuses all but planes, where a fitted edge is not refused), quadrature on sphere, cylinder and cone faces, and import that recovers it. Without those it is a regression. **What would move me back:** if those readers need to know which pair a curve came from, the kind is a zoo under one name, and the compact fit alone is the better final state.

## The one question for Ev

**When two surfaces meet in a curve that is exactly one square root over an angle, which no spline can hold exactly, should the edge store that formula, in one curve kind that replaces `Spiric`, instead of a spline fitted to within ε?** Example: a hole drilled off-centre through a ball. *Yes* means exact edges at a cost flat in ε, and one general kind to maintain. *No* means that these edges stay within ε, at about 0.3 s on this example with the compact fit, and `Spiric` stays the lone case.

*Not checked:* cones, and torus poses where `D` has four or more zeros (several ovals; each needs its own fold). Neither is in `form.py`.
