import { afterAll, expect, test, vi } from "vitest";
import { Window } from "happy-dom";
import {
  SessionRedirect,
  fetchDashboard,
  parseDashboard,
  parseServerHTML,
  preservePostedValues,
  withCellLabels,
  type ViewNode,
} from "./adapter";

const win = new Window({ url: "http://localhost:18080/dashboard/overview" });
Object.assign(globalThis, {
  Node: win.Node,
  Element: win.Element,
  DOMParser: win.DOMParser,
  location: win.location,
});
afterAll(() => win.happyDOM.abort());

const parse = (html: string, href = "/dashboard/overview") =>
  parseDashboard(
    new win.DOMParser().parseFromString(html, "text/html") as unknown as Document,
    href,
  );

const page = (body: string) =>
  `<title>Settings - xPay</title><div id="xpay-server-page"><header class="dash-head"><span class="muted">a@example.com (admin)</span></header><nav class="dash-nav"><a href="/dashboard/settings">Settings</a></nav><section class="dash-main">${body}</section></div>`;

test("an empty text node in the server page keeps an empty string", () => {
  const doc = new win.DOMParser().parseFromString(
    page(""),
    "text/html",
  ) as unknown as Document;
  doc.querySelector(".dash-main")!.appendChild(doc.createTextNode(""));
  const p = parseDashboard(doc, "/dashboard/overview");
  expect(p.content.some((n) => n.tag === "#text" && n.text === "")).toBe(true);
});

test("date inputs are labelled from their attribute, their name or a fallback", () => {
  const labelled = (input: string) =>
    parse(page(`<label>When ${input}</label>`))
      .content[0].children.find((n) => n.tag === "input")!;
  const plain = (input: string) =>
    parse(page(input)).content[0].attrs["data-date-label"];

  expect(plain('<input type="date" name="due">')).toBe("due");
  expect(plain('<input type="date" aria-label="Due date">')).toBe("Due date");
  expect(plain('<input type="date">')).toBe("Date");
  // A labelled date field already has a name, so the adapter leaves it alone.
  expect(
    labelled('<input type="date" name="due">').attrs["data-date-label"],
  ).toBeUndefined();
});

test("unlabelled controls fall back to their placeholder or a generic name", () => {
  const first = (input: string) => parse(page(input)).content[0].attrs;
  expect(first('<input placeholder="Search payments">')["aria-label"]).toBe(
    "Search payments",
  );
  expect(first("<input>")["aria-label"]).toBe("Form value");
  expect(first('<input name="retry_after">')["aria-label"]).toBe("Retry after");
  expect(first('<input name="file_1">')["aria-label"]).toBe("Evidence file 1");
});

test("a server page without a workspace is rejected", () => {
  expect(() =>
    parseDashboard(
      new win.DOMParser().parseFromString(
        "<html><body><p>login</p></body></html>",
        "text/html",
      ) as unknown as Document,
      "/dashboard/overview",
    ),
  ).toThrow(/xPay workspace/);
});

const htmlResponse = (
  overrides: {
    contentType?: string | null;
    redirected?: boolean;
    url?: string;
    body?: string;
  } = {},
) => {
  const {
    contentType = "text/html; charset=utf-8",
    redirected = false,
    url = "http://localhost:18080/dashboard/overview",
    body = page("<p>body</p>"),
  } = overrides;
  return {
    ok: true,
    status: 200,
    redirected,
    url,
    headers: {
      get: (name: string) =>
        name.toLowerCase() === "content-type" ? contentType : null,
    },
    text: async () => body,
  };
};

test("a response that is not HTML is reported instead of parsed", async () => {
  vi.stubGlobal(
    "fetch",
    vi.fn(async () => htmlResponse({ contentType: "application/json" })),
  );
  await expect(fetchDashboard("/dashboard/overview")).rejects.toThrow(
    /workspace returned 200/,
  );
  vi.unstubAllGlobals();
});

test("a response with no content type at all is reported too", async () => {
  vi.stubGlobal(
    "fetch",
    vi.fn(async () => htmlResponse({ contentType: null })),
  );
  await expect(fetchDashboard("/dashboard/overview")).rejects.toThrow(
    /workspace returned 200/,
  );
  vi.unstubAllGlobals();
});

test("an expired session redirect is raised for another page", async () => {
  const assign = vi.fn();
  Object.defineProperty(win.location, "assign", {
    value: assign,
    configurable: true,
    writable: true,
  });
  vi.stubGlobal(
    "fetch",
    vi.fn(async () =>
      htmlResponse({
        redirected: true,
        url: "http://localhost:18080/dashboard/login",
      }),
    ),
  );
  await expect(fetchDashboard("/dashboard/overview")).rejects.toThrow(
    SessionRedirect,
  );
  expect(assign).toHaveBeenCalledWith("http://localhost:18080/dashboard/login");
  vi.unstubAllGlobals();
});

