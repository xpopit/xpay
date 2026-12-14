import { afterEach, expect, test, vi } from "vitest";
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import type { RefObject } from "react";
import {
  createMemoryHistory,
  createRootRoute,
  createRouter,
  RouterProvider,
} from "@tanstack/react-router";
import { SavedFiltersBar } from "./saved-filters-bar";

vi.mock("./runtime", () => ({
  useRuntime: () => ({
    page: { href: "/dashboard/payments", user: "u@example.com (admin)" },
  }),
}));

const KEY = "xpay-filters:u@example.com (admin):/dashboard/payments";
const storageDescriptor = Object.getOwnPropertyDescriptor(
  globalThis,
  "localStorage",
);

afterEach(() => {
  if (storageDescriptor)
    Object.defineProperty(globalThis, "localStorage", storageDescriptor);
  else delete (globalThis as unknown as Record<string, unknown>).localStorage;
  cleanup();
  vi.unstubAllGlobals();
});

function renderBar(form: RefObject<HTMLFormElement | null>) {
  const root = createRootRoute({
    component: () => <SavedFiltersBar form={form} />,
  });
  const router = createRouter({
    routeTree: root,
    history: createMemoryHistory({ initialEntries: ["/dashboard/payments"] }),
  });
  const view = render(<RouterProvider router={router} />);
  return { ...view, router };
}

const formRef = () => ({ current: null }) as RefObject<HTMLFormElement | null>;

test("storage that throws leaves the bar with nothing to show", async () => {
  Object.defineProperty(globalThis, "localStorage", {
    configurable: true,
    get() {
      throw new Error("storage blocked");
    },
  });
  renderBar(formRef());
  // The bar itself still renders its save button.
  expect(
    await screen.findByRole("button", { name: "Save filter" }),
  ).toBeTruthy();
  expect(screen.queryByRole("group")).toBeNull();
});

test("a chip with no query navigates to the page itself", async () => {
  localStorage.setItem(KEY, JSON.stringify([{ name: "Empty", query: "" }]));
  const { router } = renderBar(formRef());
  fireEvent.click(await screen.findByRole("button", { name: "Empty" }));
  await Promise.resolve();
  expect(router.state.location.pathname).toBe("/dashboard/payments");
  expect(router.state.location.searchStr).toBe("");
});

test("the naming box closes on Escape and stays on other keys", async () => {
  renderBar(formRef());
  fireEvent.click(await screen.findByRole("button", { name: "Save filter" }));
  const input = screen.getByLabelText("Filter name");
  fireEvent.keyDown(input, { key: "a" });
  expect(screen.getByLabelText("Filter name")).toBeTruthy();
  fireEvent.keyDown(screen.getByLabelText("Filter name"), { key: "Escape" });
  expect(screen.queryByLabelText("Filter name")).toBeNull();
});

test("saving without a form behind the bar keeps the empty query", async () => {
  localStorage.setItem(KEY, JSON.stringify([]));
  renderBar(formRef());
  fireEvent.click(await screen.findByRole("button", { name: "Save filter" }));
  fireEvent.change(screen.getByLabelText("Filter name"), {
    target: { value: "Orphan" },
  });
  fireEvent.click(screen.getByRole("button", { name: "Save" }));
  expect(screen.queryByRole("button", { name: "Orphan" })).toBeNull();
  expect(localStorage.getItem(KEY)).toBe("[]");
});

test("Enter in the naming box saves the filter", async () => {
  localStorage.setItem(KEY, JSON.stringify([]));
  const shared: RefObject<HTMLFormElement | null> = { current: null };
  const root = createRootRoute({
    component: () => (
      <>
        <form
          action="/dashboard/payments"
          method="get"
          ref={(el) => {
            shared.current = el;
          }}
        >
          <input name="q" defaultValue="alice" aria-label="Query" />
        </form>
        <SavedFiltersBar form={shared} />
      </>
    ),
  });
  const router = createRouter({
    routeTree: root,
    history: createMemoryHistory({ initialEntries: ["/dashboard/payments"] }),
  });
  render(<RouterProvider router={router} />);
  fireEvent.click(await screen.findByRole("button", { name: "Save filter" }));
  fireEvent.input(screen.getByLabelText("Filter name"), {
    target: { value: "Typed" },
  });
  fireEvent.keyDown(screen.getByLabelText("Filter name"), { key: "Enter" });
  expect(screen.queryByLabelText("Filter name")).toBeNull();
  expect(JSON.parse(localStorage.getItem(KEY)!)).toEqual([
    { name: "Typed", query: "q=alice" },
  ]);
});
