. /root/.local/share/cad-work/review-12174-scratch/fam.sh
for e in 1e-9 1e-6 1.37e-12; do export CAD_TOLERANCE_EPS=$e; echo "### eps $e"
FAR=1 run s_$e smooth full 1500 1.0; FAR=1 run sp_$e smooth prism 1000 1.0; FAR=1 run ss_$e smooth full 1200 0.02; FAR=1 run rn_$e random full 700 0.02;  FAR=1 run sw_$e smooth reflex 500 1.0; done
