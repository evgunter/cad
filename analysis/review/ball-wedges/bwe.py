import bw
scenes={k:f for k,f in bw.scenes.items() if not k.startswith('band') and int(''.join(c for c in k if c.isdigit()))%3==0}
