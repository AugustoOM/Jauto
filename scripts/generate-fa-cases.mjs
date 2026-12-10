let seed = Number(process.env.RUST_ANYTHING_SEED ?? 20261209) >>> 0;
const random = (n) => {
  seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0;
  return Math.floor((seed / 2 ** 32) * n);
};
const pick = (xs) => xs[random(xs.length)];
for (let i = 0, n = Number(process.env.RUST_ANYTHING_CASES ?? 80); i < n; i++) {
  const states = Array.from({ length: random(5) }, (_, i) => ({
    id: ['0', '😀', '\ue000', 'expand_t0_0'][i],
    name: `q${i}`,
    x: i * 10,
    y: 0,
    isInitial: random(4) === 0,
    isFinal: random(3) === 0,
  }));
  if (states.length && random(2)) states[0].isInitial = true;
  const endpoint = () => pick([...states.map((s) => s.id), 'missing']);
  const transitions = Array.from({ length: random(7) }, (_, i) => ({
    id: `t${i}`,
    from: endpoint(),
    to: endpoint(),
    read: pick(['', 'a', 'b', 'ab', '😀', '\ue000', '\\', '!']),
    controlX: 12,
  }));
  const a = { kind: 'fa', states, transitions, meta: { comment: 'source' } };
  for (const fn of ['determinize', 'minimizeDFA', 'finiteAutomatonToRegularExpression'])
    console.log(JSON.stringify({ fn, args: [a] }));
}
