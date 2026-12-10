import { tokenizeLSystem, deriveLSystem, type LSystem } from './l-system';
export type LSystemRequest =
  | { action: 'tokenize'; value: string }
  | { action: 'derive'; system: LSystem; iterations: number; choices: readonly number[] };
export function evaluateLSystem(request: LSystemRequest): string[] {
  if (request.action === 'tokenize') return tokenizeLSystem(request.value);
  let cursor = 0;
  return deriveLSystem(request.system, request.iterations, () => request.choices[cursor++] ?? 0);
}
