import { describe, expect, it } from 'vitest';
import type { FiniteAutomaton, PushdownAutomaton, TuringMachine } from '@jauto/core';
import {
  replayDFA,
  replayNFA,
  replayPDA,
  replayTM,
  runBlocks,
  type RunnerAction,
} from '../src/migration-runners';
import {
  createDFARunner,
  createNFARunner,
  createPDARunner,
  createTMRunner,
  runTuringBlockMachine,
} from '../src';

const states = [
  { id: '0', name: 'q0', x: 0, y: 0, isInitial: true, isFinal: false },
  { id: '1', name: 'q1', x: 100, y: 0, isInitial: false, isFinal: true },
];
const fa: FiniteAutomaton = {
  kind: 'fa',
  states,
  transitions: [{ id: 'a', from: '0', to: '1', read: 'a' }],
};
const pda: PushdownAutomaton = {
  kind: 'pda',
  states,
  transitions: [{ ...fa.transitions[0]!, pop: '', push: '' }],
};
const tm: TuringMachine = {
  kind: 'turing',
  tapes: 1,
  states,
  transitions: [{ ...fa.transitions[0]!, write: 'a', move: 'S' }],
};
const actions: RunnerAction[] = [
  { type: 'run', maxSteps: 0 },
  { type: 'step' },
  { type: 'snapshot' },
  { type: 'reset' },
  { type: 'cancel' },
  { type: 'run', maxSteps: 2 },
  { type: 'reset' },
  { type: 'run' },
];
const jsonData = (value: unknown): unknown =>
  JSON.parse(JSON.stringify(value, (_key, item) => (item instanceof Set ? [...item] : item)));

