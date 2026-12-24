---
id: three-pair-section-node-rows-take-forty-cpu-minutes-each-at-1e-12
kind: issue
title: three pair_section node rows take forty CPU-minutes each at 1e-12
status: open
opened: 2026-12-19
---


Measured by PR 9607's second review, base and head alike (release, this
class of box): at ε 1e-12

- `geom-brep` `pair_section::two_loops_keep_their_sites_and_order_near_the_node`
  passed after 2,879 s on PR 9607's head and 3,180 s on its merge base
  (76 s at the default ε);
- `pair_section::near_the_node_no_site_reads_on_the_other_sheets_loop`
  and `pair_section::one_loop_keeps_its_order_near_the_node` were
  unfinished at 48 CPU-minutes on head and 43 on base when stopped.

That is past the nightly's 30-minute per-row end
(`.config/nextest-nightly.toml`), so main may be carrying them as a
TIMEOUT at 1e-12. PR 9607 did not move them (in debug at the default ε
they take 1,060–1,502 s on head and 1,448–1,968 s on base).

**Schedule**: green track's next pass over the nightly's 1e-12 job:
confirm against the nightly's record, then find where the node rows'
time goes at the finer ε.
