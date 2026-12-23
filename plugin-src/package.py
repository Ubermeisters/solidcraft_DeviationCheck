"""Write the package's colour swatches and plugin.json."""
import json,os,struct,zlib,colorsys
D=os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))),'deviation-check')
S=os.path.join(D,'swatches'); os.makedirs(S,exist_ok=True)
for f in os.listdir(S): os.remove(os.path.join(S,f))
def png(name,color):
    n,r=64,10; rows=bytearray()
    for y in range(n):
        rows.append(0)
        for x in range(n):
            dx,dy=max(r-x,x-(n-1-r),0),max(r-y,y-(n-1-r),0); a=max(0,min(1,r+.5-(dx*dx+dy*dy)**.5)); rows+=bytes([*color(x/(n-1),y/(n-1)),round(255*a)])
    c=lambda t,d: struct.pack('>I',len(d))+t+d+struct.pack('>I',zlib.crc32(t+d))
    open(os.path.join(S,name),'wb').write(b'\x89PNG\r\n\x1a\n'+c(b'IHDR',struct.pack('>IIBBBBB',n,n,8,6,0,0,0))+c(b'IDAT',zlib.compress(bytes(rows),9))+c(b'IEND',b''))
rgb=lambda h: tuple(int(h[i:i+2],16) for i in(1,3,5))
colors=[('Red','#F0555F'),('Green','#55C864'),('Blue','#5082F5'),('Dark red','#731932'),('Navy','#1C2073'),('Magenta','#FF00AA')]
base=[('red','#E53935'),('orange','#FB8C00'),('yellow','#FDD835'),('lime','#9CCC3C'),('green','#2E9E44'),('teal','#00A99D'),('cyan','#22BFE6'),('blue','#1E63E9'),('violet','#7A45E0'),('pink','#EC5FA8')]
def mix(h,o,t): return '#%02X%02X%02X'%tuple(round(a+(b-a)*t) for a,b in zip(rgb(h),o))
colors+=[('Strong '+n,h) for n,h in base]+[('Pastel '+n,mix(h,(255,255,255),.55)) for n,h in base]+[('Deep '+n,mix(h,(0,0,0),.5)) for n,h in base]+[('White','#FFFFFF'),('Light gray','#C4C8CC'),('Gray','#808488'),('Black','#141618')]
assert len({h for _,h in colors})==len(colors)==len({n for n,_ in colors})
options=[]
for n,h in colors: f=h[1:].lower()+'.png'; png(f,lambda x,y,c=rgb(h): c); options.append({'const':h,'title':n,'x-solidcraft-swatch':'swatches/'+f})
png('custom.png',lambda x,y: tuple(round(255*v) for v in colorsys.hsv_to_rgb(x*.9,1-.6*y,1))); options.append({'const':'custom','title':'Custom color','x-solidcraft-swatch':'swatches/custom.png'})
fields=[('past_top','Above upper limit','#731932','Further out than the upper limit'),('top','At upper limit','#F0555F','The colors blend from here down to On target'),('middle','On target','#55C864','Within tolerance'),('bottom','At lower limit','#5082F5','The colors blend from here up to On target'),('past_bottom','Below lower limit','#1C2073','Further out than the lower limit'),('no_data','No reference data','#FF00AA','Used when the test item is colored')]
C={}
for k,t,d,x in fields:
    C[k]={'$ref':'#/$defs/color','title':t,'default':d,'description':x}
    C[k+'_custom']={'type':'string','title':t+' code','default':d,'description':'Six hex digits, for example #55C864','x-solidcraft-visible-when':{'field':k,'eq':'custom'}}
