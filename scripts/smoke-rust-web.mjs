import {chromium} from '@playwright/test';
const base=process.argv[2]??'http://127.0.0.1:4180';
let healthy=false;
for(let i=0;i<30;i++){
  try{healthy=(await fetch(`${base}/health`)).status===200;}catch{}
  if(healthy)break;await new Promise(resolve=>setTimeout(resolve,1000));
}
if(!healthy)throw new Error('Static container did not become healthy');
const browser=await chromium.launch();
try{
  const page=await browser.newPage();const errors=[];page.on('pageerror',error=>errors.push(error.message));
  const wasm=page.waitForResponse(response=>new URL(response.url()).pathname.endsWith('.wasm'));
  await page.goto(base);const response=await wasm;
  if(!response.ok()||!response.headers()['content-type']?.startsWith('application/wasm'))throw new Error('Wrong WASM status or MIME type');
  await page.getByRole('button',{name:/Finite automaton/}).click();await page.getByRole('button',{name:'Save',exact:true}).waitFor();
  const missing=await fetch(`${base}/assets/missing.wasm`);if(missing.status!==404)throw new Error('Missing asset must return 404');
  const fallback=await fetch(`${base}/some/spa/route`);if(fallback.status!==200||!(await fallback.text()).includes('<html'))throw new Error('SPA fallback failed');
  if(errors.length)throw new Error(errors.join('\n'));
  console.log('Static container: health, WASM MIME, SPA routing and editor startup passed.');
}finally{await browser.close();}
