// rejects: plugin no-test-import
export async function loadCase() {
  return import('#tests/cases/member.mjs');
}
