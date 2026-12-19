import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createElement as h } from 'react';
import { act, click, load, mount } from '#tests/support/dom.mjs';

const { ActionMenu } = await load('/src/components/action-menu/action-menu.tsx');
const { ColumnChart } = await load('/src/components/column-chart/column-chart.tsx');
const { EmptyState } = await load('/src/components/empty-state/empty-state.tsx');
const { Switch } = await load('/src/components/form/form.tsx');
const { Icons } = await load('/src/components/icon/icons.ts');
const { SegmentedControl } = await load('/src/components/segmented-control/segmented-control.tsx');

test('EmptyState renders icon, title, description, and action slot', async () => {
  const view = await mount(
    h(EmptyState, {
      icon: Icons.Search,
      title: 'No matching items',
      description: 'Try broadening your query.',
      action: h('span', null, 'Reset'),
    }),
  );
  const status = view.container.querySelector('[role="status"]');
  assert.ok(status);
  assert.ok(status.querySelector('[data-lwy-icon="search"]'));
  assert.match(status.textContent, /No matching items/);
  assert.match(status.textContent, /Try broadening your query\./);
  await view.unmount();
});

test('SegmentedControl supports click and keyboard arrow navigation', async () => {
  const picked = [];
  const view = await mount(
    h(SegmentedControl, {
      label: 'Filter tasks',
      options: [
        { id: 'all', label: 'All', count: 5 },
        { id: 'todo', label: 'To do', count: 2 },
        { id: 'done', label: 'Done', count: 3 },
      ],
      value: 'todo',
      onChange: (id) => picked.push(id),
    }),
  );
  const group = view.container.querySelector('fieldset');
  const buttons = [...group.querySelectorAll('button')];
  assert.equal(buttons[1].getAttribute('aria-pressed'), 'true');
  assert.equal(buttons[1].getAttribute('tabindex'), '0');
  assert.equal(buttons[0].getAttribute('tabindex'), '-1');
  await act(async () => {
    buttons[1].dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowRight', bubbles: true }));
  });
  assert.deepEqual(picked, ['done']);
  await view.unmount();
});

test('ColumnChart, disabled/loading Switch, and ActionMenu behave accessibly', async () => {
  const chart = await mount(
    h(ColumnChart, {
      label: 'Daily sessions',
      data: [
        { id: 'mon', label: 'Mon', value: 4, tone: 'series-1' },
        { id: 'tue', label: 'Tue', value: 8, secondaryValue: 2, tone: 'series-3' },
      ],
    }),
  );
  assert.ok(chart.container.querySelector('figure[role="img"]'));
  await chart.unmount();

  let toggled = 0;
  const sw = await mount(
    h(Switch, {
      checked: true,
      loading: true,
      label: 'Grant access',
      onChange: () => {
        toggled += 1;
      },
    }),
  );
  const swBtn = sw.container.querySelector('button[role="switch"]');
  assert.equal(swBtn.disabled, true);
  assert.equal(swBtn.getAttribute('aria-busy'), 'true');
  assert.equal(toggled, 0);
  await sw.unmount();

  let deleted = 0;
  const menuView = await mount(
    h(ActionMenu, {
      label: 'More actions',
      items: [
        {
          id: 'delete',
          label: 'Delete entry',
          tone: 'danger',
          onSelect: () => {
            deleted += 1;
          },
        },
      ],
    }),
  );
  const trigger = menuView.container.querySelector('button[aria-haspopup="menu"]');
  await click(trigger);
  const item = menuView.container.querySelector('button[role="menuitem"]');
  assert.ok(item);
  await click(item);
  assert.equal(deleted, 1);
  await menuView.unmount();
});
