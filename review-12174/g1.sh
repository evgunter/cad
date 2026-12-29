. /root/.local/share/cad-work/review-12174-scratch/f3.sh
export TO=500
export CAD_TOLERANCE_EPS=1.37e-12
SEED=7 three cr_prism_s7 "pn po2 pm" crease prism 3000 1.0
SEED=8 FAR=1 three cr_prism_s8 "pn po2 pm" crease prism 3000 1.0
SEED=9 FAR=1 three cr_prism_s9_20mm "pn po2 pm" crease prism 3000 0.02
SEED=8 FAR=1 three cr_wedge_s8 "pn po2 pm" crease wedge 500 1.0
SEED=8 FAR=1 three cr_full_s8 "pn po2 pm" crease full 500 1.0
SEED=8 FAR=1 HUGE=1 three huge_full "pn po2 pm" random full 700 1.0
SEED=9 FAR=1 HUGE=1 three huge_wedge "pn po2 pm" random wedge 500 1.0
export CAD_TOLERANCE_EPS=1e-9
SEED=10 FAR=1 three cr_prism_9 "pn po2 pm" crease prism 2000 1.0
SEED=10 FAR=1 three cr_wedge_9 "pn po2 pm" crease wedge 400 1.0
SEED=11 FAR=1 HUGE=1 three huge_full_9 "pn po2 pm" random full 400 1.0
export CAD_TOLERANCE_EPS=1e-6
SEED=12 FAR=1 three cr_prism_6 "pn po2 pm" crease prism 2000 1.0
SEED=12 FAR=1 three sm_wedge_6 "pn po2 pm" smooth wedge 400 1.0
echo ALLDONE
