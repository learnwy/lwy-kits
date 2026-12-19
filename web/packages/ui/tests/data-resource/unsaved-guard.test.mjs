import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createElement as h } from 'react';
import { act, click, fire, load, mount } from '#tests/support/dom.mjs';

// An editor in a Drawer with unsaved changes: Escape, a backdrop click, the close button, and
// switching files ask "Discard unsaved changes?" first; a clean editor closes at once; the page
// keeps the browser's leave prompt only while dirty.
const { Drawer } = await load('/src/components/drawer/index.ts');
const { useUnsavedGuard } = await load('/src/components/unsaved-guard/index.ts');

/** A drawer editor; each close and file switch is recorded in `events`. */
function Editor({ dirty, events }) {
  const guard = useUnsavedGuard(dirty);
  return h(
    'div',
    null,
    h(
      Drawer,
      {
        open: true,
        onClose: () => events.push('closed'),
        confirmClose: guard.confirmDiscard,
        title: 'notes.md',
        files: [
          { label: 'notes.md', active: true, onSelect: () => events.push('notes') },
          { label: 'plan.md', onSelect: () => events.push('plan') },
        ],
      },
      h('p', null, 'body'),
    ),
    guard.dialog,
  );
}

const drawerOf = (view) => view.container.querySelector('dialog.lwy-detail-dialog');
/** The open discard question, if any. */
const question = (view) =>
  [...view.container.querySelectorAll('dialog')].find((d) => d !== drawerOf(view)) ?? null;
const answer = async (view, text) => {
  const button = [...question(view).querySelectorAll('button')].find((b) => b.textContent === text);
  await click(button);
  await act(async () => {});
};

test('a dirty drawer asks before Escape, the backdrop, the close button, or a file switch', async () => {
  const events = [];
  const view = await mount(h(Editor, { dirty: true, events }));
  const ways = [
    () => fire(drawerOf(view), 'cancel'),
    () => click(drawerOf(view)),
    () => click(drawerOf(view).querySelector('header button')),
  ];
  for (const leave of ways) {
    await leave();
    assert.match(question(view).textContent, /Discard unsaved changes\?/);
    await answer(view, 'Keep editing');
    assert.deepEqual(events, [], 'kept editing: the drawer stays');
  }
  await fire(drawerOf(view), 'cancel');
  await answer(view, 'Discard');
  assert.deepEqual(events, ['closed']);

  const plan = [...drawerOf(view).querySelectorAll('button')].find(
    (b) => b.textContent === 'plan.md',
  );
  await click(plan);
  await answer(view, 'Keep editing');
  assert.deepEqual(events, ['closed']);
  await click(plan);
  await answer(view, 'Discard');
  assert.deepEqual(events, ['closed', 'plan']);
  await view.unmount();
});

test('a clean drawer closes and switches at once, without a question', async () => {
  const events = [];
  const view = await mount(h(Editor, { dirty: false, events }));
  await fire(drawerOf(view), 'cancel');
  await act(async () => {});
  assert.equal(question(view), null);
  const plan = [...drawerOf(view).querySelectorAll('button')].find(
    (b) => b.textContent === 'plan.md',
  );
  await click(plan);
  await act(async () => {});
  assert.deepEqual(events, ['closed', 'plan']);
  await view.unmount();
});

test('the browser leave prompt is armed only while there are unsaved changes', async () => {
  const leave = () => {
    const event = new window.Event('beforeunload', { cancelable: true });
    window.dispatchEvent(event);
    return event.defaultPrevented;
  };
  const view = await mount(h(Editor, { dirty: true, events: [] }));
  assert.equal(leave(), true);
  await view.rerender(h(Editor, { dirty: false, events: [] }));
  assert.equal(leave(), false);
  await view.unmount();
});
