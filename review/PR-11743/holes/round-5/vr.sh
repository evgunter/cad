f=$1; e=1e-9; case $f in kn/V[ab]*) e=1e-6;; esac
for s in 0.0625 0; do r=$(RVSHARE=$s NOVOL=1 CAD_TOLERANCE_EPS=$e timeout 60 rv5-dbg read $f 2>/dev/null | grep "^OK\|^ERR" | cut -c1-260); printf "%s | " "${r:0:3}" ; [ "${r:0:2}" = OK ] || m="$r"; done | sed "s#^#$f #"; echo " ${m:40:200}"
