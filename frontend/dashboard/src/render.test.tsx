import { afterEach, beforeEach, expect, test, vi } from "vitest";
import {
  cleanup,
  fireEvent,
  render,
  screen,
  waitFor,
} from "@testing-library/react";
import type { ViewNode } from "./adapter";
import { RenderNode } from "./render";

// RenderNode reads the workspace runtime through context; the shell that
// normally provides it is out of scope here, so the module is replaced with a
// controllable stand-in.
const rt = vi.hoisted(() => {
  const state = {
    submit: undefined as
      | undefined
      | ((form: HTMLFormElement, button: HTMLButtonElement | null) => void),
    markDirty: undefined as
      | undefined
      | ((form: HTMLFormElement, dirty: boolean) => void),
    copy: undefined as undefined | ((value: string) => Promise<void>),
    focusSetting: undefined as string | undefined,
    pending: false,
    // Stable identities: the form's cleanup effect re-runs whenever these
    // change, which would cancel a pending auto search.
    submitFn: (
      form: HTMLFormElement,
      button: HTMLButtonElement | null,
    ) => state.submit?.(form, button),
    markDirtyFn: (form: HTMLFormElement, dirty: boolean) =>
      state.markDirty?.(form, dirty),
    copyFn: (value: string) => (state.copy ?? (async () => {}))(value),
  };
  return state;
});

vi.mock("./runtime", () => ({
  useRuntime: () => ({
    page: {
      href: "/dashboard/overview",
      user: "u@example.com (admin)",
      focusSetting: rt.focusSetting,
    },
    submit: rt.submitFn,
    pending: rt.pending,
    markDirty: rt.markDirtyFn,
    hasEdits: false,
    copy: rt.copyFn,
  }),
  WorkspaceLink: ({
    href = "",
    children,
    ...props
  }: React.AnchorHTMLAttributes<HTMLAnchorElement>) => (
    <a href={href} {...props}>
      {children}
    </a>
  ),
}));

const text = (t: string): ViewNode => ({
  tag: "#text",
  attrs: {},
  children: [],
  text: t,
});
const el = (
  tag: string,
  attrs: Record<string, string> = {},
  children: ViewNode[] = [],
): ViewNode => ({ tag, attrs, children });

beforeEach(() => {
  rt.submit = undefined;
  rt.markDirty = undefined;
  rt.copy = undefined;
  rt.focusSetting = undefined;
  rt.pending = false;
  document.body.innerHTML = "";
  history.replaceState(null, "", "/dashboard/overview");
});

afterEach(() => {
  cleanup();
  vi.useRealTimers();
});

const wait = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));

test("a filter form folds its fields, marks dirty state and submits an auto search", async () => {
  const submit = vi.fn();
  const markDirty = vi.fn();
  rt.submit = submit;
  rt.markDirty = markDirty;
  const form = el(
    "form",
    {
      class: "filters setting-form",
      action: "/dashboard/search",
      "data-auto-search": "true",
    },
    [
      el("input", { type: "search", name: "q", "aria-label": "Search" }),
      el("input", { name: "page", "aria-label": "Page" }),
      el("input", { type: "text", name: "tag", "aria-label": "Tag" }),
      el("input", { type: "hidden", name: "csrf" }),
    ],
  );
  render(<RenderNode node={form} />);

  const toggle = screen.getByRole("button", { name: "Filters" });
  expect(toggle.getAttribute("aria-expanded")).toBe("false");
  fireEvent.click(toggle);
  expect(
    screen
      .getByRole("button", { name: "Filters" })
      .getAttribute("aria-expanded"),
  ).toBe("true");

  fireEvent.input(screen.getByLabelText("Tag"), {
    target: { value: "changed" },
  });
  expect(screen.getByText("Unsaved change")).toBeTruthy();
  expect(markDirty).toHaveBeenCalled();

  const search = screen.getByRole("searchbox") as HTMLInputElement;
  fireEvent.input(search, { target: { value: "a" } });
  fireEvent.input(search, { target: { value: "ab" } });
  await wait(320);
  expect(submit).toHaveBeenCalledTimes(1);
  expect(submit.mock.calls[0][1]).toBeNull();
});

