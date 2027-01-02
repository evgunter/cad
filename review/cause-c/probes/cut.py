"""Cut a STEP file's reals to N significant digits, as sound-cones did: cut.py N eps in out."""
import re,sys
n,eps,i,o=int(sys.argv[1]),sys.argv[2],sys.argv[3],sys.argv[4]
def f(m):
    s='%.*g'%(n,float(m[0]))
    if 'e' in s: a,b=s.split('e'); return (a if '.' in a else a+'.')+'E'+str(int(b))
    return s if '.' in s else s+'.'
head,data=open(i).read().split('DATA;',1)
data='\n'.join(re.sub(r'(?<![#\w.])[-+]?\d+\.\d*(?:[eE][-+]?\d+)?',f,l) if 'UNCERTAINTY' not in l else re.sub(r'LENGTH_MEASURE\([^)]*\)','LENGTH_MEASURE(%s)'%eps,l) for l in data.split('\n'))
open(o,'w').write(head+'DATA;'+data)
