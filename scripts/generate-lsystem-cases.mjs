let seed = Number(process.env.RUST_ANYTHING_SEED ?? 20261209) >>> 0;
const random = (n) => {
  seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0;
  return Math.floor((seed / 2 ** 32) * n);
};
const pick = (xs) => xs[random(xs.length)];
const texts = ['', 'X X', ' X\ufeffY ', 'X\u0085Y', 'a\u00a0b', '😀 X', '\u2028X\u3000Y', 'x\tX'];
for (let i = 0, n = Number(process.env.RUST_ANYTHING_CASES ?? 180); i < n; i++) {
  const request =
    random(3) === 0
      ? { action: 'tokenize', value: pick(texts) }
      : {
          action: 'derive',
          system: {
            axiom: pick(texts),
            productions: Array.from({ length: random(5) }, () => ({
              left: pick(['X', ' X ', 'Y', '😀', 'x']),
              replacements: Array.from({ length: random(4) }, () => pick(texts)),
            })),
            parameters: { angle: '90' },
          },
          iterations: pick([0, 1, 2, 3, -1, 0.5, { $num: 'NaN' }, { $num: 'Infinity' }]),
          choices: Array.from({ length: random(5) }, () =>
            pick([0, 1, 2, -1, 0.5, { $num: 'NaN' }]),
          ),
        };
  console.log(JSON.stringify({ fn: 'evaluateLSystem', args: [request] }));
}
