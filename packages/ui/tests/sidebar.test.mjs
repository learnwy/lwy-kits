import assert from 'node:assert/strict';
import { after, test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { createSsrLoader } from '@lwy/tooling/ssr-loader';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { createServer } from 'vite';
import { navigationSections } from '../src/components/sidebar/navigation-sections';

// Moved from lwy's web/tests/navigation.test.mjs with the sidebar; the console keeps its route
// construction cases. The sidebar is TSX with extensionless imports, so it loads through Vite.
const loader = await createSsrLoader({
  createServer,
  root: fileURLToPath(new URL('../', import.meta.url)),
});
after(() => loader.close());

const order = ['manage', 'learn', 'work', 'runtime', 'tools', 'device', 'research'];

// Three boundaries as the daemon serves them: each lists its own items with a catalog group.
const served = [
  {
    boundary: 'base',
    edition: 'oss',
    label: 'lwy',
    items: [
      { id: 'manager', menu: 'Manager', path: '/manager', section: 'Manage', group: 'manage' },
      {
        id: 'learn',
        menu: 'Learning Library',
        path: '/learn',
        section: 'Learn',
        group: 'learn',
        order: 10,
      },
      { id: 'cron', menu: 'Cron Jobs', path: '/cron', section: 'Runtime', group: 'runtime' },
      {
        id: 'tool-json',
        menu: 'JSON',
        path: '/utilities/json',
        section: 'Tools',
        group: 'tools',
        order: 10,
      },
      {
        id: 'tool-hash',
        menu: 'Hash',
        path: '/utilities/hash',
        section: 'Tools',
        group: 'tools',
        order: 20,
      },
    ],
  },
  {
    boundary: 'self',
    edition: 'personal',
    label: 'Self',
    items: [
      {
        id: 'course',
        menu: 'Course',
        path: '/ext/course',
        section: 'Learn',
        group: 'learn',
        order: 5,
      },
      { id: 'notes', menu: 'Notes', path: '/ext/notes', section: 'Work', group: 'work' },
    ],
  },
  {
    boundary: 'work/team',
    edition: 'internal',
    label: 'Team',
    items: [
      {
        id: 'notes-work',
        menu: 'Notes',
        path: '/ext/notes-work',
        section: 'Work',
        group: 'work',
      },
      {
        id: 'perf',
        menu: 'Performance',
        path: '/ext/perf',
        section: 'Learn',
        group: 'learn',
        order: 20,
      },
    ],
  },
];

test('menu groups merge every boundary into its catalog group, in catalog order', async () => {
  const { menuGroups } = await loader.load('/src/components/sidebar/menu-groups.ts');
  const menus = menuGroups(served, order);
  assert.deepEqual(
    menus.map((menu) => [menu.id, menu.title, menu.items.map((item) => item.id)]),
    [
      ['manage', 'Manage', ['manager']],
      // Order merges boundaries: the personal course (5) sorts before the base library (10).
      ['learn', 'Learn', ['course', 'learn', 'perf']],
      ['work', 'Work', ['notes', 'notes-work']],
      ['runtime', 'Runtime', ['cron']],
      ['tools', 'Tools', ['tool-json', 'tool-hash']],
    ],
  );
  const learn = menus[1];
  assert.deepEqual(learn.boundaryLabels, ['lwy', 'Self', 'Team']);
  assert.deepEqual(
    learn.items.map((item) => item.boundary),
    ['self', 'base', 'work/team'],
  );
  // A badge only where two items of one group share a title.
  assert.deepEqual(
    menus[2].items.map((item) => item.badge),
    ['Self', 'Team'],
  );
  assert.ok(
    menus.flatMap((menu) => menu.items).every((item) => item.menu === 'Notes' || !item.badge),
  );
});

test('items without a catalog group fall back to their section, then their boundary', async () => {
  const { menuGroups } = await loader.load('/src/components/sidebar/menu-groups.ts');
  const legacy = [
    {
      boundary: 'base',
      edition: 'oss',
      label: 'lwy',
      items: [{ id: 'learn', menu: 'Library', path: '/learn', section: 'Learn' }],
    },
    {
      boundary: 'self',
      edition: 'personal',
      label: 'Self',
      items: [
        { id: 'journal', menu: 'Journal', path: '/journal' },
        { id: 'course', menu: 'Course', path: '/course', section: 'Learn' },
      ],
    },
  ];
  assert.deepEqual(
    menuGroups(legacy, order).map((menu) => [menu.id, menu.title, menu.items.length]),
    [
      ['section:Learn', 'Learn', 2],
      ['self:', 'Self', 1],
    ],
  );
  // An item naming only its section joins the group another item declares for that section.
  const mixed = [
    {
      boundary: 'base',
      edition: 'oss',
      label: 'lwy',
      items: [
        { id: 'lwy', menu: 'Commands', path: '/lwy', section: 'Tools' },
        { id: 'json', menu: 'JSON', path: '/json', section: 'Tools', group: 'tools' },
      ],
    },
  ];
  assert.deepEqual(
    menuGroups(mixed, order).map((menu) => [menu.id, menu.items.length]),
    [['tools', 2]],
  );
});

test('the sidebar renders groups then items, opening only the group of the active route', async () => {
  const { Sidebar } = await loader.load('/src/components/sidebar/sidebar.tsx');
  const markup = renderToStaticMarkup(
    createElement(Sidebar, {
      groups: served,
      groupOrder: order,
      activeId: 'tool-hash',
      activeBoundary: 'base',
      onSelect: () => {},
    }),
  );
  const disclosures = [
    ...markup.matchAll(
      /aria-label="Toggle ([^"]+)" aria-expanded="(true|false)" aria-controls="([^"]+)"/g,
    ),
  ].map(([, name, expanded, panelId]) => ({ name, expanded, panelId }));
  assert.deepEqual(
    disclosures.map(({ name, expanded }) => [name, expanded]),
    [
      ['Manage', 'false'],
      ['Learn', 'false'],
      ['Work', 'false'],
      ['Runtime', 'false'],
      ['Tools', 'true'],
    ],
  );
  // No boundary level: no disclosure is named after a boundary.
  assert.equal(markup.includes('aria-label="Toggle Self"'), false);
  assert.equal(markup.includes('aria-label="Toggle lwy"'), false);
  for (const { panelId, expanded } of disclosures) {
    const panelStart = markup.indexOf(`id="${panelId}"`);
    assert.notEqual(panelStart, -1);
    const panelOpeningTag = markup.slice(panelStart, markup.indexOf('>', panelStart));
    assert.equal(panelOpeningTag.includes('hidden=""'), expanded === 'false');
  }
  const disclosureButtons = [
    ...markup.matchAll(
      /<button type="button" aria-label="Toggle ([^"]+)"[^>]*>([\s\S]*?)<\/button>/g,
    ),
  ];
  assert.match(disclosureButtons[0][2], /lucide-settings/);
  assert.match(disclosureButtons[1][2], /lucide-book-open/);
  assert.match(disclosureButtons[3][2], /lucide-activity/);
  assert.match(markup, /aria-current="page"[^>]*>[\s\S]*?Hash/);
  assert.equal([...markup.matchAll(/aria-current="page"/g)].length, 1);
  assert.match(
    markup,
    /<section class="lwy-nav-group" aria-label="Learn">[\s\S]*?Course[\s\S]*?Learning Library[\s\S]*?Performance/,
  );
  assert.match(markup, /Notes<\/span><small class="lwy-nav-badge">Self<\/small>/);
  assert.match(markup, /Notes<\/span><small class="lwy-nav-badge">Team<\/small>/);
  assert.equal([...markup.matchAll(/lwy-nav-badge/g)].length, 2);
});

