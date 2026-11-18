// Pasted markup parsed without running it (html-to-jsx and selector-test share this).
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { parseInertFragment } from '@learnwy/presentation';
import { JSDOM } from 'jsdom';

/** A window that runs scripts and loads resources, so a live parse would show it. */
function liveWindow() {
  const dom = new JSDOM('<!doctype html><body></body>', {
    runScripts: 'dangerously',
    resources: 'usable',
  });
  dom.window.ran = [];
  return dom.window;
}

test('neither a script nor an event handler in pasted markup runs', async () => {
  const window = liveWindow();
  const { document, fragment } = parseInertFragment(
    '<script>window.ran.push("script")</script><img src="x.png" onerror="window.ran.push(\'onerror\')"><p>Hi</p>',
    window.document.implementation,
  );
  // Moving the nodes into the inert document's body does not run them either.
  document.body.append(fragment);
  await new Promise((resolve) => setTimeout(resolve, 50));
  assert.deepEqual(window.ran, []);
  assert.equal(document.body.querySelector('p')?.textContent, 'Hi');
  assert.equal(document.body.querySelector('script')?.textContent, 'window.ran.push("script")');
  assert.equal(document.defaultView, null);
  window.close();
});

test('fragments a body would rearrange are kept as written', () => {
  const window = liveWindow();
  const { fragment } = parseInertFragment(
    '<tr><td>a</td></tr><li>b</li>',
    window.document.implementation,
  );
  assert.deepEqual(
    Array.from(fragment.children, (element) => element.localName),
    ['tr', 'li'],
  );
  window.close();
});

test('a whole document keeps its contents without the html, head, and body tags', () => {
  const window = liveWindow();
  const { fragment } = parseInertFragment(
    '<html><head><title>T</title></head><body><main>m</main></body></html>',
    window.document.implementation,
  );
  assert.deepEqual(
    Array.from(fragment.children, (element) => element.localName),
    ['title', 'main'],
  );
  window.close();
});
