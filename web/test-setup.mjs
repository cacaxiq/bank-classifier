// A test that runs out of time is not stopped: it goes on, on the page of the
// next ones. Here it is stopped at its next event, of a key or of the pointer,
// so that a test that fails cannot take others with it.
import { AsyncLocalStorage } from 'node:async_hooks';
import { configure, getConfig } from '@testing-library/react';
import { aroundEach } from 'vitest';

const running = new AsyncLocalStorage();
const { eventWrapper } = getConfig();
configure({
  eventWrapper: (dispatch) => {
    if (running.getStore()?.ended) {
      throw new Error('This test has already ended, and cannot write in the page of another.');
    }
    return eventWrapper(dispatch);
  },
});

aroundEach(async (run) => {
  const test = { ended: false };
  try {
    await running.run(test, run);
  } finally {
    test.ended = true;
  }
});
