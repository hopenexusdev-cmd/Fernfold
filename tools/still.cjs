require('node:fs').mkdirSync('.temp',{recursive:true});
const {chromium}=require('playwright'),fs=require('fs'),assert=require('node:assert');
(async()=>{let b=await chromium.launch({channel:'msedge'});try{
let t=await b.newPage({viewport:{width:1540,height:910}});t.setDefaultTimeout(3500);let errors=[];t.on('pageerror',e=>{errors.push(e.message);console.log(e.message)});
await t.route('**/*',require('./fixture.cjs').route);
await t.addInitScript(()=>{if(window===top){window.events=[];window.ipc={postMessage:s=>{let x=JSON.parse(s);events.push(x);if(x.op==='ready')window.receive({load:{current:0,pages:{}},flags:[false,false]})}}}});
await t.goto('http://studio.localhost');let f=t.frameLocator('#frame'),wait=()=>t.waitForTimeout(620);await wait();await t.screenshot({path:'.temp/editor.png'});
async function click(l){let a=await l.boundingBox();assert(a);await t.mouse.click(a.x+a.width/2,a.y+a.height/2)}
let card=f.locator('main .card').first(),r=await card.boundingBox();
for(const [x,y] of [[r.x+22,r.y+10],[r.x+22,r.y-10],[r.x+22,r.y+10],[r.x-3,r.y+8]]){
 await t.mouse.move(x,y);await t.waitForTimeout(320);
 assert.equal((await card.boundingBox()).y,r.y);
 console.log('top', (await card.boundingBox()).y,'scroll',await t.evaluate(()=>[desk.scrollTop,desk.scrollLeft,desk.scrollWidth,desk.clientWidth]));
}
}finally{await b.close()}})()
