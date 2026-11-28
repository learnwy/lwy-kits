import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createElement } from 'react';
import { load, mount } from '#tests/support/dom.mjs';

// Board columns' structure a keyboard and a screen reader rely on: each column body is a
// focusable region named by the column title alone (not its count), holding that column's items.
// The wide-screen height and per-column scrolling are layout, checked in consumers' browser
// tests with `expectOnlyPanesScroll` from `@learnwy/tooling/playwright`.
const { BoardColumns } = await load('/src/components/board-columns/index.ts');

test('each column body is a focusable region named by its title, with its own items', async () => {
  const view = await mount(
    createElement(BoardColumns, {
      label: 'Board',
      columns: [
        { id: 'todo', title: 'To do', count: 2, description: 'Not started', children: 'a, b' },
        { id: 'done', title: 'Done', count: 0, children: 'Nothing here.' },
      ],
    }),
  );
  const board = view.container.querySelector('section[aria-label="Board"]');
  assert.ok(board, 'the board is a region named by its label');
  // A named <section> is a region.
  const panes = [...board.querySelectorAll('section[aria-labelledby]')];
  const name = (pane) => document.getElementById(pane.getAttribute('aria-labelledby')).textContent;
  assert.deepEqual(panes.map(name), ['To do', 'Done']);
  assert.deepEqual(
    panes.map((pane) => pane.tabIndex),
    [0, 0],
  );
  assert.deepEqual(
    panes.map((pane) => pane.textContent),
    ['a, b', 'Nothing here.'],
  );
  assert.match(board.textContent, /To do2Not started/);
  await view.unmount();
});