test("an auto search is skipped while the form sits in a hidden content pane", async () => {
  const submit = vi.fn();
  rt.submit = submit;
  const form = el(
    "form",
    {
      class: "filters",
      action: "/dashboard/search",
      "data-auto-search": "true",
    },
    [el("input", { type: "search", name: "q", "aria-label": "Search" })],
  );
  render(
    <div className="react-content" hidden>
      <RenderNode node={form} />
    </div>,
  );
  fireEvent.input(screen.getByRole("searchbox", { hidden: true }), {
    target: { value: "a" },
  });
  await wait(320);
  expect(submit).not.toHaveBeenCalled();
});

test("unmounting clears a pending auto search and releases the dirty marker", () => {
  const markDirty = vi.fn();
  rt.markDirty = markDirty;
  const form = el(
    "form",
    {
      class: "filters",
      action: "/dashboard/search",
      "data-auto-search": "true",
    },
    [el("input", { type: "search", name: "q", "aria-label": "Search" })],
  );
  const { unmount } = render(<RenderNode node={form} />);
  fireEvent.input(screen.getByRole("searchbox"), { target: { value: "a" } });
  unmount();
  expect(markDirty).toHaveBeenCalledWith(expect.anything(), false);
});

test("a re-render without a search field stops the restore effect early", async () => {
  const submit = vi.fn();
  rt.submit = submit;
  const form = (search: boolean) =>
    el(
      "form",
      {
        class: "filters",
        action: "/dashboard/search",
        "data-auto-search": "true",
      },
      search
        ? [
            el("input", { type: "search", name: "q", "aria-label": "Search" }),
            el("input", { name: "page", "aria-label": "Page" }),
          ]
        : [el("input", { name: "page", "aria-label": "Page" })],
    );
  const view = render(<RenderNode node={form(true)} />);
  fireEvent.input(screen.getByRole("searchbox"), { target: { value: "a" } });
  await wait(320);
  expect(submit).toHaveBeenCalledTimes(1);

  // The pane re-renders with a fresh node, which is when the restore effect
  // runs: there is no search field left, so it stops without focusing.
  view.rerender(<RenderNode node={form(false)} />);
  expect(submit).toHaveBeenCalledTimes(1);
  expect(screen.getByLabelText("Page")).toBeTruthy();
});

test("a search that lost focus to another field is not pulled back", async () => {
  const submit = vi.fn();
  rt.submit = submit;
  const form = (tag: string) =>
    el(
      "form",
      {
        class: "filters",
        action: "/dashboard/search",
        "data-auto-search": "true",
      },
      [
        el("input", { type: "search", name: "q", "aria-label": "Search" }),
        el("input", {
          name: "tag",
          "aria-label": "Tag",
          "data-node": tag,
        }),
      ],
    );
  const view = render(<RenderNode node={form("one")} />);
  const search = screen.getByRole("searchbox") as HTMLInputElement;
  const tag = screen.getByLabelText("Tag") as HTMLInputElement;
  tag.focus();
  fireEvent.input(search, { target: { value: "a" } });
  await wait(320);
  expect(submit).toHaveBeenCalledTimes(1);

  view.rerender(<RenderNode node={form("two")} />);
  expect(document.activeElement).toBe(tag);
});

test("blurring the search field marks the caret unrestorable", async () => {
  const submit = vi.fn();
  rt.submit = submit;
  const form = (tag: string) =>
    el(
      "form",
      {
        class: "filters",
        action: "/dashboard/search",
        "data-auto-search": "true",
      },
      [
        el("input", { type: "search", name: "q", "aria-label": "Search" }),
        el("input", {
          name: "tag",
          "aria-label": "Tag",
          "data-node": tag,
        }),
      ],
    );
  const view = render(<RenderNode node={form("one")} />);
  const search = screen.getByRole("searchbox") as HTMLInputElement;
  fireEvent.input(search, { target: { value: "a" } });
  await wait(320);
  expect(submit).toHaveBeenCalledTimes(1);

  // Blurring the search field with somewhere to go drops the restore flag.
  fireEvent.blur(search, { relatedTarget: screen.getByLabelText("Tag") });
  view.rerender(<RenderNode node={form("two")} />);
  expect(document.activeElement).not.toBe(search);
});

