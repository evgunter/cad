import json,sys
from collections import Counter
sys.path.insert(0, __import__('os').path.join(__import__('os').path.dirname(__file__), '..'))
import r2_10814_survey as R
T=json.load(open(sys.argv[1]))
pr={l.split()[1]:dict(x.split('=',1) for x in l.split()[2:]) for l in open(sys.argv[2]) if 'PANIC' not in l}
mn={l.split()[1]:dict(x.split('=',1) for x in l.split()[2:]) for l in open(sys.argv[3]) if 'PANIC' not in l}
c=Counter(); ex={}
def cls(said,ref,reader):
    if said.startswith('U'): return 'unread'
    if ref is None: return 'ans?'
    if (said=='T')==ref: return 'right'
    if reader in ('faces','arcs') and said=='F': return 'missed'
    return 'WRONG'
for n in pr:
    if n not in mn: continue
    for key,said in pr[n].items():
        reader,order=key.split('_')
        if reader.startswith('tang'): continue
        ref=R.READERS[reader]; ref=T[n][ref+'_'+order if ref=='opposite' else ref]
        m=mn[n][key]
        k=(reader,'main:'+cls(m,ref,reader),'pr:'+cls(said,ref,reader))
        if cls(m,ref,reader)=='ans?' and m!=said and not said.startswith('U'): k=(reader,'main:ans?','pr:OTHER-ans?')
        c[k]+=1; ex.setdefault(k,[]).append(n)
for k,v in sorted(c.items()): print(v,k,ex[k][:3] if 'WRONG' in str(k) or 'OTHER' in str(k) or (k[1]=='main:right' and k[2]=='pr:unread') else '')
