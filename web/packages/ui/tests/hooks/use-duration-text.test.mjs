import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createElement as h } from 'react';
import { load, mount } from '#tests/support/dom.mjs';

const { useDurationText } = await load('/src/hooks/use-duration-text/index.ts');

function Durations({ seconds }) {
  const { duration, part, parts } = useDurationText();
  return h(
    'ul',
    null,
    h('li', null, duration(seconds) ?? 'never'),
    h('li', null, part({ unit: 's', value: 1.23 })),
    h(
      'li',
      null,
      parts([
        { unit: 'h', value: 2 },
        { unit: 'min', value: 5 },
      ]),
    ),
  );
}

test('durations are worded from the kit catalog in the page locale', async () => {
  const view = await mount(h(Durations, { seconds: 2592 }));
  const items = () => [...view.container.querySelectorAll('li')].map((li) => li.textContent);
  assert.deepEqual(items(), ['43 min 12 s', '1.23 s', '2 h 5 min']);
  await view.rerender(h(Durations, { seconds: Number.POSITIVE_INFINITY }));
  assert.equal(items()[0], 'never', 'a duration that never ends is the page’s own word');
  await view.unmount();
});