test("blurs that do not match the search field leave the restore flag alone", async () => {
  const submit = vi.fn();
  rt.submit = submit;
  const form = el(
    "form",
    {
      class: "filters",
      action: "/dashboard/search",
      "data-auto-search": "true",
    },
    [
      el("input", { type: "search", name: "q", "aria-label": "Search" }),
      el("input", { name: "tag", "aria-label": "Tag" }),
      el("textarea", { name: "notes", "aria-label": "Notes" }),
    ],
  );
  render(<RenderNode node={form} />);
  const search = screen.getByRole("searchbox") as HTMLInputElement;
  const tag = screen.getByLabelText("Tag");
  const notes = screen.getByLabelText("Notes");

  // No auto search in flight: the guard short-circuits before the field checks.
  fireEvent.blur(search, { relatedTarget: tag });
  // Auto search in flight, but the target is not an input at all.
  fireEvent.input(search, { target: { value: "a" } });
  await wait(320);
  fireEvent.blur(notes, { relatedTarget: tag });
  // An input, but not the search field.
  fireEvent.blur(tag, { relatedTarget: search });
  // The search field, but with nowhere to move to.
  fireEvent.blur(search);
  expect(submit).toHaveBeenCalledTimes(1);
});

test("submitting the form is reported to the runtime", () => {
  const submit = vi.fn();
  rt.submit = submit;
  const form = el("form", { action: "/dashboard/payments" }, [
    el("input", { name: "q", "aria-label": "Query" }),
  ]);
  render(<RenderNode node={form} />);
  const node = document.querySelector("form")!;
  fireEvent.submit(node);
  expect(submit).toHaveBeenCalledTimes(1);
  expect(submit.mock.calls[0][0]).toBe(node);
});

test("a settings policy table groups its rows into tabs", () => {
  rt.focusSetting = "setting-first";
  const table = el("table", { class: "settings" }, [
    el("thead", {}, [
      el("tr", {}, [
        el("th", {}, [text("Setting")]),
        el("th", {}, [text("Value")]),
      ]),
    ]),
    el("tbody", {}, [
      el("tr", { id: "setting-first", "data-setting-group": "Payments" }, [
        el("td", {}, [text("Retry")]),
      ]),
      el("tr", { "data-setting-group": "Security" }, [
        el("td", {}, [text("MFA")]),
      ]),
      el("tr", {}, [el("td", {}, [text("Ungrouped")])]),
    ]),
  ]);
  render(<RenderNode node={table} />);

  expect(
    screen.getAllByRole("tab").map((t) => t.textContent),
  ).toEqual(["Payments", "Security"]);
  expect(
    screen.getByRole("tab", { name: "Payments" }).getAttribute("aria-selected"),
  ).toBe("true");
  expect(screen.getByText("Retry")).toBeTruthy();
  // The ungrouped row belongs to every tab panel, so both copies are mounted.
  expect(screen.getAllByText("Ungrouped").length).toBeGreaterThan(0);

  const security = screen.getByRole("tab", { name: "Security" });
  fireEvent.mouseDown(security);
  fireEvent.click(security);
  expect(security.getAttribute("aria-selected")).toBe("true");
  expect(screen.getByText("MFA")).toBeTruthy();
});

test("the policy table follows a hash focus when nothing else names a row", () => {
  history.replaceState(null, "", "/dashboard/settings#setting-second");
  const table = el("table", { class: "settings" }, [
    el("thead", {}, [el("tr", {}, [el("th", {}, [text("Setting")])])]),
    el("tbody", {}, [
      el("tr", { id: "setting-first", "data-setting-group": "Payments" }, [
        el("td", {}, [text("Retry")]),
      ]),
      el("tr", { id: "setting-second", "data-setting-group": "Security" }, [
        el("td", {}, [text("MFA")]),
      ]),
    ]),
  ]);
  render(<RenderNode node={table} />);
  expect(
    screen.getByRole("tab", { name: "Security" }).getAttribute("aria-selected"),
  ).toBe("true");
});

