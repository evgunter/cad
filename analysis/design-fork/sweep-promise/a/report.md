# What a sweep along a path promises
## Recommendation
**A sweep along a path is the solid that the section covers as it is carried rigidly along the path without turning
about it. Every sweep door builds that solid: exactly where the kernel has the surface, and otherwise within ε by a
certified bound. No caller gives a number of stations. A surface fitted through placed sections is a loft; it is
written as one, and promises its sections and nothing about a path.**
So `sweep_body` and `sweep_geometry` go. They are a loft under a sweep's name.
- **Reason.** The meaning is already settled everywhere else. DESIGN `[variables.kinds]`: "A path sweep is the exact
  solid the section sweeps, carried rigidly along the path without turning about it". `Node::Sweep`: "the solid a
  section covers as a motion carries it". `[sweep.screw]`: a sweep is one operation whose motion has several forms, a
  path being one (Ev, PR 10203), and a screw's wall "cannot stray from its helix and say nothing". `sweep_body` alone
  means something else by the word.
- **What it asks of the caller has no right answer.** `stations` and `v_degree` choose how wrong the body is, in a
  unit nobody can read. A door without them cannot be misused that way (`[unrepresentable]`).

**Three steps, each a coherent state:**
1. *Now:* delete the two doors. `sweep_places` (the frames carried along a curve) stays, for someone who lofts along a
   curve. The gap "a sweep along a free curve" goes in `docs/KERNEL-VERBS.md`, with that loft as what to do meanwhile
   and what it does not promise.
2. *Next, small:* let `path_sweep` take turns out of one plane. A 3-D run of straights and bends (a bent tube, a pipe
   run) is exact: each bend is a revolve about its own axis, and `NotPlanar` is a rule about what a path is, not about
   what the walls can be.
3. *When a part needs it:* a free-curve leg of that same sweep, its walls certified fits (below).
Confidence: **sure** of the meaning, and that the station count must go. **Likely** on deleting before step 3 exists
rather than with it. **Likely** on step 2's size (read, not tried).

## The premise, checked
1. **The table is right, and understates it.** I ran the kernel's own `sweep_geometry` on the Klein spine and measured
   the walls against the exact arcs (worst of 20 001 points).

   | stations, degree | centre line | section point 275 mm toward the bend | lean at the start |
   |---|---|---|---|
   | 9, 2 | 51.3 mm | 63.4 mm | 3.56° |
   | 13, 2 | 17.7 mm | 21.6 mm | 1.24° |
   | 13, 3 | 12.7 mm | 16.9 mm | 6.36° |
   | 17, 3 | 7.15 mm | 9.47 mm | 2.00° |
   | 33, 3 | 1.80 mm | 2.38 mm | 0.188° |
   | 65, 3 | 0.454 mm | 0.599 mm | 0.017° |

   The row's last two leans (0.17°, 0.004°) are wrong. The wall strays more than the centre line.
2. **The strays are not the only thing left unsaid: the roll depends on the station count too.** `[sweep.frame]` says
   the frame goes by parallel transport, but the step between stations is an approximation of it. On the tour's
   twisted cubic, 6 stations end 0.097° off parallel transport (0.6 mm at a corner 354 mm out), 17 stations 0.001° (6
   µm). (My replica of the algorithm; it agrees with the kernel on the table above.) So clamping the end tangents or
   adding stations between the ends would mend the symptom that was reported and not the class.
3. **"What should the door tell its caller?" is the wrong question.** It takes for granted that the door returns some
   other body than the one asked for. Neither a measure nor a warning is needed once it returns the right one.
4. **Nothing a person authors reaches `sweep_body`.** The document's and Python's sweep are `path_sweep` and
   `screw_sweep` (`Node::Sweep`; the binding census lists `sweep_body` as gap G2). Its callers are tests, one example,
   a test fixture and two tour scenes:
   - `projectbox`'s spring, which `screw_sweep` now writes (PR 10708). As built it strays about 7 µm (replica);
   - `twisted_duct`, the one real use: a square duct on a twisted cubic.
   The Klein bottle has moved to `path_sweep` (PR 10224).

