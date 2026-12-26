require('node:fs').mkdirSync('.temp',{recursive:true});
const {chromium}=require('playwright'),assert=require('node:assert/strict');
(async()=>{
 const browser=await chromium.launch({channel:'msedge',args:['--disable-background-networking','--host-resolver-rules=MAP * ~NOTFOUND']});
 const t=await browser.newPage({viewport:{width:1540,height:910}});
 const errors=[];
 t.on('pageerror',e=>{console.error(e);errors.push(e.message)});
 t.setDefaultTimeout(4500);
 try{
  await t.route('**/*',require('./fixture.cjs').route);
  await t.addInitScript(()=>{
   if(window!==top)return;
   let doc={current:0,pages:{}},past=[],future=[],saved;
   window.events=[];
   window.ipc={postMessage:s=>{
    let v=JSON.parse(s),reload=false;events.push(v);
    switch(v.op){
     case 'ready':reload=true;break;
     case 'edit':past.push(structuredClone(doc));future=[];doc.pages[v.id]=v.html;doc.current=v.id;break;
     case 'undo':future.push(doc);doc=past.pop();reload=true;break;
     case 'redo':past.push(doc);doc=future.pop();reload=true;break;
     case 'save':saved=structuredClone(doc);break;
     case 'open':doc=structuredClone(saved);past=[];future=[];reload=true;break
    }
    window.receive({load:reload?structuredClone(doc):null,flags:[!!past.length,!!future.length]})
   }}
  });
  await t.goto('http://studio.localhost');
  const ready=async()=>{await t.waitForFunction(()=>!!D&&D===F.contentDocument&&mapping.size>0);await t.evaluate(()=>D.fonts.ready.then(()=>true))};
  const frame=t.frameLocator('#frame'),el=s=>frame.locator(s),btn=name=>t.getByRole('button',{name,exact:true});
  const action=name=>t.locator('#props').getByRole('button',{name,exact:true}).click();
  const drag=async (loc,dx,dy)=>{
   let r=await loc.boundingBox();assert(r);let x=r.x+r.width/2,y=r.y+r.height/2;
   await t.mouse.move(x,y);await t.mouse.down();await t.mouse.move(x+dx,y+dy,{steps:7});await t.mouse.up()
  };
  const screen=async i=>{await t.selectOption('#pages',String(i));await ready()};
  const press=key=>t.keyboard.press(key);
  const edits=()=>t.evaluate(()=>events.filter(v=>v.op==='edit').length);
  t.on('dialog',d=>d.accept());
  const load=async html=>{
   let seq=await t.evaluate(()=>rev);
   await t.setInputFiles('#file',{name:'scene.html',mimeType:'text/html',buffer:Buffer.from(html)});
   await t.waitForFunction(s=>rev>s,seq);await ready()
  };
  await ready();
  const card=el('main .card').first(),label=await card.locator(':scope > div').nth(1).innerText(),title=frame.getByText(label,{exact:true});
  const fixed=()=>t.evaluate(()=>{
   let r=D.querySelector('main .card').getBoundingClientRect(),f=F.getBoundingClientRect();
   return [r.x,r.y,r.width,r.height,f.x,f.y,desk.scrollTop,desk.scrollLeft,desk.scrollHeight,desk.scrollWidth,desk.clientHeight,desk.clientWidth]
  });
  for(let zoom of ['scale','actual','scale']){
   await t.click('#'+zoom);await title.scrollIntoViewIfNeeded();let base=await fixed(),r=await card.boundingBox();
   for(let i=0;i<3;i++){
    await t.mouse.move(r.x+12,r.y+12);await t.mouse.down();await t.waitForTimeout(100);assert.deepEqual(await fixed(),base);
    await t.mouse.up();await t.mouse.move(r.x-6,r.y-10);await t.waitForTimeout(150);assert.deepEqual(await fixed(),base);
    await title.click();assert.deepEqual(await fixed(),base);assert.equal(await t.evaluate(()=>pick().textContent),label);
    await action('Parent');assert.deepEqual(await fixed(),base);assert(await t.evaluate(()=>pick().matches('.card')))
   }
  }
  assert.equal(await edits(),0);
  let initialView=await fixed();await t.locator('#sections button').first().click();await action('Focus');assert(await t.evaluate(()=>z>1));
  assert(await t.locator('#shade').isVisible());
  await t.screenshot({path:'.temp/section.png'});
  await title.click();assert.equal(await t.evaluate(()=>pick().textContent),label);
  await el('main .card').nth(1).click({position:{x:15,y:15}});
  assert(await t.evaluate(()=>pick()===scope));
  await t.click('#exitFocus');assert(!await t.locator('#shade').isVisible());assert.deepEqual(await fixed(),initialView);
  await t.fill('#search',label);assert.equal(await t.locator('#sections button').count(),1);await t.fill('#search','');
  await t.click('#keys');assert(await t.locator('dialog').isVisible());await press('Escape');
  assert.equal(await edits(),0);
  await t.click('#preview');await ready();await t.mouse.move(0,0);await t.waitForTimeout(500);let r=await card.boundingBox();await t.mouse.move(r.x+15,r.y+15);await t.waitForTimeout(400);
  assert((await card.boundingBox()).y<r.y-1);
  await t.click('#preview');await ready();
  await title.click();await action('Copy');assert.equal(await edits(),0);
  await el('main .card').nth(1).click({position:{x:15,y:15}});await action('Paste');
  assert.equal(await el('main section.card').getByText(label,{exact:true}).count(),1);
  await press('Control+z');await ready();assert.equal(await title.count(),1);
  await press('Control+Shift+z');await ready();assert.equal(await title.count(),2);
  console.log('PASS stationary card, desk, nested selection, hover in Preview, copy to linked card, undo/redo');
  await load('<style>body{margin:0} main{display:flex;gap:24px;padding:90px} section{width:420px;height:320px;background:#dde4ff;padding:24px;position:relative}.tile{width:220px;height:130px;background:#438;transition:all .4s;transform:translateX(5px)}@media(min-width:600px){section:hover{--space:30px}section:hover .tile, .other{padding:var(--space);transform:translateX(70px)!important}}.tile:active{margin:50px} #b{background:#bbf}</style><main><section id="a"><div id="tile" class="tile"><label for="field">Name</label><input id="field" style="display:block;margin:16px" disabled></div></section><section id="b"></section></main>');
  let tile=el('#tile'),original=await tile.boundingBox();
  await tile.hover();await t.waitForTimeout(460);assert.deepEqual(await tile.boundingBox(),original);
  await tile.click();assert.equal(await t.evaluate(()=>pick().id),'tile');assert.deepEqual(await tile.boundingBox(),original);
  await action('Corners');await drag(t.locator('#shape .corner').first(),13,13);
  let radius=await tile.evaluate(n=>getComputedStyle(n).borderTopLeftRadius);
  assert(parseFloat(radius)>10);assert.equal(await tile.evaluate(n=>getComputedStyle(n).borderTopRightRadius),'0px');
  await action('Free shape');await drag(t.locator('#shape .vertex').nth(1),-32,10);
  await drag(t.locator('#shape .mid').nth(2),0,-23);
  assert.equal(await t.locator('.vertex').count(),5);
  await t.screenshot({path:'.temp/shape-check.png'});
  let clip=await tile.evaluate(n=>getComputedStyle(n).clipPath);assert.match(clip,/^polygon\(/);
  await t.locator('#shape .vertex').nth(3).dblclick();assert.equal(await t.locator('.vertex').count(),4);
  await press('Control+z');await ready();
  const checkShape=async()=>assert.deepEqual(await tile.evaluate(n=>[getComputedStyle(n).clipPath,getComputedStyle(n).borderTopLeftRadius]),[clip,radius]);
  await checkShape();await t.click('#save');await t.click('#preview');await ready();await checkShape();
  await t.click('#preview');await ready();await t.click('#files');await t.click('#open');await ready();await checkShape();
  await t.click('#export');let output=await t.evaluate(()=>events.at(-1).html);
  assert(!/canvasEditing|data-selected-cv|cv-inactive|contenteditable/.test(output));assert(output.includes('section:hover'));
  let exported=await browser.newPage();await exported.setContent(output);
  assert.deepEqual(await exported.locator('#tile').evaluate(n=>[getComputedStyle(n).clipPath,getComputedStyle(n).borderTopLeftRadius]),[clip,radius]);await exported.close();
  console.log('PASS individual corner, polygon, add/remove point, preview, reopen and rendered export',radius,clip);
  await tile.click();await press('Control+c');await el('#b').click();await press('Control+v');
  assert.equal(await el('#b .tile').count(),1);
  assert(await el('#b label').evaluate(n=>n.control===n.nextElementSibling));
  await press('Control+d');assert.equal(await el('#b .tile').count(),2);
  await press('Delete');assert.equal(await el('#b .tile').count(),1);
  await el('#field').click({force:true});assert.equal(await t.evaluate(()=>pick()?.id),'field');
  await press('Delete');assert.equal(await el('#field').count(),0);
  await press('Control+z');await ready();
  await tile.click();await action('Arrange');await t.getByLabel('Layer name').fill('Purple box');
  await action('Delete');assert.equal(await tile.count(),0);
  await press('Control+z');await ready();assert.equal(await tile.count(),1);
  console.log('PASS clipboard IDs, duplicate, property blur, disabled control and keyboard delete');
  await screen(18);
  const add=k=>t.locator('#insert button').filter({hasText:new RegExp(k+'$')}).click();
  await add('Box');await press('Control+d');
  let items=el('main > div'),first=items.first(),second=items.last();
  let before=await first.boundingBox(),under=await second.boundingBox();
  await t.mouse.click(before.x+2,before.y+24);await action('Bring to front');
  const onTop=()=>t.evaluate(()=>{let [a,b]=D.querySelectorAll('main > div'),r=b.getBoundingClientRect();return D.elementFromPoint(r.x+22,r.y+22)===a});
  assert(await onTop());await action('Arrange');await action('To back');assert(!await onTop());
  assert.deepEqual(await first.boundingBox(),before);assert.deepEqual(await second.boundingBox(),under);
  await t.mouse.click(under.x+25,under.y+20);await t.keyboard.down('Control');await t.mouse.click(under.x+25,under.y+20);await t.keyboard.up('Control');
  assert(await t.evaluate(()=>pick()===D.querySelector('main>div')));
  await t.click('#layersTab');await action('Arrange');await action('Lock');assert.equal(await t.evaluate(()=>selected.length),0);
  await t.locator('[title^="Unlock Box"]').click();await action('Arrange');await action('Hide');
  assert(!(await first.isVisible()));await t.locator('[title^="Show Box"]').click();assert(await first.isVisible());
  await action('Bring to front');await press('ArrowRight');
  assert(await onTop());assert((await first.boundingBox()).x>before.x);
  await drag(first,40,26);let after=await first.boundingBox();assert(Math.abs(after.x-before.x-41)<1.5);assert(Math.abs(after.y-before.y-26)<1.5);
  let count=await edits();await t.mouse.down();await t.mouse.move(after.x+51,after.y+23);
  await t.evaluate(()=>window.dispatchEvent(new Event('blur')));await t.mouse.up();
  let stopped=await first.boundingBox();await t.mouse.move(300,300);assert.deepEqual(await first.boundingBox(),stopped);assert.equal(await edits(),count+1);
  await t.mouse.move(stopped.x+13,stopped.y+14);await t.mouse.down();await t.mouse.move(stopped.x+14,stopped.y+15);await t.mouse.up();assert.deepEqual(await first.boundingBox(),stopped);
  await drag(t.locator('#box i').nth(4),22,12);let resized=await first.boundingBox();
  assert(Math.abs(resized.width-stopped.width-22)<1);assert(Math.abs(resized.height-stopped.height-12)<1);
  console.log('PASS stacking, select underneath, lock, hide, nudge, drag, blur, slop and resize');
  await load('<style>body{margin:0}main{display:flex;padding:64px;gap:20px}section{position:relative;padding:20px;width:410px;height:360px;background:#ddd}div{background:#f55;width:160px;height:90px}#z{margin-left:20px}</style><main><section data-cv-name="Alpha"><div id="x">Square one</div><div id="y">Square two</div><div id="z">Square three</div></section><section data-cv-name="Beta"></section></main>');
  const layer=name=>t.locator('#layers .label').filter({hasText:name}).last();
  const x=el('#x'),y=el('#y'),third=el('#z');
  await x.click();await y.click({modifiers:['Shift']});await third.click({modifiers:['Shift']});
  assert.equal(await t.evaluate(()=>selected.length),3);
  await action('Left');assert.equal((await third.boundingBox()).x,(await x.boundingBox()).x);
  await action('Space down');await press('Control+c');await el('section').last().click();await press('Control+v');
  assert.equal(await el('section:last-child > div').count(),3);
  await press('Delete');assert.equal(await el('section:last-child > div').count(),0);
  await layer('Square two').dragTo(layer('Beta'));
  assert.equal(await el('section:last-child > #y').count(),1);
  let dest=await el('section').first().boundingBox(),src=await y.boundingBox();
  await t.mouse.move(src.x+10,src.y+10);await t.mouse.down();await t.keyboard.down('Alt');
  await t.mouse.move(dest.x+dest.width-32,dest.y+58,{steps:8});
  assert(await t.locator('#target').isVisible());await t.mouse.up();await t.keyboard.up('Alt');
  assert.equal(await el('section:first-child > #y').count(),1);
  await layer('Square one').dragTo(layer('Square two'),{targetPosition:{x:24,y:2}});
  assert(await t.evaluate(()=>level(D.getElementById('x'))>level(D.getElementById('y'))));
  await layer('Square three').click();await action('Arrange');await t.locator('#props input[title="Offset from layout in pixels"]').first().fill('54');
  await press('Tab');assert.equal(await t.evaluate(()=>pos(pick())[0]),54);
  await t.click('#actual');await t.mouse.move(620,510);await t.keyboard.down('Space');await t.mouse.down();await t.mouse.move(580,470,{steps:4});await t.mouse.up();await t.keyboard.up('Space');
  assert(await t.evaluate(()=>desk.scrollTop>0&&desk.scrollLeft>0&&!pan&&!drag));
  console.log('PASS multi-select, align, distribute, nested drops, Alt-drag, layer ordering, X offset and intentional pan');
  await t.click('#scale');await t.click('#sectionsTab');await t.click('#board');
  await action('Grid');assert(await t.evaluate(()=>pick().style.display==='grid'));
  await add('Button');await add('Input');assert(await t.evaluate(()=>container().children.length===3));
  await action('Parent');await action('Row');assert(await t.evaluate(()=>pick().style.flexDirection==='row'));
  await t.getByLabel('Distribute').selectOption('space-between');assert(await t.evaluate(()=>pick().style.justifyContent==='space-between'));
  await action('Stack');assert(await t.evaluate(()=>pick().style.flexDirection==='column'));
  await t.click('#toggleLeft');assert(!(await t.locator('#left').isVisible()));await t.click('#toggleLeft');
  await t.click('#toggleRight');assert(!(await t.locator('#right').isVisible()));await t.click('#toggleRight');
  await t.setViewportSize({width:1110,height:740});await t.screenshot({path:'.temp/compact.png'});
  console.log('PASS sections, focus, search, shortcuts, templates, nested insert, panels');
  assert.deepEqual(errors,[]);
 }catch(e){await t.screenshot({path:'.temp/failure.png'});throw e}
 finally{await browser.close()}
})()
