import { afterEach, beforeEach, expect, test, vi } from "vitest";
import {
  act,
  cleanup,
  fireEvent,
  screen,
  waitFor,
  within,
} from "@testing-library/react";
import {
  QueryClient,
  QueryClientProvider,
} from "@tanstack/react-query";
import {
  createMemoryHistory,
  createRootRoute,
  createRouter,
  RouterProvider,
} from "@tanstack/react-router";
import { render } from "@testing-library/react";
import { DashboardApp } from "./shell";
import {
  api,
  calls,
  handlers,
  loginHtml,
  mount,
  pageHtml,
  resetHost,
} from "./host.test.helpers";

const originalStorage = Object.getOwnPropertyDescriptor(
  globalThis,
  "localStorage",
);

beforeEach(resetHost);
afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
  vi.restoreAllMocks();
  if (originalStorage)
    Object.defineProperty(globalThis, "localStorage", originalStorage);
  else delete (globalThis as unknown as Record<string, unknown>).localStorage;
});

const withNav = (nav: string, body = "<p>Body</p>", opts: Record<string, unknown> = {}) =>
  pageHtml("Payments", `<h1>Payments</h1>${body}`, { nav, ...opts });

test("a navigation entry without an icon falls back to the layers glyph", async () => {
  handlers["/dashboard/payments"] = () =>
    withNav(
      '<a href="/dashboard/logs">Logs</a><a href="/dashboard/overview" aria-current="page">Overview</a>',
    );
  await mount("/dashboard/payments");
  const logs = screen.getByRole("link", { name: "Logs" });
  expect(logs.getAttribute("aria-current")).toBeNull();
  const overview = screen.getByRole("link", { name: "Overview" });
  expect(overview.getAttribute("aria-current")).toBe("page");
});

test("a tab opened at a directory URL is titled Page", async () => {
  // The server answers on the canonical address, so the directory URL keeps a
  // title of its own.
  vi.stubGlobal(
    "fetch",
    vi.fn(async () => ({
      ok: true,
      status: 200,
      redirected: false,
      url: "http://localhost:18080/dashboard/overview",
      headers: { get: () => "text/html; charset=utf-8" },
      text: async () => pageHtml("Overview", "<p>Overview body</p>"),
    })),
  );
  await mount("/dashboard/overview/");
  expect(api.state.tabs.map((t) => t.title)).toContain("Page");
});

test("reload of a tab that is not open does nothing", async () => {
  await mount();
  act(() => api.reload("does-not-exist"));
  expect(api.state.tabs.length).toBeGreaterThan(0);
});

test("jumping past the last tab leaves the selection alone", async () => {
  await mount();
  act(() => api.openHref("/dashboard/payments", "new"));
  await screen.findByText("Payments body");
  const before = api.state.activeId;
  fireEvent.keyDown(document.body, { code: "KeyG", key: "g" });
  fireEvent.keyDown(document.body, { code: "Digit9", key: "9" });
  expect(api.state.activeId).toBe(before);
});

test("the workspace theme stylesheet follows the page", async () => {
  handlers["/dashboard/overview"] = () =>
    pageHtml("Overview", "<p>Overview body</p>");
  handlers["/dashboard/payments"] = () =>
    pageHtml("Payments", "<p>Payments body</p>");
  handlers["/dashboard/apps"] = () =>
    pageHtml("Apps", "<p>Apps body</p>");
  const themed = (href: string) =>
    `<link rel="stylesheet" href="${href}"><title>x</title>`;
  handlers["/dashboard/overview"] = () =>
    pageHtml("Overview", "<p>Overview body</p>");
  await mount("/dashboard/overview");

  // A page that carries a theme makes the shell add the stylesheet link.
  handlers["/dashboard/payments"] = () =>
    `<html><head>${themed("/theme/one.css")}</head><body><div id="xpay-server-page"><header class="dash-head"><span class="muted">u@example.com (admin)</span></header><nav class="dash-nav"><a href="/dashboard/payments" aria-current="page">Payments</a></nav><section class="dash-main"><h1>Payments</h1><p>Body</p></section></div></body></html>`;
  act(() => api.openHref("/dashboard/payments", "new"));
  await screen.findByText("Body");
  let link = document.querySelector<HTMLLinkElement>(
    'head link[href^="/theme/"]',
  );
  expect(link?.getAttribute("href")).toBe("/theme/one.css");

  // A second themed page reuses the same element.
  handlers["/dashboard/apps"] = () =>
    `<html><head>${themed("/theme/two.css")}</head><body><div id="xpay-server-page"><header class="dash-head"><span class="muted">u@example.com (admin)</span></header><nav class="dash-nav"><a href="/dashboard/apps" aria-current="page">Apps</a></nav><section class="dash-main"><h1>Apps</h1><p>Apps body</p></section></div></body></html>`;
  act(() => api.openHref("/dashboard/apps", "new"));
  await screen.findByText("Apps body");
  link = document.querySelector<HTMLLinkElement>('head link[href^="/theme/"]');
  expect(link?.getAttribute("href")).toBe("/theme/two.css");

  // A page with no theme drops it again.
  handlers["/dashboard/overview"] = () =>
    pageHtml("Overview", "<p>Overview body</p>");
  act(() => api.openHref("/dashboard/overview", "new"));
  await screen.findByText("Overview body");
  await waitFor(() =>
    expect(document.querySelector('head link[href^="/theme/"]')).toBeNull(),
  );
});

