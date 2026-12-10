import { describe, expect, it } from 'vitest';
import type { FiniteAutomaton, PushdownAutomaton, TuringMachine, TuringBlockMachine } from '@jauto/core';
import { runBatch, acceptDFA } from '../src/migration-batch';
const states = [{id:'0',name:'q0',x:0,y:0,isInitial:true,isFinal:true}];
const fa:FiniteAutomaton = {kind:'fa',states,transitions:[{id:'a',from:'0',to:'0',read:'a'}]};
const pda:PushdownAutomaton = {kind:'pda',states,transitions:[{id:'a',from:'0',to:'0',read:'a',pop:'',push:''}]};
const tm:TuringMachine = {kind:'turing',tapes:1,states,transitions:[]};
const blocks:TuringBlockMachine = {kind:'turing-blocks',tapes:1,states,transitions:[]};
describe('batch reference boundary', () => {
  it.each(['dfa','nfa','pda','tm','blocks'] as const)('%s keeps input order and terminal outcomes',kind => {
    const machine = kind==='pda'?pda:kind==='tm'?tm:kind==='blocks'?blocks:fa;
    const result=runBatch({kind,machine,inputs:['aa','','b'],maxSteps:10});
    expect(result).toHaveLength(3);
    expect(result[0]).toMatchObject({outcome:'accepted'});
    expect(result[1]).toMatchObject({outcome:'accepted'});
    expect(result[2]).toMatchObject({outcome:kind==='tm'||kind==='blocks'?'accepted':'rejected'});
    expect(result.every(v=>!('steps' in (v as object)) || kind==='blocks')).toBe(true);
  });
  it('does no validation or execution for an empty batch',()=> {
    expect(runBatch({kind:'dfa',machine:{...fa,states:[]},inputs:[],maxSteps:-1})).toEqual([]);
  });
  it('preserves incomplete results and budget errors',()=> {
    expect(runBatch({kind:'dfa',machine:fa,inputs:['a'],maxSteps:0})).toMatchObject([{outcome:'incomplete',incompleteReason:'step-limit'}]);
    expect(()=>runBatch({kind:'dfa',machine:fa,inputs:['a'],maxSteps:-1})).toThrow(RangeError);
    expect(()=>runBatch({kind:'blocks',machine:blocks,inputs:['a'],maxSteps:0})).toThrow(RangeError);
  });
  it('supports the scalar retained-input benchmark boundary',()=> {
    expect(acceptDFA(fa,'aaa')).toBe(true);
    expect(acceptDFA(fa,'b')).toBe(false);
    expect(acceptDFA(fa,'a',0)).toBe(false);
    expect(()=>acceptDFA(fa,'a',-1)).toThrow(RangeError);
  });
});
