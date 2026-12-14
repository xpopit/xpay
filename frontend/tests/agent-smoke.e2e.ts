import { test } from '@e2e-dev/web';

// Smoke: proves the agent loop (screenshot → mimo → assertion) works end to end
// before team cards rely on it. Locator-only tests never touch the model.
test('agent smoke: mimo can read the dashboard screen', async ({ app, agent }) => {
  await app.open('/');
  await agent.assert(
    'the screen shows a web application (dashboard, login, or setup UI) — report honestly if it shows an error or blank state',
  );
});
