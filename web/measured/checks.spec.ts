// The checks of this suite, seen to fail: a check that cannot fail proves
// nothing (lesson 1). Nothing here writes a line of a measure.
import { expect, test } from '@playwright/test';
import { elsewhereOf, ofLsof, ofProc, ofWindows } from './connections.mjs';
import { lineOf, timeAgainst } from './measure';
import { amountsAsWritten, foundIn } from './private';
import { helper } from './helper.mjs';

test('a time over its limit is not met, and says by how much', () => {
  expect(timeAgainst(1234, 0.001)).toEqual({ value: '1.23 s - 1.23 s over the limit', target: 'under 0.001 s', met: false });
  expect(timeAgainst(2000, 2).met).toBe(false);
  expect(timeAgainst(1999, 2, 'the slowest of 3')).toEqual({ value: '2.00 s (the slowest of 3)', target: 'under 2 s', met: true });
});

test('a measure is one line that the workflow can read', () => {
  const read = /^MEASURED( [|] [^|]+){3} [|] (not )?met$/;
  const measure = { name: 'J1', value: '3 s', target: 'under 5 s', met: true };
  expect(lineOf(measure)).toBe('MEASURED | J1 | 3 s | under 5 s | met');
  expect(lineOf({ ...measure, met: false })).toMatch(read);
  for (const value of ['', 'a | b', 'a\nb']) {
    expect(() => lineOf({ ...measure, value })).toThrow();
  }
});

test('a description, a name or an amount in what was written is found, and what only looks like one is not', () => {
  const written = '{"time":"2026-12-27T17:03:41.200Z","event":"import_stored","rows":1500,"took_ms":41.2}\nversion 2026.41.20\n';
  const [description, amount] = ['TRF DE ALGUEM INVENTADO', amountsAsWritten([-4120])];
  expect(foundIn(written, [description, ...amount])).toEqual([]);
  expect(foundIn(`${written}could not read "trf de alguem inventado"`, [description])).toEqual([description]);
  expect(foundIn(`${written}amount -41.20 refused`, amount)).toEqual(['41.20']);
  expect(amountsAsWritten([-123456])).toEqual(expect.arrayContaining(['1234.56', '1234,56', '1.234,56', '1 234,56']));
});

test('what each system answers is read, and any address but 127.0.0.1 is told', () => {
  // The table of Linux: a listener, a connection from another computer, the same to itself, and one of another process.
  const proc = [
    '  sl  local_address rem_address   st tx_queue rx_queue tr tm->when retrnsmt   uid  timeout inode',
    '   0: 0100007F:1F90 00000000:0000 0A 00000000:00000000 00:00000000 00000000     0        0 11 1',
    '   1: 0100007F:1F90 0100007F:9C40 01 00000000:00000000 00:00000000 00000000     0        0 12 1',
    '   2: 0A00A8C0:9C41 010200C0:01BB 02 00000000:00000000 00:00000000 00000000     0        0 13 1',
    '   3: 00000000:0016 00000000:0000 0A 00000000:00000000 00:00000000 00000000     0        0 99 1',
  ].join('\n');
  expect(elsewhereOf(ofProc(proc, new Set(['11', '12'])))).toEqual([]);
  expect(elsewhereOf(ofProc(proc, new Set(['13'])))).toEqual(['192.168.0.10', '192.0.2.1']);
  expect(elsewhereOf(ofProc(proc, new Set(['99'])))).toEqual(['0.0.0.0']);

  expect(elsewhereOf(ofLsof('p1\nf5\nn127.0.0.1:8080\nf6\nn127.0.0.1:8080->127.0.0.1:52000\n'))).toEqual([]);
  expect(elsewhereOf(ofLsof('p1\nf6\nn192.168.0.10:52000->192.0.2.1:443\n'))).toEqual(['192.168.0.10', '192.0.2.1']);
  expect(elsewhereOf(ofLsof('p1\nf6\nn*:8080\nn[::1]:80\n'))).toEqual(['*', '::1']);

  expect(elsewhereOf(ofWindows('127.0.0.1 0.0.0.0 Listen\r\n127.0.0.1 127.0.0.1 Established\r\n0.0.0.0 0.0.0.0 Bound\r\n'))).toEqual([]);
  expect(elsewhereOf(ofWindows('192.168.0.10 192.0.2.1 SynSent\r\n'))).toEqual(['192.168.0.10', '192.0.2.1']);
  expect(elsewhereOf(ofWindows('0.0.0.0 0.0.0.0 Listen\r\n'))).toEqual(['0.0.0.0']);
});

for (const [what, address, expected] of [
  ['one that talks only to itself passes', '127.0.0.1', []],
  ['one that another computer could reach fails', '0.0.0.0', ['0.0.0.0']],
] as const) {
  test(`SP-022/TC-3: a process that is looked at: ${what}`, async () => {
    const seen = await helper.lookAt({ listen: address });
    // Every address of the computer: `lsof`, on the Macs, writes it as a star.
    expect(seen.elsewhere.map((one) => (one === '*' ? '0.0.0.0' : one))).toEqual(expected);
    expect(seen.looks).toBeGreaterThan(0);
  });
}

test('SP-022/TC-3: a process that connects elsewhere fails', async () => {
  // Without a network nothing can connect elsewhere: the run without one has the listener above.
  test.skip(!helper.hasNetwork(), 'this computer has no network');
  // An address for documentation (RFC 5737): nobody answers.
  const { elsewhere } = await helper.lookAt({ connect: '192.0.2.1' });
  expect(elsewhere).toContain('192.0.2.1');
});
