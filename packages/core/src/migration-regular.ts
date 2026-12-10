import {
  parseRegularExpression,
  formatRegularExpression,
  regularExpressionToNFA,
  regularExpressionOperations,
  type RegularExpression,
} from './regular-expression';
import type { FiniteAutomaton } from './types';

export type RegularRequest =
  | { action: 'parse'; source: string }
  | { action: 'format'; expression: RegularExpression }
  | { action: 'nfa'; source: string | RegularExpression }
  | { action: 'union' | 'concat' | 'star'; expressions: readonly RegularExpression[] };

export function evaluateRegular(
  request: RegularRequest,
): RegularExpression | string | FiniteAutomaton {
  switch (request.action) {
    case 'parse':
      return parseRegularExpression(request.source);
    case 'format':
      return formatRegularExpression(request.expression);
    case 'nfa':
      return regularExpressionToNFA(request.source);
    case 'union':
      return regularExpressionOperations.union(...request.expressions);
    case 'concat':
      return regularExpressionOperations.concat(...request.expressions);
    case 'star':
      return regularExpressionOperations.star(request.expressions[0]!);
  }
}
