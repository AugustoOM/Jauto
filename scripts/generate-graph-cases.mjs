// Structural drafts are allowed; inputs retain the declared data types and Unicode scalar text.
let seed = Number(process.env.RUST_ANYTHING_SEED ?? 20261209) >>> 0;
const count = Number(process.env.RUST_ANYTHING_CASES ?? 100);
const random = (limit) => {
  seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0;
  return Math.floor((seed / 0x100000000) * limit);
};
const pick = (values) => values[random(values.length)];
const symbols = ['', 'a', 'ab', 'b', '😀', 'a😀', '□', ' ', '\0'];
const coordinate = () =>
  pick([
    0,
    1.25,
    -100,
    5e-324,
    Number.MAX_VALUE,
    { $num: 'NaN' },
    { $num: 'Infinity' },
    { $num: '-Infinity' },
    { $num: '-0' },
  ]);
const state = (id) => ({
  id,
  name: `q${id}`,
  x: coordinate(),
  y: coordinate(),
  isInitial: random(3) === 0,
  isFinal: random(3) === 0,
  label: pick(['', ' λ ', '😀']),
  custom: { retained: true },
});

for (let index = 0; index < count; index++) {
  const kind = pick(['fa', 'pda', 'turing']);
  const states = Array.from({ length: random(8) }, (_, i) =>
    state(pick([String(i), `q${i}`, '', 'duplicate'])),
  );
  const endpoint = () => pick([...states.map((s) => s.id), 'missing']);
  const transition = (id) => {
    const edge = {
      id,
      from: endpoint(),
      to: endpoint(),
      read: pick(symbols),
      controlX: coordinate(),
      custom: 'preserved',
    };
    if (kind === 'pda')
      Object.assign(edge, { pop: pick(['', 'Z', 'AZ', '😀']), push: pick(['', 'Z', 'ZA', '😀']) });
    if (kind === 'turing') {
      Object.assign(edge, { write: pick(symbols), move: pick(['L', 'R', 'S', 'UP']) });
      if (random(3) !== 0) {
        edge.tapeActions = Array.from({ length: random(5) }, () => ({
          read: pick(symbols),
          write: pick(symbols),
          move: pick(['L', 'R', 'S', 'UP']),
        }));
        if (edge.tapeActions.length && random(2) === 0) Object.assign(edge, edge.tapeActions[0]);
      }
    }
    return edge;
  };
  const transitions = Array.from({ length: random(12) }, (_, i) =>
    transition(pick([`t${i}`, '', 'duplicate'])),
  );
  const automaton = {
    kind,
    states,
    transitions,
    meta: { comment: ' spaced λ ', notes: [{ text: ' note ', x: 0, y: -1 }] },
    custom: 'document',
  };
  if (kind === 'turing')
    automaton.tapes = pick([0, 1, 2, 3, 8, 0.5, -1, { $num: 'NaN' }, { $num: 'Infinity' }]);
  const stateId = endpoint();
  const transitionId = pick([...transitions.map((t) => t.id), 'missing']);
  const action = pick([
    { type: 'add-state', state: state(pick([stateId, 'new'])) },
    { type: 'remove-state', stateId },
    {
      type: 'update-state',
      stateId,
      updates: { name: 'updated', x: coordinate(), label: 'changed', isInitial: false },
    },
    { type: 'add-transition', transition: transition(pick([transitionId, 'new'])) },
    { type: 'remove-transition', transitionId },
    {
      type: 'update-transition',
      transitionId,
      updates: { read: pick(symbols), controlY: coordinate() },
    },
  ]);
  console.log(JSON.stringify({ fn: 'editGraph', args: [automaton, action] }));
  console.log(JSON.stringify({ fn: 'inspectGraph', args: [automaton, stateId] }));
}
