. /root/.local/share/cad-work/review-12174-scratch/fam.sh
until grep -q 'c_prism_0.02_1e-9 head' $S/go5.txt; do sleep 2; done
export CAD_TOLERANCE_EPS=1.37e-12; run n_prism crease prism 4000 1.0; run n_full crease full 3000 1.0; run n_wedge crease wedge 3000 1.0; run n_mirror crease mirror 3000 1.0
