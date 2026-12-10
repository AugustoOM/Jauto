import { readFileSync, readdirSync } from 'node:fs';
const directory = new URL('../packages/jff/__tests__/fixtures/official/', import.meta.url);
export const officialInputs = readdirSync(directory)
  .filter((f) => f.endsWith('.jff'))
  .flatMap((file) => {
    const xml = readFileSync(new URL(file, directory), 'utf8');
    return ['parse', 'round-trip', ...(file === 'asfirst.jff' ? ['parse-blocks'] : [])].map(
      (action) => ({ fn: 'evaluateJff', args: [{ action, xml }] }),
    );
  });
const wrap = (type, body) => `<structure><type>${type}</type>${body}</structure>`;
const state = '<state id="0"><initial/></state>';
const xmlCases = [
  ...['&#;', '&#x;', '&a-b;', '&abcdefghijklmnopqrstu;'].map((value) =>
    wrap(
      'fa',
      `<automaton>${state}<transition><from>0</from><to>0</to><read>${value}</read></transition></automaton>`,
    ),
  ),
  '<a x="1" x="2"/>',
  '<structure><type>fa</type><type>pda</type></structure>',
  '<structure><type>fa</type><automaton/><state id="0"/></structure>',
  wrap(
    'fa',
    `<automaton>${state}<transition><from>0</from><to>0</to><read/><read>a</read></transition></automaton>`,
  ),
  wrap('fa', `<automaton>${state}<state id="1"><initial/></state></automaton>`),
  wrap('fa', '<automaton><state id="0"><x>1</x><x>2</x></state></automaton>'),
  wrap(
    'fa',
    `<automaton>${state}<transition><from>0</from><to>0</to><read>&#X41;&amp;lt;</read></transition></automaton>`,
  ),
  wrap('fa', '<automaton><state id="0"><label><![CDATA[<&amp;]]></label></state></automaton>'),
  ...['0', '9', '1.5', 'NaN'].map((tapes) =>
    wrap('turing', `<tapes>${tapes}</tapes><automaton>${state}</automaton>`),
  ),
  ...['', '0', '2', 'x'].map((tape) =>
    wrap(
      'turing',
      `<automaton>${state}<transition><from>0</from><to>0</to><read tape="${tape}"/><write/><move>R</move></transition></automaton>`,
    ),
  ),
  wrap(
    'turing',
    `<automaton>${state}<transition><from>0</from><to>0</to><read/><write/><move>UP</move></transition></automaton>`,
  ),
  wrap('turing', `<automaton>${state}<block id="1"><tag>missing</tag></block></automaton>`),
  wrap('turing', '<automaton><block id="0"><initial/><tag>bad tag</tag></block></automaton>'),
  wrap(
    'turing',
    '<automaton><block id="0"><initial/><tag>A</tag></block><A><block id="1"><initial/><tag>A</tag></block><A/></A></automaton>',
  ),
  wrap('lsystem', '<axiom>X</axiom><production><left> </left><right>a</right></production>'),
  wrap(
    'lsystem',
    '<axiom>X</axiom><parameter><name>2</name><value>b</value></parameter><parameter><name>1</name><value>a</value></parameter>',
  ),
  wrap('grammar', '<production><left>S</left><right>a</right><right>b</right></production>'),
  wrap('regular pumping lemma', '<name>test</name><case><unknown/></case>'),
  wrap(
    'mealy',
    '<automaton><state id="0"><initial/></state><transition><from>0</from><to>missing</to><read>a</read><transout>b</transout></transition></automaton>',
  ),
  wrap('re', '<expression>&#0;</expression>'),
  '<?xml version="1.1"?><structure><type>fa</type><automaton/></structure>',
];
export const extraInputs = xmlCases.map((xml) => ({
  fn: 'evaluateJff',
  args: [{ action: 'parse', xml }],
}));
if (
  process.argv[1] &&
  new URL(`file:///${process.argv[1].replaceAll('\\', '/')}`).pathname.endsWith(
    '/jff-extra-inputs.mjs',
  )
)
  for (const input of [...officialInputs, ...extraInputs]) console.log(JSON.stringify(input));
