import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import type { E2EConfig } from 'e2e';
import { web } from '@e2e-dev/web';
import { createOpenAICompatible } from '@ai-sdk/openai-compatible';

// e2e does not load .env files itself. MIMO_API_KEY lives in .env.local
// (gitignored, mode 600) — same xi endpoint the goclaw agents use.
const here = dirname(fileURLToPath(import.meta.url));
try {
  for (const line of readFileSync(join(here, '.env.local'), 'utf8').split('\n')) {
    const m = line.match(/^\s*([A-Za-z_][A-Za-z0-9_]*)\s*=\s*(.*)\s*$/);
    if (m && process.env[m[1]] === undefined) {
      process.env[m[1]] = m[2].replace(/^["']|["']$/g, '');
    }
  }
} catch {
  // no .env.local: agent steps fail later with MODEL_PROVIDER_FAILED
}

// xiaomimimo (provider `xi` in goclaw): OpenAI-compatible, tool calls + images OK.
// Note: mimo refuses tool_choice=required; e2e falls back to auto per its docs.
const xi = createOpenAICompatible({
  name: 'xi',
  baseURL: 'https://token-plan-sgp.xiaomimimo.com/v1',
  apiKey: process.env.MIMO_API_KEY,
});

export default {
  agents: {
    default: {
      model: xi.chatModel(process.env.MIMO_MODEL ?? 'mimo-v2.6-flash'),
      system: 'You are a thorough QA agent. Verify every outcome.',
    },
  },
  targets: [{
    engine: web(),
    app: {
      // xpay hub with the dashboard embedded (same shape Playwright tests use).
      // vite dev was dropped: its API proxy targets :18080, occupied by another
      // service on this machine, so pages never finish loading behind it.
      url: process.env.APP_URL ?? 'http://127.0.0.1:8094',
      command: {
        executable: 'bash',
        args: ['scripts/e2e-hub.sh'],
        reuseExisting: true,
        log: '.e2e/logs/app.log',
        startupTimeout: 180_000,
      },
    },
  }],
} satisfies E2EConfig;