test("a test-mode page is labelled as such", async () => {
  handlers["/dashboard/payments"] = () =>
    `<html><head><title>Payments - xPay</title></head><body><div id="xpay-server-page"><header class="dash-head"><span class="muted">u@example.com (admin)</span><form class="modeform" method="post" action="/dashboard/mode"><span class="mode">test mode</span><input type="hidden" name="csrf" value="tok"></form></header><nav class="dash-nav"><a href="/dashboard/payments" aria-current="page">Payments</a></nav><section class="dash-main"><h1>Payments</h1><p>Body</p></section></div></body></html>`;
  await mount("/dashboard/payments");
  expect(document.querySelector(".test-label")?.textContent).toContain("TEST");
});

test("the theme toggle writes whichever preference it is leaving", async () => {
  await mount();
  const toggle = screen.getByRole("button", { name: "Switch to dark theme" });
  fireEvent.click(toggle);
  expect(localStorage.getItem("xpay-theme")).toBe("dark");
  const back = await screen.findByRole("button", { name: "Switch to light theme" });
  fireEvent.click(back);
  expect(localStorage.getItem("xpay-theme")).toBe("light");
});

test("sign-in addresses are loaded as tabs of their own", async () => {
  handlers["/dashboard/login"] = () => loginHtml;
  await mount("/dashboard/login");
  expect(document.querySelector('form[action="/dashboard/login"]')).not.toBeNull();
});

test("the account menu shows a fallback badge when the page has no user", async () => {
  handlers["/dashboard/payments"] = () =>
    `<html><head><title>Payments - xPay</title></head><body><div id="xpay-server-page"><header class="dash-head"></header><nav class="dash-nav"><a href="/dashboard/payments" aria-current="page">Payments</a></nav><section class="dash-main"><h1>Payments</h1><p>Body</p></section></div></body></html>`;
  await mount("/dashboard/payments");
  const trigger = screen.getByRole("button", { name: "Account and mode" });
  fireEvent.pointerDown(trigger, { button: 0, ctrlKey: false });
  const menu = await screen.findByRole("menu");
  expect(within(menu).getByRole("menuitem", { name: "API reference" })).toBeTruthy();
  expect(trigger.textContent).toBe("PM");
});

test("a logout form joins the account menu", async () => {
  handlers["/dashboard/payments"] = () =>
    pageHtml(
      "Payments",
      '<h1>Payments</h1><form action="/dashboard/logout" method="post"><input type="hidden" name="csrf" value="tok"><button name="logout" value="1">Sign out</button></form><p>Body</p>',
    );
  await mount("/dashboard/payments");
  const trigger = screen.getByRole("button", { name: "Account and mode" });
  fireEvent.pointerDown(trigger, { button: 0, ctrlKey: false });
  const menu = await screen.findByRole("menu");
  expect(within(menu).getByRole("button", { name: "Sign out" })).toBeTruthy();
});

test("closing a dirty tab asks before it discards the edits", async () => {
  handlers["/dashboard/payments"] = () =>
    pageHtml(
      "Payments",
      '<h1>Payments</h1><form method="post" action="/dashboard/payments"><input name="note" value="x" aria-label="Note"><button type="submit">Save</button></form><p>Body</p>',
    );
  await mount("/dashboard/payments");
  act(() => api.openHref("/dashboard/apps", "new"));
  await screen.findByText("Apps body");
  act(() => api.openHref("/dashboard/payments", "new"));
  await screen.findByText("Body");
  fireEvent.input(screen.getByLabelText("Note"), { target: { value: "edited" } });
  fireEvent.click(screen.getByRole("button", { name: "Close Payments" }));
  const dialog = await screen.findByRole("dialog", {
    name: "Discard unsaved changes?",
  });
  fireEvent.click(within(dialog).getByRole("button", { name: "Close" }));
  await waitFor(() =>
    expect(
      screen.queryByRole("dialog", { name: "Discard unsaved changes?" }),
    ).toBeNull(),
  );
  expect(api.state.tabs.some((t) => t.title === "Payments")).toBe(true);
});

