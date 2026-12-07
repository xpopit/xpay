import { expect, test, type Page } from "./fixtures";
import { OWNER_EMAIL, OWNER_PASSWORD } from "./global-setup";

// WT5: the workspace at a 360px phone viewport, and the keyboard path through
// sign-in and the shortcut sheet. The owner's phone.spec.ts checks 390px;
// this file checks the narrower 360px width the round-2 ask names.

const WIDTH = 360;
const HEIGHT = 740;

// No element may push the document wider than the viewport.
const docOverflow = (page: Page) =>
  page.evaluate(
    () => document.documentElement.scrollWidth - window.innerWidth,
  );

// Tables wider than their box, except those that opt out with data-phone="scroll".
const clippedTables = (page: Page) =>
  page.evaluate(() =>
    Array.from(
      document.querySelectorAll<HTMLElement>(
        'table.operational-table:not([data-phone="scroll"])',
      ),
    )
      .filter(
        (t) =>
          t.scrollWidth > t.clientWidth + 1 ||
          t.getBoundingClientRect().right > window.innerWidth + 1,
      )
      .map((t) => t.outerHTML.slice(0, 120)),
  );

test("sign-in works with the keyboard alone at 360px", async ({ page }) => {
  await page.setViewportSize({ width: WIDTH, height: HEIGHT });
  await page.goto("/dashboard/login");
  expect(await docOverflow(page), "login page scrolls sideways").toBeLessThanOrEqual(1);

  // Walk to the email field with Tab (the adapter drops the autofocus
  // attribute), then Tab on to the password field: a keyboard-initiated focus
  // carries the :focus-visible ring from styles.css.
  for (let i = 0; i < 10; i++) {
    const at = await page.evaluate(() => {
      const el = document.activeElement as HTMLInputElement | null;
      return { tag: el?.tagName ?? "", type: el?.type ?? "" };
    });
    if (at.tag === "INPUT" && at.type === "email") break;
    await page.keyboard.press("Tab");
  }
  await page.keyboard.press("Tab");
  const focused = await page.evaluate(() => {
    const el = document.activeElement as HTMLElement | null;
    if (!el) return { tag: "", type: "", outline: "" };
    const cs = getComputedStyle(el);
    return {
      tag: el.tagName,
      type: (el as HTMLInputElement).type || "",
      outline: `${cs.outlineStyle} ${cs.outlineWidth}`,
    };
  });
  expect(focused.tag).toBe("INPUT");
  expect(focused.type).toBe("password");
  expect(focused.outline, "keyboard focus ring").toContain("solid");

  await page.keyboard.press("Shift+Tab");
  await page.keyboard.type(OWNER_EMAIL);
  await page.keyboard.press("Tab");
  await page.keyboard.type(OWNER_PASSWORD);
  await page.keyboard.press("Enter");
  await page.waitForURL(/\/dashboard\/(overview)?$/);
});

test("the shortcut sheet opens with ? and closes with Escape", async ({
  page,
}) => {
  await page.setViewportSize({ width: WIDTH, height: HEIGHT });
  await page.goto("/dashboard/login");
  await page.getByLabel("Email address").fill(OWNER_EMAIL);
  await page.getByLabel("Password").fill(OWNER_PASSWORD);
  await page.getByRole("button", { name: /sign in|log in|continue/i }).click();
  await page.waitForURL(/\/dashboard\/(overview)?$/);

  // The binding is Shift+/ (code Slash), which is what the sheet lists.
  await page.keyboard.press("Shift+Slash");
  const sheet = page.getByRole("dialog", { name: "Keyboard shortcuts" });
  await expect(sheet).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(sheet).toBeHidden();
});

test("key pages fit a 360px viewport", async ({ page }) => {
  await page.setViewportSize({ width: WIDTH, height: HEIGHT });
  await page.goto("/dashboard/login");
  await page.getByLabel("Email address").fill(OWNER_EMAIL);
  await page.getByLabel("Password").fill(OWNER_PASSWORD);
  await page.getByRole("button", { name: /sign in|log in|continue/i }).click();
  await page.waitForURL(/\/dashboard\/(overview)?$/);

  for (const path of [
    "overview",
    "payments",
    "audit",
    "reconciliation",
    "disputes",
    "users",
    "account",
    "settings",
    "logs",
  ]) {
    await page.goto(`/dashboard/${path}`);
    await expect(
      page.locator(".react-content, .dash-main").first(),
      path,
    ).toBeVisible();
    expect(await docOverflow(page), `${path}: document width`).toBeLessThanOrEqual(1);
    expect(await clippedTables(page), `${path}: clipped tables`).toEqual([]);
  }
});
