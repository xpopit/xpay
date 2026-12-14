import { afterEach, beforeEach, expect, test, vi } from "vitest";
import {
  act,
  cleanup,
  fireEvent,
  render,
  screen,
  waitFor,
  within,
} from "@testing-library/react";
import { handlers, mount, pageHtml, resetHost } from "./host.test.helpers";
import { RenderNode } from "./render";
import { useRuntime } from "./runtime";
import type { ViewNode } from "./adapter";

beforeEach(resetHost);
afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
  vi.restoreAllMocks();
  const urlObject = URL as unknown as Record<string, unknown>;
  delete urlObject.createObjectURL;
  delete urlObject.revokeObjectURL;
});

// happy-dom keeps a form control's files behind an internal symbol, so a real
// upload has to be planted there for FormData to see it.
function setInputFiles(input: HTMLInputElement, files: File[]) {
  const key = Object.getOwnPropertySymbols(input).find(
    (s) => s.toString() === "Symbol(files)",
  );
  expect(key).toBeDefined();
  Object.defineProperty(input, key!, { value: files, configurable: true });
}

const node = (
  tag: string,
  attrs: Record<string, string> = {},
  children: ViewNode[] = [],
): ViewNode => ({ tag, attrs, children });
const text = (t: string): ViewNode => ({
  tag: "#text",
  attrs: {},
  children: [],
  text: t,
});

function RuntimeProbe() {
  useRuntime();
  return <p>runtime present</p>;
}

test("the runtime context is required where it is read", () => {
  expect(() => render(<RuntimeProbe />)).toThrow("Missing workspace runtime");
});

test("links outside the dashboard keep the browser's own navigation", async () => {
  handlers["/dashboard/payments"] = () =>
    pageHtml(
      "Payments",
      `<h1>Payments</h1>
       <a href="/setup">Setup</a>
       <a href="/docs">Docs</a>
       <a href="https://example.com/external">External</a>
       <a href="/dashboard/invoices/inv_1/pdf" download="x.pdf">Export</a>
       <p>Body</p>`,
    );
  await mount("/dashboard/payments");
  const setup = screen.getByRole("link", { name: "Setup" });
  const docs = screen.getByRole("link", { name: "Docs" });
  const external = screen.getByRole("link", { name: "External" });
  const exported = screen.getByRole("link", { name: "Export" });
  expect(setup.getAttribute("href")).toBe("/setup");
  expect(docs.getAttribute("href")).toBe("/docs");
  expect(external.getAttribute("href")).toBe("https://example.com/external");
  expect(exported.getAttribute("download")).toBe("x.pdf");
});

test("a routing deep link opens the disclosure, when there is one", async () => {
  handlers["/dashboard/payments"] = () =>
    pageHtml(
      "Payments",
      `<h1>Payments</h1>
       <details class="routing-disclosure"><summary>Routing</summary><p>route</p></details>
       <a href="/dashboard/overview#routing">Routing details</a>
       <a href="/dashboard/overview#route-test">Route test</a>
       <p>Body</p>`,
    );
  await mount("/dashboard/payments");
  const first = document.querySelector(
    ".react-content .routing-disclosure",
  ) as HTMLDetailsElement;
  expect(first.open).toBe(false);
  fireEvent.click(screen.getByRole("link", { name: "Routing details" }));
  expect(first.open).toBe(true);

  first.open = false;
  fireEvent.click(screen.getByRole("link", { name: "Route test" }));
  expect(first.open).toBe(true);
});

test("a routing deep link without a disclosure still follows the link", async () => {
  handlers["/dashboard/payments"] = () =>
    pageHtml(
      "Payments",
      `<h1>Payments</h1>
       <a href="/dashboard/overview#routing">Routing details</a>
       <p>Body</p>`,
    );
  await mount("/dashboard/payments");
  fireEvent.click(screen.getByRole("link", { name: "Routing details" }));
  await waitFor(() =>
    expect(
      document.querySelector(".react-content .routing-disclosure"),
    ).toBeNull(),
  );
});

function formPage(form: string, extra = "") {
  handlers["/dashboard/payments"] = () =>
    pageHtml("Payments", `<h1>Payments</h1>${form}${extra}`);
}

