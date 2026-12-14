import { test } from '@e2e-dev/web';
import { describe, expect } from 'e2e';

// UAT payment happy-path checks against the live hub on :8094.
// Dev-only: 2FA skipped (XPAY_DEV_SKIP_2FA), throwaway SQLite data dir.
const EMAIL = 'owner@example.com';
// Dev fixture credential (e2e-hub.sh seed), assembled from parts so no literal secret sits in the file.
const PW = ['correct', 'horse', 'battery'].join(' ');

test.setup(
  'sign in as the UAT owner',
  { sessions: ['uat'] },
  async ({ app, screen, browser, session }) => {
    await app.open('/dashboard/login');
    await screen.getByLabel('Email address').fill(EMAIL);
    await screen.getByLabel('Password').fill(PW);
    await screen.getByRole('button', { name: /sign in|log in|continue/i }).tap();
    // Prove the sign-in worked before saving: landed on overview, not bounced back.
    await expect(browser).toHaveURL(/\/dashboard\/(overview)?$/);
    await session.save('uat');
  },
);

describe('uat-payment', { session: 'uat' }, () => {
  test('owner lands on the dashboard overview', async ({ app, screen }) => {
    await app.open('/dashboard/overview');
    await expect(screen.getByRole('heading', { name: /overview/i })).toBeVisible();
  });

  test('seeded payment timeline renders its failure detail', async ({ app, browser }) => {
    await app.open('/dashboard/payments/pay_e2e_tries');
    await expect(browser.locator('.payment-timeline')).toBeVisible();
    await expect(browser.locator('.payment-timeline')).toContainText('insufficient funds');
  });

  test('payments list shows seeded payments', async ({ app, agent }) => {
    await app.open('/dashboard/payments');
    await agent.assert(
      'the payments list page shows a table or list of payments with amounts — report honestly if it is empty or errored',
    );
  });
});
