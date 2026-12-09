/** Pure, eagerly detached transcripts for TS/Rust behavioral verification. */
import type {
  FiniteAutomaton,
  PushdownAutomaton,
  TuringMachine,
  TuringBlockMachine,
} from '@jauto/core';
import type { DFAConfig, NFAConfig, PDAConfig, TMConfig } from './configs';
import type { RunResult, SimulationRunner, StepResult } from './types';
import { createDFARunner } from './dfa-runner';
import { createNFARunner } from './nfa-runner';
import { createPDARunner } from './pda-runner';
import { createTMRunner, type TMRunnerOptions } from './tm-runner';
import { runTuringBlockMachine, type TuringBlockRunResult } from './turing-block-runner';

export type RunnerAction =
  { type: 'step' | 'reset' | 'cancel' | 'snapshot' } | { type: 'run'; maxSteps?: number };
export interface SerializableNFAConfig {
  activeStates: string[];
  remainingInput: string;
  inputIndex: number;
}
export type SerializableConfig = DFAConfig | SerializableNFAConfig | PDAConfig | TMConfig;
type Config = DFAConfig | NFAConfig | PDAConfig | TMConfig;

export interface RunnerFrame {
  currentStep: StepResult<SerializableConfig>;
  runResult: RunResult<SerializableConfig> | null;
  isHalted: boolean;
  isAccepted: boolean;
}

function configData(config: Config): SerializableConfig {
  return 'activeStates' in config ? { ...config, activeStates: [...config.activeStates] } : config;
}

function stepData(step: StepResult<Config>): StepResult<SerializableConfig> {
  return {
    config: configData(step.config),
    configurations: step.configurations.map((branch) => ({
      id: branch.id,
      config: configData(branch.config),
      path: branch.path,
      ...(branch.transitionId === undefined ? {} : { transitionId: branch.transitionId }),
    })),
    transitionIds: step.transitionIds,
    ...(step.acceptingPath === undefined ? {} : { acceptingPath: step.acceptingPath }),
    status: step.status,
    stepIndex: step.stepIndex,
  };
}

function replay(runner: SimulationRunner<Config>, actions: readonly RunnerAction[]): RunnerFrame[] {
  const frame = (runResult: RunResult<Config> | null = null): RunnerFrame =>
    structuredClone({
      currentStep: stepData(runner.currentStep),
      runResult:
        runResult === null
          ? null
          : {
              accepted: runResult.accepted,
              outcome: runResult.outcome,
              ...(runResult.incompleteReason === undefined
                ? {}
                : { incompleteReason: runResult.incompleteReason }),
              finalConfig: configData(runResult.finalConfig),
              steps: runResult.steps.map(stepData),
            },
      isHalted: runner.isHalted,
      isAccepted: runner.isAccepted,
    });
  const frames = [frame()];
  for (const action of actions) {
    // step() reports transitions executed now; currentStep is a later observation
    // and intentionally reports none. Keep the actual return value for step actions.
    if (action.type === 'step') {
      const step = runner.step();
      const next = frame();
      next.currentStep = structuredClone(stepData(step));
      frames.push(next);
    } else if (action.type === 'run') {
      frames.push(frame(runner.run(action.maxSteps)));
    } else {
      if (action.type === 'reset') runner.reset();
      if (action.type === 'cancel') runner.cancel();
      frames.push(frame());
    }
  }
  return frames;
}

export function replayDFA(
  automaton: FiniteAutomaton,
  input: string,
  actions: readonly RunnerAction[],
): RunnerFrame[] {
  return replay(createDFARunner(automaton, input), actions);
}

export function replayNFA(
  automaton: FiniteAutomaton,
  input: string,
  actions: readonly RunnerAction[],
): RunnerFrame[] {
  return replay(createNFARunner(automaton, input), actions);
}

export function replayPDA(
  automaton: PushdownAutomaton,
  input: string,
  actions: readonly RunnerAction[],
): RunnerFrame[] {
  return replay(createPDARunner(automaton, input), actions);
}

export function replayTM(
  automaton: TuringMachine,
  input: string,
  actions: readonly RunnerAction[],
  options: TMRunnerOptions = {},
): RunnerFrame[] {
  return replay(createTMRunner(automaton, input, options), actions);
}

export function runBlocks(
  machine: TuringBlockMachine,
  input: string,
  maxSteps = 100_000,
): TuringBlockRunResult {
  return runTuringBlockMachine(machine, input, maxSteps);
}
