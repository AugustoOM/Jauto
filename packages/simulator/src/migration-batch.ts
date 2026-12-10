/** Reference-only batch facade. Production runners remain unchanged. */
import type { FiniteAutomaton, PushdownAutomaton, TuringMachine, TuringBlockMachine } from '@jauto/core';
import { createDFARunner } from './dfa-runner';
import { createNFARunner } from './nfa-runner';
import { createPDARunner } from './pda-runner';
import { createTMRunner, type TMRunnerOptions } from './tm-runner';
import { runTuringBlockMachine } from './turing-block-runner';
import { validateRunBudget } from './run-budget';

export interface BatchRequest {
  kind: 'dfa' | 'nfa' | 'pda' | 'tm' | 'blocks';
  machine: FiniteAutomaton | PushdownAutomaton | TuringMachine | TuringBlockMachine;
  inputs: readonly string[];
  maxSteps?: number;
  options?: TMRunnerOptions;
}
export function runBatch(request: BatchRequest): unknown[] {
  return request.inputs.map((input) => {
    if (request.kind === 'blocks')
      return runTuringBlockMachine(request.machine as TuringBlockMachine, input, request.maxSteps);
    const runner = request.kind === 'dfa'
      ? createDFARunner(request.machine as FiniteAutomaton, input)
      : request.kind === 'nfa'
        ? createNFARunner(request.machine as FiniteAutomaton, input)
        : request.kind === 'pda'
          ? createPDARunner(request.machine as PushdownAutomaton, input)
          : createTMRunner(request.machine as TuringMachine, input, request.options);
    const result = runner.run(request.maxSteps);
    return {
      accepted: result.accepted,
      outcome: result.outcome,
      ...(result.incompleteReason === undefined ? {} : { incompleteReason: result.incompleteReason }),
      finalConfig: 'activeStates' in result.finalConfig
        ? { ...result.finalConfig, activeStates: [...result.finalConfig.activeStates] }
        : result.finalConfig,
    };
  });
}

/** Small scalar result permits rust-anything's retained-input --batch bridge. */
export function acceptDFA(automaton: FiniteAutomaton, input: string, maxSteps = 10000): boolean {
  const runner = createDFARunner(automaton, input);
  validateRunBudget(maxSteps);
  return runner.run(maxSteps).accepted;
}
