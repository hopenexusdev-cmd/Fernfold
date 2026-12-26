'use strict';
const $=id=>document.getElementById(id),F=$('frame'),desk=$('desk'),sheet=$('sheet'),box=$('box'),hover=$('hover'),props=$('props');
let lastPage=0,data,D,selected=[],pages={},id=0,z=1,zoom=0,preview=false,snap=false,pan=false,drag=null,typing=null,timeout,live=0,testing=false,rev=0;
const pick=()=>selected.at(-1),send=(op,x={})=>window.ipc.postMessage(JSON.stringify({op,id,...x}));
// The navigator is independent of the imported document. No UI state is serialized.
const glyphs={
 folder:'M3 6h7l2 2h9v11H3zM3 6V4h6l2 2',
 import:'M12 3v12m-5-5 5 5 5-5M4 15v5h16v-5',
 export:'M12 16V3m-5 5 5-5 5 5M4 15v5h16v-5',
 undo:'M9 5 3 11l6 6M3 11h11a6 6 0 0 1 6 6v2',
 redo:'M15 5l6 6-6 6m6-6H10a6 6 0 0 0-6 6v2',
 save:'M4 3h13l3 3v15H4zM8 3v6h8V3M8 20v-7h8v7',
 play:'M6 3l14 9-14 9z',copy:'M8 8h12v13H8zM4 15H3V3h12v1',
 left:'M3 4h18v16H3zM9 4v16',right:'M3 4h18v16H3zM15 4v16',
 pointer:'M5 3l15 10-7 1-4 7z',hand:'M6 12V6a1.5 1.5 0 0 1 3 0v5-7a1.5 1.5 0 0 1 3 0v7-6a1.5 1.5 0 0 1 3 0v6-4a1.5 1.5 0 0 1 3 0v8q0 6-6 6H9l-7-9q1-3 4 0z',
 grid:'M8 3v18M16 3v18M3 8h18M3 16h18',layers:'M2 8l10-5 10 5-10 5zM3 12l9 5 9-5M3 16l9 5 9-5',
 keys:'M2 5h20v14H2zM6 10h.2m3.8 0h.2m3.8 0h.2m3.8 0h.2M8 15h8',
 Section:'M3 4h18v16H3zM3 9h18M9 9v11',Box:'M4 4h16v16H4z',
 Text:'M4 7V4h16v3M12 4v16m-4 0h8',Button:'M3 7h18v10H3zM9 12h6',
 Input:'M3 7h18v10H3zM7 5v14',Radio:'M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0M15 12a3 3 0 1 1-6 0 3 3 0 0 1 6 0',
 Checkbox:'M4 4h16v16H4zM8 12l3 3 6-7',Select:'M3 6h18v12H3zM13 11l2 2 2-2M6 12h3',
 Parent:'M12 20V5m-6 6 6-6 6 6',front:'M8 8h12v12H8zM5 15H3V3h12v2',
 Paste:'M8 5H5v16h14V5h-3M8 3h8v5H8zM9 12h6M9 16h4',
 Duplicate:'M8 8h12v13H8zM4 15H3V3h12v1M11 14h6m-3-3v6',
 Delete:'M4 6h16M7 6l1 15h8l1-15M9 6V3h6v3m-5 4v7m4-7v7',
 Stack:'M3 3h18v4H3zM3 10h18v4H3zM3 17h18v4H3z',
 Row:'M3 3h4v18H3zM10 3h4v18h-4zM17 3h4v18h-4z',
 Grid:'M3 3h7v7H3zM14 3h7v7h-7zM3 14h7v7H3zM14 14h7v7h-7z',
 add:'M12 4v16M4 12h16',focus:'M4 9V4h5m6 0h5v5m0 6v5h-5m-6 0H4v-5M9 9h6v6H9z'
};
function icon(key){
 let svg=document.createElementNS('http://www.w3.org/2000/svg','svg');
 for(let [k,v] of Object.entries({class:'glyph',viewBox:'0 0 24 24',fill:'none',stroke:'currentColor','stroke-width':1.65,'stroke-linecap':'round','stroke-linejoin':'round','aria-hidden':true}))svg.setAttribute(k,v);
 let path=document.createElementNS(svg.namespaceURI,'path');path.setAttribute('d',glyphs[key]||glyphs.Box);svg.append(path);return svg
}
function command(parent,title,fn,key){
 let b=button(title,fn,parent);b.prepend(icon(key));return b
}
let inspector='Design',hand=false,scope=null,priorView=null;
function restoreView(){
 if(!priorView)return;
 let previous=priorView;priorView=null;
 zoom=previous.zoom;fit();desk.scrollTo(previous.x,previous.y)
}
function chooseTool(on){
 hand=on;document.body.classList.toggle('hand',on);
 $('hand').classList.toggle('active',on);$('pointer').classList.toggle('active',!on)
}
function navigatorTab(showLayers){
 $('layersTab').classList.toggle('active',showLayers);$('sectionsTab').classList.toggle('active',!showLayers);
 $('layers').hidden=$('layerHeader').hidden=!showLayers;$('sections').hidden=showLayers;
 $('search').value='';$('search').placeholder=showLayers?'Find a layer':'Find a section';
 layers()
}
function sectionLabel(n){
 if(!n)return 'Board';
 let title=n.querySelector('legend,h1,h2,h3,h4,strong,.title')||[...n.children].find(el=>el.innerText?.trim());
 return n.dataset.cvName||n.getAttribute('aria-label')||title?.innerText.trim().split('\n')[0].slice(0,48)||name(n)
}
function sectionList(){
 if(!D)return [];
 return [...D.body.querySelectorAll(sectionSelector)].filter(n=>n.getClientRects().length&&!locked(n))
}
function renderSections(){
 let list=$('sections'),query=$('search').value.toLowerCase(),scroll=list.scrollTop;
 list.replaceChildren();
 let sections=sectionList();
 for(let n of sections){
  let label=sectionLabel(n);if(!label.toLowerCase().includes(query))continue;
  let b=button('',()=>{if(scope&&!scope.contains(n))setFocus(null);chooseTool(false);select(n);reveal(n)},list);
  b.title=label;b.append(icon('Section'));textLine(b,'span',label);textLine(b,'small',String(n.children.length));
  b.classList.toggle('active',n===container());
  let parent=n.parentElement.closest(sectionSelector);if(parent)b.style.paddingLeft='24px';
  b.onpointerenter=()=>{if(!drag&&pick()!==n){hover.hidden=false;rect(n,hover)}};b.onpointerleave=()=>hover.hidden=true;
  b.ondragover=e=>{if(!canContain(n))return;e.preventDefault();showTarget(n,'Inside')};
  b.ondragleave=()=>showTarget(null);
  b.ondrop=e=>{
   e.preventDefault();showTarget(null);
   let k=e.dataTransfer.getData('text/plain');
   if(Object.hasOwn(library,k)){if(scope&&!scope.contains(n))setFocus(null);insert(k,n)}
  }
 }
 if(!list.childElementCount)textLine(list,'p',query?'No matching sections.':"Start with a section below or select a box and choose Use as section.");
 list.scrollTop=scroll
}
function reveal(n){
 let r=n.getBoundingClientRect();
 if(r.bottom<0||r.top>F.clientHeight||r.right<0||r.left>F.clientWidth)n.scrollIntoView({block:'nearest',inline:'nearest',behavior:'instant'});
 outline()
}
function setFocus(n){
 scope=n;
 if(n){
  priorView??={zoom,x:desk.scrollLeft,y:desk.scrollTop};
  reveal(n);
  let r=n.getBoundingClientRect();
  zoom=clamp(Math.min((desk.clientWidth-120)/r.width,(desk.clientHeight-100)/r.height),.1,3);
  fit();
  let board=sheet.getBoundingClientRect(),view=desk.getBoundingClientRect();
  desk.scrollBy(board.left-view.left+(r.x+r.width/2)*z-desk.clientWidth/2,board.top-view.top+(r.y+r.height/2)*z-desk.clientHeight/2)
 }else restoreView();
 showScope();if(D)layers();trail()
}
function showScope(){
 if(scope&&(!scope.isConnected||!scope.getClientRects().length||locked(scope))){
  scope=null;restoreView()
 }
 $('shade').hidden=!scope||preview;if(scope)rect(scope,$('shade'))
}
function trail(){
 let nav=$('trail');nav.replaceChildren();
 button('Board',()=>{setFocus(null);select(null)},nav);
 let path=[];
 for(let n=pick();n&&n!==D.body;n=n.parentElement){
  if(n===pick()||n.matches(sectionSelector))path.unshift(n)
 }
 for(let n of path.slice(-4)){
  nav.append('›');button(n.matches(sectionSelector)?sectionLabel(n):name(n),()=>select(n),nav)
 }
 if(scope)button('Exit focus',()=>{setFocus(null);details()},nav).id='exitFocus'
 $('dest').textContent='Into '+sectionLabel(container());$('dest').title=$('dest').textContent
}
function layoutChoice(parent,n){
 let row=document.createElement('div');row.className='layouts';parent.append(row);
 let cs=n&&D.defaultView.getComputedStyle(n);
 let current=cs?.display==='grid'?'Grid':cs?.display==='flex'?(cs.flexDirection.startsWith('column')?'Stack':'Row'):'';
 for(let key of ['Stack','Row','Grid']){
  let b=command(row,key,()=>{
   let section=n;
   if(!section){
    section=makePiece('Section');place(section,null);
    section.style.width=key==='Stack'?'340px':'min(480px, 90%)'
   }
   section.style.setProperty('display',key==='Grid'?'grid':'flex','important');
   if(key==='Grid')section.style.setProperty('grid-template-columns','repeat(2,minmax(0,1fr))','important');
   else{
    section.style.setProperty('flex-direction',key==='Row'?'row':'column','important');
    section.style.setProperty('flex-wrap',key==='Row'?'wrap':'nowrap','important')
   }
   saveEdit();select(section)
  },key);b.classList.toggle('active',key===current)
 }
}
function inspectorGroup(title){
 let g=document.createElement('div');g.className='group';props.append(g);textLine(g,'h3',title);return g
}
function startPanel(){
 textLine(props,'h2','Page');
 let summary=document.createElement('div');summary.className='summary';props.append(summary);
 textLine(summary,'strong',titles[id]);textLine(summary,'small',$('size').value);
 let block=inspectorGroup('New section');
 textLine(block,'p','Choose a layout, then add controls from Insert.').className='instruction';layoutChoice(block,null);
 if(clipboard.length)command(block,'Paste on board',paste,'Paste').className='start';
 let quick=inspectorGroup('Quick actions');
 command(quick,'Open a project',()=>$('open').click(),'folder').className='start';
 command(quick,'Import HTML, XML or image',()=>$('import').click(),'import').className='start';
 command(quick,'Go to blank board',()=>go(18),'add').className='start';
 let tips=inspectorGroup('Select and edit');
 textLine(tips,'p','Pick a section on the left or click a detail on the board. Double-click text to rewrite it.').className='instruction';
 textLine(tips,'p','Use Corners to round edges and Free shape to move or add points.').className='instruction'
}
function setupInspector(n){
 let top=document.createElement('div');top.className='sectionTop';props.append(top);
 let group=n.matches(sectionSelector);
 let title=selected.length>1?selected.length+' layers':group?sectionLabel(n):name(n);
 let h=textLine(top,'h2',title);h.title=title;
 if(group&&selected.length===1)command(top,scope===n?'Exit':'Focus',()=>{setFocus(scope===n?null:n);details()},'focus');
 let row=document.createElement('div');row.className='actions';props.append(row);
 for(let [title,fn,key,tip] of [
  ['Parent',()=>select(n.parentElement),'Parent','Select parent'],
  ['Bring to front',front,'front','Bring to front · Ctrl+Shift+]'],
  ['Copy',copy,'copy','Copy · Ctrl+C'],['Paste',paste,'Paste','Paste · Ctrl+V'],
  ['Duplicate',duplicate,'Duplicate','Duplicate · Ctrl+D'],['Delete',remove,'Delete','Delete']
 ]){
  let b=command(row,'',fn,key);b.title=tip;b.setAttribute('aria-label',title);
  if(title==='Parent')b.disabled=n.parentElement===D.body||n===scope;
  if(title==='Paste')b.disabled=!clipboard.length;
  if(title==='Delete')b.className='danger'
 }
 if(selected.length>1){layoutPanel(n);return}
 let tabs=document.createElement('div');tabs.className='tabs';props.append(tabs);
 for(let key of ['Design','Arrange','Style']){
  let b=button(key,()=>{mode='';inspector=key;outline();details()},tabs);b.classList.toggle('active',key===inspector)
 }
 if(inspector==='Arrange'){layoutPanel(n);return}
 if(inspector==='Style')return true;
 shapePanel(n);
 if(group){
  let g=inspectorGroup('Section layout');layoutChoice(g,n);
  let label=textLine(g,'label','Gap'),v=document.createElement('input');v.type='number';v.min=0;v.value=parseFloat(D.defaultView.getComputedStyle(n).gap)||0;
  v.onchange=()=>changeField(()=>n.style.setProperty('gap',Math.max(0,+v.value)+'px','important'));label.append(v);
  let cs=D.defaultView.getComputedStyle(n);
  if(['flex','grid'].includes(cs.display)){
   for(let [caption,k,options] of [
    ['Align items','align-items',['normal','start','center','end','stretch']],
    ['Distribute','justify-content',['normal','start','center','end','space-between','space-around','space-evenly']]
   ]){
    let label=textLine(g,'label',caption),select=document.createElement('select');
    let current=cs.getPropertyValue(k);
    for(let option of new Set([...options,current]))select.add(new Option(option.replaceAll('-',' '),option));
    select.value=current;select.onchange=()=>changeField(()=>n.style.setProperty(k,select.value,'important'));label.append(select)
   }
  }
  let tree=inspectorGroup('Contents');
  for(let c of n.children){
   if(!c.getClientRects().length||locked(c))continue;
   let b=command(tree,'',()=>select(c),c.dataset.piece||'Box');b.className='member';textLine(b,'span',name(c))
  }
  if(tree.children.length===1)textLine(tree,'small','Insert a control to add it here.')
 }else if(n.matches('div,header,nav,footer,aside')){
  command(props,'Use as section',()=>modify(()=>n.dataset.piece='Section'),'Section').className='start'
 }
 inspectorGroup('Size');
 return true
}
function setupChrome(){
 for(let b of document.querySelectorAll('[data-icon]')){
  b.prepend(icon(b.dataset.icon));if(!b.textContent&&!b.hasAttribute('aria-label'))b.setAttribute('aria-label',b.title)
 }
 $('sectionsTab').onclick=()=>navigatorTab(false);$('layersTab').onclick=()=>navigatorTab(true);
 $('board').onclick=()=>{setFocus(null);select(null)};
 $('keys').onclick=()=>$('shortcuts').showModal();$('closeKeys').onclick=()=>$('shortcuts').close();
 $('files').onclick=()=>$('fileMenu').hidden=!$('fileMenu').hidden;
 document.addEventListener('click',e=>{if(!e.target.closest('#files'))$('fileMenu').hidden=true});
 $('hand').onclick=()=>chooseTool(true);$('pointer').onclick=()=>chooseTool(false);
 for(let side of ['Left','Right'])$('toggle'+side).onclick=()=>{
  document.body.classList.toggle('no'+side);
  if(innerWidth<=870)document.body.classList.add(side==='Left'?'noRight':'noLeft');fit()
 };
 if(innerWidth<=870)document.body.classList.add('noLeft','noRight')
}
setupChrome();

