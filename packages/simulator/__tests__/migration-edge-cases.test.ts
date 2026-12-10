import { expect, it } from 'vitest';
import type { FiniteAutomaton, TuringMachine } from '@jauto/core';
import { replayDFA, replayNFA, replayTM } from '../src/migration-runners';
const states=[{id:'0',name:'q0',x:0,y:0,isInitial:true,isFinal:false},{id:'1',name:'q1',x:0,y:0,isInitial:false,isFinal:true}];
it('keeps empty transition IDs in witnesses while snapshot branch paths stay empty',()=> {
  const m:FiniteAutomaton={kind:'fa',states,transitions:[{id:'',from:'0',to:'1',read:'a'}]};
  for(const replay of [replayDFA,replayNFA]) {
    const frames=replay(m,'a',[{type:'step'}]);
    expect(frames[1]?.currentStep.acceptingPath).toEqual(['']);
    expect(frames[1]?.currentStep.configurations[0]).toMatchObject({transitionId:'',path:[]});
  }
});
it('retains initial-state identity on duplicate-ID TM drafts and after reset',()=> {
  const m:TuringMachine={kind:'turing',tapes:1,states:[{...states[0]!,isFinal:true},{...states[0]!,isInitial:false}],transitions:[]};
  const frames=replayTM(m,'',[{type:'step'},{type:'reset'}]);
  expect(frames.map(f=>f.currentStep.status)).toEqual(['accepted','accepted','accepted']);
});
it('preserves TM validation precedence for delimiter-colliding read keys',()=> {
  const m:TuringMachine={kind:'turing',tapes:2,states,transitions:[
    {id:'a',from:'0',to:'1',read:'a',write:'',move:'S',tapeActions:[{read:'a',write:'',move:'S'},{read:'\0b',write:'',move:'S'}]},
    {id:'b',from:'0',to:'1',read:'a',write:'',move:'S',tapeActions:[{read:'a\0',write:'',move:'S'},{read:'b',write:'',move:'S'}]},
  ]};
  expect(()=>replayTM(m,'',[])).toThrow('Nondeterministic');
});
