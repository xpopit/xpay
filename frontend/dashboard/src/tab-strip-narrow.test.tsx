import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { act, cleanup, fireEvent, screen } from "@testing-library/react";
import { api, mount, resetHost } from "./host.test.helpers";

beforeEach(resetHost);
afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

test("a drag that ends after the strip goes compact still lands", async () => {
  const listeners = new Set<() => void>();
  let narrow = false;
  vi.stubGlobal("matchMedia", (query: string) => ({
    matches: narrow && query.includes("639"),
    media: query,
    addEventListener: (_: string, cb: () => void) => listeners.add(cb),
    removeEventListener: (_: string, cb: () => void) => listeners.delete(cb),
    addListener() {},
    removeListener() {},
  }));
  await mount();
  act(() => api.openHref("/dashboard/payments", "new"));
  await screen.findByText("Payments body");

  const tabs = screen.getAllByRole("tab");
  fireEvent.pointerDown(tabs[1], { clientX: 150, button: 0, pointerId: 11 });
  fireEvent.pointerMove(window, { clientX: 250, pointerId: 11 });
  // The window goes compact mid-drag, so the desktop strip (and its ref) is gone.
  narrow = true;
  act(() => {
    for (const notify of listeners) notify();
  });
  expect(screen.queryByRole("tablist")).toBeNull();
  fireEvent.pointerUp(window, { clientX: 999, pointerId: 11 });
  await act(async () => {});
  expect(api.state.tabs).toHaveLength(2);
});
