// Optional output test. The Windows application runs without Node or Playwright.
const assert=require('node:assert/strict');
const {chromium}=require('playwright');
const fs=require('node:fs'),path=require('node:path');
const dir=process.argv[2]||'Studio-Test/NativeWorkspace';
const read=name=>fs.readFileSync(path.join(dir,name),'utf8');
(async()=>{
 const browser=await chromium.launch({channel:'msedge',args:['--disable-background-networking','--host-resolver-rules=MAP * ~NOTFOUND']});
 try{
  const tab=await browser.newPage({viewport:{width:1460,height:920}});
  await tab.route('**/*',r=>r.abort());
  const page=read('page.html'),asset=read('curve.svg'),section=read('card.html'),placed=read('selection.txt');
  assert(page.includes(placed));assert(!/data-fern|<script|<canvas|contenteditable/.test(page));
  const geometry=JSON.parse(read('geometry.json'));
  await tab.setContent(page);
  let result=await tab.locator('main > svg').evaluate(svg=>{
   const path=svg.querySelector('path'),rect=svg.getBoundingClientRect();
   const coords=path.getAttribute('d').match(/[-+]?(?:\d*\.)?\d+(?:e[-+]?\d+)?/gi).map(Number);
   return {coords:coords.map((v,i)=>v+(i%2?rect.y:rect.x)),d:path.getAttribute('d'),len:path.getTotalLength()}
  });
  let expected=[geometry[0][0],...geometry.flatMap(segment=>segment.slice(1))].flat();
  assert.equal(result.coords.length,expected.length);assert(result.len>800);
  const error=Math.max(...result.coords.map((v,i)=>Math.abs(v-expected[i])));
  assert(error<=1/32,'curve position changed by '+error);
  assert.deepEqual(await tab.locator('section').boundingBox(),{x:100,y:335,width:960,height:290});
  assert.deepEqual(await tab.locator('input[name=user]').boundingBox(),{x:136,y:421,width:290,height:48});
  await tab.screenshot({path:path.join(dir,'web-output.png')});
  await tab.setContent(read('reopened.html'));
  assert.equal(await tab.locator('section > *').count(),8);
  const newLength=await tab.locator('main > svg path').evaluate(el=>el.getTotalLength());
  assert(Math.abs(result.len-newLength)<0.01);
  assert.equal(await tab.locator('select option').count(),2);
  await tab.setContent('<!doctype html><body style="margin:53px"><article style="width:360px">'+asset+'</article><form style="margin:30px">'+section+'</form>');
  let svg=tab.locator('article svg');assert.equal(await svg.locator('path').getAttribute('d'),result.d);
  assert.equal((await svg.boundingBox()).width,360);
  assert.equal((await tab.locator('form section').boundingBox()).x,83);
  await tab.getByPlaceholder('Your name').fill('New name');
  await tab.getByRole('checkbox').check();
  await tab.getByRole('radio',{name:'Yes'}).check();
  await tab.getByRole('radio',{name:'No'}).check();
  assert(!await tab.getByRole('radio',{name:'Yes'}).isChecked());
  await tab.getByRole('combobox').selectOption('Work');
  assert.deepEqual(await tab.evaluate(()=>Object.fromEntries(new FormData(document.querySelector('form')))),{user:'New name',category:'Work','opt-in':'Keep in touch',reply:'No'});
  await tab.getByRole('link',{name:'Continue'}).click();assert(tab.url().endsWith('#next'));
  console.log('PASS standalone HTML, reusable controls, SVG rescaling and '+geometry.length+' cubic segments. Maximum coordinate difference '+error.toFixed(5)+' CSS px.');
  const layouts=JSON.parse(read('grid.json'));
  let worst=0, boxes=0;
  for(const source of ['grid.html','grid-reopened.html']){
   const markup=read(source);
   assert(!/<script|<canvas|data-fern|Hidden layer/.test(markup));
   assert(markup.includes('repeat(auto-fit,minmax('));
   await tab.setContent(markup);
   for(const [width,expected] of Object.entries(layouts)){
    await tab.setViewportSize({width:Number(width),height:912});
    const actual=await tab.evaluate(()=>{
     const nodes=document.querySelectorAll('main, main :is(section,div,button,a,svg,input)');
     return {overflow:document.documentElement.scrollWidth-innerWidth,rects:[...nodes].map(n=>{
      const r=n.getBoundingClientRect();return {x:r.x,y:r.y,w:r.width,h:r.height}
     })};
    });
    assert.equal(actual.overflow,0,source+' overflow at '+width);
    assert.equal(actual.rects.length,expected.length);
    actual.rects.forEach((r,i)=>{
     boxes++;
     for(const k of ['x','y','w','h']){
      const delta=Math.abs(r[k]-expected[i][k]);worst=Math.max(worst,delta);
      assert(delta<0.15,source+' width '+width+' item '+i+' '+k+' expected '+expected[i][k]+' observed '+r[k]);
     }
    });
    if([390,768,1200].includes(+width)&&source==='grid.html'){
     await tab.screenshot({path:path.join(dir,'browser-grid-'+width+'.png'),fullPage:true});
     await tab.getByPlaceholder('Your name').fill('Test user');
     assert.equal(await tab.getByPlaceholder('Your name').inputValue(),'Test user');
     await tab.evaluate(()=>window.scrollTo(0,0));
    }
   }
  }
  console.log('PASS '+boxes+' boxes across '+Object.keys(layouts).length+' widths on export and reimport. Maximum difference '+worst.toFixed(4)+' CSS px.');
  for(const width of [320,390,655,656,768,972,1080,1280]){
   await tab.setViewportSize({width,height:940});
   const measure=async file=>{
    await tab.setContent(read(file));
    return tab.evaluate(async()=>{
     await document.fonts.ready;
     return [...document.querySelectorAll('main,main > *')].map(el=>{
      const {x,y,width,height}=el.getBoundingClientRect();
      const {color,backgroundColor,fontSize,fontWeight,lineHeight,textAlign}=getComputedStyle(el);
      const runs=[];
      if(el.tagName!=='MAIN'){
       const range=new Range();range.selectNodeContents(el);
       for(const r of range.getClientRects())runs.push([r.x,r.y,r.width,r.height]);
      }
      // A container has no text runs. In this LTR fixture start and left resolve identically.
      const text=runs.length?{fontSize,fontWeight,lineHeight,textAlign:textAlign==='start'?'left':textAlign}:{};
      return {x,y,width,height,color,backgroundColor,text,runs};
     });
    });
   };
   const before=await measure('original.html'),pixels=await tab.screenshot();
   const after=await measure('converted.html');
   assert(pixels.equals(await tab.screenshot()),'CSS import changed rendered pixels at '+width);
   assert.deepEqual(after,before,'CSS import changed the supported page at '+width);
  }
  await tab.setContent('<!doctype html><form style="width:260px;margin:0">'+read('mailing-list.html')+'</form>');
  const reused=tab.getByPlaceholder('Email address');
  assert.equal((await reused.boundingBox()).width,190);
  await reused.fill('test@example.invalid');
  assert.equal(await tab.locator('form').evaluate(f=>new FormData(f).get('email')),'test@example.invalid');
  console.log('PASS original CSS and converted page matched at 8 widths, scaled form asset retained field geometry and data.');
  const designs=JSON.parse(read('workflow.json'));
  let lineCount=0,paragraphs=0,mixedWorst=0;
  for(const file of ['workflow.html','workflow-reopened.html']){
   await tab.setContent(read(file));
   for(const [width,items] of Object.entries(designs)){
    await tab.setViewportSize({width:Number(width),height:980});
    const result=await tab.evaluate(async()=>{
     await document.fonts.ready;
     const groups=document.querySelectorAll('section');
     const nodes=[document.querySelector('main'),groups[0],...groups[0].children,groups[1],...groups[1].children];
     return {overflow:document.documentElement.scrollWidth-innerWidth,items:nodes.map(el=>{
      const r=el.getBoundingClientRect(),lines=[];
      if(getComputedStyle(el).whiteSpace==='pre-wrap'){
       const node=el.firstChild,range=new Range();
       let y;
       for(let i=0;i<node.length;i++){
        range.setStart(node,i);range.setEnd(node,i+1);
        const top=range.getBoundingClientRect().y;
        if(y===undefined||Math.abs(top-y)>1){lines.push('');y=top}
        lines[lines.length-1]+=node.data[i];
       }
      }
      return {box:{x:r.x,y:r.y,w:r.width,h:r.height},lines:lines.map(s=>s.trimEnd())};
     })};
    });
    assert.equal(result.overflow,0,file+' overflow at '+width);
    assert.equal(result.items.length,items.length);
    result.items.forEach(({lines},i)=>{
     if(items[i].lines.length){
      paragraphs++;lineCount+=lines.length;
      assert.deepEqual(lines,items[i].lines.map(s=>s.trimEnd()),file+' line breaks at width '+width+' item '+i);
     }
    });
    result.items.forEach(({box},i)=>{
     for(const key of ['x','y','w','h']){
      const delta=Math.abs(box[key]-items[i].box[key]);
      mixedWorst=Math.max(mixedWorst,delta);
      assert(delta<0.15,file+' width '+width+' item '+i+' '+key+' delta '+delta);
     }
    });
    if(+width===390||+width===1100){
     await tab.getByPlaceholder('Email address').fill('hello@example.invalid');
     assert.equal(await tab.getByPlaceholder('Email address').inputValue(),'hello@example.invalid');
     await tab.evaluate(()=>window.scrollTo(0,0));
     await tab.screenshot({path:path.join(dir,'web-workflow-'+width+'.png'),fullPage:true});
    }
   }
  }
  console.log('PASS '+paragraphs+' paragraphs, '+lineCount+' native and browser lines across '+Object.keys(designs).length+' mixed-layout widths. Maximum box difference '+mixedWorst.toFixed(4)+' CSS px.');
  await tab.setContent(read('starter.html'));
  for(const [width,count] of [[1200,3],[768,2],[390,1]]){
   await tab.setViewportSize({width,height:860});
   const sizes=await tab.locator('main > section').evaluateAll(cards=>cards.map(c=>c.getBoundingClientRect().top));
   assert.equal(sizes.length,6);
   assert.equal(sizes.filter(y=>y===sizes[0]).length,count);
   const choice=tab.getByRole('checkbox',{name:'Select Fern'});
   await choice.check();assert(await choice.isChecked());await choice.uncheck();
  }
  console.log('PASS responsive starter, three device sizes and native HTML checkboxes');
 }finally{await browser.close()}
})()
