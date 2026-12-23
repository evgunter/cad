Designer B — round 4: A's form attacked, the callers near a fold, which to build, my C2

RECOMMENDATION
Build A's form and take A's question, with one thing from mine added: re-posing about the core centre. Without it A's form gives wrong answers at a far centre (below). Drop my turn rule and its C2. Confidence: likely. I ran A's Rust (b74507d13, mode 3) on all my poses, and my form and reference on A's own families with fresh seeds.
My probe and the round-4 harness are pushed to analysis/design-fork/selection-form-B (fbf8ea336), that branch only.

1. THE ATTACK ON A's FORM (measured unless marked)
a. A far centre: A's form is wrong, mine is not. 785 of my breaker poses sit 1e6 m from the origin at eps 1e-12. A reads transverse on 20 where a critical value is within eps (down to 0.00 eps), transverse on 140 more inside the band, and tangent on 69 where the critical gap is 10 to 52 eps and my form reads transverse. Today's sweep refuses these by its charge. Cause (read): A dropped the charge and kept world coordinates, which round by 1.1e-10 m there, 110 eps. A's search stopped at 500 m. At 1e3 m, and at 1e6 m with eps 1e-9 or 1e-6, A has no wrong answer. Re-posing (one subtraction of the stored centres, then no world coordinate) removes it: my form has 0 wrong on the same 785.
b. Everything else: 29,921 poses (fuzz, square-wall, breakers, folds; near and 1e3 m; three eps). A reads transverse with a critical value inside the band once, at 9.55 eps, and never with one inside eps. A undecided past the band 1,591, undecided on a true tangency 11. Mine: 3,665 and 3,319. A decides 5,461 poses I refuse; I decide 64 that A refuses.
c. Is A's "shift" the real one? A's reference computes the shift with A's own formula, so I derived the least translation of a line partner that makes the pair tangent separately (sigma.py; it uses |Pi p'| where A uses sqrt(|Pi p'|^2 + D^2), so A's is the smaller) and solved it at 40 digits on 480 line poses. Every A tangent has it at or under 1.10 eps (164 poses); every A transverse at or over 10.25 eps (185). Circle and cone: not derived, not checked.
d. A double root under the sign noise: not found. My fold poses are exact double roots (G' = G'' = 0 solved, then slid 0 to 1e-5 m): 12,960 poses, A never transverse with a critical value in the band. A's own families 0 to 9, fresh seeds 911 and 912, 1,575 poses, judged by my reference: no wrong answer from either form. I built no near-parallel double roots of my own beyond A's family 9, so A's stated gap is still open.
e. The least over phi missed, or a wrong branch: not found in b, c or d.
f. The winds of a tangent circle (read): they are not read. A tangent pose lists "one stand-in component whatever the rest of the section is" (section_cert.rs:1723-1727), and the Boolean returns Section::Tangent for any tangency that is not a point touch before it reads winds (section_cert.rs:1671-1676); offset_derive.rs:1021 returns SectionVerdict::Tangent. So A's changed test can read Tangent safely: in that pose D is 0.3 = |rho1 - rho2| along the whole core, tangent under either question. [false, false] is wrong as a claim (a tube circle winds on both tori), but no reader takes it as one.
g. One flaw in my own set: my "core through the cone's axis" breakers have a tube radius of 11 eps or less. A reads them transverse and is right; my reference counted the core piercing the cone as a critical value, and my form reads a torus thinner than eps tangent. I left that family out of every count above.

2. WHAT THE CALLERS DO NEAR A FOLD
Read: Tangent in the general stance becomes one stand-in loop with no carrier (torus.rs:1073, 1324); Transverse becomes Marched; undecided becomes SectionError::Escalated, which the Boolean also returns as Section::Tangent (section_cert.rs:1574-1575). So where A says tangent and I refuse, the Boolean gets the same class of refusal under a different name.
Run (zz_c.rs: pair_section, then carry with the march, under today's gap and A's), 78 fold and breaker poses with valid radii:
- A tangent, critical gap 10 eps or more (19): today the section refuses; with A one tangent stand-in, and carry refuses Unminted(Tangent).
- A transverse where I refuse (40): the march refused all 40 (CertificateEscalated 28, StepRefinementFailed 7, others 5). Today's gap refused 14 of them before the march.
- I read transverse where A refuses (19): the march refused 12; today's gap refused 7.
So A's question gives the march nothing it can use where I refuse. It names the refusal. Weak evidence, though: on easy poses far from any fold the same harness carried 1 of the 4 it finished (debug build, big random poses), so the march's refusals here say little about folds in particular. Parallel and square stances, where Tangent asks the closed-form arm for a touch, I did not run.

3. WHICH TO BUILD
Soundness: equal once A re-poses. Both are empirical; each of us removed wrong rules on the way (A four, I two).
What each refuses that is valid: A's refuses far less (b), and is no worse anywhere I measured.
Simplicity: about even. A's is today's sweep changed in place (349 lines), generic, already through the repo's 27 gap tests, and it keeps a sign read for root finding. Mine reads no sign, but needs the turn rule's constants, and one of them was wrong (4).
On the question itself: my transverse rule already asks A's question. My slope length is a lower bound on A's shift, so the two forms mean the same thing by transverse. They differ only on a pose within eps of tangent that has no critical value on the level: A says tangent, I refuse. Given 2, refusing buys nothing downstream, and A's answer is the band's usual meaning of Zero. README 1404-1406 already describes the slope margin as a bound on the sine of the crossing, so the text change is to what Zero means, not to what clears a cell. I did not check whether Ev ratified those sentences (git log -S finds them in 9c161d255, dddf8a85f, a2addf012; I did not trace a sign-off).
From mine, into A's: re-posing (required, a), and cells held as integer stations so corners do not widen at Interval.

4. MY C2, DERIVED (inferred; a reviewer can check each line)
Translate the partner by t, |t| = 1 m: w becomes w - t; p' and p'' do not move. rho = |Pi w|, n = Pi w / rho, h = w.d.
 d(rho) <= 1, d(h) <= 1, d(n) <= 1/rho
 rho' = n.Pi p', so d(rho') <= R/rho
 rho'' = n.Pi p'' + (|Pi p'|^2 - rho'^2)/rho, so |rho''| <= R + R^2/rho and d(rho'') <= R/rho + 3R^2/rho^2
Circle, G'' = 2(rho'^2 + (rho -+ r2) rho'' + h'^2 + h h''):
 C2 = 2[2R + 3R^2/rho + |rho -+ r2| (R/rho)(1 + 3R/rho)]
Cone, g = rho cos a -+ h sin a, G'' = 2(g'^2 + g g''), with d(g) <= 1, d(g') <= cos a R/rho, d(g'') <= cos a (R/rho + 3R^2/rho^2):
 C2 = 2[R + 3 cos a R^2/rho + D cos a (R/rho)(1 + 3R/rho)]
rho is taken at its least over the padded cell. This covers translations only; turning the partner's axis adds terms I have not derived.
Against what the probe used: the circle's, 4(R + D + |w|)(1 + R/rho)^2 (1 + r2/rho), is above the derived bound always. The cone's, 4(R + D)(1 + R/rho)^2, is BELOW it where D > 2R and rho < R/3.6, so my turn rule was unsound in that corner. No wrong answer showed, and few of my cone poses reach it.
Rows: the turn rule would read the same rows as today (clear and gap of CT_GAP, TT_GAP, KT_GAP) and retire pair_gap_turn_slope (gap.rs:141). If A's form is built it lands with nothing: A's tangent needs no C2.

NOT DONE
A's form with re-posing added (I did not edit A's code); circle and cone shift references of my own; near-parallel double roots of my own; the parallel and square stances; any other suite.
