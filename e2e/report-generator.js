import fs from 'fs';
import path from 'path';

const REPORT_DIR = process.env.E2E_REPORT_DIR || './report';
const SCREENSHOT_DIR = process.env.E2E_SCREENSHOT_DIR || './report/screenshots';

function getScreenshots() {
  if (!fs.existsSync(SCREENSHOT_DIR)) return [];
  const files = fs.readdirSync(SCREENSHOT_DIR)
    .filter(f => f.endsWith('.png'))
    .map(f => {
      const stat = fs.statSync(path.join(SCREENSHOT_DIR, f));
      const isFailed = f.includes('-failed');
      const name = f.replace('.png', '').replace(/-/g, ' ');
      return {
        file: f,
        name: name.charAt(0).toUpperCase() + name.slice(1),
        isFailed,
        size: stat.size,
        mtime: stat.mtime,
      };
    })
    .sort((a, b) => a.mtime - b.mtime);
  return files;
}

function toBase64(filePath) {
  const data = fs.readFileSync(filePath);
  return `data:image/png;base64,${data.toString('base64')}`;
}

function generateHTML() {
  const screenshots = getScreenshots();
  const total = screenshots.length;
  const failed = screenshots.filter(s => s.isFailed).length;
  const passed = total - failed;

  const screenshotCards = screenshots.map(s => {
    const base64 = toBase64(path.join(SCREENSHOT_DIR, s.file));
    const statusBadge = s.isFailed
      ? '<span class="badge fail">FAIL</span>'
      : '<span class="badge pass">PASS</span>';
    return `
    <div class="card">
      <div class="card-header">
        <h3>${s.name}</h3>
        ${statusBadge}
      </div>
      <div class="card-img">
        <img src="${base64}" alt="${s.name}" loading="lazy" />
      </div>
    </div>`;
  }).join('\n');

  const html = `<!DOCTYPE html>
<html lang="zh-CN">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  <title>Lumina E2E Report</title>
  <style>
    :root {
      --bg: #FAF8F5;
      --surface: #FFFFFF;
      --text: #1A1A1A;
      --muted: #6B6B6B;
      --border: #E8E4DF;
      --pass: #4A7C59;
      --fail: #B85450;
      --primary: #3A6B8C;
    }
    * { box-sizing: border-box; margin: 0; padding: 0; }
    body {
      font-family: Inter, -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif;
      background: var(--bg);
      color: var(--text);
      line-height: 1.65;
      letter-spacing: 0.01em;
      -webkit-font-smoothing: antialiased;
    }
    .container { max-width: 1400px; margin: 0 auto; padding: 32px 24px; }
    header { margin-bottom: 32px; }
    h1 { font-size: 28px; font-weight: 600; letter-spacing: -0.01em; margin-bottom: 8px; }
    .subtitle { color: var(--muted); font-size: 14px; }
    .summary {
      display: flex; gap: 16px; margin-bottom: 32px;
    }
    .summary-box {
      background: var(--surface);
      border: 1px solid var(--border);
      border-radius: 14px;
      padding: 20px 24px;
      min-width: 140px;
      flex: 1;
    }
    .summary-box .label { font-size: 12px; color: var(--muted); text-transform: uppercase; letter-spacing: 0.05em; }
    .summary-box .value { font-size: 32px; font-weight: 600; margin-top: 4px; }
    .summary-box.pass .value { color: var(--pass); }
    .summary-box.fail .value { color: var(--fail); }
    .summary-box.total .value { color: var(--primary); }
    .grid {
      display: grid;
      grid-template-columns: repeat(auto-fill, minmax(420px, 1fr));
      gap: 20px;
    }
    .card {
      background: var(--surface);
      border: 1px solid var(--border);
      border-radius: 14px;
      overflow: hidden;
      transition: box-shadow 0.2s ease;
    }
    .card:hover { box-shadow: 0 4px 20px rgba(0,0,0,0.06); }
    .card-header {
      display: flex; align-items: center; justify-content: space-between;
      padding: 14px 18px;
      border-bottom: 1px solid var(--border);
    }
    .card-header h3 { font-size: 14px; font-weight: 500; }
    .badge {
      font-size: 10px; font-weight: 600;
      padding: 3px 8px; border-radius: 6px;
      letter-spacing: 0.03em;
    }
    .badge.pass { background: rgba(74,124,89,0.12); color: var(--pass); }
    .badge.fail { background: rgba(184,84,80,0.12); color: var(--fail); }
    .card-img { background: #F5F3F0; }
    .card-img img {
      display: block; width: 100%; height: auto;
    }
    .empty {
      text-align: center; padding: 80px 20px; color: var(--muted);
    }
    footer {
      margin-top: 48px; padding-top: 24px;
      border-top: 1px solid var(--border);
      text-align: center; font-size: 12px; color: var(--muted);
    }
  </style>
</head>
<body>
  <div class="container">
    <header>
      <h1>Lumina E2E Report</h1>
      <p class="subtitle">Desktop application end-to-end test results</p>
    </header>

    <div class="summary">
      <div class="summary-box total">
        <div class="label">Total</div>
        <div class="value">${total}</div>
      </div>
      <div class="summary-box pass">
        <div class="label">Passed</div>
        <div class="value">${passed}</div>
      </div>
      <div class="summary-box fail">
        <div class="label">Failed</div>
        <div class="value">${failed}</div>
      </div>
    </div>

    ${total === 0
      ? '<div class="empty">No screenshots captured.</div>'
      : `<div class="grid">\n${screenshotCards}\n</div>`
    }

    <footer>
      Generated at ${new Date().toLocaleString('zh-CN')}
    </footer>
  </div>
</body>
</html>`;

  fs.mkdirSync(REPORT_DIR, { recursive: true });
  fs.writeFileSync(path.join(REPORT_DIR, 'index.html'), html, 'utf-8');
  console.log(`[report] Generated ${path.join(REPORT_DIR, 'index.html')} (${total} screenshots)`);
}

generateHTML();
