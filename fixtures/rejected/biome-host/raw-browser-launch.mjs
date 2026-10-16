import { chromium } from 'playwright';

export async function open() {
  return chromium.launch({ headless: true });
}
