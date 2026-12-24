(delta review of 10416) Head 481c378629 against its merge base 26b314e1b8.
VERDICT: the four MINORs are fixed, and I found nothing new wrong in the code. No MAJOR, no MINOR. Two corrections to the body.
1. COMPARISON, results and decision logs, sound and corrupted bodies. All identical (sure):
- f64, 17 bodies (cut cylinders, two shells, cavity, pole caps, tilted-cut balls, tori, lane sphere AGAINST its normal, two with its pole moved to a trim vertex, one rebuilt in place): 1305 lines each at 1e-6 and 1e-9. At 1e-12 the first 845 lines, then my time limit; four of the bodies were not reached (both double-cut cylinders and the two pole-on-trim ones), and the last was partial.
- Interval, two cut cylinders and a cut torus: 50 lines at each of 1e-6, 1e-9, 1e-12. Sym, the same bodies: 44 lines at 1e-6 and 1e-9, node ids left out (they differ between two runs of main).
- Still not covered: a sphere in the lane at Interval or Sym. It cannot be built: the boolean refuses the rod and ball (`NoLane` at that scalar) on both trees. Corrupted transversal and ball-and-rod bodies were not run on this head.
2. THE MINORs, by planted faults at 1e-6:
- MINOR 1 fixed (sure). Both finish doors losing the sharing: RED, on the finish and on the boolean's gate. `rounds` entering edges again: RED in sweep and in geom-brep. Check 7 ignoring what was entered: RED.
- MINOR 2 fixed (sure). Letting a torus past the early refusal: RED. `geometric` is now cheaper than main there.
- MINOR 3 fixed (likely). By reading only: the new topo row must go red if the pole rule goes, since its edge has no stored image. I did not plant it.
- MINOR 4 fixed (sure). Wrong sense: RED in sweep. `placed` losing `closed`: RED in the geom-brep zone row, run alone; nothing caught it before.
3. TIME, `validate_geometric` at 1e-9, main -> head, middle of three medians, quiet box, opt-level 1:
- cut torus 11.2 -> 9.9 ms (the other part 9.3 -> 8.0); its `geometric` 5.4 -> 3.9 ms.
- ball ∪ rod 2.59 -> 1.89 s; transversal ∪ 3.50 -> 2.44 s; transversal ∩ 3.41 -> 2.79 s (noisiest).
BODY, please correct: (a) "`gate ok`, every job run" is wrong. Run 51562384717 skipped `interval`, sym instrument, both demos jobs, python, viewer, step export (freecad) and font readers. (b) The bit-for-bit comparison listed as not run on this head is now this one, on my bodies and not the seven operations.
CI: the closure red is time alone, as the body says (6387 passed; one editor-core test over its bar, untouched here). `probe.yml` 51564923653 was still pending when I looked.
STYLE: both "most" findings are gone.
NOTE (sure): `lane_work_by` counts process-wide, so under plain `cargo test` the geom-brep row `a_face_entered_for_its_side_reads_its_volume_wherever_it_is_placed` is falsely red: 10 of 10 runs beside one neighbour, 0 of 10 alone. nextest (one process a test) is safe, the doc says so, and `ROUNDS_RUN` has the same terms. That row runs on its own thread, so a per-thread count like `WORK_SPENT` would do for it.
My harness and faults were local; the only new file on `lathe/review-10416` is this text, `review-delta-report.md`.