test("a redirect away from the login page itself is left alone", async () => {
  const assign = vi.fn();
  Object.defineProperty(win.location, "assign", {
    value: assign,
    configurable: true,
    writable: true,
  });
  vi.stubGlobal(
    "fetch",
    vi.fn(async () =>
      htmlResponse({
        redirected: true,
        url: "http://localhost:18080/dashboard/login",
      }),
    ),
  );
  const p = await fetchDashboard("/dashboard/login");
  expect(p.href).toBe("/dashboard/login");
  expect(assign).not.toHaveBeenCalled();
  vi.unstubAllGlobals();
});

test("a redirect that did not land on the login page is ignored", async () => {
  const assign = vi.fn();
  Object.defineProperty(win.location, "assign", {
    value: assign,
    configurable: true,
    writable: true,
  });
  vi.stubGlobal(
    "fetch",
    vi.fn(async () =>
      htmlResponse({
        redirected: true,
        url: "http://localhost:18080/dashboard/apps",
      }),
    ),
  );
  const p = await fetchDashboard("/dashboard/overview");
  expect(p.href).toBe("/dashboard/apps");
  expect(assign).not.toHaveBeenCalled();
  vi.unstubAllGlobals();
});

test("cell labels skip rows whose children are not cells", () => {
  const text = (t: string): ViewNode => ({
    tag: "#text",
    attrs: {},
    children: [],
    text: t,
  });
  const table: ViewNode = {
    tag: "table",
    attrs: {},
    children: [
      {
        tag: "thead",
        attrs: {},
        children: [
          {
            tag: "tr",
            attrs: {},
            children: [{ tag: "th", attrs: {}, children: [text("Amount")] }],
          },
        ],
      },
      {
        tag: "tbody",
        attrs: {},
        children: [
          {
            tag: "tr",
            attrs: {},
            children: [
              text(" "),
              { tag: "td", attrs: {}, children: [text("10.00")] },
            ],
          },
        ],
      },
    ],
  };
  const labelled = withCellLabels(table);
  const row = labelled.children[1].children[0];
  expect(row.children[0]).toEqual(text(" "));
  expect(row.children[1].attrs["data-label"]).toBe("Amount");
});

const controlsForm = `
<form action="/save">
  <input type="checkbox" name="flags" value="yes">
  <input type="checkbox" name="flags2">
  <input type="checkbox" name="off" value="a">
  <select name="bucket">
    <option value="auto">auto</option>
    <option>week</option>
  </select>
  <textarea name="notes">old</textarea>
  <textarea name="notes">old</textarea>
  <input type="file" name="upload">
  <input name="dup">
  <input name="dup">
</form>
<form>
  <input name="bare">
</form>`;

test("posted values reach checkboxes, selects, textareas and plain inputs", () => {
  const p = parse(page(controlsForm), "/dashboard/settings");
  const data = new FormData();
  data.append("flags", "yes");
  data.append("flags2", "on");
  data.append("off", "b");
  data.append("bucket", "week");
  data.append("notes", "typed");
  data.append("upload", "evidence.txt");
  data.append("dup", "only-one");

  const out = preservePostedValues(p, "/save", data);
  const form = out.content.find(
    (n) => n.tag === "form" && n.attrs.action === "/save",
  )!;
  const find = (tag: string, name: string) =>
    form.children.find((n) => n.tag === tag && n.attrs.name === name)!;

  expect(find("input", "flags").attrs.checked).toBe("");
  expect(find("input", "flags2").attrs.checked).toBe("");
  expect(find("input", "off").attrs.checked).toBeUndefined();

  const options = find("select", "bucket").children.filter(
    (n) => n.tag === "option",
  );
  expect(options[0].attrs.selected).toBeUndefined();
  expect(options[1].attrs.selected).toBe("");

  const textareas = form.children.filter(
    (n) => n.tag === "textarea" && n.attrs.name === "notes",
  );
  expect(textareas[0].children[0].text).toBe("typed");
  expect(textareas[1].children[0].text).toBe("typed");

  expect(find("input", "upload").attrs.value).toBeUndefined();

  const dups = form.children.filter(
    (n) => n.tag === "input" && n.attrs.name === "dup",
  );
  expect(dups[0].attrs.value).toBe("only-one");
  expect(dups[1].attrs.value).toBe("only-one");
});

test("a form without an action is matched against the page address", () => {
  const p = parse(page(controlsForm), "/dashboard/settings");
  const data = new FormData();
  data.append("bare", "value");
  const out = preservePostedValues(p, p.href, data);
  const form = out.content.find(
    (n) => n.tag === "form" && !("action" in n.attrs),
  )!;
  expect(
    form.children.find((n) => n.tag === "input")!.attrs.value,
  ).toBe("value");
});

test("server html drops its style blocks before parsing", () => {
  const doc = parseServerHTML(
    '<html><head><style>b{color:red}</style></head><body><p>hi</p></body></html>',
  );
  expect(doc.querySelector("style")).toBeNull();
  expect(doc.body.textContent).toContain("hi");
});
