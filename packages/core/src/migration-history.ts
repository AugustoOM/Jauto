/** Verification facade: rebuild the real history from data on every invocation. */
import type { AnyAutomaton, AnyTransition, AutomatonState } from './types';
import {
  AddStateCommand,
  AddTransitionCommand,
  BatchCommand,
  CommandHistory,
  MoveStateCommand,
  RemoveStateCommand,
  RemoveTransitionCommand,
  UpdateStateCommand,
  UpdateTransitionCommand,
} from './commands';
import { ReplaceAutomatonCommand } from './commands/replace-automaton';
import type { Command } from './commands/types';

export type CommandData =
  | { type: 'add-state'; state: AutomatonState }
  | { type: 'remove-state'; state: AutomatonState; connectedTransitions: readonly AnyTransition[] }
  | { type: 'move-state'; stateId: string; oldX: number; oldY: number; newX: number; newY: number }
  | {
      type: 'update-state';
      stateId: string;
      oldProps: Partial<Omit<AutomatonState, 'id'>>;
      newProps: Partial<Omit<AutomatonState, 'id'>>;
    }
  | { type: 'add-transition'; transition: AnyTransition }
  | { type: 'remove-transition'; transition: AnyTransition }
  | {
      type: 'update-transition';
      transitionId: string;
      oldProps: Partial<Omit<AnyTransition, 'id'>>;
      newProps: Partial<Omit<AnyTransition, 'id'>>;
    }
  | { type: 'replace'; label: string; replacement: AnyAutomaton }
  | { type: 'batch'; label: string; commands: readonly CommandData[] };

export type HistoryAction =
  { type: 'execute'; command: CommandData } | { type: 'undo' | 'redo' | 'clear' };

export interface HistorySnapshot {
  automaton: AnyAutomaton;
  canUndo: boolean;
  canRedo: boolean;
  undoLabel: string | null;
  redoLabel: string | null;
}

function commandFromData(data: CommandData): Command {
  switch (data.type) {
    case 'add-state':
      return new AddStateCommand(data.state);
    case 'remove-state':
      return new RemoveStateCommand(data.state, data.connectedTransitions);
    case 'move-state':
      return new MoveStateCommand(data.stateId, data.oldX, data.oldY, data.newX, data.newY);
    case 'update-state':
      return new UpdateStateCommand(data.stateId, data.oldProps, data.newProps);
    case 'add-transition':
      return new AddTransitionCommand(data.transition);
    case 'remove-transition':
      return new RemoveTransitionCommand(data.transition);
    case 'update-transition':
      return new UpdateTransitionCommand(data.transitionId, data.oldProps, data.newProps);
    case 'replace':
      return new ReplaceAutomatonCommand(data.label, data.replacement);
    case 'batch':
      return new BatchCommand(data.label, data.commands.map(commandFromData));
  }
}

/** The first frame is the initial document; subsequent frames follow each action. */
export function replayHistory(
  initial: AnyAutomaton,
  actions: readonly HistoryAction[],
): HistorySnapshot[] {
  const history = new CommandHistory();
  let automaton = structuredClone(initial);
  const snapshot = (): HistorySnapshot =>
    structuredClone({
      automaton,
      canUndo: history.canUndo,
      canRedo: history.canRedo,
      undoLabel: history.undoLabel ?? null,
      redoLabel: history.redoLabel ?? null,
    });
  const frames = [snapshot()];
  for (const action of structuredClone(actions)) {
    switch (action.type) {
      case 'execute':
        automaton = history.execute(commandFromData(action.command), automaton);
        break;
      case 'undo':
        automaton = history.undo(automaton)?.automaton ?? automaton;
        break;
      case 'redo':
        automaton = history.redo(automaton)?.automaton ?? automaton;
        break;
      case 'clear':
        history.clear();
        break;
    }
    frames.push(snapshot());
  }
  return frames;
}
