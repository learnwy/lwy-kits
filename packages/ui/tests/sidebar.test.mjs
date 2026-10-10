import assert from 'node:assert/strict';
import { after, test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { createSsrLoader } from '@lwy/tooling/ssr-loader';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { createServer } from 'vite';
import { navigationSections } from '../src/components/sidebar/navigation-sections.ts';

// Moved from lwy's web/tests/navigation.test.mjs with the sidebar; the console keeps its route
// construction cases. The sidebar is TSX with extensionless imports, so it loads through Vite.
const loader = await createSsrLoader({
  createServer,
  root: fileURLToPath(new URL('../', import.meta.url)),
});
after(() => loader.close());

test('sidebar disclosures open the active route and control collapsed boundary and section panels', async () => {
  const { Sidebar } = await loader.load('/src/components/sidebar/sidebar.tsx');
  const groups = [
    {
      boundary: 'base',
      edition: 'oss',
      label: 'lwy',
      items: [
        { id: 'manager', menu: 'Manager', path: '/manager', section: 'Manage' },
        { id: 'learn', menu: 'Learning Library', path: '/learn', section: 'Learn' },
        { id: 'reports', menu: 'Work Reports', path: '/reports', section: 'Work' },
        { id: 'overview', menu: 'Overview', path: '/overview', section: 'Runtime' },
        {
          id: 'tools',
          menu: 'Tools',
          path: '/tools',
          section: 'Tools',
          children: [{ id: 'color', menu: 'Color', path: '/color' }],
        },
      ],
    },
    {
      boundary: 'self',
      edition: 'personal',
      label: 'Personal',
      items: [{ id: 'journal', menu: 'Journal', path: '/journal' }],
    },
    {
      boundary: 'work',
      edition: 'internal',
      label: 'Work',
      items: [{ id: 'project', menu: 'Project', path: '/project' }],
    },
  ];
  const markup = renderToStaticMarkup(
    createElement(Sidebar, {
      groups,
      activeId: 'learn',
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
      ['lwy', 'true'],
      ['Manage', 'false'],
      ['Learn', 'true'],
      ['Work', 'false'],
      ['Runtime', 'false'],
      ['Tools', 'false'],
      ['Personal', 'false'],
      ['Work', 'false'],
    ],
  );
  const disclosureButtons = [
    ...markup.matchAll(
      /<button type="button" aria-label="Toggle ([^"]+)"[^>]*>([\s\S]*?)<\/button>/g,
    ),
  ];
  assert.deepEqual(
    disclosureButtons.map(([, title]) => title),
    ['lwy', 'Manage', 'Learn', 'Work', 'Runtime', 'Personal', 'Work'],
  );
  for (const [, title, content] of disclosureButtons) {
    assert.equal(
      [...content.matchAll(/<svg\b/g)].length,
      2,
      `${title} has an icon and a disclosure chevron`,
    );
  }
  assert.match(disclosureButtons[0][2], /lucide-terminal/);
  assert.match(disclosureButtons[1][2], /lucide-settings/);
  assert.match(disclosureButtons[2][2], /lucide-book-open/);
  assert.match(disclosureButtons[4][2], /lucide-activity/);
  assert.match(disclosureButtons[5][2], /lucide-star/);
  assert.match(disclosureButtons[6][2], /lucide-file-text/);
  for (const { panelId, expanded } of disclosures) {
    const panelStart = markup.indexOf(`id="${panelId}"`);
    assert.notEqual(panelStart, -1);
    const panelOpeningTag = markup.slice(panelStart, markup.indexOf('>', panelStart));
    assert.equal(panelOpeningTag.includes('hidden=""'), expanded === 'false');
  }
  assert.match(markup, /aria-current="page"[^>]*>.*Learning Library/s);
  assert.equal(markup.includes('role="group" aria-label="Personal"'), false);
  assert.equal(markup.includes('role="group" aria-label="Tools"'), false);
  assert.match(
    markup,
    /<div id="[^"]+" class="lwy-nav-boundary-items">[\s\S]*?<div class="lwy-nav-section" role="group" aria-label="Learn">[\s\S]*?<div id="[^"]+" class="lwy-nav-section-items">[\s\S]*?Learning Library/,
  );
  assert.match(markup, /<div class="lwy-nav-direct-items">[\s\S]*?Tools/);
  assert.match(
    markup,
    /<section class="lwy-nav-group" aria-label="Personal">[\s\S]*?<div id="[^"]+" class="lwy-nav-boundary-items" hidden="">[\s\S]*?Journal/,
  );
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
