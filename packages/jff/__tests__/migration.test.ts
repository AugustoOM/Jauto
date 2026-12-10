import { describe, expect, it } from 'vitest';
import { evaluateXml } from '../src/migration-xml';
import { parseJFF, type ParseSession } from '../src/parser';
import { createIdGenerator as faIds } from '../src/parsers/fa';
import { createIdGenerator as pdaIds } from '../src/parsers/pda';
import { createIdGenerator as tmIds } from '../src/parsers/tm';
const xml =
  '<structure><type>fa</type><automaton><state id="0"><initial/></state><transition><from>0</from><to>0</to><read/></transition></automaton></structure>';
const session = (): ParseSession => ({ fa: faIds(), pda: pdaIds(), tm: tmIds() });
describe('JFF migration boundaries', () => {
  it('uses isolated sessions while preserving sequential IDs in each session', () => {
    const a = session();
    const b = session();
    expect(parseJFF(xml, a).automaton.transitions[0]?.id).toBe('jff_fa_t0');
    expect(parseJFF(xml, a).automaton.transitions[0]?.id).toBe('jff_fa_t1');
    expect(parseJFF(xml, b).automaton.transitions[0]?.id).toBe('jff_fa_t0');
  });
  it('escapes semantic whitespace and decodes numeric references once', () => {
    expect(evaluateXml({ action: 'escape', value: ' <&>"\'\r\n\t😀' })).toBe(
      ' &lt;&amp;&gt;&quot;&apos;&#13;&#10;&#9;😀',
    );
    expect(evaluateXml({ action: 'decode', value: '&amp;lt;&#x1F600;' })).toBe('&lt;😀');
    expect(() => evaluateXml({ action: 'decode', value: '&#0;' })).toThrow('Invalid XML entity');
    expect(() => evaluateXml({ action: 'escape', value: '\u0000' })).toThrow('forbidden');
  });
  it('checks repeated values, unknown fields, XML version and numeric layouts', () => {
    expect(() => evaluateXml({ action: 'text', value: ['x'], context: 'read' })).toThrow(
      'Unsupported or repeated',
    );
    expect(() => evaluateXml({ action: 'keys', value: { unknown: '' }, context: 'state' })).toThrow(
      'discard data',
    );
    expect(evaluateXml({ action: 'number', value: ' 0x10 ', context: 'x' })).toBe(16);
    expect(evaluateXml({ action: 'parse-layout', value: { controlx: '-2.5' } })).toEqual({
      controlX: -2.5,
    });
    expect(
      evaluateXml({ action: 'serialize-layout', value: { controlX: 1e-7, controlY: -0 } }),
    ).toBe('\t\t\t<controlx>1e-7</controlx>\n\t\t\t<controly>0</controly>\n');
    expect(() => evaluateXml({ action: 'version', value: '1.1' })).toThrow('Only XML 1.0');
    expect(evaluateXml({ action: 'node', value: ' \n' })).toEqual({});
    expect(evaluateXml({ action: 'elements', value: ['', { x: '1' }] })).toEqual([{}, { x: '1' }]);
  });
});
