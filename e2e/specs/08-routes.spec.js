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

const ROUTES = [
  { path: '#/login', name: 'login' },
  { path: '#/register', name: 'register' },
  { path: '#/', name: 'dashboard' },
  { path: '#/library', name: 'library' },
  { path: '#/knowledge', name: 'knowledge' },
  { path: '#/graph', name: 'graph' },
  { path: '#/scout', name: 'scout' },
  { path: '#/articles', name: 'articles' },
  { path: '#/settings', name: 'settings' },
  { path: '#/publish', name: 'publish' },
  { path: '#/sources', name: 'sources' },
];

describe('Route Integrity', () => {
  for (const route of ROUTES) {
    it(`should load ${route.name} without Application error`, async () => {
      await navigateTo(route.path);
      await browser.pause(600);

      const body = await $('body');
      const text = await body.getText();
      expect(text).not.toContain('Application error');
    });
  }

  it('should capture dashboard screenshot', async () => {
    await navigateTo('#/');
    await browser.pause(1000);
    await screenshot('08-dashboard');
  });
});
