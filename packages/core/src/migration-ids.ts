import { createIdGenerator } from './ids';

export type IdAction =
  { type: 'state' | 'transition'; existing: readonly { id: string }[] } | { type: 'reset' };

/** Fresh local counters reproduce the module-level allocators without changing them. */
export function replayIds(actions: readonly IdAction[]): (string | null)[] {
  const generator = createIdGenerator();
  return actions.map((action) => {
    if (action.type === 'reset') {
      generator.reset();
      return null;
    }
    const used = new Set(action.existing.map((item) => item.id));
    let id: string;
    do {
      id = action.type === 'state' ? generator.nextStateId() : generator.nextTransitionId();
    } while (used.has(id));
    return id;
  });
}
