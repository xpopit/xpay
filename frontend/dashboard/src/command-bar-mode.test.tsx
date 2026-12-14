import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { act, cleanup, fireEvent, screen, waitFor } from "@testing-library/react";
import { handlers, mount, resetHost } from "./host.test.helpers";

beforeEach(resetHost);
afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

const key = (init: KeyboardEventInit & { target?: Element }) =>
  fireEvent.keyDown(init.target ?? document.body, init);
const box = () => screen.findByRole("combobox");
const optionNames = () =>
  screen.getAllByRole("option").map((o) => o.textContent ?? "");

test("a remembered mode action is offered again on a page with no mode form", async () => {
  // The mode form is gone from this page's markup, so `mode` is null, but the
  // action is still in the recent list the bar reads.
  localStorage.setItem(
    "xpay-recent:u@example.com (admin)",
    JSON.stringify([
      { id: "action:mode", label: "Switch to test", action: "switch-mode" },
    ]),
  );
  handlers["/dashboard/payments"] = () =>
    `<html><head><title>Payments - xPay</title></head><body><div id="xpay-server-page"><header class="dash-head"><span class="muted">u@example.com (admin)</span></header><nav class="dash-nav"><a href="/dashboard/payments" aria-current="page">Payments</a></nav><section class="dash-main"><h1>Payments</h1><p>Body</p></section></div></body></html>`;
  await mount("/dashboard/payments");
  key({ code: "KeyK", key: "k", ctrlKey: true });
  const field = await box();
  fireEvent.input(field, { target: { value: "Switch" } });
  await waitFor(() =>
    expect(optionNames().some((n) => n === "Switch to test")).toBe(true),
  );
  key({ code: "Enter", key: "Enter", target: field });
  await waitFor(() => expect(screen.queryByRole("combobox")).toBeNull());
});
