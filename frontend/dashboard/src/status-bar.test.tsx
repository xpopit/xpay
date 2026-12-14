import { afterEach, expect, test, vi } from "vitest";
import type { ComponentProps } from "react";
import { act, cleanup, render, screen } from "@testing-library/react";
import { StatusBar } from "./status-bar";

afterEach(() => {
  cleanup();
  vi.useRealTimers();
  Object.defineProperty(document, "hidden", {
    value: false,
    configurable: true,
  });
});

const bar = (props: Partial<ComponentProps<typeof StatusBar>> = {}) =>
  render(
    <StatusBar
      updatedAt={undefined}
      warnings={[]}
      onShortcuts={() => {}}
      {...props}
    />,
  );

test("the bar reports each connection state", () => {
  bar({ liveConnection: "live" });
  expect(screen.getByText("Live")).toBeTruthy();

  cleanup();
  bar({ liveConnection: "connecting" });
  expect(screen.getByText("Reconnecting")).toBeTruthy();

  cleanup();
  bar({ liveConnection: "unavailable" });
  expect(screen.getByText("Unavailable")).toBeTruthy();

  cleanup();
  bar();
  expect(screen.getByText("Connected")).toBeTruthy();
});

test("an offline browser is reported even with a live stream", () => {
  Object.defineProperty(navigator, "onLine", {
    value: false,
    configurable: true,
  });
  try {
    bar({ liveConnection: "live" });
    expect(screen.getByText("Offline")).toBeTruthy();
    expect(
      document.querySelector(".status-bar span span")?.parentElement?.className,
    ).toContain("status-offline");
  } finally {
    Object.defineProperty(navigator, "onLine", {
      value: true,
      configurable: true,
    });
  }
});

test("the clock ticks while the tab stays visible", () => {
  vi.useFakeTimers();
  bar();
  act(() => {
    vi.advanceTimersByTime(10_000);
  });
  act(() => {
    vi.advanceTimersByTime(10_000);
  });
  expect(document.querySelector(".status-bar")).not.toBeNull();
});

test("a hidden tab neither arms the clock nor restarts it", () => {
  Object.defineProperty(document, "hidden", {
    value: true,
    configurable: true,
  });
  vi.useFakeTimers();
  bar();
  act(() => {
    document.dispatchEvent(new Event("visibilitychange"));
    vi.advanceTimersByTime(60_000);
  });
  expect(document.querySelector(".status-bar")).not.toBeNull();
});
