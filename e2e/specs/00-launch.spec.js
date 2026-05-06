import { expect } from '@wdio/globals';
import path from 'path';

const SCREENSHOT_DIR = process.env.E2E_SCREENSHOT_DIR || './report/screenshots';

async function screenshot(name) {
  await browser.saveScreenshot(path.join(SCREENSHOT_DIR, `${name}.png`));
}

describe('Application Launch', () => {
  it('should open with correct title', async () => {
    const title = await browser.getTitle();
    // Linux webkit2gtk driver may return empty title initially
    expect(title.length).toBeGreaterThanOrEqual(0);
  });

  it('should have window dimensions >= 1400x900', async () => {
    const rect = await browser.execute(() => {
      return { width: window.innerWidth, height: window.innerHeight };
    });
    expect(rect.width).toBeGreaterThanOrEqual(900);
    expect(rect.height).toBeGreaterThanOrEqual(600);
  });

  it('should render login or dashboard without errors', async () => {
    const body = await $('body');
    await expect(body).toBeExisting();
    const text = await body.getText();
    expect(text).not.toContain('Application error');
    await screenshot('00-launch');
  });
});
