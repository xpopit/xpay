import { describe, expect, test } from "vitest";
import { textOf, type ViewNode } from "./adapter";
import { extractToolbar, overflowEdges } from "./toolbar";

const t = (text: string): ViewNode => ({
  tag: "#text",
  attrs: {},
  children: [],
  text,
});
const el = (
  tag: string,
  attrs: Record<string, string> = {},
  ...children: (ViewNode | string)[]
): ViewNode => ({
  tag,
  attrs,
  children: children.map((c) => (typeof c === "string" ? t(c) : c)),
});
const a = (href: string, label: string, cls = "") =>
  el("a", cls ? { href, class: cls } : { href }, label);
const mode = el("span", { class: "mode mode-live" }, "live");
const h1 = (...kids: (ViewNode | string)[]) => el("h1", {}, ...kids);
const filters = el(
  "form",
  { class: "filters", method: "get", action: "/dashboard/payments" },
  el(
    "select",
    { name: "status" },
    el("option", { value: "" }, "Any status"),
    el("option", { value: "succeeded", selected: "" }, "succeeded"),
    el("option", { value: "failed" }, "failed"),
  ),
);

describe("extractToolbar", () => {
  test("title drops the mode span but keeps status pills and muted small text", () => {
    const status = el("span", { class: "status status-paid" }, "paid");
    const r = extractToolbar([
      h1("pay_1 ", status, " ", mode, el("small", { class: "muted" }, "x")),
    ])!;
    const tags = r.toolbar.title.map((n) => n.tag);
    expect(tags).toContain("span");
    expect(r.toolbar.title.find((n) => n.tag === "span")).toBe(status);
    expect(r.toolbar.title.some((n) => n.attrs.class?.includes("mode"))).toBe(
      false,
    );
    expect(r.toolbar.title.map(textOf).join("").trim()).toContain("pay_1");
    expect(r.rest).toEqual([]);
  });

  test("the first p.muted right after the title becomes the description", () => {
    const desc = el("p", { class: "muted" }, "Track each payment.");
    const other = el("p", {}, "Body");
    const r = extractToolbar([h1("Payments ", mode), desc, other])!;
    expect(r.toolbar.description).toBe("Track each payment.");
    expect(r.rest).toEqual([other]);
  });

  test("a muted paragraph that is not directly after the title stays content", () => {
    const body = el("section", {});
    const muted = el("p", { class: "muted" }, "later");
    const r = extractToolbar([h1("Apps"), body, muted])!;
    expect(r.toolbar.description).toBeNull();
    expect(r.rest).toEqual([body, muted]);
  });

  test("actions come from nav.overview-actions and a.btn after the title", () => {
    const view = a("/dashboard/payments", "View payments", "btn");
    const manage = a("/dashboard/providers", "Manage");
    const nav = el("nav", { class: "overview-actions" }, view, manage);
    const r = extractToolbar([
      h1("Overview"),
      el("p", { class: "muted" }, "d"),
      nav,
      el("section", {}),
    ])!;
    expect(r.toolbar.actions).toEqual([view, manage]);
    expect(r.rest).toHaveLength(1);

    const solo = a("/dashboard/links/new", "New link", "btn");
    const r2 = extractToolbar([
      h1("Links"),
      el("p", {}, solo),
      el("table", {}),
    ])!;
    expect(r2.toolbar.actions).toEqual([solo]);
    expect(r2.rest).toHaveLength(1);
  });

  test("a lone link in a paragraph after the title is a secondary action", () => {
    const logs = a("/dashboard/logs?payment_id=pay_1", "Logs for this payment");
    const r = extractToolbar([
      h1("pay_1"),
      el("p", {}, logs),
      el("p", { class: "notice" }, "Saved"),
      el("p", {}, a("/x", "later link")),
    ])!;
    expect(r.toolbar.actions).toEqual([logs]);
    expect(r.rest).toHaveLength(2);
    // A paragraph with prose around its link stays content.
    const prose = el("p", {}, "See ", a("/x", "docs"), " for more");
    expect(extractToolbar([h1("X"), prose])!.rest).toEqual([prose]);
  });

  test("a leading back link becomes the back button", () => {
    const r = extractToolbar([
      el("p", {}, a("/dashboard/payments", "← Payments")),
      h1("pay_1"),
      el("dl", {}),
    ])!;
    expect(r.toolbar.back).toEqual({
      href: "/dashboard/payments",
      label: "Payments",
    });
    expect(r.rest).toHaveLength(1);
  });

  test("a GET filter form with a status select supplies the chips", () => {
    const r = extractToolbar([h1("Payments", mode), filters, el("table", {})])!;
    expect(r.toolbar.statuses).toEqual({
      options: [
        { value: "", label: "All", selected: false },
        { value: "succeeded", label: "succeeded", selected: true },
        { value: "failed", label: "failed", selected: false },
      ],
    });
    // The form itself stays in the page.
    expect(r.rest[0].tag).toBe("form");
  });

  test("the form's status select is replaced by a hidden input with the current value", () => {
    const r = extractToolbar([h1("Payments"), filters])!;
    const form = r.rest[0];
    const selects = (n: ViewNode): ViewNode[] =>
      (n.tag === "select" ? [n] : []).concat(n.children.flatMap(selects));
    expect(selects(form)).toEqual([]);
    const hidden = form.children.find(
      (c) => c.tag === "input" && c.attrs.name === "status",
    )!;
    expect(hidden.attrs).toMatchObject({ type: "hidden", value: "succeeded" });
    // With no status chosen nothing is submitted for it.
    const none = el(
      "form",
      { class: "filters", method: "get" },
      el(
        "select",
        { name: "status" },
        el("option", { value: "" }, "Any"),
        el("option", { value: "x" }, "x"),
      ),
    );
    const r2 = extractToolbar([h1("P"), none])!;
    expect(r2.rest[0].children).toEqual([]);
    // Other controls are untouched.
    const withSearch = el(
      "form",
      { class: "filters", method: "get" },
      filters.children[0],
      el("input", { name: "q" }),
    );
    expect(
      extractToolbar([h1("P"), withSearch])!.rest[0].children.some(
        (c) => c.attrs.name === "q",
      ),
    ).toBe(true);
  });

  test("the form's tag select supplies tag chips, without an All, and leaves the form", () => {
    const tagged = el(
      "form",
      { class: "filters", method: "get" },
      filters.children[0],
      el(
        "select",
        { name: "tag" },
        el("option", { value: "" }, "Any tag"),
        el("option", { value: "fraud", selected: "" }, "Fraud"),
        el("option", { value: "risk_blocked" }, "Blocked before charge"),
      ),
    );
    const r = extractToolbar([h1("Payments"), tagged])!;
    expect(r.toolbar.tags).toEqual({
      options: [
        { value: "fraud", label: "Fraud", selected: true },
        {
          value: "risk_blocked",
          label: "Blocked before charge",
          selected: false,
        },
      ],
    });
    const form = r.rest[0];
    expect(form.children.filter((c) => c.tag === "select")).toEqual([]);
    expect(form.children.map((c) => [c.attrs.name, c.attrs.value])).toEqual([
      ["status", "succeeded"],
      ["tag", "fraud"],
    ]);
    expect(extractToolbar([h1("Payments"), filters])!.toolbar.tags).toBeNull();
  });

  test("no chips for POST forms or forms without a status select", () => {
    const post = el(
      "form",
      { class: "filters", method: "post" },
      filters.children[0],
    );
    expect(extractToolbar([h1("X"), post])!.toolbar.statuses).toBeNull();
    const plain = el(
      "form",
      { class: "filters", method: "get" },
      el("input", { name: "q" }),
    );
    expect(extractToolbar([h1("X"), plain])!.toolbar.statuses).toBeNull();
  });

  test("blank text nodes between parts are ignored", () => {
    const r = extractToolbar([
      t("\n"),
      h1("Alerts"),
      t("\n"),
      el("p", { class: "muted" }, "d"),
      t("\n"),
      el("section", {}),
    ])!;
    expect(r.toolbar.description).toBe("d");
    expect(r.rest.filter((n) => n.tag !== "#text")).toHaveLength(1);
  });

  test("pages that do not start with a title get no toolbar", () => {
    expect(
      extractToolbar([el("p", { class: "notice" }, "hi"), h1("X")]),
    ).toBeNull();
    expect(extractToolbar([])).toBeNull();
  });
});

