import { afterEach, describe, expect, it } from 'vitest';
import { replayIds, type IdAction } from '../src/migration-ids';
import { generateStateId, generateTransitionId, resetIdCounters } from '../src/ids';

afterEach(resetIdCounters);

describe('serializable ID allocation', () => {
  const scenarios: IdAction[][] = [
    [],
    [{ type: 'reset' }],
    [
      { type: 'state', existing: [] },
      { type: 'state', existing: [] },
      { type: 'transition', existing: [] },
    ],
    [
      { type: 'state', existing: [{ id: 's0' }, { id: 's1' }, { id: 's3' }] },
      { type: 'state', existing: [{ id: 's2' }, { id: 's3' }] },
      { type: 'transition', existing: [{ id: 't0' }, { id: 't1' }] },
    ],
    [
      { type: 'transition', existing: [{ id: 's0' }, { id: 't00' }, { id: 't-1' }, { id: 'λ' }] },
      { type: 'state', existing: [{ id: '' }, { id: 's00' }, { id: 's0' }, { id: 's0' }] },
    ],
    [
      { type: 'state', existing: [] },
      { type: 'transition', existing: [] },
      { type: 'reset' },
      { type: 'transition', existing: [] },
      { type: 'state', existing: [{ id: 's0' }] },
    ],
  ];

  it.each(scenarios.map((actions, index) => ({ index, actions })))(
    'matches original allocators for scenario $index',
    ({ actions }) => {
      resetIdCounters();
      const expected = actions.map((action) => {
        if (action.type === 'reset') {
          resetIdCounters();
          return null;
        }
        return action.type === 'state'
          ? generateStateId(action.existing)
          : generateTransitionId(action.existing);
      });
      const before = structuredClone(actions);
      const result = replayIds(actions);
      expect(result).toEqual(expected);
      expect(actions).toEqual(before);
      expect(replayIds(JSON.parse(JSON.stringify(actions)))).toEqual(expected);
    },
  );

  it('does not affect the production counters', () => {
    resetIdCounters();
    expect(generateStateId()).toBe('s0');
    expect(replayIds([{ type: 'state', existing: [{ id: 's0' }] }, { type: 'reset' }])).toEqual([
      's1',
      null,
    ]);
    expect(generateStateId()).toBe('s1');
    expect(generateTransitionId()).toBe('t0');
  });

  it('skips a long contiguous set of imported IDs', () => {
    const existing = Array.from({ length: 1000 }, (_, index) => ({ id: `s${index}` }));
    expect(
      replayIds([
        { type: 'state', existing },
        { type: 'state', existing: [] },
      ]),
    ).toEqual(['s1000', 's1001']);
  });
});