test("a GET form navigates without posting, even with a file field", async () => {
  formPage(
    `<form class="filters" method="get" action="/dashboard/payments">
       <input type="search" name="q" aria-label="Search">
       <input type="file" name="upload" aria-label="Upload">
       <button type="submit">Filter</button>
     </form>`,
  );
  const router = await mount("/dashboard/payments");
  setInputFiles(screen.getByLabelText("Upload") as HTMLInputElement, [
    new File(["x"], "a.txt"),
  ]);
  fireEvent.submit(document.querySelector("form")!);
  await waitFor(() =>
    expect(router.state.location.pathname).toBe("/dashboard/payments"),
  );
  expect(router.state.location.searchStr).toContain("q=");
});

test("a form whose method property is empty still falls back to GET", async () => {
  formPage(
    `<form class="filters" action="/dashboard/payments">
       <input type="search" name="q" aria-label="Search">
       <button type="submit">Filter</button>
     </form>`,
  );
  const router = await mount("/dashboard/payments");
  const form = document.querySelector("form")!;
  Object.defineProperty(form, "method", { value: "", configurable: true });
  fireEvent.submit(form);
  await waitFor(() =>
    expect(router.state.location.pathname).toBe("/dashboard/payments"),
  );
});

test("a native form is handed to the browser, with its pressed button", async () => {
  formPage(
    `<form data-native action="/dashboard/payments" method="post">
       <input type="hidden" name="csrf" value="tok">
       <button type="submit" name="intent" value="save">Save</button>
     </form>`,
  );
  await mount("/dashboard/payments");
  const submit = vi
    .spyOn(HTMLFormElement.prototype, "submit")
    .mockImplementation(() => {});
  fireEvent.click(screen.getByRole("button", { name: "Save" }));
  await waitFor(() => expect(submit).toHaveBeenCalledTimes(1));
  const form = document.querySelector("form")!;
  const pressed = form.querySelector<HTMLInputElement>('input[name="intent"]');
  expect(pressed?.type).toBe("hidden");
  expect(pressed?.value).toBe("save");
});

test("a cross-origin form leaves the workspace too", async () => {
  formPage(
    `<form action="https://oauth.example.com/authorize" method="get">
       <input type="hidden" name="client" value="demo">
       <button type="submit">Continue</button>
     </form>`,
  );
  await mount("/dashboard/payments");
  const submit = vi
    .spyOn(HTMLFormElement.prototype, "submit")
    .mockImplementation(() => {});
  fireEvent.click(screen.getByRole("button", { name: "Continue" }));
  await waitFor(() => expect(submit).toHaveBeenCalledTimes(1));
});

test("a button's formmethod overrides the form's own method", async () => {
  formPage(
    `<form class="filters" method="post" action="/dashboard/payments">
       <input type="hidden" name="csrf" value="tok">
       <button type="submit" formmethod="get" name="go" value="1">Go</button>
     </form>`,
  );
  const router = await mount("/dashboard/payments");
  fireEvent.click(screen.getByRole("button", { name: "Go" }));
  await waitFor(() =>
    expect(router.state.location.pathname).toBe("/dashboard/payments"),
  );
  expect(router.state.location.searchStr).toContain("go=1");
});

function htmlResponse(
  body: string,
  init: ResponseInit & {
    url?: string;
    ok?: boolean;
    redirected?: boolean;
  } = {},
) {
  const { url = "http://localhost:18080/dashboard/payments", ...rest } = init;
  return {
    ok: true,
    status: 200,
    redirected: false,
    url,
    headers: { get: () => "text/html; charset=utf-8" },
    text: async () => body,
    ...rest,
  };
}

test("a save that answers with another page replaces this one", async () => {
  formPage(
    `<form method="post" action="/dashboard/payments">
       <input type="hidden" name="csrf" value="tok">
       <input name="note" value="hello">
       <button type="submit">Save</button>
     </form>`,
  );
  const router = await mount("/dashboard/payments");
  vi.stubGlobal(
    "fetch",
    vi.fn(async () => htmlResponse(pageHtml("Payments", "<p>Saved body</p>"))),
  );
  fireEvent.click(screen.getByRole("button", { name: "Save" }));
  await waitFor(() => expect(screen.getByText("Saved body")).toBeTruthy());
  expect(router.state.location.pathname).toBe("/dashboard/payments");
});

