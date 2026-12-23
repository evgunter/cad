# gap3.py <pairs log>: gap2.py's reading under a table by the measure that says whether a floor helps: the shortest edge at the corner
import sys,re,subprocess
from gap import parse; from gap2 import corner,F
import numpy as np
print('''A certificate reads a corner by its angle in a cell that holds the corner and little else, so what
says whether a finer floor helps is THE SHORTEST EDGE AT THE CORNER, and not where the gap clears the band.
the_corners_offer_executes builds its refused body at eps 8.9991e-12; the other tests here run at 1e-9.

test\tpair\tvertex both hold\tshortest edge at the corner, m\tin eps\tgap / r at 1e-7 m (the_corners_offer_executes: at 1e-4 m, below which doubles do not hold it)''')
for c in parse(sys.argv[1]):
    f,g=c['f']; W=dict(g['v']); eps=8.9991e-12 if 'the_corners_offer' in c['t'] else 1e-9
    m=re.search(r'shared: Vertex\(VertexKey\((\w+)\)\)',c['ref']); sh=[m[1]] if m else sorted({k for k,_ in f['v']}&set(W))
    for k in sh or ['none']:
        if k=='none': r=['-','-','-']
        else:
            v=W[k]; e=min(corner(f,k)[1]+corner(g,k)[1]); A,B=F(f,v),F(g,v); q=1e-4 if eps<1e-9 else 1e-7; d=min(B.dist(A.ring(q)).min(),A.dist(B.ring(q)).min()); r=['%.3g'%e,'%.3g'%(e/eps),'shares an edge' if not m else '%.2g'%(d/q)]
        print(c['t'].split('::')[-1],c['pair'].replace('FaceKey',''),k,*r,sep='\t')
print(); sys.stdout.flush(); subprocess.run([sys.executable,'gap2.py',sys.argv[1]])
