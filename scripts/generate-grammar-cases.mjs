let seed = Number(process.env.RUST_ANYTHING_SEED ?? 20261209) >>> 0;
const random = (n) => {
  seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0;
  return Math.floor((seed / 2 ** 32) * n);
};
const pick = (xs) => xs[random(xs.length)];
const examples = [
  {
    startSymbol: 'S',
    productions: [
      { left: 'S', right: 'aSb' },
      { left: 'S', right: '' },
    ],
  },
  {
    startSymbol: 'S',
    productions: [
      { left: 'S', right: 'AB' },
      { left: 'A', right: '😀' },
      { left: 'B', right: 'b' },
    ],
  },
  {
    startSymbol: 'S',
    productions: [
      { left: 'S', right: 'SS' },
      { left: 'S', right: 'a' },
      { left: 'S', right: '' },
    ],
  },
];
for (let i = 0, n = Number(process.env.RUST_ANYTHING_CASES ?? 100); i < n; i++) {
  const grammar = random(2)
    ? pick(examples)
    : {
        startSymbol: pick(['S', 'A', 'ab', '', '😀']),
        productions: Array.from({ length: random(7) }, () => ({
          left: pick(['S', 'A', 'B', 'a', 'ab', '', '😀']),
          right: pick(['', 'a', 'b', 'AB', 'aS', 'Sa', 'SS', '😀', 'ab', 'A']),
        })),
      };
  const input = Array.from({ length: random(6) }, () => pick(['a', 'b', '😀'])).join('');
  console.log(JSON.stringify({ fn: 'classifyGrammar', args: [grammar] }));
  console.log(JSON.stringify({ fn: 'recognizeCYK', args: [grammar, input] }));
  console.log(
    JSON.stringify({
      fn: 'recognizeContextFree',
      args: [grammar, input, pick([1, 2, 8, 1000, 0, -1, 0.5, { $num: 'Infinity' }])],
    }),
  );
}
