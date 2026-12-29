. /root/.local/share/cad-work/review-12174-scratch/fam.sh
for f in bite dimple; do for m in full mirror wedge; do run ${f}_$m $f $m 1500 1.0; for w in ok TogetherAxialCorner; do echo "     $w: $(grep "$w" ${f}_$m.ph.txt | grep -c PARTS) of $(grep "$w" ${f}_$m.ph.txt | grep -vc '^==') part on the way if the shrinking arc goes first"; done; done; done
