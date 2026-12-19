// Rejected fixture: an inline `<svg>` glyph instead of `<Icon name={Icons.*} />`.
// rejects: plugin no-inline-svg
export function InlineGlyph() {
  return (
    <svg viewBox="0 0 24 24" aria-hidden="true">
      <path d="M4 12h16" />
    </svg>
  );
}
