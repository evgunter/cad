Designer B — is there a well-posed f64 form of critical_gap? (built and measured; nothing pushed, tree clean)

RECOMMENDATION
Yes, for all three partner kinds: the question can be asked so that every quantity it decides is a length that moves about one metre per metre of pose, and f64 is then trusted with no charge and no enclosure. I built it as an f64 probe and measured it on 33,140 poses at eps 1e-6, 1e-9, 1e-12: no wrong "transverse", every "tangent" backed by a critical value within 1.2 eps, the seven poses that fail today decided, A's three wrong-f64 poses right. Confidence: line likely, circle likely, cone likely but thinner (see end). I withdraw my round-2 recommendation of an Interval sweep behind ScalarLanes for this site: the measurements below say the sweep's trouble was one ill-conditioned reading and one charge measured from the world origin, not f64.
What "built" means: a Python probe (IEEE doubles, same arithmetic as f64; libm sin/cos may differ from Rust's by an ulp), NOT a kernel change. It has not run under the repo's tests, nor at Interval, Dual, Probe or Sym.

WHAT WAS ILL-POSED (inferred from the code and A's three poses, then confirmed by the fix)
Terms: D(phi) = distance from the core point to the partner's spine; G = D^2; level L = rho1+rho2 or |rho1-rho2|; a critical value = D at a point where D'=0 (or at D's least).
1. Today's slope test reads lever*|G'|/(2*D*R), that is D' itself. G' = 2D*D' is a polynomial in the pose and well determined; dividing by D is not: moved by delta, the offset direction turns by delta/D. Where the cores nearly cross (D ~ 1e-12) that reading moves ~R metres per 1e-12 m of pose. All three of A's wrong f64 answers have least core distance under 5e-12 m (read from A's report).
2. The charge is made of |centre - world origin|, so a far pose is refused for where it stands (read, gap.rs `size`).
3. The answer itself is ill-posed in two places whatever the arithmetic: where two critical points merge (a fold), and on a kink (core through a circle's or cone's axis). See "the answer moves".

THE FORM (what the probe does)
Re-posing, once: e = centre - spine anchor (one subtraction of stored coordinates; a line's anchor slid to the centre's foot); every reading is e + R(cos phi u + sin phi v). No world coordinate after that.
A cell of the turn is dropped when one of three lengths stands past the band (escalate), each read in f64 as it stands:
 a. value: |D - L| over the cell (today's test, and today's Taylor bound of G).
 b. slope: |G'|/C over the cell, C = how far G' moves per metre the pose moves, read at the point: line 2(|Pi p'| + 2D); circle 2(|p' off the circle's tangent| + R|rho -+ R2|/rho + 2D); cone 2(|g'| + D(2 + R cos a/rho)), rho the distance from the partner's axis. The line's C replaces today's 2D: it keeps the term 2|Pi p'| (sliding the spine sideways) that today's reading drops, and that term is the one that dominates when D is small. No division by D anywhere.
 c. one turn: G'' is definite over the cell padded to twice its width, as a length (|G''|/C2 past the band, C2 the same kind of sensitivity), so the cell holds at most one critical point; its value, bracketed from G - G'^2/(2G''), stands past the band from both levels.
Tangent is decided two ways, each a real critical value within zero: rule c's bracket inside zero of a level with G' vanishing well inside the cell; or today's least-distance rule (max(D, |rho1-rho2|) within zero), reached by a descent of G. No sign of G' is ever read, no bisection for a sign change.
Otherwise it refuses, at today's floor and budget. Once any reading rules transverse out, cells are dropped at zero instead of escalate, which is most of the cost saving on in-band poses.
What is decided is unchanged for the callers (read, torus.rs / cone_torus.rs): Transverse -> march or count closed-form arms; Tangent -> a tangency component. I looked for a better-posed pose to hand them and found none needed.

CONDITIONING (the argument, then the measurement)
D is 1-Lipschitz in space, so it moves <= 1 m per metre of pose. A critical value at an isolated critical point moves <= 1 m per metre (the foot's own motion drops out). The slope and curvature readings are divided by their own first-order sensitivity, so they move <= ~1 m per metre by construction (I bound the line's at 2.5). These C are sensitivities of the pose, not rounding bounds: no ulp appears in the form.
Measured, f64 against 60 digits at the same angle, 28,000 readings, size = R + |centre - anchor| + R2, u = 2^-53:
 - D: at most 3.4 u*size (circle, cone); 28 u*size for a line whose origin sits 100 R down the line (its direction is only known to u, so that is the input's own conditioning).
 - slope length: at most 1 u*size (circle, cone), 25 u*size (that line).
 - identical at 1e3 m and 1e6 m from the world origin. Read in world coordinates instead, the same poses at 1e6 m reach 3e6 u*size (7e-11 m).
So at a 100 m pose a decided length is off by about 4e-14 m against a zero band of 1e-12.
Direct check: the f64 sweep and the same sweep run at 60 digits gave the same verdict on 3,313 of 3,313 poses (all square-wall poses and the 1e-12 fuzz poses under 3,000 readings).

THE ANSWER MOVES (the pose asked for, measured)
At a fold, with a level on the fold's value: sliding the spine 1e-13 m one way leaves two critical values within 0.01 eps of the level (tangent); 1e-13 m the other way leaves none within metres (transverse). Seen on 72 folds, 24 per kind, built by solving G' = G'' = 0. That is the question, not a formula: no arithmetic decides it. The form refuses on both sides out to about 100 eps from the fold (at eps 1e-12: undecided to 1e-11 m, mostly decided at 1e-10, all at 1e-9; with the level 30 eps off the fold's value it reads transverse at every distance, 1,077 of 1,077). Kink tangencies refuse as they do today.

MEASUREMENTS (reference: critical points located in f64 on a 4,096-point grid with refinements, values taken at 60 digits)
Fuzz and square-wall poses, 6,985 distinct, dumped from torus_gap, cone_torus_pose and the square-wall search (seeds: default, 1, 2, 3, A's two, my four failing ones):
 - wrong verdicts: 0 new, 0 today.
 - undecided past the band: new 12, today 142. Undecided inside zero: new 38, today 133.
 - verdict movement: at 1e-12, 98 poses go undecided -> transverse and 75 undecided -> tangent, none lost; at 1e-9, 36 and 24, none lost; at 1e-6 none gained and 8 lost (4 transverse, 4 tangent, all cores touching tangentially).
 - the seven square-wall poses that fail today (gaps 54 to 734 eps): all transverse.
 - A's three: 0x07fd… (my reference has its gap at 48.6 eps, not 49): transverse. 0xadbc… at 1e-6 (9.35 eps): refused in band. Square-wall seed 2 (4.638 eps): refused in band.
Breakers, 13,188 poses, each kind at each eps (a level set k eps off a critical value; cores crossing at angles from 90 degrees to 0 with radii differing 0 to 1e4 eps; a core through the cone's axis and apex; nearly coaxial; each also moved 1e3 or 1e6 m off): wrong transverse 0. Undecided past the band 339 (2.6%), inside zero 718 (5.4%), by family at 1e-12: nearly coaxial 206 of 864; cores touching tangentially 86 of 1,014; core through the cone's axis 40 of 288; cores crossing at an angle 2 of 1,078; a plain level on a critical value 0 of 1,152. Far-centre poses refuse no more than near ones (36 of 1,622 against 298 of 2,774).
Folds, 12,960 poses: wrong 0; the refusals are the neighbourhood above.
Tangent verdicts with no critical value in zero by the reference: 15. Ten are the reference's misses (cone, three roots closer than its grid; at 60 digits G' changes sign there and the value is within 0.9 eps). Five have the critical value at 1.02 to 1.18 eps at R of 88 to 188 m and eps 1e-12: D's own rounding there (up to 2e-13 m) blurs the band edge by 0.2 eps.
Cost, in readings per sweep (one reading is today's minus the charges, plus one norm), same poses, eps 1e-12: square-wall line median 32 against 32, mean 89 against 815; fuzz line median 148 against 8,228; fuzz circle median 304 against 8,338; cone 64 against 100. In-band refusals: median 100 against 5,613. Wall time not compared (Python against Rust).

WHAT THIS MEANS FOR THE FORK
No door, no ScalarLanes method, no bounds_allowlist entry, no new sentence: DL5.1-5.3, "No site holds a rounding bound" and the Bounds scope rule stand as written, and the gap leaves the census of hand charges (U6) by re-posing, which is what the row planned. critical_gap can stay one generic function (inferred: the form uses only arithmetic, sqrt and band decisions; not built).
Still owed whichever way this goes, from round 1: cell corners held as T widen at Interval; the form's cells are integer stations, which removes that.

WHAT I AM NOT SURE OF
 - The sensitivities C and C2 are hand-derived. The line's I derived term by term; the circle's and cone's C2 are crude upper bounds (safe side: a too-large C2 only refuses more), and an under-estimated C would be a wrong transverse the reference would have to catch. 0 in 33,140 is evidence, not proof.
 - The third-derivative bounds are today's, taken as read.
 - Cone: only 7 distinct cone poses per eps come from the repo's tests; the other 7,200 are my breakers.
 - The reference had three flaws I found and fixed during the work (a critical point on the grid seam, pairs closer than the grid, a spurious extremum from the seam fix), and it still misses close triples. "0 wrong" is against that reference.
 - Nearly coaxial and tangentially touching cores refuse more than they need to: there the critical value is real and in zero, but G'' is too flat for rule c. A two-sided least-distance rule would take most of them; not built.
 - My first two tangent rules were wrong (one fired with no critical value near; one read a comparison with no band on it and gave three wrong transverse answers at cells narrower than f64's spacing of phi). Both were caught by the references and removed; they are why I trust this less than the counts suggest.

Per kind: line — form exists, likely sound, decides more than today at 1e-9 and 1e-12 and 8 fewer at 1e-6. Circle — exists, likely; kink and tangent-core refusals remain. Cone — exists, likely on the evidence I could make; needs real cone poses.
Probe and logs (my container only): /tmp/claude-0/s/776255762318/scratchpad/py/ (gapform.py the form, ref.py the reference, breakers.py, folds.py, cond.py, *.out).
