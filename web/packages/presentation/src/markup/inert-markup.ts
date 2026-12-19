// Pasted HTML parsed without running it. The browser's own parser reads the markup into a
// `<template>` of a document made by `DOMImplementation.createHTMLDocument`; that document has no
// browsing context, so no script runs, no event handler fires, and no image or style is fetched.

/** What `parseInertFragment` returns. */
export interface InertFragment {
  /** The document without a browsing context the markup was parsed in; nodes can move under its `<body>`. */
  document: Document;
  /** The parsed nodes, as a `<template>`'s content holds them. */
  fragment: DocumentFragment;
}

/**
 * Parses `html` (or inline SVG) inertly with `dom` (a browser's `document.implementation`, or
 * jsdom's in a test). A template keeps fragments such as a lone `<tr>` or `<li>` that a body
 * would rearrange; the `<html>`, `<head>`, and `<body>` tags of a whole document are dropped and
 * their contents kept.
 */
export function parseInertFragment(html: string, dom: DOMImplementation): InertFragment {
  const document = dom.createHTMLDocument('');
  const template = document.createElement('template');
  template.innerHTML = html;
  return { document, fragment: template.content };
}
