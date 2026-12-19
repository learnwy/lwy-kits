import assert from 'node:assert/strict';
import { test } from 'node:test';
import { fail, ok, readJson } from '@learnwy/ui/outcome';
import { createElement as h } from 'react';
import { act, accessibleName, click, load, mount, type } from '#tests/support/dom.mjs';

// DataTransferDialog: the JSON export/import dialog habit-grid and subscriptions wrote twice —
// export by copying or downloading, import by pasting or choosing a file, read and checked,
// confirmed as "replace N with M", reported through a status. readJson is the shared
// parse → check → word step behind each page's `read`.
const { DataTransferDialog } = await load('/src/components/data-transfer/index.ts');

/** A made-up store: `{ "version": 1, "notes": ["…"] }`. */
const check = (value) =>
  value?.version !== 1
    ? { ok: false, problem: { code: 'version' } }
    : Array.isArray(value.notes)
      ? { ok: true, value }
      : { ok: false, problem: { code: 'notes' } };
const say = (problem) => `problem:${problem.code}`;
const read = (text) => readJson(text, check, say, { code: 'json' });

test('readJson parses, checks, and words the first problem', () => {
  assert.deepEqual(read('{"version":1,"notes":["a"]}'), ok({ version: 1, notes: ['a'] }));
  assert.deepEqual(read('{"version":1'), fail('problem:json'));
  assert.deepEqual(read('{"version":2}'), fail('problem:version'));
  assert.deepEqual(read('{"version":1,"notes":3}'), fail('problem:notes'));
});

const WORDS = {
  description: 'Keep a copy of your notes.',
  exportSummary: '2 notes as JSON',
  replaceTitle: 'Replace your notes?',
  replaceMessage: (incoming) => `Your 2 notes will be replaced by the ${incoming} in the file.`,
  imported: (count) => `Imported ${count} notes.`,
};

async function open(imports) {
  return mount(
    h(DataTransferDialog, {
      open: true,
      onClose: () => {},
      exportText: '{"version":1,"notes":["a","b"]}\n',
      fileName: 'notes.json',
      read,
      countOf: (value) => value.notes.length,
      onImport: (value) => imports.push(value),
      words: WORDS,
    }),
  );
}

const part = (view, name) => view.container.querySelector(`[data-part="${name}"]`);
const button = (root, text) =>
  [...root.querySelectorAll('button')].find((each) => each.textContent === text);

test('the dialog names its parts with the shared wording and the page sentences', async () => {
  const view = await open([]);
  const dialog = view.container.querySelector('dialog');
  assert.equal(accessibleName(dialog), 'Export or import');
  assert.match(part(view, 'export').textContent, /^Export2 notes as JSONCopy JSONDownload file$/u);
  const field = part(view, 'import').querySelector('textarea');
  assert.equal(accessibleName(field), 'Paste an exported file');
  assert.ok(button(part(view, 'import'), 'Replace with import').disabled, 'nothing pasted yet');
  await view.unmount();
});

test('a refused file says what to fix and replaces nothing', async () => {
  const imports = [];
  const view = await open(imports);
  await type(part(view, 'import').querySelector('textarea'), '{"version":2}');
  await click(button(part(view, 'import'), 'Replace with import'));
  assert.match(part(view, 'import').textContent, /problem:version/u);
  assert.equal(view.container.querySelectorAll('dialog').length, 1, 'no confirmation asked');
  assert.deepEqual(imports, []);
  await view.unmount();
});

test('a read file is confirmed with its count, imported, and reported', async () => {
  const imports = [];
  const view = await open(imports);
  await type(part(view, 'import').querySelector('textarea'), '{"version":1,"notes":["x","y","z"]}');
  await click(button(part(view, 'import'), 'Replace with import'));
  const question = [...view.container.querySelectorAll('dialog')].find(
    (each) => accessibleName(each) === 'Replace your notes?',
  );
  assert.ok(question, 'the confirmation is open');
  assert.match(question.textContent, /replaced by the 3 in the file/u);
  await click(button(question, 'Replace'));
  assert.deepEqual(imports, [{ version: 1, notes: ['x', 'y', 'z'] }]);
  assert.equal(part(view, 'import-status').textContent, 'Imported 3 notes.');
  assert.equal(part(view, 'import').querySelector('textarea').value, '');
  await view.unmount();
});

test('a chosen file fills the field; one that cannot be read says so', async () => {
  const view = await open([]);
  const input = part(view, 'import').querySelector('input[type="file"]');
  assert.equal(accessibleName(input), 'Or choose a .json file');
  const choose = async (file) => {
    Object.defineProperty(input, 'files', { value: [file], configurable: true });
    await act(async () => {
      input.dispatchEvent(new window.Event('change', { bubbles: true }));
    });
  };
  await choose({ text: async () => '{"version":1,"notes":[]}' });
  assert.equal(part(view, 'import').querySelector('textarea').value, '{"version":1,"notes":[]}');
  await choose({
    text: async () => {
      throw new Error('gone');
    },
  });
  assert.match(
    part(view, 'import').textContent,
    /The file could not be read\. Choose it again, or paste its text\./u,
  );
  await view.unmount();
});
