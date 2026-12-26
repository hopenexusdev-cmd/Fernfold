require('node:fs').mkdirSync('.temp',{recursive:true});
const {chromium}=require('playwright'),fs=require('fs'),assert=require('node:assert');
(async()=>{let b=await chromium.launch({channel:'msedge'});try{
let t=await b.newPage({viewport:{width:1540,height:910}});t.setDefaultTimeout(3500);let errors=[];t.on('pageerror',e=>{errors.push(e.message);console.log(e.message)});
await t.route('**/*',require('./fixture.cjs').route);
await t.addInitScript(()=>{if(window===top){window.events=[];window.ipc={postMessage:s=>{let x=JSON.parse(s);events.push(x);if(x.op==='ready')window.receive({load:{current:0,pages:{}},flags:[false,false]})}}}});
await t.goto('http://studio.localhost');let f=t.frameLocator('#frame'),wait=()=>t.waitForTimeout(620);await wait();await t.screenshot({path:'.temp/editor.png'});
async function click(l){let a=await l.boundingBox();assert(a);await t.mouse.click(a.x+a.width/2,a.y+a.height/2)}
let n=f.locator('main .card').first().locator(':scope > div').nth(1);await click(n);assert(await t.evaluate(()=>pick().tagName==='DIV'));let r=await n.boundingBox();await t.mouse.move(r.x+12,r.y+8);await t.mouse.down();await t.mouse.move(r.x+38,r.y+35,{steps:7});await t.mouse.up();assert(await t.evaluate(()=>!!pick().style.translate));
await t.selectOption('#pages','18');await wait();for(let label of ['Section','Radio','Checkbox','Button','Input','Select'])await t.locator('#insert button').filter({hasText:label}).first().click();
assert.equal(await f.locator('section > *').count(),6);await t.click('#export');assert(await t.evaluate(()=>events.at(-1).html.includes('type="radio"')));
await t.click('#preview');await wait();await f.locator('input[type=radio]').check();await f.locator('input[type=checkbox]').check();await t.click('#preview');await wait();
await t.setInputFiles('#file',{name:'input.html',mimeType:'text/html',buffer:Buffer.from('<style>label{color:red}</style><div><label>Role<input type="text"></label></div><script>alert(1)</script>')});await wait();assert.equal(await f.locator('script').count(),0);assert.equal(await f.locator('label').innerText(),'Role');
await t.on('dialog',d=>d.accept());await t.setInputFiles('#file','.temp/editor.png');await wait();assert.equal(await f.locator('img').count(),1);
await t.setInputFiles('#file',{name:'android.xml',mimeType:'application/xml',buffer:Buffer.from('<hierarchy><node bounds="[0,0][1080,2200]" class="android.view.View"><node bounds="[10,25][480,180]" class="android.widget.Button" text="Test action"/><node class="android.widget.EditText" bounds="[80,230][540,430]" password="true" text="mustBeAbsent"/></node></hierarchy>')});await wait();assert.equal(await f.locator('button').innerText(),'Test action');assert(!await t.evaluate(()=>pages[19].includes('mustBeAbsent')));
let count=await t.evaluate(()=>data.list.length);for(let i=0;i<count;i++){await t.selectOption('#pages',String(i));await t.waitForTimeout(130);await f.locator('main').first().waitFor({state:'attached'})}
assert.deepEqual(errors,[]);console.log('PASS '+count+' screens, nested move, section, controls, preview, export markup, HTML and image import');
}finally{await b.close()}})()
