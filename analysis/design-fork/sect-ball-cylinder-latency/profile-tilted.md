# The tilted torus and block on the fit branch, profiled by the orchestrator (callgrind, 10⁹ instructions, 0.05 rad)

Whole process 15.03. `planar_run_winding` 6.23 (41 %): it wants which way a planar loop turns, reads it off a certified
area at 16 pieces a span, and takes that area twice, throwing the first away. This is a defect of the reader, filed and
dispatched. It confirms round-3-A's figure. The march and its proofs (`march_over_the_ball`) 3.60, of which the search for
branches (`past_the_gap`) 2.20 and the certificate (`finish_r3`) 1.49. Contacts 1.67. The finish's volumes 1.41.
With the winding read once at a coarse count, about 9 would be left for the four ovals; that is subtraction.
