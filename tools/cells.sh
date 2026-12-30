#!/bin/bash
# cells.sh <bin> <test> <secs>: cells each chart_foot reads
B=$1; T=$2; S=$3
A1=$(nm -C $B | grep -E " [tT] geom_brep::edge_nurbs::chart_foot::<f64>$" | awk '{print "0x"$1}')
A2=$(nm -C $B | grep -E " [tT] geom::surfaces::inversion::proved$" | awk '{print "0x"$1}')
A3=$(nm -C $B | grep -E " [tT] .*NurbsSurface<f64>>::project_from_seed(_run)?$" | head -1| awk '{print "0x"$1}')
echo "$A1 $A2 $A3"
cat > /tmp/cells.gdb <<G
set pagination off
set confirm off
set print thread-events off
starti
python
import time
base=int([l.split()[0] for l in gdb.execute("info proc mappings",to_string=True).splitlines() if l.strip().startswith("0x")][0],16)
n=[0]; last=[None]; t0=time.time()
P=gdb.Breakpoint("*%#x"%(base+$A2),internal=True); P.silent=True; P.ignore_count=100000000
Q=gdb.Breakpoint("*%#x"%(base+${A3:-0}),internal=True); Q.silent=True; Q.ignore_count=100000000
class C(gdb.Breakpoint):
    def stop(self):
        print("foot",n[0],"proved",P.hit_count,"newton",Q.hit_count,"t %.2f"%(time.time()-t0),flush=True)
        P.hit_count=0; Q.hit_count=0; n[0]+=1
        return False
C("*%#x"%(base+$A1),internal=True)
end
continue
bt 6
kill
quit
G
timeout -s INT $S gdb -q -batch -x /tmp/cells.gdb --args $B $T --exact 2>&1 | grep -E "^foot|^test|Error|error" | cut -c1-160