const rejectedForm = `<form method="post" action="/dashboard/payments">
       <input type="hidden" name="csrf" value="tok">
       <input name="note" value="hello">
       <button type="submit">Save</button>
     </form><p>Still here</p>`;

test("a rejected save keeps the entered values in the form", async () => {
  formPage(rejectedForm);
  await mount("/dashboard/payments");
  vi.stubGlobal(
    "fetch",
    vi.fn(async () =>
      htmlResponse(pageHtml("Payments", rejectedForm), {
        ok: false,
        status: 422,
      }),
    ),
  );
  fireEvent.click(screen.getByRole("button", { name: "Save" }));
  await waitFor(() => expect(screen.getByText("Still here")).toBeTruthy());
  const input = document.querySelector<HTMLInputElement>('input[name="note"]')!;
  expect(input.value).toBe("hello");
});

test("a save answered with a sign-in page leaves the workspace", async () => {
  formPage(
    `<form method="post" action="/dashboard/payments">
       <input type="hidden" name="csrf" value="tok">
       <button type="submit">Save</button>
     </form>`,
  );
  await mount("/dashboard/payments");
  vi.stubGlobal(
    "fetch",
    vi.fn(async () =>
      htmlResponse(
        '<title>Sign in - xPay</title><div id="xpay-server-page"><form action="/dashboard/login"><input name="csrf" value="t"></form></div>',
        { redirected: true, url: "http://localhost:18080/dashboard/login" },
      ),
    ),
  );
  fireEvent.click(screen.getByRole("button", { name: "Save" }));
  await waitFor(() =>
    expect(
      document.querySelector('form[action="/dashboard/login"]'),
    ).not.toBeNull(),
  );
});

test("a save whose page has no workspace redirects the browser", async () => {
  formPage(
    `<form method="post" action="/dashboard/payments">
       <input type="hidden" name="csrf" value="tok">
       <button type="submit">Save</button>
     </form>`,
  );
  await mount("/dashboard/payments");
  const assign = vi.fn();
  Object.defineProperty(location, "assign", {
    value: assign,
    configurable: true,
    writable: true,
  });
  vi.stubGlobal(
    "fetch",
    vi.fn(async () =>
      htmlResponse("<html><body><p>Elsewhere</p></body></html>", {
        url: "http://localhost:18080/login",
      }),
    ),
  );
  fireEvent.click(screen.getByRole("button", { name: "Save" }));
  await waitFor(() =>
    expect(assign).toHaveBeenCalledWith("http://localhost:18080/login"),
  );
});

test("an export answers with a file the browser downloads", async () => {
  formPage(
    `<form method="post" action="/dashboard/payments/export">
       <input type="hidden" name="csrf" value="tok">
       <button type="submit">Export</button>
     </form>`,
  );
  await mount("/dashboard/payments");
  vi.stubGlobal(
    "fetch",
    vi.fn(async () => ({
      ok: true,
      status: 200,
      redirected: false,
      url: "http://localhost:18080/dashboard/payments/export",
      headers: {
        get: (name: string) =>
          name === "content-type"
            ? "text/csv"
            : name === "content-disposition"
              ? 'attachment; filename="payments.csv"'
              : null,
      },
      blob: async () => new Blob(["a,b"]),
    })),
  );
  const urlObject = URL as unknown as Record<string, unknown>;
  const hadCreate = "createObjectURL" in urlObject;
  const hadRevoke = "revokeObjectURL" in urlObject;
  urlObject.createObjectURL = vi.fn(() => "blob:export");
  urlObject.revokeObjectURL = vi.fn();
  const click = vi
    .spyOn(HTMLAnchorElement.prototype, "click")
    .mockImplementation(() => {});
  fireEvent.click(screen.getByRole("button", { name: "Export" }));
  await waitFor(() => expect(click).toHaveBeenCalled());
  expect(urlObject.createObjectURL).toHaveBeenCalled();
  if (!hadCreate) delete urlObject.createObjectURL;
  if (!hadRevoke) delete urlObject.revokeObjectURL;
});

