import test from 'node:test';
import assert from 'node:assert/strict';
import { sanitizeShell, SHELL_DEFAULT } from './shell-layout.js';

test('navegacao unica: preferencia antiga cai nela', () => {
  assert.equal(SHELL_DEFAULT, 'redesenho');
  for (const v of [undefined, 'qualquer', 'redesenho', 'atual', 'modulos']) {
    assert.equal(sanitizeShell(v), 'redesenho');
  }
});
