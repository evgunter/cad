cd ~/.local/share/cad-work/r1
for m in fit_loose fit_never fit_nofall fit_nocut fit_noplace fit_nowithin; do ./mutrun.sh $m - ssi::fit ssi::refine ssi::ends pair_section::wiring; done
for m in grade_once grade_short grade_noown; do ./mutrun.sh $m - ssi::ends ssi::fit ssi::refine pair_section::wiring; done
for m in ref_nolimb3 ref_unsettled; do ./mutrun.sh $m - ssi::refine ssi::certify pair_section::wiring; done
for m in box_window box_droplast short_off short_cube; do ./mutrun.sh $m - ssi::certify ssi::refine pair_section::wiring; done
for m in wind_always wind_hi; do ./mutrun.sh $m - pair_section::winds pair_section::wiring; done
./mutrun.sh proj_go - pcurve_cache::projected
