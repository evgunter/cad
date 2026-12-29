. /root/.local/share/cad-work/review-12174-scratch/f3.sh
export TO=600
for sd in 31 32; do SEED=$sd FAR=1 three unl_$sd "pn po2" random unlike 1500 1.0; SEED=$sd three spun_$sd "pn po2" spike unlike 700 1.0;  SEED=$sd three tipun_$sd "pn po2" tip unlike 700 1.0; done
for m in full mirror wedge reflex; do SEED=33 three spike_$m "pn po2" spike $m 500 1.0; done
for m in full mirror wedge reflex moved; do SEED=21 FAR=1 three random_$m "pn po2" random $m 900 1.0; done
for m in full mirror wedge wmirror; do SEED=22 three tip_$m "pn po2" tip $m 500 1.0; done
for m in mirror wedge; do SEED=23 FLIP=1 three tipflip_$m "pn po2" tip $m 500 1.0; done
SEED=25 FAR=1 three random02_mirror "pn po2" random mirror 700 0.02
for e in 1e-6 1.37e-12; do export CAD_TOLERANCE_EPS=$e; for m in prism wedge mirror; do SEED=24 FAR=1 three smooth_${m}_$e "pn po2" smooth $m 700 1.0; done; SEED=26 FAR=1 HUGE=1 three huge_$e "pn po2" random full 700 1.0;SEED=26 FAR=1 HUGE=1 three hugew_$e "pn po2" random wedge 700 1.0; done
echo ALLDONE
