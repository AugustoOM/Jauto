let seed = Number(process.env.RUST_ANYTHING_SEED ?? 20261209) >>> 0;
const random = (n) => {
  seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0;
  return Math.floor((seed / 2 ** 32) * n);
};
const pick = (xs) => xs[random(xs.length)];
for (let i = 0, n = Number(process.env.RUST_ANYTHING_CASES ?? 120); i < n; i++) {
  const text = () => Array.from({ length: random(4) }, () => pick(['a', 'b', '😀', ' '])).join('');
  const p = { x: text(), y: text(), z: text() };
  const q = { u: text(), v: text(), ...p };
  const number = pick([0, 1, 2, 4, 8, -1, 0.5, { $num: 'NaN' }, { $num: 'Infinity' }, 1e30]);
  const word = random(2) ? p.x + p.y + p.z : text();
  const cfWord = random(2) ? q.u + q.v + q.x + q.y + q.z : text();
  for (const [fn, args] of [
    ['validateRegularPumping', [word, number, p]],
    ['pumpRegular', [p, number]],
    ['validateContextFreePumping', [cfWord, number, q]],
    ['pumpContextFree', [q, number]],
  ])
    console.log(JSON.stringify({ fn, args }));
}
