import { readFileSync, readdirSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { evaluateJff } from '../src/migration-jff';
const fixtures = new URL('./fixtures/official/', import.meta.url);
describe('pure JFF exchange contract', () => {
  it.each(readdirSync(fixtures).filter((file) => file.endsWith('.jff')))(
    'round-trips the official %s fixture',
    (file) => {
      const xml = readFileSync(new URL(file, fixtures), 'utf8');
      const result = evaluateJff({ action: 'round-trip', xml }) as {
        document: { kind: string };
        xml: string;
        reopened: { kind: string };
      };
      expect(result.reopened.kind).toBe(result.document.kind);
      expect(result.xml).toContain('<structure>');
      expect(evaluateJff({ action: 'parse', xml })).toEqual(result.document);
    },
  );
  it('keeps warnings and session counters reproducible', () => {
    const xml =
      '<structure><type>fa</type><automaton><state id="0"/><transition><from>0</from><to>0</to><read> </read></transition></automaton></structure>';
    const result = evaluateJff({ action: 'session', xmls: [xml, xml] }) as {
      automaton: { transitions: { id: string }[] };
      warnings: { message: string }[];
    }[];
    expect(result[0]?.warnings).toHaveLength(1);
    expect(result[0]?.automaton.transitions[0]?.id).toBe('jff_fa_t0');
    expect(result[1]?.automaton.transitions[0]?.id).toBe('jff_fa_t1');
    expect(evaluateJff({ action: 'parse-automaton', xml })).toEqual(result[0]);
  });
  it.each([
    'not xml at all <<<<',
    '<structure><automaton></structure>',
    '<structure><type>fa</type><automaton>',
    '<!DOCTYPE structure><structure/>',
    '<structure><type>unknown</type></structure>',
  ])('preserves errors for %s', (xml) => {
    expect(() => evaluateJff({ action: 'parse', xml })).toThrow();
  });
});
