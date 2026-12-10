let seed = Number(process.env.RUST_ANYTHING_SEED ?? 20261209) >>> 0;
const random = (n) => {
  seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0;
  return Math.floor((seed / 2 ** 32) * n);
};
const pick = (xs) => xs[random(xs.length)];
for (let i = 0, n = Number(process.env.RUST_ANYTHING_CASES ?? 150); i < n; i++) {
  const kind = pick(['mealy', 'moore']);
  const states = Array.from({ length: random(4) + 1 }, (_, i) => ({
    id: String(i),
    name: `q${i}`,
    x: 0,
    y: 0,
    isInitial: i === 0,
    ...(kind === 'moore' ? { output: pick(['', 'λ', '😀']) } : {}),
  }));
  if (random(8) === 0) states[0].isInitial = false;
  if (random(8) === 0 && states.length > 1) states[1].isInitial = true;
  const transitions = states.flatMap((s) =>
    Array.from({ length: random(3) }, (_, i) => ({
      id: pick([`t${s.id}_${i}`, 'duplicate']),
      from: s.id,
      to: random(12) === 0 ? 'missing' : pick(states).id,
      read: pick(['a', 'b', '😀', 'ab', '']),
      ...(kind === 'mealy' ? { output: pick(['', 'x', '😀']) } : {}),
    })),
  );
  const input = Array.from({ length: random(6) }, () => pick(['a', 'b', '😀'])).join('');
  console.log(
    JSON.stringify({ fn: 'runTransducer', args: [{ kind, states, transitions }, input] }),
  );
}
