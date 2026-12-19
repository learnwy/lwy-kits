import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createElement as h, useEffect } from 'react';
import { accessibleName, act, click, fire, load, mount, type, wait } from '#tests/support/dom.mjs';

// The kit's feedback primitives: Notice (inline status), the Dialog behind useConfirm (modal
// questions with Escape and focus return), and toasts (one polite live region).
const { Notice, noticeTimeout } = await load('/src/components/notice/notice.tsx').then(
  async (notice) => ({
    ...notice,
    ...(await load('/src/components/notice/notice.helpers.ts')),
  }),
);
const { useConfirm } = await load('/src/components/dialog/use-confirm.tsx');
const { ToastProvider, useToast } = await load('/src/components/toast/toast.tsx');

test('Notice is an alert for an error and a status otherwise, with a named dismiss', async () => {
  let dismissed = 0;
  const view = await mount(
    h(Notice, { tone: 'crit', title: 'Refused', onDismiss: () => dismissed++ }, 'detail'),
  );
  const alert = view.container.querySelector('[role="alert"]');
  assert.match(alert.textContent, /Refused/);
  const close = alert.querySelector('button');
  assert.equal(accessibleName(close), 'Dismiss');
  await click(close);
  assert.equal(dismissed, 1);
  await view.unmount();

  for (const tone of ['info', 'ok', 'warn']) {
    const status = await mount(h(Notice, { tone, title: tone }));
    assert.ok(status.container.querySelector('[role="status"]'), tone);
    assert.equal(status.container.querySelector('button'), null, 'no dismiss without onDismiss');
    await status.unmount();
  }
});

test('success and information dismiss themselves; warnings and errors stay', () => {
  assert.equal(noticeTimeout('ok'), 5000);
  assert.equal(noticeTimeout('info'), 5000);
  assert.equal(noticeTimeout('warn'), null);
  assert.equal(noticeTimeout('crit'), null);
});

/** A page that asks through useConfirm and records each answer. */
function Asker({ ask, answers }) {
  const api = useConfirm();
  return h(
    'div',
    null,
    h('button', {
      type: 'button',
      id: 'ask',
      onClick: () => ask(api).then((a) => answers.push(a)),
    }),
    api.dialog,
  );
}

test('confirm opens a named modal dialog, answers once, and returns focus', async () => {
  const answers = [];
  const view = await mount(
    h(Asker, {
      answers,
      ask: (api) => api.confirm({ title: 'Delete it?', message: 'Gone for good.' }),
    }),
  );
  const trigger = view.container.querySelector('#ask');
  trigger.focus();
  await click(trigger);
  const dialog = view.container.querySelector('dialog');
  assert.ok(dialog.hasAttribute('open'), 'shown modally');
  assert.equal(accessibleName(dialog), 'Delete it?');
  assert.equal(
    document.getElementById(dialog.getAttribute('aria-describedby')).textContent,
    'Gone for good.',
  );
  const [cancel, ok] = dialog.querySelectorAll('button');
  assert.equal(cancel.textContent, 'Cancel');
  assert.equal(document.activeElement, ok, 'a plain question starts on its action');

  await click(ok);
  assert.deepEqual(answers, [true]);
  assert.equal(view.container.querySelector('dialog'), null);
  assert.equal(document.activeElement, trigger, 'focus returns to the trigger');
  await view.unmount();
});

test('Escape cancels; a destructive question starts on Cancel', async () => {
  const answers = [];
  const view = await mount(
    h(Asker, {
      answers,
      ask: (api) => api.confirm({ title: 'Drop?', tone: 'danger', confirmLabel: 'Drop' }),
    }),
  );
  await click(view.container.querySelector('#ask'));
  const dialog = view.container.querySelector('dialog');
  assert.equal(document.activeElement.textContent, 'Cancel');
  await fire(dialog, 'cancel');
  assert.deepEqual(answers, [false]);
  assert.equal(view.container.querySelector('dialog'), null);
  await view.unmount();
});

test('asking again cancels the open question, and unmounting cancels the last', async () => {
  const answers = [];
  const view = await mount(h(Asker, { answers, ask: (api) => api.confirm({ title: 'Q' }) }));
  const trigger = view.container.querySelector('#ask');
  await click(trigger);
  await click(trigger);
  assert.deepEqual(answers, [false]);
  assert.equal(view.container.querySelectorAll('dialog').length, 1);
  await view.unmount();
  await act(async () => {});
  assert.deepEqual(answers, [false, false]);
});

test('prompt validates on submit, wires the error, and resolves the text', async () => {
  const answers = [];
  const view = await mount(
    h(Asker, {
      answers,
      ask: (api) =>
        api.prompt({
          title: 'Rename',
          label: 'New name',
          initialValue: '',
          validate: (value) => (value.trim() ? null : 'Required'),
        }),
    }),
  );
  await click(view.container.querySelector('#ask'));
  const dialog = view.container.querySelector('dialog');
  const input = dialog.querySelector('input');
  assert.equal(document.activeElement, input);
  assert.equal(accessibleName(input), 'New name');

  const submit = [...dialog.querySelectorAll('button')].find((b) => b.type === 'submit');
  await click(submit);
  assert.deepEqual(answers, []);
  assert.equal(input.getAttribute('aria-invalid'), 'true');

  await type(input, 'notes');
  assert.equal(input.getAttribute('aria-invalid'), null);
  await click(submit);
  assert.deepEqual(answers, ['notes']);
  await view.unmount();
});

/** Shows the given toasts once mounted, through the nearest provider. */
function Show({ toasts, ids }) {
  const toast = useToast();
  useEffect(() => {
    for (const options of toasts) ids.push(toast.show(options));
  }, [toast, toasts, ids]);
  return null;
}

test('toasts live in one named polite region; an error is an alert', async () => {
  const ids = [];
  const toasts = [
    { tone: 'ok', title: 'Saved', duration: null },
    { tone: 'crit', title: 'Failed', description: 'disk full' },
  ];
  const view = await mount(h(ToastProvider, null, h(Show, { toasts, ids })));
  const region = view.container.querySelector('section');
  assert.equal(accessibleName(region), 'Notifications');
  assert.equal(region.getAttribute('aria-live'), 'polite');
  const items = [...region.querySelectorAll('li')];
  assert.deepEqual(
    items.map((li) => [li.querySelector('p').textContent, li.getAttribute('role')]),
    [
      ['Saved', null],
      ['Failed', 'alert'],
    ],
  );
  const dismiss = items[1].querySelector('button');
  assert.equal(accessibleName(dismiss), 'Dismiss notification');
  await click(dismiss);
  assert.equal(region.querySelectorAll('li').length, 1);
  await view.unmount();
});

test('a timed toast leaves by itself but waits while it has focus', async () => {
  const ids = [];
  const toasts = [{ title: 'Copied', duration: 30 }];
  const view = await mount(h(ToastProvider, null, h(Show, { toasts, ids })));
  const item = view.container.querySelector('li');
  await act(async () => item.querySelector('button').focus());
  await act(() => wait(60));
  assert.equal(view.container.querySelectorAll('li').length, 1, 'paused while focused');
  await act(async () => item.querySelector('button').blur());
  await act(() => wait(60));
  assert.equal(view.container.querySelectorAll('li').length, 0);
  await view.unmount();
});

test('useToast outside a provider is a programming error', async () => {
  function Orphan() {
    useToast();
    return null;
  }
  const original = console.error;
  console.error = () => {};
  try {
    await assert.rejects(() => mount(h(Orphan)), /ToastProvider/);
  } finally {
    console.error = original;
  }
});