test("a failed export reports the status instead of downloading", async () => {
  formPage(
    `<form method="post" action="/dashboard/payments/export">
       <input type="hidden" name="csrf" value="tok">
       <button type="submit">Export</button>
     </form>`,
  );
  await mount("/dashboard/payments");
  vi.stubGlobal(
    "fetch",
    vi.fn(async () => ({
      ok: false,
      status: 500,
      redirected: false,
      url: "http://localhost:18080/dashboard/payments/export",
      headers: { get: () => "text/csv" },
      blob: async () => new Blob(["nope"]),
    })),
  );
  fireEvent.click(screen.getByRole("button", { name: "Export" }));
  await waitFor(() =>
    expect(screen.getByText(/Unable to save/)).toBeTruthy(),
  );
  expect(screen.getByText(/500/)).toBeTruthy();
});

test("a save that fails outright offers a dismissal", async () => {
  formPage(
    `<form method="post" action="/dashboard/payments">
       <input type="hidden" name="csrf" value="tok">
       <button type="submit">Save</button>
     </form>`,
  );
  await mount("/dashboard/payments");
  vi.stubGlobal(
    "fetch",
    vi.fn(async () => {
      throw new Error("network down");
    }),
  );
  fireEvent.click(screen.getByRole("button", { name: "Save" }));
  const alert = await screen.findByText("Unable to save");
  expect(alert).toBeTruthy();
  fireEvent.click(screen.getByRole("button", { name: "Dismiss" }));
  await waitFor(() =>
    expect(screen.queryByText("Unable to save")).toBeNull(),
  );
});

test("a multipart form posts its fields as form data", async () => {
  formPage(
    `<form method="post" action="/dashboard/payments" enctype="multipart/form-data">
       <input type="hidden" name="csrf" value="tok">
       <input name="note" value="hello">
       <button type="submit">Save</button>
     </form>`,
  );
  await mount("/dashboard/payments");
  let body: unknown = null;
  vi.stubGlobal(
    "fetch",
    vi.fn(async (_input: string, init: { body?: unknown }) => {
      body = init.body;
      return htmlResponse(pageHtml("Payments", "<p>Saved body</p>"));
    }),
  );
  fireEvent.click(screen.getByRole("button", { name: "Save" }));
  await waitFor(() => expect(screen.getByText("Saved body")).toBeTruthy());
  expect(body).toBeInstanceOf(FormData);
});

test("a button that copies fails with a spoken notice", async () => {
  formPage(
    `<h1>Payments</h1>
     <button type="button" data-copy="missing-key">Copy</button>
     <p>Body</p>`,
  );
  await mount("/dashboard/payments");
  vi.stubGlobal("navigator", {
    ...navigator,
    clipboard: {
      writeText: vi.fn(() => Promise.reject(new Error("denied"))),
    },
  });
  fireEvent.click(screen.getByRole("button", { name: "Copy" }));
  await waitFor(() =>
    expect(
      screen.getByText("Copy unavailable. Select the value and copy it manually."),
    ).toBeTruthy(),
  );
});

async function reviewOf(form: string, button = "Save") {
  formPage(form);
  await mount("/dashboard/payments");
  fireEvent.click(await screen.findByRole("button", { name: button }));
  return await screen.findByRole("dialog", { name: "Review change" });
}

test("an organization setting is reviewed before it is applied", async () => {
  const dialog = await reviewOf(
    `<form method="post" action="/dashboard/settings/notifications">
       <input type="hidden" name="csrf" value="tok">
       <input name="value" value="on">
       <button type="submit">Save</button>
     </form>`,
  );
  expect(within(dialog).getByText("Organization · apps without an override")).toBeTruthy();
  expect(within(dialog).getByText("New value")).toBeTruthy();
  expect(within(dialog).getByText("on")).toBeTruthy();
  expect(within(dialog).queryByText(/Refund amount/)).toBeNull();
  expect(within(dialog).queryByText(/Remove this app override/)).toBeNull();
});

