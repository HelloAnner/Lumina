import { expect } from '@wdio/globals';
import path from 'path';

const SCREENSHOT_DIR = process.env.E2E_SCREENSHOT_DIR || './report/screenshots';
const TEST_USER = {
  name: 'E2E Test User',
  email: `e2e-${Date.now()}@test.local`,
  password: 'e2etest123',
};

async function screenshot(name) {
  await browser.saveScreenshot(path.join(SCREENSHOT_DIR, `${name}.png`));
}

async function navigateTo(route) {
  await browser.execute((r) => { window.location.hash = r; }, route);
  await browser.pause(1500);
}

async function clearAuthAndNavigate(route) {
  await browser.execute((r) => {
    localStorage.removeItem('lumina_token');
    window.location.hash = r;
    window.location.reload();
  }, route);
  await browser.pause(2500);
}

async function waitForHash(route, timeoutMsg) {
  await browser.waitUntil(
    async () => {
      const hash = await browser.execute(() => window.location.hash);
      return hash === route;
    },
    { timeout: 10000, interval: 200, timeoutMsg },
  );
}

async function expectDashboard() {
  await waitForHash('#/', 'expected authentication to navigate to dashboard');
  await browser.waitUntil(
    async () => {
      const text = await $('body').getText();
      return text.includes('Dashboard') && text.includes('Welcome to your knowledge workspace');
    },
    { timeout: 10000, interval: 200, timeoutMsg: 'expected dashboard content after authentication' },
  );
}

async function clickButtonByText(label) {
  const clicked = await browser.execute((text) => {
    const buttons = Array.from(document.querySelectorAll('button'));
    const button = buttons.find((candidate) => candidate.textContent?.trim() === text);
    if (!button) return false;
    button.click();
    return true;
  }, label);
  expect(clicked).toBe(true);
}

describe('Authentication', () => {
  it('should display login page', async () => {
    await clearAuthAndNavigate('#/login');
    const loginForm = await $('input[type="email"]');
    await expect(loginForm).toBeExisting();
    await screenshot('01-login-page');
  });

  it('should register a new user', async () => {
    await navigateTo('#/register');
    await browser.pause(500);

    const nameInput = await $('input[type="text"]');
    const emailInput = await $('input[type="email"]');
    const passwordInput = await $('input[type="password"]');
    const submitBtn = await $('button[type="submit"]');

    if (await nameInput.isExisting()) {
      await nameInput.setValue(TEST_USER.name);
      await emailInput.setValue(TEST_USER.email);
      await passwordInput.setValue(TEST_USER.password);
      await submitBtn.click();
    }

    await expectDashboard();
    await screenshot('01-register-result');
  });

  it('should login with registered user', async () => {
    await clearAuthAndNavigate('#/login');

    const emailInput = await $('input[type="email"]');
    await expect(emailInput).toBeExisting();
    const passwordInput = await $('input[type="password"]');
    const submitBtn = await $('button[type="submit"]');

    await emailInput.setValue(TEST_USER.email);
    await passwordInput.setValue(TEST_USER.password);
    await submitBtn.click();

    await expectDashboard();
    await screenshot('01-login-success');
  });

  it('should navigate to an authenticated page from the dashboard', async () => {
    await expectDashboard();
    await clickButtonByText('Library');

    await waitForHash('#/library', 'expected dashboard Library action to navigate to library');
    await browser.waitUntil(
      async () => {
        const text = await $('body').getText();
        return text.includes('Library') && !text.includes('Sign in to your workspace');
      },
      { timeout: 10000, interval: 200, timeoutMsg: 'expected library content after dashboard navigation' },
    );
    await screenshot('01-library-navigation');
  });
});
