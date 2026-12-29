D=/tmp/claude-0/s/229924427431/scratchpad/t3-review; . $D/env.sh
cargo nextest run --profile ci --ignore-default-filter --no-capture -p geom-brep --lib tests::zz_a_spheroids tests::zz_a_decided > $D/walks3.log 2>&1
S=nonormal,wrongturnend,askopen,undecidedpasses,oneend,anyrung
T3_MUT= timeout 2400 cargo nextest run --profile ci -p topo > $D/topo_plain.log 2>&1
T3_MUT=$S timeout 2400 cargo nextest run --profile ci -p topo > $D/topo_surv.log 2>&1
T3_MUT=anyturn timeout 2400 cargo nextest run --profile ci -p topo > $D/topo_anyturn.log 2>&1
T3_MUT=nogate timeout 2400 cargo nextest run --profile ci -p topo > $D/topo_nogate.log 2>&1
T3_MUT=$S timeout 3000 cargo nextest run --profile ci -p sweep --test all -E 'not test(/zz_/)' > $D/sweep_surv.log 2>&1
