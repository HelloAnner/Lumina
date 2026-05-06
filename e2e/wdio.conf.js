import path from 'path';

const REPORT_DIR = process.env.E2E_REPORT_DIR || './report';
const SCREENSHOT_DIR = process.env.E2E_SCREENSHOT_DIR || './report/screenshots';

export const config = {
  hostname: '127.0.0.1',
  port: 4444,
  path: '/',
  specs: ['./specs/**/*.spec.js'],
  maxInstances: 1,
  injectGlobals: true,
  capabilities: [{
    maxInstances: 1,
    'tauri:options': {
      application: '/app/src-tauri/target/debug/lumina',
    },
  }],
  logLevel: 'info',
  framework: 'mocha',
  mochaOpts: {
    ui: 'bdd',
    timeout: 120000,
  },
  reporters: ['spec'],

  beforeSession: async function () {
    console.log('[wdio] Connecting to tauri-driver at 127.0.0.1:4444');
  },

  afterTest: async function (test, context, result) {
    if (!result.passed) {
      const name = `${test.parent}-${test.title}-failed`.replace(/[^a-z0-9]/gi, '_').toLowerCase();
      const filename = `${name}.png`;
      await browser.saveScreenshot(path.join(SCREENSHOT_DIR, filename));
    }
  },

  onComplete: async function () {
    console.log('[wdio] All tests complete');
  },
};
