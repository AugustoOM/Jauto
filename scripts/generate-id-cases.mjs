// Semantic inputs for record, fuzz and gate; the seed and count come from rust-anything.
let state = Number(process.env.RUST_ANYTHING_SEED ?? 20261209) >>> 0;
const count = Number(process.env.RUST_ANYTHING_CASES ?? 200);
const random = (limit) => {
  state = (Math.imul(state, 1664525) + 1013904223) >>> 0;
  return Math.floor((state / 0x100000000) * limit);
};
for (let index = 0; index < count; index++) {
  const actions = [];
  for (let step = 0, length = random(60); step < length; step++) {
    if (random(8) === 0) {
      actions.push({ type: 'reset' });
      continue;
    }
    const prefix = random(2) === 0 ? 's' : 't';
    const existing = Array.from({ length: random(40) }, (_, i) => ({ id: `${prefix}${i}` }));
    existing.push({ id: ['λ', 's00', '', 't-1', '😀'][random(5)] });
    actions.push({ type: random(2) === 0 ? 'state' : 'transition', existing });
  }
  console.log(JSON.stringify({ fn: 'replayIds', args: [actions] }));
}
