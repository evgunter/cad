cd ~/w; while ! grep -q B3DONE ~/b3.log; do sleep 2; done; rm -f sw3.out mb.rv*.tsv
run(){ CAD_TOLERANCE_EPS=1e-9 xargs -P 4 -I{} timeout 120 ~/bin/$1 read {} 2>/dev/null | sort -k2; }
cut -f1 mb.list | NOVOL=1 run rv3-head > mb.rv3-head.tsv; echo mb >> sw3.out
ls el/*.step | run rv3-head > el.rv3-head.tsv; echo el >> sw3.out
bash sw2.sh rv3-head 4; echo sweep >> sw3.out
