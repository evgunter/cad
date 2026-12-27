import sys
from compare import *
for f in faces(sys.argv[1]):
    c=check(f,True); t=c['truth']; a=float(t[0])
    s=lambda r: c[r] if False else (('REFUSED '+c[r].split('{')[0]+(' LoopClosed' if 'LoopClosed' in f[r] else '')+(' hard' if c[r].startswith('SphereLoop') else '')) if isinstance(c[r],str) else ('off %.1e'%c[r][0][1] if r=='f64' else 'width %.1e%s'%(c[r][0][4],' MISS' if c[r][0][0]>1 else '')))
    print('%-22s area %.2e strip<=%.1e | f64 %s | closed %s | quad %s'%(f['id'],a,float(t[2]*t[3])*max(1,float(f['T'][13]/f['T'][12])),s('f64') if f['R'][0]==0 or 'Kind' not in f['f64'] else '-',s('clo') if f['R'][1]==0 or 'Kind' not in f['clo'] else '-',s('qua')))
