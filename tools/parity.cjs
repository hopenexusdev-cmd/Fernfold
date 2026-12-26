// Compare design and a fresh, independent browser page at the same CSS size.
const {chromium}=require('playwright'),{PNG}=require('pngjs'),assert=require('node:assert/strict');
const fs=require('node:fs');
(async()=>{
 fs.mkdirSync('.temp',{recursive:true});
 const browser=await chromium.launch({channel:'msedge',args:['--disable-background-networking','--host-resolver-rules=MAP * ~NOTFOUND']});
 try{
  const page=await browser.newPage({viewport:{width:2200,height:1301},deviceScaleFactor:1});
  const standalone=await browser.newPage({deviceScaleFactor:1});
  await page.route('**/*',require('./fixture.cjs').route);await standalone.route('**/*',r=>r.abort());
  await page.addInitScript(()=>{
   if(window===top)window.ipc={postMessage:s=>{
    let m=JSON.parse(s);
    if(m.op==='ready')receive({load:{current:0,pages:{}},flags:[false,false]});
    if(m.op==='export')window.result=m.html
   }}
  });
  await page.goto('http://studio.localhost');page.setDefaultTimeout(5000);
  async function ready(){await page.waitForFunction(()=>!!D&&D===F.contentDocument&&mapping.size>0);await page.evaluate(()=>D.fonts.ready.then(()=>true))}
  await ready();
  let failures=[],cases=0;
  async function compare(key,width,height){
   await page.selectOption('#size',width+' × '+height);await page.click('#actual');
   await page.mouse.move(5,5);await page.keyboard.press('Escape');
   await page.click('#export');await page.mouse.move(5,5);
   let html=await page.evaluate(()=>window.result);
   await standalone.setViewportSize({width,height});await standalone.setContent(html);
   await standalone.mouse.move(width-1,height-1);
   await standalone.evaluate(()=>document.fonts.ready.then(()=>true));
   await standalone.waitForTimeout(950);
   let a=await page.locator('#frame').screenshot({}),b=await standalone.screenshot();
   let x=PNG.sync.read(a),y=PNG.sync.read(b);assert.equal(x.width,y.width);assert.equal(x.height,y.height);
   let diff=0,max=0;
   let measure=()=>[...document.body.querySelectorAll('*')].map(el=>{let r=el.getBoundingClientRect();return [r.x,r.y,r.width,r.height]});
   let d=await page.frames()[1].evaluate(measure),e=await standalone.evaluate(measure);
   let paints=()=>[...document.body.querySelectorAll('*')].map(el=>{
    let s=getComputedStyle(el);
    return [s.color,s.backgroundColor,s.font,s.border,s.borderRadius,s.boxShadow,s.clipPath,s.opacity,s.translate,s.transform,s.visibility]
   });
   let styles=await page.frames()[1].evaluate(paints),rendered=await standalone.evaluate(paints);
   for(let i=0;i<styles.length;i++)for(let j=0;j<styles[i].length;j++)if(styles[i][j]!==rendered[i][j]){console.log('Style mismatch',key,i,j,styles[i][j],rendered[i][j]);failures.push([key,i,j])}
   assert.equal(d.length,e.length);
   let gap=Math.max(0,...d.flatMap((r,i)=>r.map((v,k)=>Math.abs(v-e[i][k]))));
   console.log('maximum geometry delta',gap);
   for(let i=0;i<x.data.length;i+=4)if(x.data.readUInt32LE(i)!==y.data.readUInt32LE(i)){diff++;for(let j=0;j<4;j++)max=Math.max(max,Math.abs(x.data[i+j]-y.data[i+j]))}
   console.log(key,width,height,diff,'different pixels, maximum channel delta',max);cases++;
   if(gap>0.001)failures.push([key,'position',gap]);
   if(diff){
    if(!require('./fixture.cjs').local||process.env.STRICT_PIXELS)failures.push([key,width,diff]);
    fs.writeFileSync('.temp/'+key+'-'+width+'-design.png',a);fs.writeFileSync('.temp/'+key+'-'+width+'-export.png',b)
   }
  }
  let count=await page.evaluate(()=>data.list.length);
  for(let i=0;i<count;i++){
   if(i){await page.selectOption('#pages',String(i));await ready()}
   await compare('screen'+i,1536,900);
   if(i===0){
    await compare('tablet',1280,800);await compare('phone',390,844);
    await page.selectOption('#size','1536 × 900');
    await page.evaluate(()=>{
     let card=D.querySelector('main .card');
     select(card);setRadius(card,0,32,false);polygon(card,[[0,0],[100,0],[87,50],[100,100],[0,100]]);moveBy(card,16,12);saveEdit();select(null)
    });
    await compare('shaped',1536,900)
   }
  }
  await page.setInputFiles('#file',{name:'fixture.html',mimeType:'text/html',buffer:Buffer.from('<html class="sage" style="--brand:#32705f"><style>.sage main{padding:64px}section{width:250px;height:120px;background:var(--brand);border-radius:30px 4px;clip-path:polygon(0 0,100% 0,88% 50%,100% 100%,0 100%)}section:hover{translate:12px}</style><body><main><section></section></main></body></html>')});
  await page.waitForFunction(()=>id===19);await ready();await compare('import',390,844);
  assert.deepEqual(failures,[]);console.log('PASS',cases,'layout and style comparisons')
 }finally{await browser.close()}
})()
