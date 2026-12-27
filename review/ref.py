import sys,re
from compare import *
for f in faces(sys.argv[1]):
    if isinstance(f['qua'],str) and (f['R'][1] or isinstance(f['clo'],str)): 
        print(f['id'],f['R'],'off',mp.nstr(f['T'][8],3)); 
        for r in('f64','clo','qua'): print('   ',r, f[r] if isinstance(f[r],str) else 'ok')
    elif f['R'][1]==0 and isinstance(f['clo'],str) or f['R'][0]==0 and isinstance(f['f64'],str): print('SENT TO THE CLOSED FORM AND REFUSED',f['id'],f['R'],'off',mp.nstr(f['T'][8],3),f['clo'],f['f64'] if isinstance(f['f64'],str) else 'ok')