test('a page shown on another boundary still marks its menu item', async () => {
  const { activeMenuItem, menuGroups } = await loader.load(
    '/src/components/sidebar/menu-groups.ts',
  );
  const menus = menuGroups(served, order);
  assert.equal(activeMenuItem(menus, 'learn', 'self')?.boundary, 'base');
  assert.equal(activeMenuItem(menus, 'notes', 'self')?.id, 'notes');
  assert.equal(activeMenuItem(menus, 'missing', 'base'), undefined);
});

test('navigation sections regroup interleaved items without changing routes or boundary ownership', () => {
  const items = [
    { id: 'manager', menu: 'Manager', path: '/manager', section: 'Manage' },
    { id: 'course', menu: 'Course', path: '/course', section: 'Learn' },
    { id: 'reports', menu: 'Reports', path: '/reports', section: 'Work' },
    { id: 'settings', menu: 'Settings', path: '/settings', section: 'Manage' },
  ];
  const group = { boundary: 'work', edition: 'internal', label: 'Work', items };
  const sections = navigationSections(group);
  assert.deepEqual(
    sections.map(({ title, items: sectionItems }) => [title, sectionItems.map((item) => item.id)]),
    [
      ['Manage', ['manager', 'settings']],
      ['Learn', ['course']],
      ['Work', ['reports']],
    ],
  );
  assert.equal(sections[0].items[0], items[0]);
  assert.equal(sections[0].items[1], items[3]);
  assert.deepEqual(
    items.map((item) => item.id),
    ['manager', 'course', 'reports', 'settings'],
  );
});

test('navigation sections use the boundary label for unsectioned items', () => {
  const groups = [
    {
      boundary: 'self',
      edition: 'personal',
      label: 'Personal',
      items: [
        { id: 'journal', menu: 'Journal', path: '/journal', section: '  ' },
        { id: 'lessons', menu: 'Lessons', path: '/lessons', section: 'Learn' },
      ],
    },
    {
      boundary: 'base',
      edition: 'oss',
      label: 'Base',
      items: [{ id: 'tools', menu: 'Tools', path: '/tools' }],
    },
  ];
  assert.deepEqual(
    groups.map((group) => navigationSections(group).map((section) => section.title)),
    [['Personal', 'Learn'], ['Base']],
  );
});