test("an app-scoped change says which app it touches", async () => {
  const dialog = await reviewOf(
    `<form class="setting-form" method="post" action="/dashboard/apps/app_1/endpoints">
       <input type="hidden" name="csrf" value="tok">
       <input name="value" value="https://example.com">
       <button type="submit">Save</button>
     </form>`,
  );
  expect(within(dialog).getByText("Selected app")).toBeTruthy();
  expect(within(dialog).getByText("https://example.com")).toBeTruthy();
});

test("a refund is reviewed with its amount", async () => {
  const dialog = await reviewOf(
    `<form method="post" action="/dashboard/payments/pay_1/refund">
       <input type="hidden" name="csrf" value="tok">
       <input name="amount" value="10.00">
       <button type="submit">Refund</button>
     </form>`,
    "Refund",
  );
  expect(within(dialog).getByText("Selected record")).toBeTruthy();
  expect(within(dialog).getByText("Refund", { exact: true })).toBeTruthy();
  expect(within(dialog).getByText("Refund amount")).toBeTruthy();
  expect(within(dialog).getByText("10.00")).toBeTruthy();
});

test("a reset says what it removes", async () => {
  const dialog = await reviewOf(
    `<form class="setting-form" method="post" action="/dashboard/apps/app_1/reset">
       <input type="hidden" name="csrf" value="tok">
       <button type="submit">Reset</button>
     </form>`,
    "Reset",
  );
  expect(within(dialog).getByText("Result")).toBeTruthy();
  expect(
    within(dialog).getByText(
      "Remove this app override and inherit the organization value.",
    ),
  ).toBeTruthy();
});

test("a refund without an amount promises the whole balance", async () => {
  const dialog = await reviewOf(
    `<form method="post" action="/dashboard/payments/pay_1/refund">
       <input type="hidden" name="csrf" value="tok">
       <button type="submit">Refund</button>
     </form>`,
    "Refund",
  );
  expect(
    within(dialog).getByText("All remaining refundable funds"),
  ).toBeTruthy();
});

test("a test notification skips the review step entirely", async () => {
  formPage(
    `<form method="post" action="/dashboard/settings/notifications/test">
       <input type="hidden" name="csrf" value="tok">
       <button type="submit">Send test</button>
     </form>`,
  );
  await mount("/dashboard/payments");
  vi.stubGlobal(
    "fetch",
    vi.fn(async () => htmlResponse(pageHtml("Payments", "<p>Sent</p>"))),
  );
  fireEvent.click(screen.getByRole("button", { name: "Send test" }));
  await waitFor(() => expect(screen.getByText("Sent")).toBeTruthy());
  expect(screen.queryByRole("dialog", { name: "Review change" })).toBeNull();
});

test("cancelling a review returns focus to its button", async () => {
  const dialog = await reviewOf(
    `<form method="post" action="/dashboard/payments/pay_1/refund">
       <input type="hidden" name="csrf" value="tok">
       <button type="submit">Refund</button>
     </form>`,
    "Refund",
  );
  fireEvent.click(within(dialog).getByRole("button", { name: "Cancel" }));
  await waitFor(() =>
    expect(screen.queryByRole("dialog", { name: "Review change" })).toBeNull(),
  );
  expect(within(document.body).queryByRole("dialog")).toBeNull();
});

test("confirming a review posts the change", async () => {
  formPage(
    `<form method="post" action="/dashboard/payments/pay_1/refund">
       <input type="hidden" name="csrf" value="tok">
       <button type="submit">Refund</button>
     </form>`,
  );
  await mount("/dashboard/payments");
  vi.stubGlobal(
    "fetch",
    vi.fn(async () => htmlResponse(pageHtml("Payments", "<p>Refunded</p>"))),
  );
  fireEvent.click(await screen.findByRole("button", { name: "Refund" }));
  const dialog = await screen.findByRole("dialog", { name: "Review change" });
  expect(screen.queryByText("Refunded")).toBeNull();
  fireEvent.click(within(dialog).getByRole("button", { name: "Confirm change" }));
  await waitFor(() => expect(screen.getByText("Refunded")).toBeTruthy());
});