C['past_top'].update({'x-solidcraft-section':'Colors','x-solidcraft-section-open':True})
def num(t,d,x,**k): return dict(type='number',title=t,default=d,description=x,unit='mm',**k)
G={'upper':num('Upper limit',1.25,'Where the upper limit color is reached',**{'x-solidcraft-section':'Ranges'}),'tolerance':num('Tolerance',.25,'Anything this close counts as on target',minimum=0),'lower':num('Lower limit',-1.25,'Where the lower limit color is reached')}
def pick(t,d): return {'type':'array','title':t,'description':d,'minItems':1,'x-solidcraft-selection':{'version':1,'accept':['body']}}
def schema(title,props,label,req=()): return {'type':'object','title':title,'x-solidcraft-field-order':'declared','x-solidcraft-sections':'collapsible','x-solidcraft-submit-label':label,'required':list(req),'properties':props}
M={'reference':pick('Reference','What the part should match, such as a scan'),'test':pick('Test item','What you want to check, such as your model'),
 'color_on':{'type':'string','title':'Color the','default':'reference','oneOf':[{'const':'reference','title':'Reference'},{'const':'test','title':'Test item'}]},
 'folder':{'type':'string','title':'Results folder','description':'The folder you approved when installing the plugin','format':'directory','x-solidcraft-grant':'read'},**G,**C}
def e(n,s,**k): return {'name':n,'effect':'edit','input_schema':s,**k}
def plain(t): return {'type':'object','title':t}
def bar(*b): return {'widget':{'toolbar':[{'label':l,'icon':None,'entry':n} for l,n in b]}}
J={'id':'deviation-check','name':'Surface Deviation Check','version':'1.0.0','description':'Colors a scan or a model by how far the two are apart, with adjustable ranges and colors.','min_host_version':'0.70.0','updates':{'github':'Ubermeisters/solidcraft_DeviationCheck'},
 'capabilities':['commands@0.2','folders@0.1','forms@0.1','ui@0.1','user-storage@0.1','dialog@0.1'],'$defs':{'color':{'type':'string','oneOf':options}},
 'runtime':{'module':'deviation-check.wasm','commands':['file.save_mesh','pointcloud.insert','pointcloud.list','pointcloud.delete','browser.visibility'],
 'entries':[e('measure',schema('Surface Deviation',M,'Measure',['reference','test','folder']),job=True,dialog_hook=True,slots=[{'kind':'ribbon','name':'Inspect','label':'Surface Deviation','model_group':False}]),
  e('show',schema('Ready. Show the map?',{'hide_bodies':{'type':'boolean','title':'Hide the two bodies','description':'So only the colored map shows. Unhide bodies in the results panel brings them back.','default':True}},'Show map'),job=True,slots=[{'kind':'ribbon','name':'Inspect','label':'Show Last Map','model_group':False}]),e('start-colors',plain('Deviation Colors')),e('colors',schema('Deviation Colors',{**G,**C},'Apply colors'),job=True,dialog_hook=True,host_ui=False),e('clear',plain('Clear Deviation Map'),job=True),e('unhide-bodies',plain('Unhide Bodies')),e('hide-bodies',plain('Hide Bodies')),
  # The same two steps for scripts and agents, which have no window for the next dialog.
  e('measure-script',schema('Surface Deviation (script)',M,'Measure',['reference','test','folder']),job=True,host_ui=False),e('colors-script',schema('Deviation Colors (script)',{**G,**C},'Apply colors'),job=True,host_ui=False)],
 'ui':{'ui_version':1,'workspaces':[],'panels':[{'id':'deviation','title':'Deviation Results','zones':['right','left','bottom'],'initially_visible':False,'default_height':720,'layout':{'root':0,'nodes':[{'widget':{'group':[1,2,3]}},
  bar(('Unhide bodies','unhide-bodies'),('Hide bodies','hide-bodies')),bar(('Colors…','start-colors'),('Clear map, unhide bodies','clear')),
  {'widget':{'table':{'bind':'/results','row_id':'id','columns':[{'key':'item','label':'Result','unit':None},{'key':'value','label':'Value','unit':None}],'select':'none','on_select':None,'on_edit':None}}}]}}]},
 'permissions':{'command_groups':['file'],'files':[{'name':'results','read':True,'write':True}]},'limits':{'fuel':2000000000000,'memory_mib':3072,'deadline_ms':30000,'stack_kib':1024}}}
json.dump(J,open(D+'/plugin.json','w',encoding='utf-8',newline='\n'),indent=1,ensure_ascii=False); print(len(options),'swatches, plugin.json',os.path.getsize(D+'/plugin.json'),'bytes')
