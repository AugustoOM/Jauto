let seed = Number(process.env.RUST_ANYTHING_SEED ?? 20261209) >>> 0;
const random = (n) => {
  seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0;
  return Math.floor((seed / 2 ** 32) * n);
};
const pick = (xs) => xs[random(xs.length)];
for (let i = 0, n = Number(process.env.RUST_ANYTHING_CASES ?? 200); i < n; i++) {
  const action = pick([
    'escape',
    'decode',
    'version',
    'node',
    'text',
    'number',
    'keys',
    'elements',
    'parse-layout',
    'serialize-layout',
  ]);
  let value;
  if (action === 'escape') value = pick([' <&>"\'\r\n\t😀', '\0', '\u0001', 'λ', '\uffff', '']);
  else if (action === 'decode')
    value = pick([
      '&amp;lt;&#x1F600;',
      '&#13;&#10;&#9;',
      '&unknown;',
      '&#0;',
      '&#xD800;',
      '&#X41;',
      'a & b',
      '&; &amp;',
      '&&amp;',
      '',
    ]);
  else if (action === 'version') value = pick(['1.0', '1.1', 1, '01', '']);
  else if (action === 'number')
    value = pick([
      '',
      ' ',
      '-0',
      '0x10',
      '0b11',
      '0o12',
      '1e-7',
      '1e21',
      '12abc',
      0,
      null,
      ['1'],
      { $undefined: true },
    ]);
  else if (action === 'serialize-layout')
    value = pick([
      { controlX: 1e-7, controlY: { $num: '-0' } },
      { controlX: { $num: 'Infinity' } },
      { controlY: 5.5 },
      {},
    ]);
  else if (action === 'parse-layout')
    value = pick([
      { controlx: '0x10', controly: ' -2.5 ' },
      { controlx: '' },
      { controly: ['1', '2'] },
      {},
    ]);
  else if (action === 'keys')
    value = pick([{ x: '1', '#text': ' \n' }, { unknown: 'x' }, { '#text': 'x' }, {}]);
  else value = pick(['', ' \n', 'text', null, {}, [], ['', {}], { x: '1' }, { $undefined: true }]);
  console.log(
    JSON.stringify({
      fn: 'evaluateXml',
      args: [
        {
          action,
          value,
          context: pick(['x', 'state', 'read']),
          allowed: ['x'],
          ...(action === 'text'
            ? { fallback: 'fallback' }
            : action === 'number'
              ? { fallback: 5 }
              : {}),
        },
      ],
    }),
  );
}
