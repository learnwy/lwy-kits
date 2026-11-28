import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { after, test } from 'node:test';
import { createSsrLoader } from '@learnwy/tooling/ssr-loader';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { createServer } from 'vite';
import { packagePath, siblingPackagePath } from '#tests/support/package-root.mjs';

// The sidebar is TSX with extensionless imports, so it loads through Vite.
const loader = await createSsrLoader({
  createServer,
  root: packagePath('.', import.meta.url),
});
after(() => loader.close());
const { activeSidebarItem, menuItemTitle, sidebarMenu } = await loader.load(
  '/src/components/sidebar/menu-groups.ts',
);

// The parity case: the menu the daemon assembles from the scrambled `menuInput` registry
// (lwy-wire's daemon fixtures). Rust, Swift, and this kit expect the same sequence from it.
const { menu } = JSON.parse(
  readFileSync(
    siblingPackagePath('host', 'tests/fixtures/daemon-wire.json', import.meta.url),
    'utf8',
  ),
);

/** The served sequence: group title → `boundary:id` with its badge. */
const sequence = (groups) =>
  groups.map((group) => [
    group.title,
    group.items.map(
      ({ item }) => `${item.boundary}:${item.id}${item.badge ? ` [${item.badge}]` : ''}`,
    ),
  ]);

const expected = [
  ['Dashboard', ['base:clock']],
  [
    'Learn',
    ['self:vocab', 'base:cards', 'self:reader', 'base:history [lwy]', 'self:study-history [Self]'],
  ],
  ['Tools', ['base:json']],
  ['Life', ['self:budget']],
  // Items whose manifest names no known group: the boundary's own group, last.
  ['Self', ['self:notes']],
];

test('the sidebar menu keeps the served group and item order and the served badges', () => {
  assert.deepEqual(sequence(sidebarMenu(menu)), expected);
});

test('nothing is re-sorted: a reversed menu is drawn reversed', () => {
  const reversed = {
    groups: [...menu.groups].reverse().map((group) => ({
      ...group,
      items: [...group.items].reverse(),
    })),
  };
  assert.deepEqual(
    sequence(sidebarMenu(reversed)),
    [...expected].reverse().map(([title, items]) => [title, [...items].reverse()]),
  );
});

test('group titles come from the shell catalog when the group is a catalog group', () => {
  const groups = sidebarMenu(menu, { groupTitle: (group) => `group.${group}` });
  assert.deepEqual(
    groups.map((group) => group.title),
    ['group.dashboard', 'group.learn', 'group.tools', 'group.life', 'Self'],
  );
  // A catalog without the entry falls back to the served label.
  assert.equal(sidebarMenu(menu, { groupTitle: () => undefined })[1].title, 'Learn');
});

test('item titles follow the locale through `titles`, else the wire-language title', () => {
  const zh = sidebarMenu(menu, { locale: 'zh-CN' });
  assert.equal(zh[0].items[0].title, menu.groups[0].items[0].titles['zh-CN']);
  assert.equal(sidebarMenu(menu, { locale: 'en' })[0].items[0].title, 'Clock');
  // A manifest's script tag stands in for the web app locale's region tag.
  assert.equal(
    menuItemTitle({ menu: 'Notes', titles: { 'zh-Hans': 'Notes (zh-Hans)' } }, 'zh-CN'),
    'Notes (zh-Hans)',
  );
  assert.equal(menuItemTitle({ menu: 'Notes' }, 'zh-CN'), 'Notes');
});

test('the active entry matches route and boundary, else the first entry with that id', () => {
  const groups = sidebarMenu({
    groups: [
      {
        label: 'Learn',
        group: 'learn',
        items: [
          { ...menu.groups[1].items[1], id: 'shared' },
          { ...menu.groups[1].items[0], id: 'shared' },
        ],
      },
    ],
  });
  assert.equal(activeSidebarItem(groups, 'shared', 'self')?.item.boundary, 'self');
  assert.equal(activeSidebarItem(groups, 'shared', 'work')?.item.boundary, 'base');
  assert.equal(activeSidebarItem(groups, 'missing', 'base'), undefined);
  assert.equal(activeSidebarItem(groups, null), undefined);
});

test('the sidebar renders the served menu, opening only the group of the active route', async () => {
  const { Sidebar } = await loader.load('/src/components/sidebar/sidebar.tsx');
  const markup = renderToStaticMarkup(
    createElement(Sidebar, {
      menu,
      activeId: 'study-history',
      activeBoundary: 'self',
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
      ['Dashboard', 'false'],
      ['Learn', 'true'],
      ['Tools', 'false'],
      ['Life', 'false'],
      ['Self', 'false'],
    ],
  );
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
  assert.match(disclosureButtons[1][2], /data-lwy-icon="entities"/);
  // The items of a group in the served order, each once.
  const learn = markup.slice(
    markup.indexOf('<section class="lwy-nav-group" aria-label="Learn">'),
    markup.indexOf('<section class="lwy-nav-group" aria-label="Tools">'),
  );
  assert.deepEqual(
    [...learn.matchAll(/<span>([^<]+)<\/span>(?:<small class="lwy-nav-badge">([^<]+)<\/small>)?/g)]
      .slice(1)
      .map(([, title, badge]) => (badge ? `${title} [${badge}]` : title)),
    ['Vocabulary', 'Cards', 'Reader', 'History [lwy]', 'History [Self]'],
  );
  assert.match(
    markup,
    /aria-current="page"[^>]*>[\s\S]*?History<\/span><small class="lwy-nav-badge">Self/,
  );
  assert.equal([...markup.matchAll(/aria-current="page"/g)].length, 1);
  assert.equal([...markup.matchAll(/lwy-nav-badge/g)].length, 2);
});
