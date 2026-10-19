import { chromium } from 'playwright';
// rejects: plugin no-raw-browser-launch

export async function open() {
  return chromium.launch({ headless: true });
}