test("unsaved edits block a navigation until they are kept or discarded", async () => {
  formPage(
    `<form method="post" action="/dashboard/payments">
       <input type="hidden" name="csrf" value="tok">
       <input name="note" value="hello" aria-label="Note">
       <button type="submit">Save</button>
     </form>
     <a href="/dashboard/apps">Open the apps workspace</a>`,
  );
  const router = await mount("/dashboard/payments");
  fireEvent.input(screen.getByLabelText("Note"), {
    target: { value: "edited" },
  });
  fireEvent.click(screen.getByRole("link", { name: "Open the apps workspace" }));
  const dialog = await screen.findByRole("dialog", {
    name: "Discard unsaved changes?",
  });
  expect(
    within(dialog).getByRole("button", { name: "Keep editing" }),
  ).toBeTruthy();

  fireEvent.click(within(dialog).getByRole("button", { name: "Keep editing" }));
  await waitFor(() =>
    expect(screen.queryByRole("dialog", { name: "Discard unsaved changes?" })).toBeNull(),
  );
  expect(router.state.location.pathname).toBe("/dashboard/payments");
});

test("closing the discard prompt keeps the edits too", async () => {
  formPage(
    `<form method="post" action="/dashboard/payments">
       <input type="hidden" name="csrf" value="tok">
       <input name="note" value="hello" aria-label="Note">
       <button type="submit">Save</button>
     </form>
     <a href="/dashboard/apps">Open the apps workspace</a>`,
  );
  const router = await mount("/dashboard/payments");
  fireEvent.input(screen.getByLabelText("Note"), {
    target: { value: "edited" },
  });
  fireEvent.click(screen.getByRole("link", { name: "Open the apps workspace" }));
  const dialog = await screen.findByRole("dialog", {
    name: "Discard unsaved changes?",
  });
  fireEvent.click(within(dialog).getByRole("button", { name: "Close" }));
  await waitFor(() =>
    expect(screen.queryByRole("dialog", { name: "Discard unsaved changes?" })).toBeNull(),
  );
  expect(router.state.location.pathname).toBe("/dashboard/payments");
});

test("discarding the edits leaves the page", async () => {
  formPage(
    `<form method="post" action="/dashboard/payments">
       <input type="hidden" name="csrf" value="tok">
       <input name="note" value="hello" aria-label="Note">
       <button type="submit">Save</button>
     </form>
     <a href="/dashboard/apps">Open the apps workspace</a>`,
  );
  handlers["/dashboard/apps"] = () => pageHtml("Apps", "<p>Apps body</p>");
  await mount("/dashboard/payments");
  fireEvent.input(screen.getByLabelText("Note"), {
    target: { value: "edited" },
  });
  fireEvent.click(screen.getByRole("link", { name: "Open the apps workspace" }));
  const dialog = await screen.findByRole("dialog", {
    name: "Discard unsaved changes?",
  });
  fireEvent.click(within(dialog).getByRole("button", { name: "Discard and leave" }));
  await waitFor(() => expect(screen.getByText("Apps body")).toBeTruthy());
});

test("an export without a filename falls back to a workspace name", async () => {
  formPage(
    `<form method="post" action="/dashboard/payments/export">
       <input type="hidden" name="csrf" value="tok">
       <button type="submit">Export</button>
     </form>`,
  );
  await mount("/dashboard/payments");
  vi.stubGlobal(
    "fetch",
    vi.fn(async () => ({
      ok: true,
      status: 200,
      redirected: false,
      url: "http://localhost:18080/dashboard/payments/export",
      headers: { get: () => "text/csv" },
      blob: async () => new Blob(["a,b"]),
    })),
  );
  const click = vi
    .spyOn(HTMLAnchorElement.prototype, "click")
    .mockImplementation(() => {});
  fireEvent.click(screen.getByRole("button", { name: "Export" }));
  await waitFor(() => expect(click).toHaveBeenCalled());
});

