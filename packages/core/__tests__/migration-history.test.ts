import { describe, expect, it } from 'vitest';
import { replayHistory, type CommandData, type HistoryAction } from '../src/migration-history';
import {
  AddStateCommand,
  AddTransitionCommand,
  BatchCommand,
  CommandHistory,
  MoveStateCommand,
  RemoveStateCommand,
  RemoveTransitionCommand,
  ReplaceAutomatonCommand,
  UpdateStateCommand,
  UpdateTransitionCommand,
} from '../src';
import type { Command, FiniteAutomaton } from '../src';

const states = [0, 1, 2].map((id) => ({
  id: String(id),
  name: `q${id}`,
  x: id * 100,
  y: 0,
  isInitial: id === 0,
  isFinal: id === 2,
}));
const transitions = [
  { id: 'a', from: '0', to: '1', read: 'a' },
  { id: 'b', from: '1', to: '2', read: 'b' },
  { id: 'c', from: '2', to: '0', read: '' },
];
const initial: FiniteAutomaton = { kind: 'fa', states, transitions };

describe('serializable history facade', () => {
  it('preserves duplicate ID exceptions from the original commands', () => {
    expect(() =>
      replayHistory(initial, [
        { type: 'execute', command: { type: 'add-state', state: states[0]! } },
      ]),
    ).toThrow('State ID already exists: 0');
    expect(() =>
      replayHistory(initial, [
        { type: 'execute', command: { type: 'add-transition', transition: transitions[0]! } },
      ]),
    ).toThrow('Transition ID already exists: a');
  });
  const newState = { ...states[0]!, id: '3', name: 'q3', isInitial: false };
  const newTransition = { id: 'd', from: '0', to: '2', read: 'ab' };
  const commands: [CommandData, () => Command][] = [
    [{ type: 'add-state', state: newState }, () => new AddStateCommand(newState)],
    [
      { type: 'remove-state', state: states[1]!, connectedTransitions: transitions.slice(0, 2) },
      () => new RemoveStateCommand(states[1]!, transitions.slice(0, 2)),
    ],
    [
      { type: 'move-state', stateId: '1', oldX: 100, oldY: 0, newX: 20, newY: 40 },
      () => new MoveStateCommand('1', 100, 0, 20, 40),
    ],
    [
      {
        type: 'update-state',
        stateId: '1',
        oldProps: { name: 'q1' },
        newProps: { name: 'renamed' },
      },
      () => new UpdateStateCommand('1', { name: 'q1' }, { name: 'renamed' }),
    ],
    [
      { type: 'add-transition', transition: newTransition },
      () => new AddTransitionCommand(newTransition),
    ],
    [
      { type: 'remove-transition', transition: transitions[1]! },
      () => new RemoveTransitionCommand(transitions[1]!),
    ],
    [
      {
        type: 'update-transition',
        transitionId: 'a',
        oldProps: { read: 'a' },
        newProps: { read: 'aa' },
      },
      () => new UpdateTransitionCommand('a', { read: 'a' }, { read: 'aa' }),
    ],
    [
      {
        type: 'replace',
        label: 'New PDA',
        replacement: { kind: 'pda', states: [], transitions: [] },
      },
      () => new ReplaceAutomatonCommand('New PDA', { kind: 'pda', states: [], transitions: [] }),
    ],
    [
      {
        type: 'batch',
        label: 'Nested batch',
        commands: [
          { type: 'add-state', state: newState },
          {
            type: 'batch',
            label: 'Edges',
            commands: [{ type: 'add-transition', transition: newTransition }],
          },
        ],
      },
      () =>
        new BatchCommand('Nested batch', [
          new AddStateCommand(newState),
          new BatchCommand('Edges', [new AddTransitionCommand(newTransition)]),
        ]),
    ],
  ];

  it.each(commands)(
    'matches the actual command and history for $type',
    (command, createCommand) => {
      const actions: HistoryAction[] = [
        { type: 'execute', command },
        { type: 'undo' },
        { type: 'redo' },
        { type: 'undo' },
      ];
      const frames = replayHistory(initial, actions);
      const history = new CommandHistory();
      let automaton = history.execute(createCommand(), initial);
      expect(frames[1]).toEqual({
        automaton,
        canUndo: true,
        canRedo: false,
        undoLabel: history.undoLabel,
        redoLabel: null,
      });
      automaton = history.undo(automaton)!.automaton;
      expect(frames[2]?.automaton).toEqual(automaton);
      expect(automaton).toEqual(initial);
      automaton = history.redo(automaton)!.automaton;
      expect(frames[3]?.automaton).toEqual(automaton);
      expect(frames[4]?.automaton).toEqual(initial);
      expect(replayHistory(initial, JSON.parse(JSON.stringify(actions)))).toEqual(frames);
      expect(JSON.parse(JSON.stringify(frames))).toEqual(frames);
    },
  );

  it('preserves exact order after removing an interior state and its edges', () => {
    const frames = replayHistory(initial, [
      {
        type: 'execute',
        command: {
          type: 'remove-state',
          state: states[1]!,
          connectedTransitions: transitions.slice(0, 2),
        },
      },
      { type: 'undo' },
      { type: 'redo' },
      { type: 'undo' },
    ]);
    expect(frames[2]?.automaton).toEqual(initial);
    expect(frames[4]?.automaton).toEqual(initial);
  });

  it('handles empty stacks, branching after undo, and clear without changing the document', () => {
    const frames = replayHistory(initial, [
      { type: 'undo' },
      { type: 'redo' },
      { type: 'execute', command: { type: 'add-state', state: newState } },
      { type: 'undo' },
      { type: 'execute', command: { type: 'add-transition', transition: newTransition } },
      { type: 'redo' },
      { type: 'clear' },
      { type: 'undo' },
    ]);
    expect(frames[1]).toEqual(frames[0]);
    expect(frames[2]).toEqual(frames[0]);
    expect(frames[4]?.canRedo).toBe(true);
    expect(frames[5]?.canRedo).toBe(false);
    expect(frames[6]).toEqual(frames[5]);
    expect(frames[7]).toMatchObject({
      canUndo: false,
      canRedo: false,
      undoLabel: null,
      redoLabel: null,
    });
    expect(frames[8]).toEqual(frames[7]);
  });

  it('does not retain inputs or share documents across frames or calls', () => {
    const before = structuredClone(initial);
    const actions: HistoryAction[] = [
      { type: 'execute', command: { type: 'add-state', state: newState } },
    ];
    const frames = replayHistory(initial, actions);
    const expected = structuredClone(frames);
    Object.assign(frames[0]!.automaton.states[0]!, { name: 'changed' });
    expect(frames[1]).toEqual(expected[1]);
    expect(initial).toEqual(before);
    expect(replayHistory(initial, actions)).toEqual(expected);
  });
});
