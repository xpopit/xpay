import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { fireEvent, screen, waitFor } from "@testing-library/react";

// home/src/main.tsx builds the marketing router and mounts it as a side
// effect, so each scenario re-imports the module on a fresh DOM with the
// storage / media / URL state that scenario needs.
type Boot = {
  path?: string;
  saved?: string | null;
  getItemThrows?: boolean;
  setItemThrows?: boolean;
  meta?: boolean;
  matchDark?: boolean;
};

async function boot(options: Boot = {}) {
  const {
    path = "/",
    saved = null,
    getItemThrows = false,
    setItemThrows = false,
    meta = true,
    matchDark = false,
  } = options;
  const store: Record<string, string> = {};
  if (saved !== null) store["xpay-home-theme"] = saved;
  vi.stubGlobal("localStorage", {
    getItem: (key: string) => {
      if (getItemThrows) throw new Error("storage blocked");
      return store[key] ?? null;
    },
    setItem: (key: string, value: string) => {
      if (setItemThrows) throw new Error("storage blocked");
      store[key] = String(value);
    },
    removeItem: (key: string) => {
      delete store[key];
    },
    clear: () => {
      for (const key of Object.keys(store)) delete store[key];
    },
  });
  vi.stubGlobal(
    "matchMedia",
    vi.fn(() => ({ matches: matchDark })),
  );
  document.head.innerHTML = meta
    ? '<meta name="theme-color" content="#000000">'
    : "";
  document.body.innerHTML = '<div id="root"></div>';
  document.title = "";
  history.replaceState(null, "", path);
  vi.resetModules();
  await import("./main");
  await waitFor(() =>
    expect(document.querySelector("header.site-head")).not.toBeNull(),
  );
}

beforeEach(() => {
  document.body.innerHTML = "";
  document.head.innerHTML = "";
  history.replaceState(null, "", "/");
});

afterEach(() => {
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
  vi.resetModules();
});

test("the home shell mounts, titles the index page and follows the light theme", async () => {
  await boot();
  expect(document.title).toBe("Payment infrastructure you own · xPay");
  expect(document.documentElement.classList.contains("dark")).toBe(false);
  expect(
    document.querySelector('meta[name="theme-color"]')?.getAttribute("content"),
  ).toBe("#fbfcfa");
  expect(
    screen.getByRole("button", { name: "Use dark theme" }),
  ).toBeTruthy();
  expect(document.querySelector("header .logo img")).not.toBeNull();
  expect(
    document
      .querySelector('nav.desktop-site-nav a[href="/integrations"]')
      ?.getAttribute("aria-current"),
  ).toBeNull();
  expect(
    document
      .querySelector('nav.desktop-site-nav a[href="/docs"]')
      ?.getAttribute("aria-current"),
  ).toBeNull();
});

test("a stored dark preference wins and the toggle writes the light value back", async () => {
  await boot({ saved: "dark" });
  expect(document.documentElement.classList.contains("dark")).toBe(true);
  expect(
    document.querySelector('meta[name="theme-color"]')?.getAttribute("content"),
  ).toBe("#101c20");
  expect(
    screen.getByRole("button", { name: "Use light theme" }),
  ).toBeTruthy();

  fireEvent.click(screen.getByRole("button", { name: "Use light theme" }));
  expect(document.documentElement.classList.contains("dark")).toBe(false);
  expect(localStorage.getItem("xpay-home-theme")).toBe("light");
  expect(
    screen.getByRole("button", { name: "Use dark theme" }),
  ).toBeTruthy();
});

test("a stored light preference keeps the light theme", async () => {
  await boot({ saved: "light" });
  expect(document.documentElement.classList.contains("dark")).toBe(false);
  expect(
    screen.getByRole("button", { name: "Use dark theme" }),
  ).toBeTruthy();
});

test("an unreadable theme key falls back to the light theme", async () => {
  await boot({ getItemThrows: true });
  expect(document.documentElement.classList.contains("dark")).toBe(false);
  expect(
    screen.getByRole("button", { name: "Use dark theme" }),
  ).toBeTruthy();
});

test("a blocked write still flips the visible theme", async () => {
  await boot({ saved: "dark", setItemThrows: true });
  expect(document.documentElement.classList.contains("dark")).toBe(true);

  fireEvent.click(screen.getByRole("button", { name: "Use light theme" }));
  expect(document.documentElement.classList.contains("dark")).toBe(false);
  expect(
    screen.getByRole("button", { name: "Use dark theme" }),
  ).toBeTruthy();
});

test("leaving the light theme stores the dark preference", async () => {
  await boot();
  expect(localStorage.getItem("xpay-home-theme")).toBeNull();
  fireEvent.click(screen.getByRole("button", { name: "Use dark theme" }));
  expect(localStorage.getItem("xpay-home-theme")).toBe("dark");
  expect(document.documentElement.classList.contains("dark")).toBe(true);
});

test("the media query is used when nothing is stored and no theme meta exists", async () => {
  await boot({ matchDark: true, meta: false });
  expect(document.documentElement.classList.contains("dark")).toBe(true);
  expect(document.querySelector('meta[name="theme-color"]')).toBeNull();
});

test("the docs route titles itself instead of the marketing headline", async () => {
  await boot({ path: "/docs" });
  await waitFor(() =>
    expect(document.title).toContain("xPay documentation"),
  );
  expect(document.title).not.toBe("Payment infrastructure you own · xPay");
  expect(
    document
      .querySelector('nav.desktop-site-nav a[href="/docs"]')
      ?.getAttribute("aria-current"),
  ).toBe("page");
  expect(
    document
      .querySelector('nav.desktop-site-nav a[href="/integrations"]')
      ?.getAttribute("aria-current"),
  ).toBeNull();
});

test("a docs slug route still counts as documentation", async () => {
  await boot({ path: "/docs/some-guide" });
  await waitFor(() =>
    expect(document.title).toContain("xPay documentation"),
  );
  expect(document.title).not.toBe("Payment infrastructure you own · xPay");
});

test("an unknown path titles itself and renders the not-found page", async () => {
  await boot({ path: "/no-such-page", meta: false });
  expect(document.title).toBe("Page not found · xPay");
  await waitFor(() =>
    expect(screen.getByRole("heading", { name: "Page not found" })).toBeTruthy(),
  );
});

test("the mobile navigation sheet opens over the marketing header", async () => {
  await boot();
  fireEvent.click(screen.getByRole("button", { name: "Open navigation" }));
  await waitFor(() =>
    expect(screen.getByText("Explore xPay")).toBeTruthy(),
  );
  expect(screen.getByRole("navigation", { name: "Mobile navigation" })).toBeTruthy();
});
