import { readFileSync, readdirSync } from 'node:fs';
import { extraInputs } from './jff-extra-inputs.mjs';
let seed = Number(process.env.RUST_ANYTHING_SEED ?? 20261209) >>> 0;
const random = (n) => {
  seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0;
  return Math.floor((seed / 2 ** 32) * n);
};
const pick = (xs) => xs[random(xs.length)];
const directory = new URL('../packages/jff/__tests__/fixtures/official/', import.meta.url);
const fixtures = readdirSync(directory)
  .filter((f) => f.endsWith('.jff'))
  .map((f) => readFileSync(new URL(f, directory), 'utf8'));
const wrap = (type, body) => `<structure><type>${type}</type>${body}</structure>`;
const q = '<state id="0" name=" q &amp; 😀 "><x>-0</x><y>0x10</y><initial/><final/></state>';
const invalid = [
  'not xml at all <<<<',
  '<structure><automaton></structure>',
  '<structure><type>fa</type><automaton>',
  '<!DOCTYPE structure><structure/>',
  wrap('unknown', ''),
  wrap('fa', '<automaton><state id="0"/><state id="0"/></automaton>'),
  wrap('fa', '<automaton><state id="0"><x/></state></automaton>'),
  wrap(
    'fa',
    `<automaton>${q}<transition><from>0</from><to>99</to><read/></transition></automaton>`,
  ),
  wrap('fa', `<automaton>${q}<unknown/></automaton>`),
  wrap(
    'fa',
    `<automaton>${q}<transition><from>0</from><to>0</to><read>&unknown;</read></transition></automaton>`,
  ),
  wrap(
    'turing',
    `<tapes>2</tapes><automaton>${q}<transition><from>0</from><to>0</to><read/><write/><move>R</move></transition></automaton>`,
  ),
  wrap('grammar', '<production><left/><right>a</right></production>'),
  wrap('re', '<expression>(a</expression>'),
  wrap('lsystem', '<axiom> </axiom>'),
  wrap('moore', '<automaton/>'),
];
for (let i = 0, n = Number(process.env.RUST_ANYTHING_CASES ?? 180); i < n; i++) {
  let request;
  if (random(5) === 0) {
    request = structuredClone(pick(extraInputs).args[0]);
  } else if (random(4) === 0) {
    const kind = pick(['fa', 'pda', 'turing']);
    const value = pick(['a', ' <&>"\'\r\n\t😀', '\0', '']);
    const s = {
      id: pick(['s0', '0', '00', '2147483648']),
      name: pick(['', ' q ', '😀']),
      x: pick([0, -0, 1e-7, 1e21]),
      y: 2,
      isInitial: true,
      isFinal: false,
    };
    const edge = {
      id: 't',
      from: s.id,
      to: pick([s.id, s.id, 'missing']),
      read: value,
      ...(kind === 'pda' ? { pop: 'Z', push: 'AZ' } : {}),
      ...(kind === 'turing' ? { write: '', move: pick(['L', 'R', 'S']) } : {}),
    };
    request = {
      action: 'serialize',
      document: {
        kind,
        states: [s],
        transitions: [edge],
        ...(kind === 'turing' ? { tapes: 1 } : {}),
        meta: { notes: [{ text: ' note & \n ', x: -1, y: 3.5 }] },
      },
    };
  } else if (random(3) === 0) {
    const text = () =>
      Array.from({ length: random(6) }, () =>
        pick(['a', 'λ', '😀', ' ', '&', '<', '\t', '\n']),
      ).join('');
    const kind = pick([
      'grammar',
      'regular-expression',
      'l-system',
      'mealy',
      'moore',
      'pumping-lemma',
      'turing-blocks',
    ]);
    let document;
    if (kind === 'grammar')
      document = {
        kind,
        startSymbol: 'S',
        productions: Array.from({ length: random(4) }, () => ({
          left: pick(['S', 'A', '']),
          right: text(),
        })),
      };
    if (kind === 'regular-expression')
      document = {
        kind,
        expression: pick(['(a+b)*😀', '(a', 'a+', '\\+', '!']) + pick(['', 'a', '😀']),
      };
    if (kind === 'l-system')
      document = {
        kind,
        axiom: pick(['X X', ' ', '😀 X']),
        productions: [{ left: pick(['X', ' X ', '']), replacements: [text(), text()] }],
        parameters: { 2: text(), 1: text(), angle: text() },
      };
    if (kind === 'mealy' || kind === 'moore')
      document = {
        kind,
        states: [
          {
            id: 'a',
            name: text(),
            x: pick([0, 1e-7, 1e21]),
            y: -10,
            isInitial: true,
            ...(kind === 'moore' ? { output: text() } : {}),
          },
        ],
        transitions: [
          {
            id: 't',
            from: 'a',
            to: 'a',
            read: text(),
            ...(kind === 'mealy' ? { output: text() } : {}),
          },
        ],
      };
    if (kind === 'pumping-lemma')
      document = {
        kind,
        family: pick(['regular', 'context-free']),
        fields: { name: text(), w: text(), m: String(random(10)) },
        cases: [{ caseI: String(random(5)), caseXLength: '0' }],
      };
    if (kind === 'turing-blocks') {
      const state = { id: 'a', name: text(), x: 10, y: 20, isInitial: true, isFinal: true };
      const child = { kind, tapes: 1, states: [state], transitions: [] };
      document = {
        kind,
        tapes: 1,
        states: [
          { ...state, block: { tag: pick(['child', 'x-y', 'bad tag', '']), machine: child } },
        ],
        transitions: [
          {
            id: 'b',
            from: 'a',
            to: 'a',
            read: '~',
            write: '~',
            move: 'S',
            blockEdge: random(2) === 0,
          },
        ],
      };
    }
    request = { action: 'serialize', document };
  } else if (random(3) === 0)
    request = { action: pick(['parse', 'parse-automaton']), xml: pick(invalid) };
  else if (random(3) === 0) {
    const type = pick(['fa', 'pda', 'turing']);
    let fields = '<read> </read>';
    if (type === 'pda') fields += '<pop>Z</pop><push/>';
    let tapes = '';
    if (type === 'turing') {
      const count = pick([1, 2, 3, 8]);
      tapes = `<tapes>${count}</tapes>`;
      fields = Array.from(
        { length: count },
        (_, j) =>
          `<read tape="${j + 1}">a</read><write tape="${j + 1}"/><move tape="${j + 1}">R</move>`,
      ).join('');
    }
    const xml = wrap(
      type,
      `${tapes}<automaton>${q}<transition><from>0</from><to>0</to>${fields}<controlx>1e-7</controlx></transition><note><text> proof &#13;&#10;&#9; </text><x>-1</x><y>2.5</y></note></automaton>`,
    );
    request = { action: pick(['parse', 'parse-automaton', 'round-trip']), xml };
  } else request = { action: pick(['parse', 'round-trip']), xml: pick(fixtures) };
  console.log(JSON.stringify({ fn: 'evaluateJff', args: [request] }));
}