function note(s){$('msg').textContent=s;$('msg').hidden=false;clearTimeout(timeout);timeout=setTimeout(()=>$('msg').hidden=true,2500)}
function button(s,fn,el=props){let b=document.createElement('button');b.textContent=s;b.onclick=fn;el.append(b);return b}
function safe(body){
 for(const n of body.querySelectorAll('script,link,meta,iframe,frame,object,embed,base,video,audio,foreignObject,style,template,animate,set'))n.remove();
 for(const n of body.querySelectorAll('*'))for(const a of [...n.attributes]){
 let k=a.name.toLowerCase(),v=a.value.trim();
 if(k.startsWith('on')||['srcdoc','formaction','action','srcset','autofocus','contenteditable','ping','target'].includes(k)||((k==='href'||k==='xlink:href')&&!v.startsWith('#')&&!routes.includes(v))||(k==='src'&&!/^data:image\/(png|webp|jpe?g|gif);base64,/i.test(v)))n.removeAttribute(a.name)}
}
function blank(){return {html:'<body style="margin:0;color:#19253c;font:16px Segoe UI;background:white"><main style="min-height:100vh;position:relative"></main></body>',attrs:[],css:''}}
function page(){let a=data.list[id]||blank();if(!pages[id])return a;return {...a,...JSON.parse(pages[id])}}
function make(a,exporting=false){
 let safeAttr=new Set(['lang','dir','id','data-scroll-behavior','data-app-theme','data-build-mode','style','class','data-sidebar-collapsed']);
 // Preserve the live responsive variables at the chosen export dimensions.
 let rootAttrs=a.attrs;
 if(exporting&&D?.documentElement.hasAttribute('style')){
  rootAttrs=a.attrs.filter(([k])=>k!=='style').concat([['style',D.documentElement.getAttribute('style')]])
 }
 let attrs=rootAttrs.filter(([k])=>safeAttr.has(k)).map(([k,v])=>k+'="'+String(v).replaceAll('&','&amp;').replaceAll('"','&quot;')+'"').join(' ');
 let css=a.css.replace(/url\("\/(.*?)"\)/g,(m,s)=>data.assets[s]?'url("'+data.assets[s]+'")':'none').replace(/<\/style/ig,'');
 let doc=new DOMParser().parseFromString(a.html,'text/html');safe(doc.body);
 return '<!doctype html><html '+attrs+'><head><meta charset=utf-8><meta name=viewport content="width=device-width,initial-scale=1"><meta http-equiv="Content-Security-Policy" content="default-src \'none\';style-src \'unsafe-inline\';img-src data:;font-src data:;form-action \'none\';base-uri \'none\'"><style>'+css+'\n[data-piece]{box-sizing:border-box}[data-cv-hidden]{display:none!important}</style></head>'+doc.body.outerHTML+'</html>'
}
function saveEdit(){if(preview)return;
 let b=D.body.cloneNode(true);b.querySelectorAll('[data-selected-cv]').forEach(n=>n.removeAttribute('data-selected-cv'));
 let state={html:b.outerHTML,size:$('size').value};if(id===19){let prev=page();state.css=prev.css;state.attrs=prev.attrs;state.size=$('size').value}
 let html=JSON.stringify(state);if(html===pages[id])return;pages[id]=html;send('edit',{html});layers();outline()
}
function fit(){
 let [w,h]=$('size').value.split(' × ').map(Number);let margin=preview?0:60;
 z=(!preview&&zoom)||Math.max(.05,Math.min((desk.clientWidth-margin)/w,(desk.clientHeight-margin)/h,1));
 Object.assign(F.style,{width:w+'px',height:h+'px',transform:'scale('+z+')'});
 Object.assign(sheet.style,{width:w*z+'px',height:h*z+'px',marginTop:Math.max(0,Math.floor((desk.clientHeight-h*z)/2))+'px',marginLeft:Math.max(0,Math.floor((desk.clientWidth-w*z)/2))+'px'});
 $('scale').textContent=Math.round(z*100)+'%';if(D){let st=D.documentElement.style;if(st.getPropertyValue('--app-viewport-width')){st.setProperty('--app-viewport-width',w+'px');st.setProperty('--app-viewport-height',h+'px');st.setProperty('--app-ui-scale',w>1024?Math.min(1.25,Math.max(.85,Math.min(w/1440,h/900))):1)}outline()}
}
function go(n){
 end();pan=false;finish();scope=null;if(priorView){zoom=priorView.zoom;priorView=null}chooseTool(false);mode='';inspector='Design';$('search').value='';showTarget(null);mapping.clear();selected=[];id=Number(n);if(!titles[id]){id=18;note('This project needs its original screen library')}D=null;box.hidden=hover.hidden=true;$('pages').value=id;$('screen').textContent=titles[id];let seq=++rev;
 let a=page();if(a.size&&[...$('size').options].some(o=>o.value===a.size))$('size').value=a.size;else if(id<18&&$('size').value==='390 × 844'&&lastPage===19)$('size').value='1536 × 900';lastPage=id;
 F.onload=()=>{if(seq!==rev)return;D=F.contentDocument;fit();attach();select(null);desk.scrollTo(0,0);if(testing)test()};
 F.srcdoc=make(a)
}
function name(n){if(!n)return 'Page';if(n.dataset.cvName)return n.dataset.cvName;let t=n.tagName.toLowerCase();let label=n.dataset.piece||({svg:'Icon',a:'Link',button:'Button',section:'Section',input:n.type,div:n.children.length?'Box':'Text'})[t]||t;return label+'  '+(n.getAttribute('placeholder')||n.textContent||'').trim().replace(/\s+/g,' ').slice(0,28)}
const mapping=new Map(),folded=new WeakSet(),target=$('target');
const sectionSelector='section,article,fieldset,[data-piece="Section"],.card,form';
const canContain=n=>n?.matches(sectionSelector+',main,div,header,footer,aside,nav')&&!n.closest('[data-locked],[data-cv-lock],[data-cv-hidden]');
const locked=n=>n.closest('[data-locked],[data-cv-lock]');
const level=n=>n?Number(D.defaultView.getComputedStyle(n).zIndex)||0:0;
function stack(parent){
 // Equal z-indices paint later siblings on top. Keep the HTML order untouched.
 return [...parent.children].reverse().sort((a,b)=>level(b)-level(a))
}
function setLevel(n,zIndex){
 if(D.defaultView.getComputedStyle(n).position==='static')n.style.setProperty('position','relative','important');
 n.style.setProperty('z-index',zIndex,'important')
}
function orderLayers(parent,items,before){
 let order=stack(parent).filter(n=>!items.includes(n)&&!n.matches('[data-locked]'));
 let index=before?order.indexOf(before):order.length;
 if(index<0)return;
 // Leave space below zero-free layers so the parent's background never covers them.
 let low=Math.max(0,level(order[index])||0);
 for(let n of items.slice().reverse())setLevel(n,++low);
 for(let i=index-1;i>=0;i--){
  if(level(order[i])>low)break;
  setLevel(order[i],++low)
 }
}
function arrange(direction){
 let parents=new Set(selected.map(n=>n.parentElement));
 for(let parent of parents){
  let list=stack(parent).filter(n=>!n.matches('[data-locked]'));
  let items=list.filter(n=>selected.includes(n)),rest=list.filter(n=>!selected.includes(n));
  let start=list.indexOf(items[0]),last=list.indexOf(items.at(-1));
  let index={front:0,back:rest.length,up:Math.max(0,start-1),down:Math.min(rest.length,last+2-items.length)}[direction];
  if(index===start&&last-start===items.length-1)continue;
  orderLayers(parent,items,rest[index])
 }
 saveEdit();selectGroup()
}
function flag(n,key){
 if(n===scope)setFocus(null);
 if(n.hasAttribute(key))n.removeAttribute(key);else n.setAttribute(key,'');
 select(null);saveEdit();
 if(!locked(n)&&!n.closest('[data-cv-hidden]'))select(n)
}
function showTarget(n,label){
 target.hidden=!n;
 if(n){rect(n,target);target.dataset.label=label+' '+name(n)}
}
function layerDrop(e,n,row){
 let p=(e.clientY-row.getBoundingClientRect().top)/row.offsetHeight;
 return canContain(n)&&p>.25&&p<.75?'inside':p<.5?'above':'below'
}
function layerEvents(row,n,b){
 b.draggable=true;
 b.ondragstart=e=>{
  e.dataTransfer.setData('application/x-canvas-node','1');
  if(!selected.includes(n))select(n)
 };
 row.ondragover=e=>{
  let mode=layerDrop(e,n,row);
  if(e.dataTransfer.types.includes('application/x-canvas-node')&&selected.some(item=>item.contains(n)))return;
  if(mode!=='inside'&&n.parentElement!==D.body&&!canContain(n.parentElement))return;
  e.preventDefault();row.dataset.drop=mode;showTarget(n,{inside:'Inside',above:'In front of',below:'Behind'}[mode])
 };
 row.ondragleave=e=>{if(!row.contains(e.relatedTarget)){delete row.dataset.drop;showTarget(null)}};
 row.ondrop=e=>{
  e.preventDefault();let mode=row.dataset.drop;delete row.dataset.drop;showTarget(null);
  if(!mode)return;
  let parent=mode==='inside'?n:n.parentElement,k=e.dataTransfer.getData('text/plain');
  if(Object.hasOwn(library,k)){
   insert(k,parent);
   if(mode==='inside')return
  }else if(!e.dataTransfer.getData('application/x-canvas-node')||selected.some(item=>item.contains(n)))return;
  parent=destination(parent);
  let rest=stack(parent).filter(v=>!selected.includes(v));
  for(let item of selected)if(item.parentElement!==parent){inFlow(item);parent.append(item)}
  if(mode!=='inside')orderLayers(parent,selected,rest[rest.indexOf(n)+(mode==='below'?1:0)]);
  folded.delete(parent);saveEdit();selectGroup()
 }
}
function layers(){
 if(!D)return;
 showScope();renderSections();
 let l=$('layers'),y=l.scrollTop,group=document.createDocumentFragment(),query=$('search').value.toLowerCase();
 mapping.clear();
 function add(n,depth){
  if(n.matches('option,br,svg *,[data-locked],style,script'))return;
  let hidden=n.hasAttribute('data-cv-hidden'),fixed=n.hasAttribute('data-cv-lock');
  if(!hidden&&!n.getClientRects().length)return;
  let expandable=!hidden&&!fixed&&!n.matches('svg,select')&&n.children.length>0;
  let txt=name(n);
  if(txt.toLowerCase().includes(query)){
   let row=document.createElement('div');row.className='layer'+(hidden||fixed?' muted':'');
   row.style.paddingLeft=Math.min(depth,6)*9+'px';group.append(row);
   if(expandable){
    let arrow=button(folded.has(n)?'▸':'▾',()=>{if(folded.has(n))folded.delete(n);else folded.add(n);layers()},row);
    arrow.title=folded.has(n)?'Expand':'Collapse'
   }else row.style.paddingLeft=21+Math.min(depth,6)*9+'px';
   let b=button(txt,e=>{if(!hidden&&!fixed){select(n,e.shiftKey);reveal(n)}},row);
   b.title=txt+' · z '+level(n);b.className='label';b.classList.toggle('active',selected.includes(n));mapping.set(n,b);
   if(!hidden&&!fixed)layerEvents(row,n,b);
   for(let [key,on,icon,title] of [['data-cv-lock',fixed,fixed?'▣':'◇',fixed?'Unlock':'Lock'],['data-cv-hidden',hidden,hidden?'–':'◉',hidden?'Show':'Hide']]){
    let toggle=button(icon,()=>flag(n,key),row);toggle.title=title+' '+txt;toggle.className='toggle'+(on?' on':'')
   }
  }
  if(expandable&&(query||!folded.has(n)))for(let child of stack(n))add(child,depth+1)
 }
 if(scope)add(scope,0);else for(let n of stack(D.body))add(n,0);
 if(!group.childElementCount)textLine(group,'p','No matching layers.');
 l.replaceChildren(group);l.scrollTop=y
}
// Shape handles live outside the iframe. Only real CSS is persisted.
const shape=$('shape'),corners=['top-left','top-right','bottom-right','bottom-left'];
const square=[[0,0],[100,0],[100,100],[0,100]];
let mode='',linked=false;
const clamp=(v,a,b)=>Math.max(a,Math.min(b,v));
const round=v=>Math.round(v*100)/100;
function toolRow(parent,actions){
 let row=document.createElement('div');row.className='strip';parent.append(row);
 for(let [title,fn,tip] of actions){
  let b=button(title,fn,row);if(tip)b.title=tip
 }
 return row
}
function textLine(parent,tag,text){
 let el=document.createElement(tag);el.textContent=text;parent.append(el);return el
}
function dimensions(n){
 let r=n.getBoundingClientRect(),s=n.currentCSSZoom||1;
 return [r.width/s,r.height/s]
}
function radii(n){
 let cs=D.defaultView.getComputedStyle(n),max=Math.min(...dimensions(n))/2;
 return corners.map(c=>{
  let v=cs.getPropertyValue('border-'+c+'-radius').split(' ')[0];
  return Math.min(max,(parseFloat(v)||0)*(v.endsWith('%')?max/50:1))
 })
}
function points(n){
 let path=D.defaultView.getComputedStyle(n).clipPath;
 if(!path.startsWith('polygon('))return square.map(p=>p.slice());
 let size=dimensions(n),list=path.slice(8,-1).split(',').map(pair=>pair.trim().split(/\s+/).map((v,i)=>
  v.endsWith('%')?parseFloat(v):parseFloat(v)*100/size[i]));
 return list.length>=3&&list.every(p=>p.length===2&&p.every(Number.isFinite))?list:square.map(p=>p.slice())
}
function polygon(n,list){
 n.style.setProperty('clip-path','polygon('+list.map(([x,y])=>round(x)+'% '+round(y)+'%').join(', ')+')','important')
}
function setRadius(n,i,r,all){
 n.style.setProperty(all?'border-radius':'border-'+corners[i]+'-radius',r+'px','important')
}
function switchMode(next){
 mode=next;outline();details();hover.hidden=true
}
function shapePanel(n){
 let panel=document.createElement('div');panel.className='shapeTools';props.append(panel);
 textLine(panel,'h3','Shape');
 let modes=toolRow(panel,[['Resize',()=>switchMode('')],['Corners',()=>switchMode('corners')],['Free shape',()=>switchMode('points')]]);
 modes.children[mode==='points'?2:mode?1:0].classList.add('active');
 if(!mode){
  textLine(panel,'small','Drag a square to resize. Choose Corners or Free shape to change the outline.');
  return
 }
 if(mode==='corners'){
  textLine(panel,'small','Drag a circle inward to round that corner. Shift adjusts all four.');
  let label=textLine(panel,'label','Link all corners'),check=document.createElement('input');check.type='checkbox';check.checked=linked;
  check.onchange=()=>linked=check.checked;label.append(check);
  let fields=document.createElement('div');fields.className='pair';panel.append(fields);
  let values=radii(n);
  for(let i of [0,1,3,2]){
   let l=textLine(fields,'label',['TL','TR','BR','BL'][i]),input=document.createElement('input');
   input.type='number';input.value=round(values[i]);input.min=0;input.title=corners[i]+' radius in pixels';
   input.onchange=()=>{setRadius(n,i,Math.max(0,Number(input.value)),linked);saveEdit();details()};l.append(input)
  }
  if(n.children.length){
   let clip=textLine(panel,'label','Clip contents at corners'),toggle=document.createElement('input');toggle.type='checkbox';
   toggle.checked=['hidden','clip'].includes(D.defaultView.getComputedStyle(n).overflow);
   toggle.onchange=()=>{n.style.setProperty('overflow',toggle.checked?'clip':'visible','important');saveEdit()};clip.append(toggle)
  }
  if(D.defaultView.getComputedStyle(n).clipPath!=='none')textLine(panel,'small','A custom outline is also active. Reset shape to remove it.')
 }else{
  textLine(panel,'small','Drag solid points. Click or drag a white midpoint to add a cut. Double-click a solid point to remove it.');
  let preset=list=>{polygon(n,list);saveEdit();details()};
  toolRow(panel,[['Diamond',()=>preset([[50,0],[100,50],[50,100],[0,50]])],
   ['Slant',()=>preset([[15,0],[100,0],[85,100],[0,100]])],
   ['Notch',()=>preset([[0,0],[100,0],[85,50],[100,100],[0,100]])]])
 }
 toolRow(panel,[['Reset shape',()=>{
  n.style.setProperty('clip-path','none','important');setRadius(n,0,0,true);saveEdit();details()
 }],['Done',()=>switchMode('')]])
}
function drawShape(n,r){
 shape.replaceChildren();
 if(!mode){delete box.dataset.mode;return}
 box.dataset.mode=mode;
 let w=r.width*z,h=r.height*z;
 if(!w||!h)return;
 function handle(x,y,kind,i,title){
  let b=button('',null,shape);b.title=title;b.setAttribute('aria-label',title);b.className=kind;
  Object.assign(b.style,{left:x+'px',top:y+'px'});
  b.onpointerdown=e=>startShape(e,n,kind,i);
 }
 if(mode==='corners'){
  radii(n).forEach((v,i)=>{
   let inset=Math.min(w*.32,h*.32,10+v*z*(n.currentCSSZoom||1)*.6);
   handle(i===0||i===3?inset:w-inset,i<2?inset:h-inset,'corner',i,'Round '+corners[i])
  });
  return
 }
 let list=points(n),svg=document.createElementNS('http://www.w3.org/2000/svg','svg');
 let path=document.createElementNS(svg.namespaceURI,'polygon');path.setAttribute('fill','none');path.setAttribute('stroke','#384ac5');path.setAttribute('stroke-width','1.5');
 path.setAttribute('points',list.map(([x,y])=>[x*w/100,y*h/100].join(',')).join(' '));svg.append(path);shape.append(svg);
 list.forEach(([x,y],i)=>{
  let [a,b]=list[(i+1)%list.length];
  handle(x*w/100,y*h/100,'vertex',i,'Move point '+(i+1));
  handle((x+a)*w/200,(y+b)*h/200,'mid',i,'Add point after '+(i+1))
 })
}
let lastVertex;
function startShape(e,n,kind,i){
 e.preventDefault();e.stopPropagation();
 if(e.button!==0||!e.isPrimary)return;
 end();
 let list=points(n),r=n.getBoundingClientRect();
 // Pointer capture sends click to the box, so match vertex taps explicitly.
 let previous=lastVertex;lastVertex=null;
 if(kind==='vertex'&&previous?.n===n&&previous.i===i&&e.timeStamp-previous.time<450){
  if(list.length<=3)return note('A shape needs at least three points');
  list.splice(i,1);polygon(n,list);saveEdit();details();return
 }
 // Capture on the stable box, since the outline is redrawn on each move.
 box.setPointerCapture(e.pointerId);
 let state={kind,i,list,radius:radii(n)[i],w:r.width*z,h:r.height*z,scale:z*(n.currentCSSZoom||1)};
 drag={t:box,x:e.clientX,y:e.clientY,pointer:e.pointerId,mask:1,shape:state};
 if(kind==='mid'){
  let [a,b]=list[i],[x,y]=list[(i+1)%list.length];
  state.i++;list.splice(state.i,0,[(a+x)/2,(b+y)/2]);polygon(n,list);drag.changed=true;outline()
 }
 state.origin=list[state.i]
}
function shapeMove(g,x,y,e){
 if(!g.changed&&Math.hypot(x,y)<2)return;
 let {kind,i,list,radius,w,h,scale,origin}=g.shape,n=pick();
 g.changed=true;
 if(kind==='corner'){
  let dx=i===0||i===3?x:-x,dy=i<2?y:-y;
  let value=clamp(Math.round(radius+(dx+dy)/(2*scale*.6)),0,Math.floor(Math.min(w,h)/(2*scale)));
  setRadius(n,i,value,linked||e.shiftKey);outline();$('grip').textContent='Radius '+value+' px'
 }else{
  let px=clamp(origin[0]+100*x/w,0,100),py=clamp(origin[1]+100*y/h,0,100);
  list[i]=[px,py];polygon(n,list);outline();$('grip').textContent=Math.round(px)+'%, '+Math.round(py)+'%'
 }
}
function rect(n,b){let r=n.getBoundingClientRect();Object.assign(b.style,{left:r.left*z+'px',top:r.top*z+'px',width:r.width*z+'px',height:r.height*z+'px'});return r}
function outline(){showScope();let n=pick();box.hidden=!n||!n.isConnected||preview||!!typing;if(box.hidden)return;let r=rect(n,box);$('grip').textContent='✥  '+Math.round(r.width)+' × '+Math.round(r.height);$('grip').style.top=r.top*z<24?'100%':'-24px';drawShape(n,r)}
function select(n,add=false){
 if(scope&&n&&!scope.contains(n))setFocus(null);
 if(!n&&scope?.isConnected&&!locked(scope)&&scope.getClientRects().length)n=scope;
 if(n!==pick()||add){inspector='Design';mode='';$('right').scrollTop=0}
 if(n&&!mapping.has(n)){
  for(let a=n.parentElement;a;a=a.parentElement)folded.delete(a);
  layers()
 }
 for(let q of selected){q.removeAttribute('data-selected-cv');mapping.get(q)?.classList.remove('active')}
 if(!n)selected=[];else if(!add)selected=[n];else if(selected.includes(n))selected=selected.filter(v=>v!==n);else selected=selected.filter(v=>!v.contains(n)&&!n.contains(v)).concat(n);
 selectGroup()
}
function selectGroup(){
 for(let q of selected){mapping.get(q)?.classList.add('active');if(q!==pick())q.setAttribute('data-selected-cv','')}
 hover.hidden=true;outline();details();
 let b=mapping.get(pick()),list=$('layers');
 if(b){
  let r=b.getBoundingClientRect(),p=list.getBoundingClientRect();
  if(r.top<p.top||r.bottom>p.bottom)list.scrollTop+=r.top-p.top-p.height/2
 }
 $('where').textContent=preview?'Preview':selected.length>1?selected.length+' layers':pick()?.matches(sectionSelector)?sectionLabel(pick()):name(pick());
 trail();renderSections()
}
function container(){return pick()?.closest(sectionSelector)||null}
// A field's change event can run during pointerdown on Delete or Copy.
// Keep the action buttons mounted until that click has been delivered.
function changeField(fn){
 fn();saveEdit();
 props.querySelector('h2').textContent=pick().matches(sectionSelector)?sectionLabel(pick()):name(pick());$('where').textContent=name(pick());trail()
}
function modify(fn){fn();saveEdit();select(pick()?.isConnected?pick():null)}
function alignLayers(axis,fraction){
 let key=axis?'top':'left',size=axis?'height':'width';
 let items=selected.map(n=>{let r=n.getBoundingClientRect();return {n,start:r[key],span:r[size]}});
 let start=Math.min(...items.map(v=>v.start)),end=Math.max(...items.map(v=>v.start+v.span));
 if(items.length===1){
  let r=pick().parentElement.getBoundingClientRect();start=r[key];end=start+r[size]
 }
 let cursor=start,gap=(end-start-items.reduce((sum,v)=>sum+v.span,0))/Math.max(1,items.length-1);
 for(let item of items.sort((a,b)=>a.start-b.start)){
  let {n,span}=item,vals=pos(n),goal=fraction==null?cursor:start+(end-start-span)*fraction;
  vals[axis]+=round((goal-item.start)/(n.currentCSSZoom||1));
  moveBy(n,...vals);cursor+=span+gap
 }
 saveEdit();details()
}
function layoutPanel(n){
 let group=document.createElement('div');group.className='group';props.append(group);
 textLine(group,'h3','Arrange');
 let siblings=stack(n.parentElement);
 textLine(group,'small','Layer '+(siblings.indexOf(n)+1)+' of '+siblings.length+' from front · '+name(n.parentElement));
 toolRow(group,[['Forward',()=>arrange('up'),'One layer closer · Ctrl+]'],['Backward',()=>arrange('down'),'One layer farther · Ctrl+['],['To back',()=>arrange('back'),'Send to back · Ctrl+Shift+[']]);
 if(selected.length===1){
  toolRow(group,[['Lock',()=>flag(n,'data-cv-lock')],['Hide',()=>flag(n,'data-cv-hidden')]]);
  let l=textLine(group,'label','Layer name'),input=document.createElement('input');input.value=n.dataset.cvName||'';input.placeholder=name(n);
  input.onchange=()=>changeField(()=>{n.dataset.cvName=input.value.trim()});l.append(input);
  let pair=document.createElement('div');pair.className='pair';group.append(pair);
  for(let i of [0,1]){
   let label=textLine(pair,'label',i?'Y':'X'),value=document.createElement('input');
   value.type='number';value.step='any';value.title='Offset from layout in pixels';value.value=round(pos(n)[i]);
   value.onchange=()=>changeField(()=>{let offsets=pos(n);offsets[i]=Number(value.value);moveBy(n,...offsets)});
   label.append(value)
  }
  textLine(group,'small','X and Y are offsets from the layout in pixels.')
 }
 let align=document.createElement('div');align.className='group';props.append(align);
 textLine(align,'h3',selected.length>1?'Align selection':'Align to parent');
 for(let axis of [0,1]){
  let labels=axis?['Top','Middle','Bottom']:['Left','Center','Right'];
  toolRow(align,labels.map((title,i)=>[title,()=>alignLayers(axis,i/2)]))
 }
 if(selected.length>=3)toolRow(align,[['Space across',()=>alignLayers(0)],['Space down',()=>alignLayers(1)]])
}
function details(){
 props.replaceChildren();let n=pick();$('reset').hidden=!!n;
 if(!n){startPanel();return}
 if(!setupInspector(n))return;
 function field(label,val,fn,type='text'){let l=document.createElement('label');l.textContent=label;let a=document.createElement('input');a.type=type;a.value=val;a.onchange=()=>changeField(()=>fn(a.value));l.append(a);props.append(l)}
 if(inspector==='Style'){
 for(let text of [...n.childNodes].filter(v=>v.nodeType===3&&v.textContent.trim())){let a=document.createElement('textarea');a.value=text.textContent;a.style.marginTop='10px';a.onchange=()=>changeField(()=>text.textContent=a.value);props.append(a)}
 if(n.matches('input,textarea'))field('Placeholder',n.placeholder,x=>n.placeholder=x);
 if(n.matches('input[type=radio]'))field('Radio group',n.name,x=>n.name=x);
 if(n.matches('button')){let l=document.createElement('label');l.textContent='Button style';let a=document.createElement('select');for(let x of ['Choose style','Primary','Outline','Text','Destructive'])a.add(new Option(x,x));a.onchange=()=>modify(()=>{let v=a.value;if(v==='Choose style')return;n.style.background=v==='Primary'?'#384ac5':v==='Destructive'?'#b81f3d':'transparent';n.style.color=v==='Primary'||v==='Destructive'?'white':'#384ac5';n.style.border=v==='Outline'?'1px solid #384ac5':'1px solid transparent'});l.append(a);props.append(l)}
 if(n.matches('select')){let choices=document.createElement('textarea');choices.title='One option per line';choices.value=[...n.options].map(o=>o.text).join('\n');choices.onchange=()=>changeField(()=>n.replaceChildren(...choices.value.split('\n').map(t=>new Option(t,t))));props.append(choices)}
 if(n.matches('input,select,button,textarea'))button(n.disabled?'Enable control':'Disable control',()=>modify(()=>n.toggleAttribute('disabled')));
 }
 let cs=D.defaultView.getComputedStyle(n);
 for(let [title,k] of [['Width','width'],['Height','height'],['Spacing','padding'],['Corners','border-radius'],['Text size','font-size'],['Weight','font-weight'],['Gap','gap'],['Opacity','opacity'],['Border','border'],['Shadow','box-shadow'],['Columns','grid-template-columns']]){
 if((inspector==='Design')!==['width','height','padding','grid-template-columns'].includes(k))continue;
 if(k==='grid-template-columns'&&cs.display!=='grid')continue;
 field(title,n.style.getPropertyValue(k)||cs.getPropertyValue(k),v=>{if(/^\d+$/.test(v)&&!['font-weight','opacity'].includes(k))v=k==='grid-template-columns'?'repeat('+v+',minmax(0,1fr))':v+'px';if(v&&!CSS.supports(k,v)){note('Check the value');return}n.style.setProperty(k,v,'important')})}
 if(inspector==='Design')return;
 for(let [title,k] of [['Text','color'],['Fill','background-color']]){let rgb=(cs.getPropertyValue(k).match(/\d+/g)||[0,0,0]).slice(0,3).map(x=>Number(x).toString(16).padStart(2,'0')).join('');field(title,'#'+rgb,v=>n.style.setProperty(k==='color'?k:'background',v,'important'),'color')}
 let flow=document.createElement('div');flow.className='group';props.append(flow);
 textLine(flow,'h3','Layout order');
 textLine(flow,'small','Changes the order in the HTML. Use Arrange for overlapping layers.');
 button('Move earlier',()=>modify(()=>n.previousElementSibling?.before(n)));button('Move later',()=>modify(()=>n.nextElementSibling?.after(n)));
 if(n.matches('div,section,article,fieldset,form')&&!n.matches(sectionSelector))button('Use as section',()=>modify(()=>n.dataset.piece='Section'))
}
// Store detached snapshots. Copy never writes to the project or OS clipboard.
let clipboard=[],copyId=0;
function snapshot(n){
 let c=n.cloneNode(true);
 c.removeAttribute('data-selected-cv');
 return c
}
function copy(){
 if(!selected.length)return;
 clipboard=selected.map(n=>document.importNode(snapshot(n),true));
 details();note('Copied '+clipboard.length+' layer'+(clipboard.length===1?'':'s')+'. Select a section and paste.')
}
function clones(nodes){
 let copies=nodes.map(n=>D.importNode(n,true));
 for(let c of copies)c.removeAttribute('data-selected-cv');
 let all=copies.flatMap(n=>[n,...n.querySelectorAll('*')]),ids=new Map();
 for(let n of all)if(n.id){
  let key=n.id,suffix;
  do{suffix=key+'-copy-'+(++copyId)}while(D.getElementById(suffix));
  ids.set(key,suffix);n.id=suffix
 }
 if(ids.size)for(let n of all)for(let a of n.attributes){
  if(['for','list','aria-labelledby','aria-controls','aria-describedby','aria-owns','headers'].includes(a.name))
   a.value=a.value.replace(/\S+/g,k=>ids.get(k)||k);
  else if(['href','xlink:href'].includes(a.name)&&a.value.startsWith('#')&&ids.has(a.value.slice(1)))
   a.value='#'+ids.get(a.value.slice(1));
  else if(a.value.includes('url('))a.value=a.value.replace(/url\(#([^)]+)\)/g,(m,k)=>ids.has(k)?'url(#'+ids.get(k)+')':m)
 }
 return copies
}
function commitCopies(nodes){
 select(null);selected=nodes;saveEdit();selectGroup()
}
function duplicate(){
 if(!selected.length)return;
 let copies=clones(selected);
 selected.forEach((n,i)=>{
  let c=copies[i],floating=['absolute','fixed'].includes(D.defaultView.getComputedStyle(n).position);
  n.after(c);
  if(floating){let [x,y]=pos(n);moveBy(c,x+16,y+16)}
 });
 commitCopies(copies)
}
function inFlow(n){
 for(let k of ['translate','position','inset','z-index'])n.style.removeProperty(k);
 n.style.position='relative';n.style.inset='auto';n.style.translate='none'
}
function destination(parent){
 if(!parent?.matches('a'))return parent;
 let section=D.createElement('section');
 for(let {name,value} of parent.attributes)if(!['href','target','data-selected-cv'].includes(name))section.setAttribute(name,value);
 section.dataset.piece='Section';section.append(...parent.childNodes);parent.replaceWith(section);if(parent===scope)scope=section;
 return section
}
function paste(){
 if(!clipboard.length)return note('Copy a layer first');
 let parent=destination(container()),copies=clones(clipboard);
 for(let [i,c] of copies.entries()){
  inFlow(c);
  if(parent)parent.append(c);
  else place(c,null,undefined,undefined,i*16)
 }
 commitCopies(copies)
}
function front(){arrange('front')}
function remove(){
 if(!selected.length)return;
 if(selected.includes(scope))setFocus(null);
 end();let nodes=selected;select(null);nodes.forEach(n=>n.remove());saveEdit()
}
const library={
 Section:['▣','section','width:340px;min-height:160px;background:white;border:1px solid #cfd6e4;border-radius:14px;padding:16px;display:flex;flex-direction:column;gap:12px','<strong>New section</strong>'],
 Text:['T','div','font:600 18px Segoe UI;color:#14213b','Text'],
 Button:['▰','button','background:#384ac5;color:white;border:0;border-radius:8px;padding:12px 20px;font:600 14px Segoe UI','Continue'],
 Input:['▭','input','width:220px;border:1px solid #ccd4e0;background:white;color:#19273c;border-radius:8px;padding:11px',''],
 Radio:['◉','label','display:flex;align-items:center;gap:9px','<input type=radio name=choices><span>Option</span>'],
 Checkbox:['☑','label','display:flex;align-items:center;gap:9px','<input type=checkbox><span>Check box</span>'],
 Select:['▾','select','padding:10px;border:1px solid #cbd5e1;border-radius:8px;background:white;color:#19273c','<option>Option 1</option><option>Option 2</option>'],
 Box:['□','div','width:160px;height:92px;background:#dbe4ff;border-radius:10px','']
};
function makePiece(k){
 let [,tag,css,content]=library[k],n=D.createElement(tag);n.style.cssText=css;n.innerHTML=content;n.dataset.piece=k;
 if(k==='Button')n.type='button';if(k==='Input')n.placeholder='Enter text';
 return n
}
function insert(k,parent,x,y){
 if(preview||!D)return;
 if(scope&&(!parent||!scope.contains(parent)))parent=scope;
 let n=makePiece(k);
 place(n,destination(parent),x,y);saveEdit();select(n)
}
function place(n,parent,x,y,offset=0){
 if(!parent){
  parent=D.body.querySelector('main')||D.body;
  if(D.defaultView.getComputedStyle(parent).position==='static')parent.style.position='relative';
  let r=parent.getBoundingClientRect(),scale=parent.currentCSSZoom||1;
  let left=((x??F.clientWidth/2-90)-r.left)/scale+parent.scrollLeft+offset;
  let top=((y??F.clientHeight/2-30)-r.top)/scale+parent.scrollTop+offset;
  Object.assign(n.style,{position:'absolute',zIndex:'20',left:Math.max(0,left)+'px',top:Math.max(0,top)+'px'})
 }
 parent.append(n)
}
for(let [k,[glyph]] of Object.entries(library)){let b=button(k,()=>insert(k,container()),$('insert'));b.prepend(icon(k));b.title='Insert '+k+' or drag onto the page';b.draggable=true;b.ondragstart=e=>e.dataTransfer.setData('text/plain',k)}
function android(xml){
 const doc=new DOMParser().parseFromString(xml,'application/xml'),root=doc.documentElement;
 if(root.tagName!=='hierarchy')throw Error('Choose an Android UI Automator hierarchy XML.');
 const nodes=[...doc.querySelectorAll('node[bounds]')];if(!nodes.length||nodes.length>5000)throw Error('Expected 1–5000 nodes.');
 const boxOf=n=>{let m=n.getAttribute('bounds')?.match(/^\[(-?\d+),(-?\d+)\]\[(-?\d+),(-?\d+)\]$/);return m?m.slice(1).map(Number):[0,0,0,0]};
 let bounds=nodes.map(boxOf),W=Math.max(...bounds.map(b=>b[2])),H=Math.max(...bounds.map(b=>b[3]));
 if(W<1||H<1||W>16384||H>16384)throw Error('Invalid Android bounds.');
 const width=W>H?800:390,k=width/W,board=document.createElement('main');
 board.style.cssText='width:'+width+'px;height:'+Math.round(H*k)+'px;position:relative;overflow:hidden;background:#f7f8fc';
 function add(n,p,ox,oy){
 let [x,y,r,b]=boxOf(n);if(n.getAttribute('visible-to-user')==='false'||r<=x||b<=y)return;
 let type=(n.getAttribute('class')||'View').split('.').pop(),label=n.getAttribute('text')||n.getAttribute('content-desc')||'',secret=n.getAttribute('password')==='true';
 let tag=n.children.length?'section':({Button:'button',EditText:'input',RadioButton:'label',Switch:'label',CheckBox:'label'})[type]||'div';
 let el=document.createElement(tag);el.dataset.piece=type;
 el.style.cssText='position:absolute;box-sizing:border-box;overflow:hidden;left:'+(x-ox)*k+'px;top:'+(y-oy)*k+'px;width:'+(r-x)*k+'px;height:'+(b-y)*k+'px;font:14px Segoe UI;color:#19253c;';
 if(tag==='button'){el.type='button';el.style.cssText+='background:#354ac0;border:none;color:white;border-radius:8px'}
 if(tag==='input'){el.placeholder=secret?'Password':(n.getAttribute('hint')||'Input');el.type=secret?'password':'text'}
 else if(tag==='label'){let cb=document.createElement('input');cb.type=type==='RadioButton'?'radio':'checkbox';cb.name='group-'+ox+'-'+oy;cb.checked=n.getAttribute('checked')==='true';cb.defaultChecked=cb.checked;el.append(cb,secret?'':label)}
 else if(!secret&&!n.children.length){el.textContent=label||(/Image/.test(type)?'Image':'');if(tag==='div')el.style.cssText+='display:flex;align-items:center;'}
 p.append(el);for(let c of n.children)add(c,el,x,y)
 }
 for(let c of root.children)add(c,board,0,0);
 return {html:'<body style="margin:0">'+board.outerHTML+'</body>',attrs:[],css:'',size:W>H?'1280 × 800':'390 × 844'}
}

function moveBy(n,x,y){
 let cs=D.defaultView.getComputedStyle(n);
 if(cs.display==='inline'&&!n.matches('img,svg,input,button,select,textarea'))n.style.display='inline-block';
 n.style.setProperty('translate',x+'px '+y+'px','important')
}
function pos(n){
 let value=D.defaultView.getComputedStyle(n).translate;
 if(!value||value==='none')return [0,0];
 let parts=value.match(/calc\([^)]+\)|\S+/g);
 return [n.offsetWidth||n.getBoundingClientRect().width,n.offsetHeight||n.getBoundingClientRect().height].map((size,i)=>{
  let total=0;
  for(let [,sign,num,unit] of (parts[i]||'').matchAll(/([+-]?)\s*(\d*\.?\d+)(px|%)/g))
   total+=(sign==='-'?-1:1)*Number(num)*(unit==='%'?size/100:1);
  return total
 })
}
function hit(t,alt){
 let el=t.closest('svg')||t;
 if((scope&&!scope.contains(el))||locked(el)||el.matches('html,body,main,.layout'))return null;
 return alt?el.closest('[data-piece],.card,button,label,section')||el:el
}
// Keep all deltas in desk pixels, including a pointer that crosses the frame edge.
function point(e){
 if(e.target.ownerDocument!==D)return [e.clientX,e.clientY];
 let r=F.getBoundingClientRect();return [r.left+e.clientX*z,r.top+e.clientY*z]
}
function start(e,h=''){
 if(preview||e.button>1||!e.isPrimary||!D)return;
 if(typing){if(typing.contains(e.target))return;typing.blur()}
 end();
 let t=e.target,outer=t.ownerDocument===document,panning=pan||hand||e.button===1;
 e.preventDefault();
 if(!panning&&!outer){
  let el=hit(t,e.altKey);
  if(e.ctrlKey){
   let hits=[...new Set(D.elementsFromPoint(e.clientX,e.clientY).map(n=>hit(n,false)).filter(Boolean))];
   el=hits[(hits.indexOf(pick())+1)%hits.length]||el
  }
  // A previous page picker or property input must not consume Delete or arrows.
  desk.focus({preventScroll:true});
  if(!el){select(null);return}
  if(e.shiftKey||!selected.includes(el))select(el,e.shiftKey);
  if(!selected.includes(el))return
 }
 if(!panning&&!pick())return;
 let [x,y]=point(e);
 try{t.setPointerCapture(e.pointerId)}catch{return}
 drag={t,h,x,y,pointer:e.pointerId,mask:e.button===1?4:1,pan:panning,sx:desk.scrollLeft,sy:desk.scrollTop};
 if(panning){hover.hidden=true;return}
 let b=pick().getBoundingClientRect(),scale=pick().currentCSSZoom||1;
 Object.assign(drag,{w:b.width/scale,ht:b.height/scale,items:selected.map(n=>[n,...pos(n),n.currentCSSZoom||1])})
}
function moving(e){
 let g=drag;
 if(!g){
  if(!preview&&e.target.ownerDocument===D&&!typing&&!e.buttons){
   let el=hit(e.target,e.altKey);hover.hidden=!el||selected.includes(el);
   if(!hover.hidden)rect(el,hover)
  }
  return
 }
 if(e.pointerId!==g.pointer)return;
 if(!(e.buttons&g.mask)){end();return}
 let [px,py]=point(e),xDiff=px-g.x,yDiff=py-g.y;
 if(g.shape){shapeMove(g,xDiff,yDiff,e);return}
 if(g.pan){desk.scrollTo(g.sx-xDiff,g.sy-yDiff);return}
 if(!g.changed&&Math.hypot(xDiff,yDiff)<4)return;
 let step=snap?8:1,delta=(v,scale)=>Math.round(v/z/scale/step)*step;
 hover.hidden=true;let n=pick(),h=g.h;
 if(!n?.isConnected){end();return}
 let [,x,y,scale]=g.items.at(-1),dx=delta(xDiff,scale),dy=delta(yDiff,scale);
 if(!g.changed&&!dx&&!dy)return;
 g.changed=true;
 if(!h){
  g.drop=null;
  if(e.altKey){
   let r=F.getBoundingClientRect();
   for(let el of D.elementsFromPoint((px-r.left)/z,(py-r.top)/z)){
    let group=el.closest(sectionSelector);
    if(group&&canContain(group)&&!selected.some(item=>item.contains(group)||item.parentElement===group)){g.drop=group;break}
   }
  }
  showTarget(g.drop,'Inside');
  for(let [v,a,b,s] of g.items)moveBy(v,a+delta(xDiff,s),b+delta(yDiff,s))
 }else{
  n.style.setProperty('box-sizing','border-box','important');
  if(/[we]/.test(h)){let w=Math.max(10,g.w+(h.includes('w')?-dx:dx));n.style.setProperty('width',w+'px','important');n.style.minWidth='0';n.style.maxWidth='none';n.style.flex='none';if(h.includes('w'))x+=g.w-w}
  if(/[ns]/.test(h)){let ht=Math.max(10,g.ht+(h.includes('n')?-dy:dy));n.style.setProperty('height',ht+'px','important');n.style.minHeight='0';n.style.maxHeight='none';if(h.includes('n'))y+=g.ht-ht}
  moveBy(n,x,y)
 }
 outline()
}
function end(e){
 let g=drag;if(!g||(e?.pointerId!=null&&e.pointerId!==g.pointer))return;
 drag=null;
 if(g.shape?.kind==='vertex'&&!g.changed&&e?.type==='pointerup')lastVertex={n:pick(),i:g.shape.i,time:e.timeStamp};
 if(g.t.hasPointerCapture(g.pointer))g.t.releasePointerCapture(g.pointer);
 showTarget(null);
 if(g.changed){
  if(g.drop&&(!scope||scope.contains(g.drop))&&e?.type==='pointerup'&&e.altKey){
   let group=destination(g.drop);
   for(let item of selected){inFlow(item);group.append(item)}
   folded.delete(group);note('Moved into '+name(group))
  }
  saveEdit();details()
 }
}
function blurEditor(){pan=false;end();hover.hidden=true}
for(let dir of ['nw','n','ne','e','se','s','sw','w']){let h=document.createElement('i');Object.assign(h.style,{left:dir.includes('w')?'0':dir.includes('e')?'100%':'50%',top:dir.includes('n')?'0':dir.includes('s')?'100%':'50%',cursor:dir+'-resize'});h.onpointerdown=e=>start(e,dir);box.append(h)}
$('grip').onpointerdown=e=>start(e);
document.addEventListener('dragend',()=>{showTarget(null);for(let row of document.querySelectorAll('[data-drop]'))delete row.dataset.drop});
desk.tabIndex=-1;desk.style.outline='none';
desk.onpointerdown=e=>{if(e.target===desk||e.target===sheet){if(pan||hand||e.button===1)start(e);else if(!preview&&e.button===0)select(null)}};
onpointermove=moving;onpointerup=onpointercancel=onlostpointercapture=end;
function finish(){
 if(!typing)return;
 let n=typing;typing=null;n.removeAttribute('contenteditable');n.onblur=null;
 changeField(()=>{});
 let field=props.querySelector('textarea');if(field)field.value=n.textContent
}
function visit(e){
 if(!preview){if(!typing)e.preventDefault();return}
 let a=e.target.closest('a'),b=e.target.closest('button,label,[role=tab]'),s=(b||e.target).textContent.trim();
 if(a){e.preventDefault();let i=routes.indexOf(a.getAttribute('href'));if(i>=0)go(i);else note('Outside this project');return}
 if(id<18)tour(b,s)
}
// Only the disposable design frame gets these rules. Keep authored transforms,
// static selector branches and the unmodified stylesheet for Preview and export.
function designStyles(){
 function freeze(rules){
  for(let rule of rules){
   if(rule.selectorText){
    let selector=rule.selectorText.replace(/"(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])*'|\\.|:(?:hover|active|focus-visible|focus-within|focus)(?![\w-])/gi,
     token=>token.startsWith(':')?':not(*):is(.cv-inactive)':token);
    if(selector!==rule.selectorText)rule.selectorText=selector
   }
   if(rule.cssRules)freeze(rule.cssRules)
  }
 }
 for(let sheet of D.styleSheets)freeze(sheet.cssRules);
 let style=D.createElement('style');
 style.textContent='@layer canvasEditing{*,*::before,*::after{animation-duration:0s!important;animation-delay:0s!important;transition:none!important;scroll-behavior:auto!important;overflow-anchor:none!important}body :is(div,span,input,button,select,label,textarea,svg){pointer-events:auto!important}body *::before,body *::after{pointer-events:none!important}}';
 style.textContent+='[data-selected-cv]{outline:1px dashed #4156e7!important}';
 D.head.prepend(style)
}
function attach(){
 if(!preview)designStyles()
 D.addEventListener('pointerdown',e=>start(e),true);D.onpointermove=moving;D.onpointerup=D.onpointercancel=D.onlostpointercapture=end;
 D.onpointerleave=()=>hover.hidden=true;
 D.defaultView.addEventListener('blur',blurEditor);
 D.addEventListener('click',visit,true);D.onsubmit=e=>e.preventDefault();D.ondragstart=D.onselectstart=e=>{if(!preview&&!typing)e.preventDefault()};
 D.ondragover=e=>{
  if(preview)return;
  e.preventDefault();let parent=e.target.closest(sectionSelector);
  showTarget(canContain(parent)?parent:null,'Inside')
 };
 D.ondragleave=e=>{if(!e.relatedTarget)showTarget(null)};
 D.ondrop=e=>{
  e.preventDefault();showTarget(null);
  let kind=e.dataTransfer.getData('text/plain'),parent=e.target.closest(sectionSelector);
  if(Object.hasOwn(library,kind))insert(kind,canContain(parent)?parent:null,e.clientX,e.clientY)
 };
 D.ondblclick=e=>{let n=e.target;if(preview||n.children.length||!n.textContent.trim()||hit(n,false)!==n||n.matches('select,textarea,input,svg'))return;select(n);typing=n;outline();n.contentEditable='plaintext-only';n.focus({preventScroll:true});let r=D.createRange();r.selectNodeContents(n);let sel=D.getSelection();sel.removeAllRanges();sel.addRange(r);n.onblur=finish};
 D.addEventListener('scroll',()=>{hover.hidden=true;outline()},true);D.onkeydown=key;D.onkeyup=releaseKey;D.addEventListener('wheel',wheel,{passive:false});layers()
}
function key(e){
 if($('shortcuts').open)return;
 if(typing){if(e.key==='Enter'&&!e.shiftKey){e.preventDefault();typing.blur()}return}
 if(e.target.ownerDocument===document&&e.target.matches?.('input,textarea,select'))return;
 if(e.key==='Escape'){end();pan=false;
 if(!$('fileMenu').hidden){$('fileMenu').hidden=true;return}
 if(hand){chooseTool(false);return}
 if(scope&&!mode){setFocus(null);details();return}if(mode){switchMode('');return}if(preview)$('preview').click();else select(null);return}
 if(preview)return;
 if(!e.ctrlKey&&!e.altKey&&['KeyH','KeyV'].includes(e.code)){chooseTool(e.code==='KeyH');return}
 if(e.code==='Space'){pan=true;e.preventDefault();return}
 if(drag||!D)return;
 if(e.ctrlKey){
  let m={KeyS:e.shiftKey?'saveAs':'save',KeyZ:e.shiftKey?'redo':'undo',KeyY:'redo',KeyO:'open'}[e.code];
  if(m){e.preventDefault();$(m).click();return}
  let action={KeyX:()=>{copy();remove()},KeyC:copy,KeyV:paste,KeyD:duplicate,BracketRight:e.shiftKey?front:()=>arrange('up'),BracketLeft:()=>arrange(e.shiftKey?'back':'down')}[e.code];
  if(action){e.preventDefault();action();return}
 }
 if(e.key==='Delete'&&pick()){e.preventDefault();remove();return}
 if(e.key.startsWith('Arrow')&&pick()){
  e.preventDefault();let d=e.shiftKey?10:1;
  for(let n of selected){let [x,y]=pos(n);moveBy(n,x+d*((e.key==='ArrowRight')-(e.key==='ArrowLeft')),y+d*((e.key==='ArrowDown')-(e.key==='ArrowUp')))}
  saveEdit();details()
 }
}
function releaseKey(e){if(e.code==='Space')pan=false}
function scale(f){end();zoom=Math.min(4,Math.max(.1,z*f));fit()}
function wheel(e){if(drag){e.preventDefault();return}if(e.ctrlKey&&!preview){e.preventDefault();scale(e.deltaY<0?1.12:1/1.12)}}
onkeydown=key;onkeyup=releaseKey;onblur=blurEditor;desk.addEventListener('wheel',wheel,{passive:false});onresize=fit;
$('less').onclick=()=>scale(.8);$('more').onclick=()=>scale(1.25);$('scale').onclick=()=>{zoom=0;fit()};$('actual').onclick=()=>{zoom=1;fit()};
$('snap').onclick=()=>{snap=!snap;$('snap').classList.toggle('active',snap)};
$('search').oninput=layers;$('size').onchange=()=>{zoom=0;fit();details()};$('pages').onchange=e=>go(e.target.value);
$('preview').onclick=()=>{finish();end();let size=$('size').value;preview=!preview;document.body.classList.toggle('preview',preview);$('preview').textContent=preview?'Design':'Preview';$('preview').prepend(icon(preview?'pointer':'play'));go(id);$('size').value=size};
for(let op of ['undo','redo','open','save','saveAs'])$(op).onclick=()=>{finish();send(op)};
$('reset').onclick=()=>{if(confirm('Reset just this screen? You can undo the reset.'))send('reset')};
$('export').onclick=()=>{finish();send('export',{html:make(page(),true)})};
$('import').onclick=()=>$('file').click();$('file').onchange=async e=>{
 const f=e.target.files[0];if(!f)return;e.target.value='';
 if(f.size>12*1024*1024)return note('Import a file smaller than 12 MiB');
 if(preview){preview=false;document.body.classList.remove('preview');$('preview').textContent='Preview';$('preview').prepend(icon('play'))}
 if(pages[19]&&!confirm('Replace the imported design? Save a copy first if needed.'))return;
 let state=blank();
 if(/\.xml$/i.test(f.name)){try{state=android(await f.text());note('Android layout reconstructed from bounds. Review styles before use.')}catch(err){note(err.message);return}}
 else if(f.type==='text/html'||/\.html?$/i.test(f.name)){
 let doc=new DOMParser().parseFromString(await f.text(),'text/html');state.attrs=[...doc.documentElement.attributes].map(a=>[a.name,a.value]);state.css=[...doc.querySelectorAll('style')].map(s=>s.textContent).join('\n');safe(doc.body);state.html=doc.body.outerHTML;note('Imported static markup and inline styles. Remote assets and scripts disabled.')}
 else if(/^image\/(png|jpeg|webp)$/.test(f.type)){
 let url=await new Promise((ok,err)=>{let r=new FileReader;r.onload=()=>ok(r.result);r.onerror=err;r.readAsDataURL(f)});
 state.size='390 × 844';state.html='<body style="margin:0;font:16px Segoe UI"><main style="position:relative;min-height:100vh"><img data-locked="true" style="display:block;width:100%" src="'+url+'"></main></body>';$('size').value='390 × 844';note('Locked image reference. Insert controls on top.')}
 else return note('Choose HTML, Android hierarchy XML or an image');
 pages[19]=JSON.stringify(state);go(19);send('edit',{html:pages[19]})
};
titles[18]='Blank board';titles[19]='Imported design';
titles.forEach((t,i)=>$('pages').add(new Option(t,i)));
window.receive=v=>{if(v.error){note(v.error);$('state').textContent='Save failed';return}
 $('undo').disabled=!v.flags[0];$('redo').disabled=!v.flags[1];$('name').textContent=v.name||'Untitled';if(v.note)$('state').textContent=v.note;
 if(v.load){testing=testing||v.smoke;pages=v.load.pages;go(v.load.current)}
};
// Runs only in the hidden --self-test window, on disposable Rust recovery data.
let smokePhase=0;
function test(){
 try{
  let count=D.querySelectorAll('.card').length;
  if(!count)throw Error('No dashboard');
  if(smokePhase===0){
   insert('Section',null,330,400);
   let group=pick();
   insert('Radio',group);insert('Checkbox',group);insert('Button',group);
   setRadius(pick(),0,19,false);polygon(pick(),[[0,0],[100,0],[90,100],[0,100]]);saveEdit();
   copy();insert('Section',null,750,400);paste();remove();
   smokePhase=1;send('undo');return
  }
  let groups=D.querySelectorAll('[data-piece="Section"]');
  if(groups.length!==2)throw Error('Section recovery mismatch');
  let found=groups[1].querySelector('button');
  if(smokePhase===1){
   if(!found||!found.style.clipPath.startsWith('polygon')||found.style.borderTopLeftRadius!=='19px')throw Error('Undo lost copied shape');
   smokePhase=2;send('redo');return
  }
  if(smokePhase===2){
   if(found)throw Error('Redo did not remove the pasted button');
   smokePhase=3;send('open');return
  }
  if(found||!groups[0].querySelector('button').style.clipPath)throw Error('Reopen lost edits');
  testing=false;
  let controls=groups[0].querySelectorAll('button,input').length;
  send('export',{html:make(page(),true)});
  send('test',{count,controls,history:true,reopened:true,ok:controls===3})
 }catch(err){testing=false;send('test',{ok:false,error:err.message})}
}
fetch('/screens.json').then(x=>x.json()).then(x=>{data=x;send('ready')}).catch(e=>note(e.message))
