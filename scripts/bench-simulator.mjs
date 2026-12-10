// Reproducible same-process comparison. Run after rust-anything build and TS build.
import { performance } from 'node:perf_hooks';
import { createRequire } from 'node:module';
import { cpus } from 'node:os';
import { createDFARunner } from '../packages/simulator/dist/index.js';
const require=createRequire(import.meta.url);
const native=require('../rust/simulator-batch-rs/index.cjs');
const machine={kind:'fa',states:[{id:'q0',name:'q0',x:0,y:0,isInitial:true,isFinal:true}],transitions:[{id:'loop',from:'q0',to:'q0',read:'a'}]};
const input='a'.repeat(10000);
const inputs=Array.from({length:32},()=>input);
const retained=new native.AcceptDFABatch(inputs);
let sink;
function measure(fn) {
  for(let i=0;i<5;i++) sink=fn();
  const samples=[];
  for(let i=0;i<21;i++){const start=performance.now();sink=fn();samples.push(performance.now()-start);}
  samples.sort((a,b)=>a-b);
  return {median_ms:samples[10],min_ms:samples[0],p95_ms:samples[19],samples:21};
}
const tsRun=()=>createDFARunner(machine,input).run(10000).accepted;
const tsStep=()=>{const r=createDFARunner(machine,input);let s=r.currentStep;while(s.status==='running')s=r.step();return r.isAccepted;};
const results={node:process.version,cpu:cpus()[0]?.model,steps_per_word:10000,words_per_batch:inputs.length,
  ts_run_one:measure(tsRun),ts_step_one:measure(tsStep),rust_scalar_one:measure(()=>native.acceptDFA(machine,input,10000)),
  ts_batch:measure(()=>inputs.map(()=>tsRun())),
  rust_run_batch:measure(()=>native.runBatch({kind:'dfa',machine,inputs,maxSteps:10000})),
  rust_retained_batch:measure(()=>retained.run(machine,10000)),
  retained_setup:'construction excluded; inputs retained in Rust; generated --batch acceptDFA:input uses rayon',
};
if(!Array.from(sink).every(Boolean) || native.runBatch({kind:'dfa',machine,inputs,maxSteps:10000}).some(r=>!r.accepted))throw new Error('Benchmark workload was not accepted');
results.run_batch_speedup=results.ts_batch.median_ms/results.rust_run_batch.median_ms;
results.retained_batch_speedup=results.ts_batch.median_ms/results.rust_retained_batch.median_ms;
console.log(JSON.stringify(results,null,2));