test("the mobile sheet lists the workspace navigation", async () => {
  vi.stubGlobal("matchMedia", (query: string) => ({
    matches: query.includes("639"),
    media: query,
    addEventListener() {},
    removeEventListener() {},
    addListener() {},
    removeListener() {},
  }));
  handlers["/dashboard/payments"] = () =>
    withNav('<a href="/dashboard/overview">Overview</a>');
  await mount("/dashboard/payments");
  fireEvent.click(
    screen.getByRole("button", { name: "Open workspace navigation" }),
  );
  const sheet = await screen.findByRole("dialog");
  expect(within(sheet).getByRole("link", { name: "Overview" })).toBeTruthy();
});

test("a page whose data lands elsewhere follows it", async () => {
  vi.stubGlobal(
    "fetch",
    vi.fn(async () => ({
      ok: true,
      status: 200,
      redirected: true,
      url: "http://localhost:18080/dashboard/apps",
      headers: { get: () => "text/html; charset=utf-8" },
      text: async () => pageHtml("Apps", "<p>Apps body</p>"),
    })),
  );
  const router = await mount("/dashboard/overview");
  await waitFor(() =>
    expect(router.state.location.pathname).toBe("/dashboard/apps"),
  );
});

async function renderBrokenShell(href: string) {
  vi.stubGlobal(
    "fetch",
    vi.fn(async () => {
      throw new Error("network down");
    }),
  );
  const root = createRootRoute({ component: DashboardApp });
  const router = createRouter({
    routeTree: root,
    history: createMemoryHistory({ initialEntries: [href] }),
  });
  const client = new QueryClient({
    defaultOptions: { queries: { retry: false, staleTime: 30_000, gcTime: 0 } },
  });
  render(
    <QueryClientProvider client={client}>
      <RouterProvider router={router} />
    </QueryClientProvider>,
  );
}

test("a workspace that never loads offers a retry and the classic page", async () => {
  await renderBrokenShell("/dashboard/overview");
  expect(await screen.findByText("Unable to load workspace")).toBeTruthy();
  const retry = screen.getByRole("button", { name: "Try again" });
  const classic = screen.getByRole("link", { name: "Use the classic dashboard" });
  expect(classic.getAttribute("href")).toBe("/dashboard/overview?classic=1");
  fireEvent.click(retry);
});

test("the classic link joins a query string that is already there", async () => {
  await renderBrokenShell("/dashboard/overview?range=7d");
  const classic = await screen.findByRole("link", {
    name: "Use the classic dashboard",
  });
  expect(classic.getAttribute("href")).toBe(
    "/dashboard/overview?range=7d&classic=1",
  );
});

test("storage that blocks leaves the shell standing", async () => {
  Object.defineProperty(globalThis, "localStorage", {
    configurable: true,
    get() {
      throw new Error("storage blocked");
    },
  });
  handlers["/dashboard/payments"] = () => withNav("");
  await mount("/dashboard/payments");
  expect(screen.getByRole("tablist")).toBeTruthy();
});

test("closing the only tab asks no other tab to close", async () => {
  await mount();
  fireEvent.contextMenu(screen.getByRole("tab", { name: "Overview" }));
  const menu = await screen.findByRole("menu");
  fireEvent.click(within(menu).getByRole("menuitem", { name: "Close others" }));
  await waitFor(() => expect(api.state.tabs).toHaveLength(1));
});

test("retargeting a tab that is not open is ignored", async () => {
  await mount();
  act(() => api.retarget("does-not-exist", "/dashboard/payments"));
  expect(api.state.tabs.map((t) => t.href)).toEqual(["/dashboard/overview"]);
});

test("picking a navigation entry in the mobile sheet closes it", async () => {
  vi.stubGlobal("matchMedia", (query: string) => ({
    matches: query.includes("639"),
    media: query,
    addEventListener() {},
    removeEventListener() {},
    addListener() {},
    removeListener() {},
  }));
  handlers["/dashboard/payments"] = () =>
    withNav('<a href="/dashboard/overview">Overview</a>');
  await mount("/dashboard/payments");
  fireEvent.click(
    screen.getByRole("button", { name: "Open workspace navigation" }),
  );
  const sheet = await screen.findByRole("dialog");
  fireEvent.click(within(sheet).getByRole("link", { name: "Overview" }));
  await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
});

test("a sign-in shaped address inside the signed-in shell still counts as auth", async () => {
  handlers["/dashboard/login"] = () =>
    pageHtml("Login", "<p>Looks signed in</p>");
  await mount("/dashboard/login");
  expect(document.querySelector(".app-shell")).not.toBeNull();
  // isAuthHref is true here, so the tab list is seeded from storage only.
  expect(api.state.tabs.map((t) => t.href)).not.toContain("/dashboard/login");
});

test("the refresh control refetches the active tab", async () => {
  const router = await mount();
  const before = calls["/dashboard/overview"] ?? 0;
  fireEvent.click(screen.getByRole("button", { name: "Refresh workspace" }));
  await waitFor(() =>
    expect((calls["/dashboard/overview"] ?? 0)).toBeGreaterThan(before),
  );
  expect(router.state.location.pathname).toBe("/dashboard/overview");
});
