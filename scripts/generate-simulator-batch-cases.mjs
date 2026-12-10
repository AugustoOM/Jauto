import { spawnSync } from 'node:child_process';
const generated=spawnSync(process.execPath,['scripts/generate-simulator-cases.mjs'],{encoding:'utf8'});
if(generated.status!==0) throw new Error(generated.stderr);
for(const line of generated.stdout.trim().split(/\r?\n/u)) {
  const {fn,args}=JSON.parse(line);
  const [machine,input,actions,options]=args;
  const kind=fn==='runBlocks'?'blocks':fn.replace('replay','').toLowerCase();
  const maxSteps=kind==='blocks'?actions:(actions.find(a=>a.type==='run')?.maxSteps ?? 30);
  console.log(JSON.stringify({fn:'runBatch',args:[{kind,machine,inputs:[input,'',input+'a','b'],maxSteps,...(options?{options}:{})}]}));
  if(kind==='dfa') console.log(JSON.stringify({fn:'acceptDFA',args:[machine,input,maxSteps]}));
}
const machine={kind:'fa',states:[{id:'0',name:'q0',x:0,y:0,isInitial:true,isFinal:true}],transitions:[{id:'a',from:'0',to:'0',read:'a'}]};
console.log(JSON.stringify({fn:'runBatch',args:[{kind:'dfa',machine,inputs:[],maxSteps:-1}]}));
// Large scalar case is timed by rust-anything bench without transporting its trace.
console.log(JSON.stringify({fn:'acceptDFA',args:[machine,'a'.repeat(10000),10000]}));
