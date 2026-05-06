import { expect } from '@wdio/globals';
import path from 'path';

const SCREENSHOT_DIR = process.env.E2E_SCREENSHOT_DIR || './report/screenshots';

async function screenshot(name) {
  await browser.saveScreenshot(path.join(SCREENSHOT_DIR, `${name}.png`));
}

async function navigateTo(route) {
  await browser.execute((r) => { window.location.hash = r; }, route);
  await browser.pause(800);
}

describe('Scout', () => {
  it('should load scout page', async () => {
    await navigateTo('#/scout');
    await browser.pause(1000);

    const body = await $('body');
    const text = await body.getText();
    expect(text).not.toContain('Application error');
    await screenshot('04-scout');
  });
});
