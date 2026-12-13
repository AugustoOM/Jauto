import { createServer } from 'node:http';
import { readFile } from 'node:fs/promises';
import { resolve,sep,extname } from 'node:path';
const root=resolve('target/dx/jauto-web/release/web/public');
const types={'.wasm':'application/wasm','.js':'text/javascript','.html':'text/html; charset=utf-8','.css':'text/css','.png':'image/png','.svg':'image/svg+xml'};
createServer(async(req,res)=>{try{const path=decodeURIComponent(new URL(req.url,'http://localhost').pathname);const file=resolve(root,'.'+(path==='/'?'/index.html':path));if(!file.startsWith(root+sep)){res.writeHead(403).end();return;}const content=await readFile(file);res.writeHead(200,{'Content-Type':types[extname(file)]??'application/octet-stream','Cache-Control':'no-store'}).end(content);}catch{res.writeHead(404).end();}}).listen(4180,'127.0.0.1');
