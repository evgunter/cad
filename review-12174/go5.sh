. /root/.local/share/cad-work/review-12174-scratch/fam.sh
for e in 1.37e-12 1e-9; do export CAD_TOLERANCE_EPS=$e; echo "### eps $e"; for m in full prism; do for sc in 1.0 0.02; do FAR=1 run c_${m}_${sc}_$e crease $m 4000 $sc; done; done; done