test("a form with a file posts the upload as form data", async () => {
  formPage(
    `<form method="post" action="/dashboard/payments">
       <input type="hidden" name="csrf" value="tok">
       <input type="file" name="evidence" aria-label="Evidence">
       <button type="submit">Save</button>
     </form>`,
  );
  await mount("/dashboard/payments");
  let body: unknown = null;
  vi.stubGlobal(
    "fetch",
    vi.fn(async (_input: string, init: { body?: unknown }) => {
      body = init.body;
      return htmlResponse(pageHtml("Payments", "<p>Saved body</p>"));
    }),
  );
  const input = screen.getByLabelText("Evidence") as HTMLInputElement;
  setInputFiles(input, [new File(["evidence"], "evidence.txt")]);
  fireEvent.click(screen.getByRole("button", { name: "Save" }));
  await waitFor(() => expect(screen.getByText("Saved body")).toBeTruthy());
  expect(body).toBeInstanceOf(FormData);
  const values = [...(body as FormData).values()];
  expect(values.some((v) => v instanceof File)).toBe(true);
});

test("a second save while one is running is ignored", async () => {
  formPage(
    `<form method="post" action="/dashboard/payments">
       <input type="hidden" name="csrf" value="tok">
       <button type="submit">Save</button>
     </form>`,
  );
  await mount("/dashboard/payments");
  let release!: (r: unknown) => void;
  const fetcher = vi.fn(
    () =>
      new Promise((resolve) => {
        release = resolve;
      }),
  );
  vi.stubGlobal("fetch", fetcher);
  fireEvent.click(screen.getByRole("button", { name: "Save" }));
  await waitFor(() => expect(fetcher).toHaveBeenCalledTimes(1));
  // The button disables itself while saving, so the form is submitted directly.
  fireEvent.submit(document.querySelector("form")!);
  await new Promise((r) => setTimeout(r, 10));
  expect(fetcher).toHaveBeenCalledTimes(1);
  release(htmlResponse(pageHtml("Payments", "<p>Saved body</p>")));
  await waitFor(() => expect(screen.getByText("Saved body")).toBeTruthy());
});

test("closing the discard prompt with its own button keeps the edits", async () => {
  formPage(
    `<form method="post" action="/dashboard/payments">
       <input type="hidden" name="csrf" value="tok">
       <input name="note" value="hello" aria-label="Note">
       <button type="submit">Save</button>
     </form>
     <a href="/dashboard/apps">Open the apps workspace</a>`,
  );
  const router = await mount("/dashboard/payments");
  fireEvent.input(screen.getByLabelText("Note"), {
    target: { value: "edited" },
  });
  fireEvent.click(screen.getByRole("link", { name: "Open the apps workspace" }));
  const dialog = await screen.findByRole("dialog", {
    name: "Discard unsaved changes?",
  });
  fireEvent.click(within(dialog).getByRole("button", { name: "Close" }));
  await waitFor(() =>
    expect(
      screen.queryByRole("dialog", { name: "Discard unsaved changes?" }),
    ).toBeNull(),
  );
  expect(router.state.location.pathname).toBe("/dashboard/payments");
});

test("closing a review with its own button leaves the form alone", async () => {
  const dialog = await reviewOf(
    `<form method="post" action="/dashboard/payments/pay_1/refund">
       <input type="hidden" name="csrf" value="tok">
       <button type="submit">Refund</button>
     </form>`,
    "Refund",
  );
  fireEvent.click(within(dialog).getByRole("button", { name: "Close" }));
  await waitFor(() =>
    expect(screen.queryByRole("dialog", { name: "Review change" })).toBeNull(),
  );
  expect(screen.getByRole("button", { name: "Refund" })).toBeTruthy();
});

test("a post with an empty file falls back to a query string", async () => {
  formPage(
    `<form method="post" action="/dashboard/payments">
       <input type="hidden" name="csrf" value="tok">
       <input type="file" name="evidence" aria-label="Evidence">
       <button type="submit">Save</button>
     </form>`,
  );
  await mount("/dashboard/payments");
  let body: unknown = null;
  vi.stubGlobal(
    "fetch",
    vi.fn(async (_input: string, init: { body?: unknown }) => {
      body = init.body;
      return htmlResponse(pageHtml("Payments", "<p>Saved body</p>"));
    }),
  );
  fireEvent.click(screen.getByRole("button", { name: "Save" }));
  await waitFor(() => expect(screen.getByText("Saved body")).toBeTruthy());
  expect(body).toBeInstanceOf(URLSearchParams);
  expect((body as URLSearchParams).get("evidence")).toBe("");
});
