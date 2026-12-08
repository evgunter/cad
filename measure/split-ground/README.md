# The split-ground measurement (`embedwalk/split-ground-instrument-2`, not for merge)

`origin/main` at `0180fb7e18` merged into the 2026-11-25 instrument
(`embedwalk/split-ground-instrument`), its hooks re-applied on today's
`crates/topo/src/injective.rs`, `clearance.rs` and `validate.rs`: every
split the injectivity walk (`topo::clearance::embedded`) makes, recorded
with its reason, its parent, its depth and the seconds spent classifying
the pair; and the at-rest gate's ask (each solid against itself at depth
40 and 65,536 cell pairs) as a log-and-pass hook in
`AtRestBody::validate`. No verdict changes; with `CAD_SPLIT_GROUND` unset
nothing is asked or recorded.

Reasons: a touching pair's exit in `first_order` (`unpresented:`,
`both-presented:<last undecided margin's class>:`, `end:`, `stuck-both:`,
`lens-pencil:`, `walled`, `cusp`, `self-near-N-edges`), each with
`r<refine>`, each face's presentation state (`Local@<line>` names the
`Unpresented::Local` site in `injective.rs` on this branch; `P2-...` a
presentation in pieces) and the pair's extent (`ext=rounding:<hi>` where
four times the extent's upper end is below the band's escalation
threshold, so no rate a separator reads levers past it; `ext=ok:<hi>`;
`ext=none`). A distance pair's separation class and whether its faces
share a cell. Site codes: `13945`/`23945` a strip end's corner lean
decided reflex / undecided; `5EEVV` `present_plane`'s catch-all, a cell
holding `EE` edges and `VV` vertices.

Run on hosted CI: `probe.yml` on this branch sets `CAD_SPLIT_GROUND` and
uploads the log as the `split-ground-log` artifact.

```sh
gh workflow run probe.yml --ref embedwalk/split-ground-instrument-2 \
  -f package="topo mesh sweep editor-core" -f slow=true \
  -f filter="$(cat measure/split-ground/filter-*.txt | sed 's/)test(/) | test(/g')"
gh run download <run> -n split-ground-log -D $S/log
python3 measure/split-ground/sg-summ.py $S/log     # reasons, lineage, sites, fixed depth, extent class
python3 measure/split-ground/sg-tables.py $S/log   # the refusal-class table
python3 measure/split-ground/sg-groups.py $S/log   # splits by reason group and lineage
python3 measure/split-ground/sg-safe.py $S/log     # per refusing pair: each ground's first depth, what follows
python3 measure/split-ground/sg-dear.py $S/log     # each dear refusing ask by pair and reason
```

`log.tgz` is the 2026-11-25 run.
