const fs=require('node:fs');
const local=!process.env.CANVAS_EXAMPLE&&fs.existsSync('assets/screens.json')&&fs.existsSync('assets/local.js');
const files={
 '/':'index.html','/app.js':'app.js','/pack.js':local?'local.js':'example.js',
 '/screens.json':local?'screens.json':'example.json'
};
function route(r){
 let url=new URL(r.request().url());
 if(url.host!=='studio.localhost'||!Object.hasOwn(files,url.pathname))return r.abort();
 return r.fulfill({path:'assets/'+files[url.pathname]})
}
module.exports={route,local};
