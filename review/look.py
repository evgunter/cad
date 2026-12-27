import sys
from compare import *
ids=sys.argv[2:]
fs=[(f,check(f,f['id'].split(':')[2]=='1')) for f in faces(sys.argv[1])]
if not ids:
    for r,i in(('clo',0),('clo',1),('qua',0)):
        for w,f,c in sorted(((c[r][i][2],f,c) for f,c in fs if not isinstance(c[r],str)),key=lambda t:-t[0])[:6]: print(r,i,f['id'],'width',c[r][i][4],'ulps',w,'truth',mp.nstr(c['truth'][i],8),'len',mp.nstr(c['truth'][2],5),'off',mp.nstr(c['truth'][3],3),'far',mp.nstr(mp.sqrt(sum(x*x for x in f['T'][9:12])),5))
for f,c in fs:
    if f['id'] in ids or f['id'].split(':')[0]+':'+f['id'].split(':')[1] in ids:
        print(f['id'],f['R'],'far',mp.nstr(mp.sqrt(sum(x*x for x in f['T'][9:12])),5)); [print('  ',k,v if k!='truth' else [mp.nstr(x,17) for x in v]) for k,v in c.items()]
