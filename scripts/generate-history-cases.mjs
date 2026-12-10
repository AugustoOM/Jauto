let seed = Number(process.env.RUST_ANYTHING_SEED ?? 20261209) >>> 0;
const count = Number(process.env.RUST_ANYTHING_CASES ?? 60);
const random = (limit) => {
  seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0;
  return Math.floor((seed / 0x100000000) * limit);
};
const pick = (values) => values[random(values.length)];
for (let index = 0; index < count; index++) {
  const kind = pick(['fa', 'pda', 'turing']);
  const state = (id) => ({
    id,
    name: `q${id}`,
    x: random(300),
    y: -random(50),
    isInitial: id === '0',
    isFinal: id === '2',
  });
  const edge = (id) => ({
    id,
    from: '0',
    to: '1',
    read: pick(['', 'a', 'ab', '😀']),
    ...(kind === 'pda' ? { pop: 'Z', push: 'AZ' } : {}),
    ...(kind === 'turing' ? { write: 'a', move: 'R' } : {}),
  });
  const states = ['0', '1', '2'].map(state);
  const transitions = [
    edge('t0'),
    { ...edge('t1'), from: '1', to: '2' },
    { ...edge('t2'), from: '2', to: '0' },
  ];
  const initial = {
    kind,
    states,
    transitions,
    meta: { comment: 'kept' },
    ...(kind === 'turing' ? { tapes: 1 } : {}),
  };
  let next = 0;
  const command = (depth = 0) => {
    const id = pick(['0', '1', '2', 'missing']);
    const transition = pick(transitions);
    const type = random(depth < 2 ? 9 : 8);
    switch (type) {
      case 0:
        return { type: 'add-state', state: state(`new${next++}`) };
      case 1:
        return {
          type: 'remove-state',
          state: states[random(states.length)],
          connectedTransitions: pick([
            transitions.filter((t) => t.from === id || t.to === id),
            [...transitions].reverse(),
            [],
          ]),
        };
      case 2:
        return {
          type: 'move-state',
          stateId: id,
          oldX: 0,
          oldY: -0.5,
          newX: -100,
          newY: pick([0, 5e-324, { $num: 'NaN' }]),
        };
      case 3:
        return {
          type: 'update-state',
          stateId: id,
          oldProps: { name: 'old', isFinal: false },
          newProps: { name: 'new', isFinal: true },
        };
      case 4:
        return { type: 'add-transition', transition: edge(`new${next++}`) };
      case 5:
        return { type: 'remove-transition', transition };
      case 6:
        return {
          type: 'update-transition',
          transitionId: transition.id,
          oldProps: { read: 'a' },
          newProps: { read: '😀', controlX: -10 },
        };
      case 7:
        return {
          type: 'replace',
          label: 'Replace document',
          replacement: { ...initial, states: [], transitions: [] },
        };
      default:
        return {
          type: 'batch',
          label: `Batch ${depth}`,
          commands: [command(depth + 1), command(depth + 1)],
        };
    }
  };
  const actions = Array.from({ length: random(16) }, () => {
    const type = random(10);
    if (type < 6) return { type: 'execute', command: command() };
    return { type: pick(['undo', 'redo', 'clear']) };
  });
  if (index % 10 === 0)
    actions.unshift({ type: 'execute', command: { type: 'add-state', state: states[0] } });
  // Exercise repeated undo/redo, even for runs ending in a batch or replacement.
  actions.push(
    ...Array.from({ length: 5 }, () => ({ type: 'undo' })),
    ...Array.from({ length: 5 }, () => ({ type: 'redo' })),
  );
  console.log(JSON.stringify({ fn: 'replayHistory', args: [initial, actions] }));
}
