import { expect, test } from "./fixtures";
import { OWNER_EMAIL, OWNER_PASSWORD } from "./global-setup";

// WT5: what can be exercised locally without the UAT backend — the permission
// gate on a state change (approve a payment) and on user management, as the
// built-in viewer role sees it. Cross-account (cross-org) access has no local
// surface: the hub is single-org (internal/dashboard/dashboard.go:686), so the
// cross-account half of the acceptance stays with the platform E2E.

const VIEWER_EMAIL = "wt5.viewer@example.com";
const VIEWER_PASSWORD = "wt5 viewer password";

async function signIn(page: import("./fixtures").Page, email: string, password: string) {
  await page.goto("/dashboard/login");
  await page.getByLabel("Email address").fill(email);
  await page.getByLabel("Password").fill(password);
  await page.getByRole("button", { name: /sign in|log in|continue/i }).click();
  await page.waitForURL(/\/dashboard\/(overview)?$/);
}

// The status of a full navigation; 0 when the response is missing.
const gotoStatus = async (
  page: import("./fixtures").Page,
  path: string,
): Promise<number> => (await page.goto(path))?.status() ?? 0;

test("a viewer cannot approve a payment or manage users; an admin can", async ({
  page,
  browser,
}) => {
  // Admin: create the viewer account through the users page.
  await signIn(page, OWNER_EMAIL, OWNER_PASSWORD);
  await page.goto("/dashboard/users");
  await page.getByLabel("Email").fill(VIEWER_EMAIL);
  await page.getByLabel("Role", { exact: true }).selectOption("viewer");
  await page.getByLabel("Initial password (12+ characters)").fill(VIEWER_PASSWORD);
  await page.getByRole("button", { name: "Create user" }).click();
  await expect(
    page.getByRole("row").filter({ hasText: VIEWER_EMAIL }),
  ).toHaveCount(1);

  // Admin contrast on the same endpoints.
  const adminCsrf = page.locator('input[name="csrf"]').first();
  await adminCsrf.waitFor({ state: "attached" });
  const csrf = await adminCsrf.inputValue();
  const approveAdmin = await page.request.post(
    "/dashboard/payments/pay_wt5_missing/approve",
    { form: { csrf } },
  );
  expect(approveAdmin.status(), "admin passes authz, misses the payment").toBe(404);
  expect(await gotoStatus(page, "/dashboard/roles")).toBe(200);

  // Viewer: fresh context, own session and its own CSRF token.
  const viewer = await browser.newContext({
    extraHTTPHeaders: { "X-Forwarded-For": "198.18.55.66" },
    viewport: { width: 1280, height: 800 },
  });
  const vp = await viewer.newPage();
  await signIn(vp, VIEWER_EMAIL, VIEWER_PASSWORD);

  // The overview shell keeps its own forms behind the account popover, so read
  // the session's CSRF token from a page that renders a form outright.
  await vp.goto("/dashboard/account");
  const csrfLocator = vp.locator('input[name="csrf"]').first();
  await csrfLocator.waitFor({ state: "attached" });
  const viewerCsrf = await csrfLocator.inputValue();

  // Payment approval is payment.cancel: the viewer role does not hold it.
  const approve = await vp.request.post(
    "/dashboard/payments/pay_wt5_missing/approve",
    { form: { csrf: viewerCsrf } },
  );
  expect(approve.status(), "viewer approving a payment").toBe(403);
  expect(await approve.text()).toContain("forbidden");

  // User management is admin-only (authz.UserManage).
  const createUser = await vp.request.post("/dashboard/users", {
    form: {
      csrf: viewerCsrf,
      email: "wt5.should-not-exist@example.com",
      role: "viewer",
      password: VIEWER_PASSWORD,
    },
  });
  expect(createUser.status(), "viewer creating a user").toBe(403);

  // Role management page is role.manage: admin-only.
  expect(await gotoStatus(vp, "/dashboard/roles")).toBe(403);

  // The viewer can still read what the role grants.
  expect(await gotoStatus(vp, "/dashboard/payments")).toBe(200);

  await viewer.close();
});

test("an anonymous approve attempt is sent to sign-in", async ({ browser }) => {
  const anon = await browser.newContext({
    extraHTTPHeaders: { "X-Forwarded-For": "198.18.55.67" },
  });
  const res = await anon.request.post(
    "/dashboard/payments/pay_wt5_missing/approve",
    { form: { csrf: "no-session" }, maxRedirects: 0 },
  );
  // authed() answers 303 SeeOther to a session-less POST.
  expect(res.status()).toBe(303);
  expect(res.headers()["location"]).toBe("/dashboard/login");
  await anon.close();
});