test("the policy table falls back to its first group without a focus target", () => {
  const table = el("table", { class: "settings" }, [
    el("thead", {}, [el("tr", {}, [el("th", {}, [text("Setting")])])]),
    el("tbody", {}, [
      el("tr", { "data-setting-group": "Payments" }, [
        el("td", {}, [text("Retry")]),
      ]),
      el("tr", { "data-setting-group": "Security" }, [
        el("td", {}, [text("MFA")]),
      ]),
    ]),
  ]);
  render(<RenderNode node={table} />);
  expect(
    screen.getByRole("tab", { name: "Payments" }).getAttribute("aria-selected"),
  ).toBe("true");
});

test("controls cover checkbox defaults, file inputs and labelled dates", () => {
  render(
    <>
      <RenderNode
        node={el("input", { type: "checkbox", name: "keep", "aria-label": "Keep" })}
      />
      <RenderNode
        node={el("input", { type: "file", name: "upload", "aria-label": "Upload" })}
      />
      <RenderNode
        node={el("input", {
          type: "date",
          name: "from",
          "data-date-label": "From",
        })}
      />
      <RenderNode
        node={el("input", { type: "text", name: "plain", "aria-label": "Plain" })}
      />
    </>,
  );
  const keep = screen.getByLabelText("Keep") as HTMLInputElement;
  expect(keep.type).toBe("checkbox");
  expect(keep.value).toBe("on");
  expect((screen.getByLabelText("Upload") as HTMLInputElement).type).toBe(
    "file",
  );
  expect(screen.getByText("From")).toBeTruthy();
  expect(screen.getByLabelText("Plain")).toBeTruthy();
});

test("a textarea and its select siblings keep their submitted values", () => {
  render(
    <>
      <RenderNode node={el("textarea", {}, [text("hello")])} />
      <RenderNode
        node={el(
          "select",
          { name: "bucket", "aria-label": "Bucket" },
          [
            // A selected option with no value keeps its label as the value.
            el("option", { selected: "" }, [text("auto")]),
            el("option", { value: "day" }, [text("day")]),
          ],
        )}
      />
      <RenderNode
        node={el(
          "select",
          { name: "apps", "aria-label": "Apps", multiple: "" },
          [
            el("option", { value: "a" }, [text("A")]),
            el("option", { value: "b" }, [text("B")]),
          ],
        )}
      />
    </>,
  );
  const area = screen.getByRole("textbox") as HTMLTextAreaElement;
  expect(area.value).toBe("hello");
  expect((screen.getByLabelText("Bucket") as HTMLSelectElement).value).toBe(
    "auto",
  );
  expect(
    (screen.getByLabelText("Apps") as HTMLSelectElement).multiple,
  ).toBe(true);
});

test("buttons pick their variant, copy payload and risk-score styling", () => {
  const copy = vi.fn(async () => {});
  rt.copy = copy;
  document.body.insertAdjacentHTML(
    "beforeend",
    '<input id="secret" value="copied-value">',
  );
  render(
    <>
      <RenderNode node={el("button", { class: "linkbtn" }, [text("Link")])} />
      <RenderNode node={el("button", { class: "btn" }, [text("Plain")])} />
      <RenderNode node={el("button", {}, [text("Outline")])} />
      <RenderNode
        node={el("button", { "data-copy": "secret" }, [text("Copy")])}
      />
      <RenderNode
        node={el("button", { "data-copy": "missing" }, [text("Copy missing")])}
      />
      <RenderNode node={el("button", { class: "risk-score" }, [text("92")])} />
    </>,
  );
  expect(screen.getByRole("button", { name: "Link" })).toBeTruthy();
  expect(screen.getByRole("button", { name: "Plain" })).toBeTruthy();
  expect(screen.getByRole("button", { name: "Outline" })).toBeTruthy();
  fireEvent.click(screen.getByRole("button", { name: "Copy" }));
  fireEvent.click(screen.getByRole("button", { name: "Copy missing" }));
  expect(copy).toHaveBeenCalledWith("copied-value");
  expect(copy).toHaveBeenCalledWith("missing");
  expect(screen.getByRole("button", { name: "92" }).tagName).toBe("BUTTON");
});

