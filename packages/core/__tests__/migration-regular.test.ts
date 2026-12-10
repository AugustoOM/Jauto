import { describe, expect, it } from 'vitest';
import { evaluateRegular } from '../src/migration-regular';

describe('regular-expression verification boundary', () => {
  it.each(['', 'a+a+∅', '()+a', '😀+\\+', '(a+b)**', '\\!∅', '+', 'a b'])(
    'parses and constructs %s',
    (source) => {
      const expression = evaluateRegular({ action: 'parse', source });
      expect(evaluateRegular({ action: 'nfa', source })).toMatchObject({ kind: 'fa' });
      expect(typeof evaluateRegular({ action: 'format', expression: expression as never })).toBe(
        'string',
      );
    },
  );
  it.each(['*', ')', '(😀', '\\', 'a)'])('preserves syntax errors for %s', (source) => {
    expect(() => evaluateRegular({ action: 'parse', source })).toThrow(/position/);
    expect(() => evaluateRegular({ action: 'nfa', source })).toThrow(/position/);
  });
  it('normalizes operations and preserves raw AST behavior for Thompson', () => {
    expect(
      evaluateRegular({
        action: 'union',
        expressions: [
          { kind: 'empty' },
          { kind: 'symbol', value: 'a' },
          { kind: 'symbol', value: 'a' },
        ],
      }),
    ).toEqual({ kind: 'symbol', value: 'a' });
    expect(evaluateRegular({ action: 'concat', expressions: [] })).toEqual({ kind: 'epsilon' });
    expect(evaluateRegular({ action: 'star', expressions: [{ kind: 'empty' }] })).toEqual({
      kind: 'epsilon',
    });
    expect(
      evaluateRegular({ action: 'nfa', source: { kind: 'star', expression: { kind: 'empty' } } }),
    ).toMatchObject({ states: expect.any(Array) });
  });
});
