import re
s=open('hbcmp3.py').read()
s=re.sub(r"^fonts=.*$","fonts=sorted(set(glob.glob('ext/**/*VF*.[ot]tf',recursive=True)+glob.glob('ext/**/Cantarell*',recursive=True)+glob.glob('ext/**/Cascadia*.ttf',recursive=True)));print(fonts)",s,flags=re.M)
exec(s)
