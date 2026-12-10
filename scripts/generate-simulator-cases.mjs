import { readFileSync } from 'node:fs';
import { parseJFFDocument } from '../packages/jff/dist/index.js';
let seed = Number(process.env.RUST_ANYTHING_SEED ?? 20261221) >>> 0;
const random = (n) => { seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0; return Math.floor(seed / 2 ** 32 * n); };
const pick = (xs) => xs[random(xs.length)];
const state = (id, initial = false, final = false) => ({id:String(id),name:`q${id}`,x:0,y:0,isInitial:initial,isFinal:final});
const emit = (fn, ...args) => console.log(JSON.stringify({fn,args}));
const run = [{type:'run',maxSteps:30}];
const mixed = [{type:'run',maxSteps:0},{type:'step'},{type:'snapshot'},{type:'run',maxSteps:2},{type:'cancel'},{type:'step'},{type:'reset'},{type:'run',maxSteps:12}];
const fixtures = [['ex1.3a.jff','replayNFA',['','a','ab','aab','abab','bbb']],['ex5.1.jff','replayPDA',['','ab','aabb','aaabbb','aab']],['ex9-anbncn.jff','replayTM',['','abc','aabbcc','aaabbbccc','abcc']],['turingAnBnCnMulti.jff','replayTM',['','abc','aabbcc','aaabbbccc','abcc']],['asfirst.jff','runBlocks',['','a','abab','bbbaa']]];
for (const [file,fn,words] of fixtures) {
  const document=parseJFFDocument(readFileSync(new URL(`../packages/jff/__tests__/fixtures/official/${file}`,import.meta.url),'utf8'));
  for (const word of words) emit(fn,document,word,fn==='runBlocks'?1000:[{type:'run',maxSteps:300}]);
}
// Explicit resource-limit case: the TS runner keeps the previous frontier on overflow.
emit('replayPDA',{kind:'pda',states:[state(0,true),state(1,false,true)],transitions:Array.from({length:1001},(_,i)=>({id:`wide${i}`,from:'0',to:'1',read:'',pop:'',push:String(i)}))},'a',[{type:'step'},{type:'run',maxSteps:1},{type:'cancel'},{type:'reset'}]);
for(let i=0;i<Number(process.env.RUST_ANYTHING_CASES ?? 350);i++) {
  const kind=pick(['DFA','NFA','PDA','TM','Blocks']);
  if (kind==='TM' && random(3)!==0) {
    const tapes=1+random(8);
    const machine={kind:'turing',tapes,states:[state(0,true),state(1,false,true)],transitions:['a','b',''].map((read,i)=>({id:`valid${i}`,from:'0',to:i===2?'1':'0',read,write:read,move:'R',tapeActions:Array.from({length:tapes},(_,t)=>({read:t===0?read:'',write:'',move:t===0?'R':pick(['S','L','R'])}))}))};
    emit('replayTM',machine,pick(['','a','abb','a'.repeat(60),'😀']),pick([run,mixed]),pick([{}, {acceptByFinalState:false,acceptByHalting:true}]));continue;
  }
  const states=Array.from({length:2+random(4)},(_,i)=>state(i,i===0 && random(12)!==0,random(3)===0));
  const input=pick(['','a','b','ab','aab','abba','😀a','\t a','é','a'.repeat(100)]);
  const actions=pick([run,mixed,[{type:'run',maxSteps:pick([-1,0.5,0,1,2,5])}],[{type:'cancel'},{type:'run'},{type:'reset'},{type:'step'}]]);
  if(kind==='Blocks') {
    const ts=Array.from({length:random(7)},(_,i)=>({id:`b${i}`,from:String(random(states.length)),to:String(random(states.length)),read:pick(['a','b','','~','!a','a,b}x','x']),write:pick(['','~','b','x']),move:pick(['L','R','S']),blockEdge:random(7)===0}));
    if(random(3)===0) states[0].block={name:'nested',machine:{states:[state('inner',true,true)],transitions:[]}};
    emit('runBlocks',{kind:'turing-blocks',tapes:1,states,transitions:ts},input,pick([-1,0,0.5,1,2,20]));continue;
  }
  const tapes=kind==='TM'?1+random(8):1;
  const transitions=Array.from({length:random(9)},(_,i)=>{
    const edge={id:`t${i}`,from:String(random(states.length)),to:String(random(states.length)),read:pick(kind==='TM'?['','a','b','□','~','!a','ab','😀']:['','a','b','ab','😀','\t',' '])};
    if(kind==='PDA') Object.assign(edge,{pop:pick(['','Z','a','ab']),push:pick(['','Z','aZ','ab','😀'])});
    if(kind==='TM') {Object.assign(edge,{write:pick(['','a','□','b']),move:pick(['L','R','S'])});if(tapes>1) edge.tapeActions=Array.from({length:tapes},(_,j)=>({read:j===0?edge.read:'',write:pick(['','a']),move:pick(['L','R','S'])}));}
    return edge;
  });
  const document={kind:kind==='PDA'?'pda':kind==='TM'?'turing':'fa',states,transitions,...(kind==='TM'?{tapes}:{})};
  const args=[document,input,actions];if(kind==='TM')args.push(pick([{}, {acceptByFinalState:false,acceptByHalting:true},{allowStay:false},{acceptByFinalState:false,acceptByHalting:false}]));
  emit(`replay${kind}`,...args);
}
