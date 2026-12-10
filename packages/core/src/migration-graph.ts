import type {
  AnyAutomaton,
  AnyTransition,
  AutomatonState,
  PushdownAutomaton,
  TuringMachine,
} from './types';
import {
  addState,
  removeState,
  updateState,
  addTransition,
  removeTransition,
  updateTransition,
  findState,
  getStateById,
  getTransitionsFrom,
  getTransitionsTo,
  getAlphabet,
} from './graph';
import { getInputAlphabet, getStackAlphabet, getTapeAlphabet } from './alphabets';
import {
  hasInitialState,
  getInitialState,
  isDeterministic,
  isComplete,
  hasUnreachableStates,
  validateStructure,
  validate,
  type ValidationDiagnostic,
} from './validation';

export type GraphAction =
  | { type: 'add-state'; state: AutomatonState }
  | { type: 'remove-state'; stateId: string }
  | { type: 'update-state'; stateId: string; updates: Partial<Omit<AutomatonState, 'id'>> }
  | { type: 'add-transition'; transition: AnyTransition }
  | { type: 'remove-transition'; transitionId: string }
  | {
      type: 'update-transition';
      transitionId: string;
      updates: Partial<Omit<AnyTransition, 'id'>>;
    };

export interface GraphInspection {
  state: AutomatonState | null;
  foundState: AutomatonState | null;
  outgoing: readonly AnyTransition[];
  incoming: readonly AnyTransition[];
  alphabet: string[];
  inputAlphabet: string[];
  stackAlphabet: string[] | null;
  tapeAlphabet: string[] | null;
  hasInitialState: boolean;
  initialState: AutomatonState | null;
  deterministic: boolean;
  complete: boolean;
  unreachable: boolean;
  structure: ValidationDiagnostic[];
  diagnostics: ValidationDiagnostic[];
}

export function editGraph(automaton: AnyAutomaton, action: GraphAction): AnyAutomaton {
  switch (action.type) {
    case 'add-state':
      return addState(automaton, action.state) as AnyAutomaton;
    case 'remove-state':
      return removeState(automaton, action.stateId) as AnyAutomaton;
    case 'update-state':
      return updateState(automaton, action.stateId, action.updates) as AnyAutomaton;
    case 'add-transition':
      return addTransition(automaton, action.transition) as AnyAutomaton;
    case 'remove-transition':
      return removeTransition(automaton, action.transitionId) as AnyAutomaton;
    case 'update-transition':
      return updateTransition(automaton, action.transitionId, action.updates) as AnyAutomaton;
  }
}

export function inspectGraph(automaton: AnyAutomaton, stateId: string): GraphInspection {
  return {
    state: getStateById(automaton, stateId) ?? null,
    foundState: findState(automaton, (state) => state.id === stateId) ?? null,
    outgoing: getTransitionsFrom(automaton, stateId),
    incoming: getTransitionsTo(automaton, stateId),
    alphabet: [...getAlphabet(automaton)],
    inputAlphabet: [...getInputAlphabet(automaton)],
    stackAlphabet:
      automaton.kind === 'pda' ? [...getStackAlphabet(automaton as PushdownAutomaton)] : null,
    tapeAlphabet:
      automaton.kind === 'turing' ? [...getTapeAlphabet(automaton as TuringMachine)] : null,
    hasInitialState: hasInitialState(automaton),
    initialState: getInitialState(automaton) ?? null,
    deterministic: isDeterministic(automaton),
    complete: isComplete(automaton),
    unreachable: hasUnreachableStates(automaton),
    structure: validateStructure(automaton),
    diagnostics: validate(automaton),
  };
}