describe('serializable runner facades', () => {
  const runners = [
    ['DFA', () => replayDFA(fa, 'a', actions), () => createDFARunner(fa, 'a')],
    ['NFA', () => replayNFA(fa, 'a', actions), () => createNFARunner(fa, 'a')],
    ['PDA', () => replayPDA(pda, 'a', actions), () => createPDARunner(pda, 'a')],
    ['TM', () => replayTM(tm, 'a', actions), () => createTMRunner(tm, 'a')],
  ] as const;

  it.each(runners)(
    '%s matches direct execution including reset, cancel and run(0)',
    (_name, replay, create) => {
      const frames = replay();
      const runner = create();
      const expected: unknown[] = [];
      expected.push(
        jsonData({
          currentStep: runner.currentStep,
          runResult: null,
          isHalted: runner.isHalted,
          isAccepted: runner.isAccepted,
        }),
      );
      for (const action of actions) {
        let step;
        let runResult = null;
        if (action.type === 'step') step = runner.step();
        if (action.type === 'run') runResult = runner.run(action.maxSteps);
        if (action.type === 'reset') runner.reset();
        if (action.type === 'cancel') runner.cancel();
        expected.push(
          jsonData({
            currentStep: step ?? runner.currentStep,
            runResult,
            isHalted: runner.isHalted,
            isAccepted: runner.isAccepted,
          }),
        );
      }
      expect(frames).toEqual(expected);
      expect(frames[1]?.runResult).toMatchObject({
        outcome: 'incomplete',
        incompleteReason: 'step-limit',
        steps: [],
      });
      expect(frames[2]?.currentStep.transitionIds).toEqual(['a']);
      expect(frames[3]?.currentStep.transitionIds).toEqual([]);
      expect(frames[6]?.runResult?.outcome).toBe('canceled');
      expect(frames[8]?.runResult?.outcome).toBe('accepted');
      expect(jsonData(frames)).toEqual(frames);
      expect(replay()).toEqual(frames);
    },
  );

  it('preserves NFA epsilon closure order and accepting witness as JSON arrays', () => {
    const nfa: FiniteAutomaton = {
      ...fa,
      transitions: [
        { id: 'epsilon', from: '0', to: '1', read: '' },
        { id: 'loop', from: '1', to: '1', read: 'ab' },
      ],
    };
    const frames = replayNFA(nfa, 'ab', [{ type: 'run' }]);
    expect(frames[0]?.currentStep.config).toMatchObject({ activeStates: ['0', '1'] });
    expect(frames[1]?.runResult).toMatchObject({ accepted: true });
    expect(frames[1]?.runResult?.steps.at(-1)?.acceptingPath).toEqual(['epsilon', 'loop']);
    expect(jsonData(frames)).toEqual(frames);
  });

  it.each([
    ['DFA', (input: string, actions: RunnerAction[]) => replayDFA(fa, input, actions)],
    ['NFA', (input: string, actions: RunnerAction[]) => replayNFA(fa, input, actions)],
    ['PDA', (input: string, actions: RunnerAction[]) => replayPDA(pda, input, actions)],
    ['TM', (input: string, actions: RunnerAction[]) => replayTM(tm, input, actions)],
  ] as const)(
    '%s distinguishes terminal outcomes, acceptance and a resumable budget',
    (name, replay) => {
      const terminalOutcome = name === 'TM' ? 'halted' : 'rejected';
      expect(replay('x', [{ type: 'run' }])[1]?.runResult?.outcome).toBe(terminalOutcome);
      expect(replay('a', [{ type: 'run', maxSteps: 1 }])[1]?.runResult?.outcome).toBe('accepted');
      const resumed = replay('a', [
        { type: 'run', maxSteps: 0 },
        { type: 'run', maxSteps: 1 },
      ]);
      expect(resumed[1]?.runResult?.outcome).toBe('incomplete');
      expect(resumed[2]?.runResult?.outcome).toBe('accepted');
      expect(replay('', [{ type: 'run' }])[1]?.runResult?.outcome).toBe(terminalOutcome);
    },
  );

  it('keeps previous frames detached from later run/reset operations and caller mutations', () => {
    const loop: FiniteAutomaton = {
      ...fa,
      states: [{ ...states[0]!, isFinal: true }],
      transitions: [{ id: 'loop', from: '0', to: '0', read: 'a' }],
    };
    const prefix: RunnerAction[] = [{ type: 'step' }];
    const first = replayDFA(loop, 'aa', prefix);
    const full = replayDFA(loop, 'aa', [...prefix, { type: 'run' }, { type: 'reset' }]);
    expect(full.slice(0, 2)).toEqual(first);
    full[1]!.currentStep.configurations[0]!.path = ['changed'];
    expect(replayDFA(loop, 'aa', prefix)).toEqual(first);
  });

  it.each([-1, 0.5, Infinity, NaN])('preserves budget errors for %s', (maxSteps) => {
    for (const replay of [
      () => replayDFA(fa, 'a', [{ type: 'run', maxSteps }]),
      () => replayNFA(fa, 'a', [{ type: 'run', maxSteps }]),
      () => replayPDA(pda, 'a', [{ type: 'run', maxSteps }]),
      () => replayTM(tm, 'a', [{ type: 'run', maxSteps }]),
    ])
      expect(replay).toThrow(RangeError);
  });

  it('preserves unsupported TM profile errors', () => {
    expect(() => replayTM(tm, 'a', [], { allowStay: false })).toThrow('Stay moves are disabled');
  });

  it('preserves multi-tape configurations and head positions', () => {
    const multi: TuringMachine = {
      ...tm,
      tapes: 3,
      transitions: [
        {
          ...tm.transitions[0]!,
          tapeActions: [
            { read: 'a', write: 'a', move: 'R' },
            { read: '', write: 'b', move: 'L' },
            { read: '', write: 'c', move: 'S' },
          ],
        },
      ],
    };
    const result = replayTM(multi, 'a', [{ type: 'run' }])[1]?.runResult;
    expect(result).toMatchObject(jsonData(createTMRunner(multi, 'a').run()) as object);
    // The runner extends the tape at the left edge, keeping its visible head at 0.
    expect(result?.finalConfig).toMatchObject({ headPositions: [1, 0, 0] });
  });

  it('delegates block execution and preserves its positive budget contract', () => {
    const machine = { states, transitions: [] };
    expect(runBlocks(machine, 'abc')).toEqual(runTuringBlockMachine(machine, 'abc'));
    expect(runBlocks(machine, 'abc', 1)).toMatchObject({
      outcome: 'rejected',
      tape: 'abc',
      steps: 0,
    });
    expect(() => runBlocks(machine, '', 0)).toThrow(RangeError);
  });
});
