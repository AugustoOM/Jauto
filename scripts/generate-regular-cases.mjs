let seed = Number(process.env.RUST_ANYTHING_SEED ?? 20261209) >>> 0;
const random = (n) => {
  seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0;
  return Math.floor((seed / 2 ** 32) * n);
};
const pick = (xs) => xs[random(xs.length)];
function ast(depth = 0) {
  const kind = pick(
    depth > 2
      ? ['empty', 'epsilon', 'symbol']
      : ['empty', 'epsilon', 'symbol', 'union', 'concat', 'star'],
  );
  if (kind === 'symbol')
    return { kind, value: pick(['', 'a', 'b', '😀', 'ab', '+', '\\', '∅', 'a!']) };
  if (kind === 'star') return { kind, expression: ast(depth + 1) };
  if (kind === 'union' || kind === 'concat')
    return {
      kind,
      [kind === 'union' ? 'alternatives' : 'factors']: Array.from({ length: random(4) }, () =>
        ast(depth + 1),
      ),
    };
  return { kind };
}
for (let i = 0, n = Number(process.env.RUST_ANYTHING_CASES ?? 160); i < n; i++) {
  const action = pick(['parse', 'format', 'nfa', 'union', 'concat', 'star']);
  const source = Array.from({ length: random(14) }, () =>
    pick(['a', 'b', '+', '*', '(', ')', '!', '∅', '\\', '😀', ' ']),
  ).join('');
  const request =
    action === 'parse'
      ? { action, source }
      : action === 'format'
        ? { action, expression: ast() }
        : action === 'nfa'
          ? { action, source: random(2) ? ast() : source }
          : {
              action,
              expressions: Array.from({ length: action === 'star' ? 1 : random(4) }, () => ast()),
            };
  console.log(JSON.stringify({ fn: 'evaluateRegular', args: [request] }));
}
