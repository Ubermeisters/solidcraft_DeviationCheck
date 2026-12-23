"""Run the plugin without the app, in a private plugins and settings folder.
try.py <name> <script.json or design.sc> <reference body> <test body> [entry:{json}] ..."""
import json,subprocess,sys,time,zipfile,os,shutil
sys.stdout.reconfigure(encoding='utf-8')
R=os.path.dirname(os.path.dirname(os.path.abspath(__file__))).replace('\\','/'); CLI=shutil.which('solidcraft-cli') or 'C:/Program Files/SolidCraft/solidcraft-cli.exe'
name,src,ref,test=sys.argv[1:5]; W=f'{R}/build/try/{name}'; shutil.rmtree(W,ignore_errors=True); P,OUT=W+'/plugins',W+'/results'; os.makedirs(P); os.makedirs(OUT)
env={**os.environ,'SOLIDCRAFT_SETTINGS_DIR':W+'/settings'}; Z=W+'/deviation-check.zip'
with zipfile.ZipFile(Z,'w',zipfile.ZIP_DEFLATED) as z:
    for d,_,fs in os.walk(R+'/deviation-check'):
        for f in fs: z.write(os.path.join(d,f),os.path.relpath(os.path.join(d,f),R+'/deviation-check'))
L=json.load(open(R+'/deviation-check/plugin.json',encoding='utf-8'))['runtime']['limits']; base=[CLI,'--plugins-dir',P,'--keep-plugin-approvals']
def cli(a,t): return subprocess.run(base+a,capture_output=True,text=True,encoding='utf-8',timeout=t,env=env)
def ex(cmd,p):
    r=cli(['exec',cmd,json.dumps(p)],120)
    if r.returncode: sys.exit(f'{cmd} FAILED {r.stdout[-1500:]} {r.stderr[-1500:]}')
    return json.loads(r.stdout)
a=ex('plugin.install',{'path':Z,'dry_run':True}); a=a.get('approval') or a['result']['approval']
ex('plugin.install',{'path':Z,'approve':{'command_groups':['file'],'folders':[{'name':'results','path':OUT,'read':True,'write':True}],'fuel':L['fuel'],'memory_mib':L['memory_mib']}})
todo=sys.argv[5:] or ['measure-script:{}','show:{}','pointcloud.list','colors-script:{"tolerance":0.6,"middle":"custom","middle_custom":"#FFD400"}','show:{}','clear:{}','pointcloud.list']
steps=json.load(open(src)) if src.endswith('.json') else []; first=len(steps)
for t in todo:
    n,_,q=t.partition(':')
    if '.' in n: steps.append({'command':n,'params':json.loads(q or '{}')}); continue
    q=json.loads(q or '{}'); q={'reference':[{'type':'body','name':ref}],'test':[{'type':'body','name':test}],'folder':OUT,**q} if n.startswith('measure') else q
    steps.append({'command':'plugin.run','params':{'path':P+'/deviation-check','approval':a,'entry':n,'named':True,'params':q}})
json.dump(steps,open(W+'/run.json','w')); t0=time.time()
r=cli(['run',W+'/run.json',*([] if src.endswith('.json') else ['--in',src]),'--results','--timings','--allow-errors','--json-out',W+'/out.json'],580)
print('exit',r.returncode,'%.1f s'%(time.time()-t0),r.stderr[-1200:]); o=json.load(open(W+'/out.json',encoding='utf-8')); T=o.get('timings') or []
for i,x in enumerate(o.get('results') or []):
    if i<first: continue
    u=x.pop('usage',{}); s=json.dumps(x.get('result',x),ensure_ascii=False)
    if 'clouds' in x: s=f"{len(x['clouds'])} clouds {[c['name'] for c in x['clouds'][:2]]} properties {[p['name'] for p in x['clouds'][0]['properties']] if x['clouds'] else ''}"
    print(todo[i-first][:60],'| %.1f s'%(T[i]['ms']/1000 if i<len(T) else 0),'| guest %.1f s, %d MB'%(u.get('running_ms',0)/1000,u.get('memory_peak_bytes',0)/1e6),'|',s[:900])
if o.get('error'): print('ERROR',o['error'])