test("status pills render plain words and richer markup differently", () => {
  render(
    <>
      <RenderNode node={el("span", { class: "status" }, [text("Paid")])} />
      <RenderNode
        node={el("span", { class: "status" }, [
          el("a", { href: "/dashboard/payments/pay_1" }, [text("2 attempts")]),
        ])}
      />
    </>,
  );
  expect(screen.getByText("Paid")).toBeTruthy();
  expect(screen.getByText("2 attempts")).toBeTruthy();
});

test("tables carry nav hints, plain tags render and dead tags are dropped", () => {
  render(
    <>
      <RenderNode
        node={el("table", { class: "operational" }, [
          el("thead", {}, [
            el("tr", {}, [
              el("th", {}, [text("Id")]),
              el("th", {}, [text("Amount")]),
            ]),
          ]),
          el("tbody", {}, [
            el("tr", {}, [
              el("td", {}, [
                el("a", { href: "/dashboard/payments/pay_1" }, [text("pay_1")]),
              ]),
              el("td", {}, [text("10.00")]),
            ]),
          ]),
        ])}
      />
      <RenderNode node={el("img", { src: "/logo.png", alt: "logo" })} />
      <RenderNode node={el("img", { src: "/logo.png" })} />
      <RenderNode node={el("br")} />
      <RenderNode node={el("hr")} />
      <RenderNode node={el("div", {}, [text("div")])} />
      <RenderNode node={el("script", {}, [text("nope")])} />
      <RenderNode node={el("style", {}, [text("nope")])} />
      <RenderNode node={el("iframe", {})} />
    </>,
  );
  expect(screen.getByRole("table").getAttribute("data-nav")).toBe("true");
  expect(screen.getByAltText("logo")).toBeTruthy();
  expect(document.querySelectorAll("img")).toHaveLength(2);
  expect(document.querySelectorAll("script, style, iframe")).toHaveLength(0);
  expect(screen.getByText("div")).toBeTruthy();
});

test("details disclosure opens for route results, explicit open and neither", () => {
  render(
    <>
      <RenderNode
        node={el("details", {}, [
          el("summary", {}, [text("Result")]),
          el("div", { class: "route-result" }, [text("hit")]),
        ])}
      />
      <RenderNode
        node={el("details", { open: "" }, [
          el("summary", {}, [text("Open")]),
        ])}
      />
      <RenderNode
        node={el("details", {}, [el("summary", {}, [text("Closed")])])}
      />
    </>,
  );
  const [first, second, third] = Array.from(
    document.querySelectorAll("details"),
  );
  expect(first.hasAttribute("open")).toBe(true);
  expect(second.hasAttribute("open")).toBe(true);
  expect(third.hasAttribute("open")).toBe(false);
});

test("a copy button inside a cell keeps the value it was given", () => {
  const copy = vi.fn(async () => {});
  rt.copy = copy;
  render(
    <RenderNode node={el("td", {}, [el("code", {}, [text("sk_live_x")])])} />,
  );
  fireEvent.click(screen.getByRole("button", { name: "Copy sk_live_x" }));
  expect(copy).toHaveBeenCalledWith("sk_live_x");
});

test("selecting a file changes the form fingerprint", () => {
  const markDirty = vi.fn();
  rt.markDirty = markDirty;
  const form = el("form", { action: "/dashboard/upload" }, [
    el("input", { type: "file", name: "upload", "aria-label": "Upload" }),
    el("input", { type: "text", name: "note", "aria-label": "Note" }),
  ]);
  render(<RenderNode node={form} />);
  const input = screen.getByLabelText("Upload") as HTMLInputElement;
  const file = new File(["evidence"], "evidence.txt", { type: "text/plain" });
  Object.defineProperty(input, "files", {
    value: [file],
    configurable: true,
  });
  fireEvent.input(input);
  expect(markDirty).toHaveBeenCalled();
});

test("the theme editor chunk loads even outside a workspace tab", async () => {
  render(<RenderNode node={el("div", { "data-theme-editor": "" })} />);
  await waitFor(() =>
    expect(document.querySelector(".theme-editor-tools")).not.toBeNull(),
  );
  // No [data-tab] ancestor here, so the tab watcher bails out immediately.
  expect(document.querySelector("[data-tab]")).toBeNull();
});
