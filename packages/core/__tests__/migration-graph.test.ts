import { describe, expect, it } from 'vitest';
import type { AnyAutomaton, FiniteAutomaton, PushdownAutomaton, TuringMachine } from '../src/types';
import { editGraph, inspectGraph } from '../src/migration-graph';

const states = [
  { id: '0', name: 'q0', x: 0, y: 0, isInitial: true, isFinal: false },
  { id: '1', name: 'q1', x: 100, y: 0, isInitial: false, isFinal: true },
];
const fa: FiniteAutomaton = {
  kind: 'fa',
  states,
  transitions: [{ id: 't0', from: '0', to: '1', read: 'ab😀' }],
};
const pda: PushdownAutomaton = {
  kind: 'pda',
  states,
  transitions: [{ ...fa.transitions[0]!, pop: 'Z', push: 'AZ' }],
};
const tm: TuringMachine = {
  kind: 'turing',
  tapes: 2,
  states,
  transitions: [
    {
      ...fa.transitions[0]!,
      read: 'a',
      write: 'x',
      move: 'R',
      tapeActions: [
        { read: 'a', write: 'x', move: 'R' },
        { read: '', write: '😀', move: 'S' },
      ],
    },
  ],
};

describe('graph verification facade', () => {
  it.each([fa, pda, tm])(
    'preserves metadata and transition families while editing $kind',
    (automaton) => {
      const original = structuredClone(automaton);
      const added = editGraph(automaton, { type: 'add-state', state: { ...states[1]!, id: '2' } });
      expect(added.states.map((state) => state.id)).toEqual(['0', '1', '2']);
      const updated = editGraph(added, {
        type: 'update-state',
        stateId: '1',
        updates: { name: 'renamed', x: -0.25, label: ' λ ' },
      });
      expect(updated.states[1]).toMatchObject({ name: 'renamed', x: -0.25, label: ' λ ' });
      const edges = editGraph(updated, {
        type: 'add-transition',
        transition: { ...automaton.transitions[0]!, id: 't1', from: '2' },
      });
      const edited = editGraph(edges, {
        type: 'update-transition',
        transitionId: 't1',
        updates: { read: 'b' },
      });
      expect(edited.transitions[1]?.read).toBe('b');
      const removed = editGraph(edited, { type: 'remove-state', stateId: '1' });
      expect(removed.transitions).toEqual([]);
      expect(
        editGraph(edges, { type: 'remove-transition', transitionId: 't0' }).transitions.map(
          (edge) => edge.id,
        ),
      ).toEqual(['t1']);
      expect(editGraph(automaton, { type: 'remove-state', stateId: 'missing' })).toEqual(automaton);
      expect(
        editGraph(automaton, {
          type: 'update-state',
          stateId: 'missing',
          updates: { name: 'ignored' },
        }),
      ).toEqual(automaton);
      expect(() => editGraph(automaton, { type: 'add-state', state: states[0]! })).toThrow(
        'State ID already exists: 0',
      );
      expect(() =>
        editGraph(automaton, { type: 'add-transition', transition: automaton.transitions[0]! }),
      ).toThrow('Transition ID already exists: t0');
      expect(automaton).toEqual(original);
    },
  );

  it('distinguishes whole transition strings from code point input alphabets', () => {
    expect(inspectGraph(fa, '0')).toMatchObject({
      state: states[0],
      foundState: states[0],
      outgoing: fa.transitions,
      incoming: [],
      alphabet: ['ab😀'],
      inputAlphabet: ['a', 'b', '😀'],
      stackAlphabet: null,
      tapeAlphabet: null,
      hasInitialState: true,
      initialState: states[0],
      deterministic: true,
      complete: false,
      unreachable: false,
      structure: [],
      diagnostics: [],
    });
    expect(inspectGraph(fa, 'missing').state).toBeNull();
    expect(inspectGraph(pda, '1')).toMatchObject({
      alphabet: ['ab😀', 'Z', 'AZ'],
      stackAlphabet: ['Z', 'A'],
    });
    expect(inspectGraph(tm, '0')).toMatchObject({
      alphabet: ['a', 'x'],
      tapeAlphabet: ['□', 'a', 'x', '😀'],
      complete: false,
    });
  });

  it('preserves diagnostic order for damaged IDs and nonfinite coordinates', () => {
    const broken: FiniteAutomaton = {
      ...fa,
      states: [states[0]!, { ...states[0]!, x: NaN, y: Infinity }],
      transitions: [
        { id: '', from: 'missing', to: 'also-missing', read: '' },
        { id: '', from: '0', to: '0', read: '' },
      ],
    };
    expect(inspectGraph(broken, '0').structure.map((diagnostic) => diagnostic.message)).toEqual([
      'Duplicate or empty state ID: "0"',
      'State coordinates must be finite numbers',
      'Multiple initial states defined',
      'Duplicate or empty transition ID: ""',
      'Transition references missing source state "missing"',
      'Transition references missing target state "also-missing"',
      'Duplicate or empty transition ID: ""',
    ]);
  });

  it('handles blank aliases and ordered TM diagnostics including invalid movements', () => {
    const invalid = {
      ...tm,
      tapes: 0.5,
      transitions: [
        {
          id: 't',
          from: '0',
          to: '0',
          read: '',
          write: '',
          move: 'UP',
          tapeActions: [{ read: '□', write: 'x', move: 'UP' }],
        },
      ],
    } as unknown as TuringMachine;
    expect(inspectGraph(invalid, '0').structure.map((diagnostic) => diagnostic.message)).toEqual([
      'Tape count must be a positive integer',
      'TM transition action count must match the tape count',
      'TM primary transition fields must match tape 1',
      'TM movement must be L, R or S',
    ]);
  });

  it.each(['fa', 'pda', 'turing'] as const)('inspects empty %s drafts', (kind) => {
    const automaton = {
      kind,
      states: [],
      transitions: [],
      ...(kind === 'turing' ? { tapes: 1 } : {}),
    } as AnyAutomaton;
    expect(inspectGraph(automaton, '')).toMatchObject({
      state: null,
      initialState: null,
      hasInitialState: false,
      unreachable: false,
      structure: [],
    });
  });
});