describe("overflowEdges", () => {
  test("nothing hidden when everything fits", () => {
    expect(overflowEdges(0, 300, 300)).toEqual({ start: false, end: false });
  });
  test("more to the right at the start", () => {
    expect(overflowEdges(0, 600, 300)).toEqual({ start: false, end: true });
  });
  test("both sides in the middle", () => {
    expect(overflowEdges(120, 600, 300)).toEqual({ start: true, end: true });
  });
  test("only the left at the end, allowing for sub-pixel rounding", () => {
    expect(overflowEdges(299.5, 600, 300)).toEqual({ start: true, end: false });
  });
});

describe("defensive branches", () => {
  const bare: ViewNode = { tag: "#text", attrs: {}, children: [] };

  test("a blank child that carries no text is dropped from the list", () => {
    const r = extractToolbar([bare, h1("Payments")])!;
    expect(r.toolbar.title.map(textOf).join("")).toContain("Payments");
    expect(r.rest).toEqual([]);
  });

  test("a back link with no href still leads the title", () => {
    const r = extractToolbar([
      el("p", {}, el("a", {}, "← Payments")),
      h1("pay_1"),
    ])!;
    expect(r.toolbar.back).toEqual({ href: "", label: "Payments" });
  });

  test("a filter form without a method attribute is still a GET form", () => {
    const form = el(
      "form",
      { class: "filters" },
      el(
        "select",
        { name: "status" },
        el("option", { value: "" }, "Any status"),
        el("option", { selected: "" }, "succeeded"),
      ),
    );
    const r = extractToolbar([h1("Payments"), form])!;
    expect(r.toolbar.statuses?.options).toEqual([
      { value: "", label: "All", selected: false },
      { value: "succeeded", label: "succeeded", selected: true },
    ]);
    const hidden = r.rest[0].children.find(
      (c) => c.tag === "input" && c.attrs.name === "status",
    );
    expect(hidden?.attrs.value).toBe("succeeded");
  });

  test("a title ending in a text child without content keeps its place", () => {
    const r = extractToolbar([h1("Payments", bare)])!;
    expect(r.toolbar.title.map(textOf).join("")).toContain("Payments");
  });

  test("actions may come from buttons inside the overview nav", () => {
    const save = el("button", {}, "Save");
    const nav = el("nav", { class: "overview-actions" }, save);
    const r = extractToolbar([h1("Overview"), nav, el("section", {})])!;
    expect(r.toolbar.actions).toEqual([save]);
  });

  test("tag chips alone still clear the form's tag select", () => {
    const form = el(
      "form",
      { class: "filters", method: "get" },
      el(
        "select",
        { name: "tag" },
        el("option", { value: "" }, "Any tag"),
        el("option", { value: "fraud" }, "Fraud"),
      ),
    );
    const r = extractToolbar([h1("Payments"), form])!;
    expect(r.toolbar.statuses).toBeNull();
    expect(r.toolbar.tags?.options).toEqual([
      { value: "fraud", label: "Fraud", selected: false },
    ]);
    const selects = (n: ViewNode): ViewNode[] =>
      (n.tag === "select" ? [n] : []).concat(n.children.flatMap(selects));
    expect(selects(r.rest[0])).toEqual([]);
  });
});

describe("title trimming", () => {
  test("leading blank text before the title is dropped", () => {
    const r = extractToolbar([
      el(
        "h1",
        {},
        t(" "),
        el("span", { class: "status status-paid" }, "paid"),
      ),
    ])!;
    expect(r.toolbar.title.map(textOf).join("")).toBe("paid");
    expect(r.toolbar.title[0].tag).toBe("span");
  });

  test("a title that is only whitespace leaves no title at all", () => {
    const r = extractToolbar([el("h1", {}, t(" "))]);
    expect(r?.toolbar.title).toEqual([]);
  });
});
