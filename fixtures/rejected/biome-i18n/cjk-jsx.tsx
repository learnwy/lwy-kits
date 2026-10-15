// Rejected fixture: Chinese text in JSX (the no-cjk-literal plugin); the text belongs in a
// `<name>.strings.json` catalog.
export function Title() {
  return <h1>设置</h1>;
}
