import { describe, expect, it } from 'vitest';
import { evaluateLSystem } from '../src/migration-l-system';
describe('serializable L-system choices', () => {
  it('uses JS whitespace and keeps NEL inside a symbol', () => {
    expect(evaluateLSystem({ action: 'tokenize', value: '\ufeff X\u0085Y\u00a0Z \ufeff' })).toEqual(
      ['X\u0085Y', 'Z'],
    );
  });
  it('consumes choices in parallel rewrite order with a default first choice', () => {
    const system = { axiom: 'X X', productions: [{ left: 'X', replacements: ['a', 'b'] }] };
    expect(evaluateLSystem({ action: 'derive', system, iterations: 1, choices: [1] })).toEqual([
      'b',
      'a',
    ]);
    expect(() =>
      evaluateLSystem({ action: 'derive', system, iterations: 1, choices: [2] }),
    ).toThrow('invalid alternative');
  });
  it('validates iterations even for an empty axiom', () => {
    expect(() =>
      evaluateLSystem({
        action: 'derive',
        system: { axiom: '', productions: [] },
        iterations: -1,
        choices: [],
      }),
    ).toThrow('non-negative integer');
  });
});
