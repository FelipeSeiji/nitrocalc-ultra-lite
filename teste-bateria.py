import ctypes as C, subprocess as sp,time,os,sys,csv,pathlib,statistics
X=C.CDLL('libX11.so.6')
X.XOpenDisplay.restype=C.c_void_p
d=C.c_void_p(X.XOpenDisplay(None))
def windows():
 for _ in range(12):
  try:return query()
  except sp.CalledProcessError:time.sleep(.15)
 raise RuntimeError("X11 ocupado")
def query():
 return {int(l.split()[0],16):l for l in sp.check_output(['xwininfo','-root','-tree']).decode().splitlines() if '"XCalc"' in l or '"NitroCalc Ultra Lite"' in l}
def key(s):
 e=(C.c_ulong*24)()
 e[0]=2;e[3]=d.value;e[4]=w;e[5]=X.XDefaultRootWindow(d);e[10]=X.XKeysymToKeycode(d,X.XStringToKeysym(s.encode()))<<32;e[11]=1
 X.XSendEvent(d,w,0,1,C.byref(e));X.XFlush(d)
def battery(k):return pathlib.Path('/sys/class/power_supply/BAT1',k).read_text().strip()
def snap():
 f=pathlib.Path('/proc',str(p.pid))
 return int((f/'schedstat').read_text().split()[0])/1e6,int((f/'smaps_rollup').read_text().split('Pss:')[1].split()[0])
def until(t):time.sleep(max(0,t-time.monotonic()))
import csv,statistics,collections,sys
from pathlib import Path
def report(path):
 data=list(csv.DictReader(open(path)))
 groups=collections.defaultdict(list)
 for r in data:
  if r['status']=='Discharging':groups[(r['app'],r['mode'])].append(r)
 full=len(groups)==4 and all(len(g)==180 for g in groups.values())
 text=['# Comparação na bateria', '', 'Rodada completa de 12 minutos.' if full else 'Rodada incompleta. Evite comparar grupos de durações diferentes.', '', '|Aplicativo|Modo|Segundos|Potência média do notebook (W)|Energia (Wh)|CPU do app (ms)|PSS mediana (KiB)|','|---|---|---:|---:|---:|---:|---:|']
 for (app,mode),g in sorted(groups.items()):
  cpu=sum(max(float(r['cpu_ms']) for r in g if r['block']==b) for b in set(r['block'] for r in g))
  w=[float(r['watts']) for r in g]
  ram=statistics.median([int(r['pss_KiB']) for r in g])
  text.append(f'|{app}|{mode}|{len(g)}|{statistics.mean(w):.3f}|{sum(w)/3600:.4f}|{cpu:.3f}|{ram:g}|')
 text+=['','A potência vem da tensão e corrente de BAT1, amostradas uma vez por segundo. Ela inclui tela, sistema, servidor gráfico e outros programas. Pequenas diferenças não provam economia de bateria do aplicativo. CPU e PSS referem-se apenas ao processo da calculadora.','', 'Cada bloco dura 90 segundos. Em uso, uma conta por segundo alterna 8−3, 9÷3, 7−9, 5÷2, 12−4 e 12÷4. O teste alterna a ordem dos programas e exclui o tempo de abertura.']
 Path(path).with_name('bateria.md').write_text('\n'.join(text)+'\n')

import atexit
secs=int(sys.argv[1])
atexit.register(report,sys.argv[2])
with open(sys.argv[2],'w',buffering=1) as log:
 out=csv.writer(log);out.writerow(['block','app','mode','second','charge_uAh','voltage_uV','current_uA','watts','cpu_ms','pss_KiB','status'])
 for block,(app,active) in enumerate([('Ultra',0),('XCalc',0),('XCalc',1),('Ultra',1),('Ultra',1),('XCalc',1),('XCalc',0),('Ultra',0)],1):
  time.sleep(.35);prev=windows()
  p=sp.Popen([os.path.expanduser('~/.local/bin/'+('xcalc' if app=='XCalc' else 'nitro-ultra'))])
  try:
   time.sleep(1)
   w,=set(windows())-set(prev)
   seq=['8','minus','3','Return']
   for k in seq:key(k)
   time.sleep(2)
   t=time.monotonic();base=snap()[0];powers=[]
   for i in range(secs):
    seq=[['8','minus','3','Return'],['9','slash','3','Return'],['7','minus','9','Return'],['5','slash','2','Return'],['1','2','minus','4','Return'],['1','2','slash','4','Return']][i%6]
    for j in range(len(seq)):
     until(t+i+j/len(seq))
     if active:key(seq[j])
    until(t+i+1)
    charge,v,a=[int(battery(k)) for k in ['charge_now','voltage_now','current_now']]
    status=battery('status');cpu,pss=snap();power=v*a/1e12
    out.writerow([block,app,'uso' if active else 'repouso',i+1,charge,v,a,power,round(cpu-base,3),pss,status]);powers.append(power)
    if status!='Discharging':sys.exit('fonte alterada')
    if charge<305000:sys.exit('carga baixa')
   print(block,app,active,statistics.mean(powers),cpu-base,pss,charge,status,flush=True)
  finally:
   p.terminate();p.wait()
