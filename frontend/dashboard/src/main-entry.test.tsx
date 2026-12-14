import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { waitFor } from "@testing-library/react";
import { pageHtml, resetHost } from "./host.test.helpers";

// The entry module mounts a real React root as a side effect, so every scenario
// below re-imports it on a fresh DOM with the router swapped for a controllable
// stand-in: one run renders normally, another throws inside the tree so the
// module's own error boundary has to take over.
const control = vi.hoisted(() => ({ routerThrows: false }));

vi.mock("@tanstack/react-router", async (importOriginal) => {
  const actual =
    await importOriginal<typeof import("@tanstack/react-router")>();
  const React = await import("react");
  return {
    ...actual,
    RouterProvider: (props: Record<string, unknown>) => {
      if (control.routerThrows) throw new Error("router render failed");
      return React.createElement(actual.RouterProvider as never, props);
    },
  };
});

type Boot = {
  source?: boolean;
  mount?: boolean;
  styleNonce?: string;
  classic?: boolean;
  throws?: boolean;
  search?: string;
};

async function boot(options: Boot = {}) {
  const { source = true, mount = true, styleNonce, classic, throws, search } =
    options;
  const parts: string[] = [];
  if (source) parts.push(pageHtml("Overview", "<p>Overview body</p>"));
  if (mount)
    parts.push(
      `<div id="xpay-react-root"${styleNonce ? ` data-style-nonce="${styleNonce}"` : ""}></div>`,
    );
  document.body.innerHTML = parts.join("");
  history.replaceState(null, "", "/dashboard/overview" + (search ?? ""));
  if (classic)
    history.replaceState(
      null,
      "",
      "/dashboard/overview" + (search ?? "") + (search ? "&" : "?") + "classic=1",
    );
  control.routerThrows = Boolean(throws);
  resetHost();
  vi.resetModules();
  await import("./main");
}

const settled = () =>
  waitFor(() =>
    expect(
      document.querySelector("[data-tab], .auth-workspace"),
    ).not.toBeNull(),
  );

beforeEach(() => {
  document.body.innerHTML = "";
  history.replaceState(null, "", "/dashboard/overview");
});

afterEach(() => {
  control.routerThrows = false;
  vi.unstubAllGlobals();
  vi.resetModules();
});

test("the entry module mounts the workspace from the server page", async () => {
  await boot();
  await settled();
  expect(document.body.textContent).toContain("Overview");
});

test("a style nonce on the mount element is handed to the style runtime", async () => {
  await boot({ styleNonce: "nonce-abc" });
  await settled();
  expect(
    document.getElementById("xpay-react-root")?.getAttribute("data-style-nonce"),
  ).toBe("nonce-abc");
});

test("classic=1 tears down the mount and loads the legacy workspace script", async () => {
  await boot({ classic: true });
  expect(document.getElementById("xpay-react-root")).toBeNull();
  expect(
    document.querySelector('script[src="/assets/js/workspace.js"]'),
  ).not.toBeNull();
});

test("without a mount element the module skips the React render entirely", async () => {
  await boot({ mount: false });
  expect(document.getElementById("xpay-react-root")).toBeNull();
  expect(document.querySelector("[data-tab]")).toBeNull();
});

test("without a server page the module starts with no seeded entry", async () => {
  await boot({ source: false, mount: false });
  expect(document.getElementById("xpay-server-page")).toBeNull();
  expect(document.querySelector("[data-tab]")).toBeNull();
});

test("a render failure falls back to the workspace error screen", async () => {
  await boot({ throws: true });
  await waitFor(() =>
    expect(
      document.querySelector(".workspace-load-error"),
    ).not.toBeNull(),
  );
  expect(document.body.textContent).toContain(
    "The workspace could not be displayed",
  );
  const classic = document.querySelector(
    ".workspace-load-error a",
  ) as HTMLAnchorElement;
  expect(classic.getAttribute("href")).toBe(
    "/dashboard/overview?classic=1",
  );
});

test("the classic link joins an existing query string", async () => {
  await boot({ throws: true, search: "?keep=1" });
  await waitFor(() =>
    expect(document.querySelector(".workspace-load-error")).not.toBeNull(),
  );
  const classic = document.querySelector(
    ".workspace-load-error a",
  ) as HTMLAnchorElement;
  expect(classic.getAttribute("href")).toBe(
    "/dashboard/overview?keep=1&classic=1",
  );
});
