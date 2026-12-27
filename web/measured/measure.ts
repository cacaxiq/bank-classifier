// A measure is one line of the output, read by the workflow (T-091), and a
// target that is not met fails the test, after the line was written.
import { expect } from '@playwright/test';

type Measure = { name: string; value: string; target: string; met: boolean };

export function lineOf({ name, value, target, met }: Measure): string {
  const parts = [name, value, target];
  if (parts.some((part) => part.trim() === '' || /[|\r\n]/.test(part))) {
    throw new Error('A measure is one line of three texts, without a bar.');
  }
  return ['MEASURED', ...parts, met ? 'met' : 'not met'].join(' | ');
}

/** Writes it; the test goes on, and fails at its end when the target was not met. */
export function measured(measure: Measure): void {
  console.log(lineOf(measure));
  expect.soft(measure.met, `${measure.name}: ${measure.value}; the target is ${measure.target}`).toBe(true);
}

const said = (milliseconds: number) => `${(milliseconds / 1000).toFixed(2)} s`;

/** A time against its limit and, when it is over, by how much. `detail` says what it is made of. */
export function timeAgainst(milliseconds: number, limitSeconds: number, detail?: string) {
  const over = milliseconds - limitSeconds * 1000;
  return {
    value: [said(milliseconds), detail && `(${detail})`, over >= 0 && `- ${said(over)} over the limit`].filter(Boolean).join(' '),
    target: `under ${limitSeconds} s`,
    met: over < 0,
  };
}

/** How long a person takes to read and to press, each time: an estimate, which no script proves. */
const SECONDS_FOR_AN_ACTION = 5;

/** Marta. Everything she presses, chooses or writes goes through here, to be counted. */
export class Person {
  actions = 0;
  readonly #since = Date.now();

  async does<Result>(action: () => Promise<Result>): Promise<Result> {
    this.actions += 1;
    return action();
  }
  /** The program and the browser as they were, and an estimate for her. */
  get milliseconds() {
    return Date.now() - this.#since + this.actions * SECONDS_FOR_AN_ACTION * 1000;
  }
  get detail() {
    return `the program ${said(Date.now() - this.#since)}, ${this.actions} actions of ${SECONDS_FOR_AN_ACTION} s`;
  }
}

/**
 * One journey from its start to its end. `figures` counts what was compared
 * with the rows of the files; a difference throws. The line is written in any
 * case, also when the journey stops halfway.
 */
export async function journey(
  name: string,
  limitSeconds: number | undefined,
  walk: (she: Person, count: (figures: number) => void) => Promise<void>,
): Promise<void> {
  const she = new Person();
  let figures = 0;
  try {
    await walk(she, (more) => (figures += more));
  } catch (failure) {
    console.log(
      lineOf({ name, value: `stopped halfway (${she.detail}), ${figures} figures equal`, target: 'the whole journey', met: false }),
    );
    throw failure;
  }
  const equal = `${figures} figures equal to the files`;
  if (limitSeconds === undefined) {
    measured({ name, value: `${equal}, in ${said(she.milliseconds)} (${she.detail})`, target: 'every figure to the cent', met: figures > 0 });
  } else {
    const { value, target, met } = timeAgainst(she.milliseconds, limitSeconds, she.detail);
    measured({ name, value: `${value}, ${equal}`, target, met: met && figures > 0 });
  }
}