## Ratified text I would change
- **`crates/geom-brep/README.md`: "A loft or a sweep defines its surface. A NURBS that holds it exactly is the wall
  and approximates nothing, so it owes no residual."** True of a loft. For a sweep the *motion* defines the surface.
  `skin.rs` goes further: "placing rigid copies of the profile along the path and skinning them does not approximate a
  swept surface, it DEFINES one". This is what makes the defect look legitimate.
  - *Provenance.* The project's own statement of the principle (commit `486773ea5ed`, Q8) lists "primitives,
    extrude/revolve, even lofts" as defining their surface, and as approximations those that "cannot represent
    exactly" their spec. A path sweep is of the second kind, and Q8 does not name it. The words "and sweeps" enter in
    the agent-written draft of CURVED-DESIGN (`58655b09ab5`, C11), ratified whole by merging PR 85, where no
    comment mentions sweeps or lofts. Q8 itself supports this recommendation.
  - *New text:* "A loft defines its surface by its sections, and a sweep by its section and its motion. A wall held
    exactly approximates nothing; one the kernel cannot hold is an `Approx` of the surface so defined."
- **`[sweep.frame]`** keeps its law (the author owns the first frame; parallel transport). It loses its station
  bullets ("The step is double reflection", "A step refuses where it has no reflection", "A section sits at its
  station's path parameter ... The skin's fit pays for that a little"), which move to `sweep_places` as facts about
  lofting along a curve.
- **DESIGN `[variables.kinds]`, `Path`** ("a planar open chain"): the meaning needs no change. Step 2 changes "planar"
  when the document takes 3-D legs; the kernel door can come first.

## The certified free-curve leg, so that the promise is known to be keepable
With `C(v)` the path and `R(v)`, `B(v)` the frame's two axes, a section point `(a, b)` sweeps `C + aR + bB`. That is
linear in `(a, b)`, so **one fit of three curves in `v` serves every wall**:
- each wall's net is the section's own net under that fit, so walls share their struts exactly and every slice is the
  section moved;
- the bound is one-dimensional: `|Ĉ−C| + ρ·√(|R̂−R|² + |B̂−B|²) ≤ ε`, `ρ` the section's reach. Where the path is a
  polynomial spline `Ĉ = C`;
- parallel transport has no closed form, so the description holds the path, the first frame and the law, and the fit
  is certified by its residual in the law's equation. Transport is a rotation, so an error made at one place is
  carried on and not magnified: the bound is the integral of the residual. (Likely; worked on paper, not built.)
- **the ends** are met exactly, in place and in direction: every point of the section leaves along the path's own
  tangent. Being within ε does not give this: a fit off by 1e-10 over a 50 mm span can lean about 1e-8 rad, several ε
  at a rim, enough for a joint with the next body not to read as tangent. Matching the three curves' first derivatives
  at the ends gives it for every wall.
- **it refuses** where the path's tangent vanishes or breaks, where the section reaches the path's centre of curvature
  (there the walls fold; today nothing reads it), and past a cap on spans. That distant parts of the body keep clear
  stays with `work/lathe/self-overlapping-spines-build-and-validate.md`.

It is the shape a screw's wall already has (one section curve times one motion, `screw_fit.rs`), and the third kind
that `work/newverbs/a-third-fitted-kind-of-surface-adds-a-third-of-each.md` warns of, so that row goes first.

**Cost.** Stations for a fit within 1.25e-10 (an eighth of the default ε, the share a screw's fit takes), counted by
doubling, so the need lies between the last two; approximation error, not a proof:

| path | degree 3 | degree 5 | degree 7 |
|---|---|---|---|
| the tour's twisted cubic | 257–513 | 65–129 | 65–129 |
| a 90° bend, r = 1 m | 257–513 | 33–65 | 17–33 |

So it can be held, at some tens of spans where today's duct has 14. Boolean time grows with spans (PR 10406); I timed
none. That cost is a reason to wait for a part that needs it, and a reason to send bends to `path_sweep`, where they
cost one torus piece. The path's own knots must be knots of the fit wherever its higher derivatives jump, so a path
interpolated through 33 points needs 30 spans anyway.

## The alternatives
| Final state | What it leaves | Why it lost |
|---|---|---|
| **Keep the fit; say on the page that the skin is the sweep** | the same path gives a different solid per station count | two meanings of "sweep"; the page would document the defect |
| **Keep it and return the measured stray** | a wrong body with a number beside it | the caller must know to read it and can only guess at more stations. `[loud-failure]`: nothing absorbs a failure |
| **Take a permitted stray from the caller** (1 mm on a duct) | one body correct to 1 mm among bodies correct to ε | a second tolerance, per entity, which `[tolerance.epsilon]` rules out. Its merit is real: far fewer spans. Someone who wants that writes the loft, whose sections say what is promised |
| **Clamp the ends along the path, leave the middle** | 1.8 to 18 mm between stations, and the roll | mends the Klein neck only |
| **Add stations until within ε, same skin** | nothing wrong; the promise holds | a means of step 3, not another design. At degree 3 it takes hundreds of spans |
| **Refuse where the stray passes ε** | a door that refuses nearly every curved path | equivalent to deletion, with more code |
| **Keep the door until step 3 replaces it** | the promise is broken in the meantime | the closest rival: a caller loses nothing by step 1, since `sweep_places` + `loft_body` builds the same kind of shape and says what it is |

**Worked example.** The Klein loop at 13 stations. Today: a tube up to 22 mm off its path and 1.24° off at the neck,
returned as "the sweep". Under this: `path_sweep` returns the two torus pieces. Lofted through the same 13 circles, it
gives a strayed tube much like today's, under a name that never promised the path.
**Reversible?** Step 1 yes: the door is a thin wrapper on the loft. The meaning is the part to settle, since step 3's
stored description would rest on it.

## Is it a question for Ev?
Partly. The meaning follows from text Ev has agreed to, so I would state it and not ask it as open. Ev's yes is needed
for the changed clause and `[sweep.frame]`, so one `[ev]` PR with two questions:
1. *A sweep along a path is the exact motion of its section, and is built to within ε; what is fitted through placed
   sections is a loft. Yes?*
2. *The fitted sweep goes now, leaving a sweep along a free curve unbuilt and listed as such. Or it stays until its
   certified replacement is built?* (I would remove it now.)

## For the orchestrator
- **Consequences of step 1.** `twisted_duct`, `projectbox`'s spring, the swept elbow of the STEP corpus and
  `rim_tangent_loft` are rebuilt: the spring by `screw_sweep`, the elbow kept as a spline-wall fixture by a loft, the
  others by lofts. A loft spaces its sections by chord length and `sweep_body` by path share, so their walls and
  pinned numbers move. Rows that need a long helical spline wall (`m8_14_long_turn_sweep.rs`) keep it through a loft.
- `sweep_places` should say that its frames are parallel transport only to the station spacing (finding 2), or refine
  between stations itself, which is cheap and better: the frame at a station is then the path's own, whatever the
  number of stations.
- Rows touched: `sweep-body-makes-every-caller-derive-its-start-frame` (closes with the door),
  `a-path-held-at-a-lane-scalar-owes-a-roll-that-follows-it` (moves to step 3),
  `a-sweep-path-is-borrowed-from-a-closed-loop` (what is left of it falls away).
- **To file** (I filed nothing, by the brief's bounds): `path_sweep` refuses a chain out of one plane that is exact
  leg by leg; the row's two wrong leans.
- **Not checked:** the residual certificate; step 2 in code; Booleans on a fitted leg; whether `twisted_duct` as a
  loft still tells its story.
- Scripts, all beside this file: `zz_design_stray.rs` (the kernel's walls; it ran as an example of `crates/sweep`,
  output in `kernel.txt`), `stray.py`, `spans.py`, `roll.py`.
