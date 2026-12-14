import { afterEach, describe, expect, test, vi } from "vitest";
import { cleanup, render, screen } from "@testing-library/react";
import { useRef } from "react";
import { shouldRefreshDashboardHref } from "./live-events";
import { keyLabel } from "./shortcuts";
import { startSigninWait } from "./signin-wait";
import { useTabs } from "./tabs-context";
import { leavesSection } from "./tabs";
import { scale } from "./revenue";
import { recordSplit } from "./section-tabs";
import { useEdgeFade } from "./use-edge-fade";
import type { ViewNode } from "./adapter";

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

const wait = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));

test("a dashboard root path carries no live section", () => {
  expect(shouldRefreshDashboardHref("/dashboard/")).toBe(false);
  expect(shouldRefreshDashboardHref("/dashboard")).toBe(false);
  expect(shouldRefreshDashboardHref("/dashboard/overview")).toBe(true);
  expect(shouldRefreshDashboardHref("/dashboard/settings")).toBe(false);
});

test("a code with no letter or digit keeps its own name", () => {
  expect(keyLabel("Enter")).toBe("Enter");
  expect(keyLabel("ArrowLeft")).toBe("ArrowLeft");
  expect(keyLabel("KeyA")).toBe("a");
  expect(keyLabel("Digit7")).toBe("7");
});

test("an answer that arrives after the wait stopped is ignored", async () => {
  let release!: (response: {
    ok: boolean;
    text: () => Promise<string>;
  }) => void;
  const fetcher = vi.fn(
    () =>
      new Promise<{ ok: boolean; text: () => Promise<string> }>((resolve) => {
        release = resolve;
      }),
  );
  const done = vi.fn();
  const stop = startSigninWait(
    "/dashboard/login/waiting",
    done,
    fetcher as unknown as typeof fetch,
    1,
  );
  // Let the first question go out, then stop before it comes back.
  await wait(10);
  stop();
  release({ ok: true, text: async () => "ready" });
  await wait(10);
  expect(fetcher).toHaveBeenCalled();
  expect(done).not.toHaveBeenCalled();
});

function TabsProbe() {
  useTabs();
  return null;
}

test("the tabs api is required wherever it is read", () => {
  expect(() => render(<TabsProbe />)).toThrow("Missing workspace tabs");
});

test("a link on the dashboard root is read as its own section", () => {
  expect(leavesSection("/dashboard", "/dashboard/overview", false)).toBe(false);
  expect(
    leavesSection("/dashboard/apps", "/dashboard/overview", false),
  ).toBe(false);
  expect(
    leavesSection("/dashboard/apps", "/dashboard/overview/pay_1", false),
  ).toBe(true);
});

describe("scale step", () => {
  const stepOf = (values: number[]) => {
    const s = scale(values, 200);
    const ticks = s.ticks;
    const steps = new Set(ticks.slice(1).map((t, i) => t - ticks[i]));
    return [...steps];
  };

  test("a span of four uses a step of one", () => {
    expect(stepOf([0, 4])).toContain(1);
  });

  test("a span of eight uses a step of two", () => {
    expect(stepOf([0, 8])).toContain(2);
  });

  test("a span of twenty uses a step of five", () => {
    expect(stepOf([0, 20])).toContain(5);
  });

  test("a span past fifty uses the coarsest step", () => {
    // The raw step is 60, so the ratio picks 10 and the decade makes it 100.
    expect(stepOf([0, 240])).toContain(100);
  });
});

const node = (
  tag: string,
  attrs: Record<string, string> = {},
): ViewNode => ({ tag, attrs, children: [] });

test("a nav without a class still counts for the tabs shortcut", () => {
  expect(
    recordSplit([node("nav"), node("nav", { class: "tabs" })]),
  ).toBeNull();
});

test("a section without a class still counts for the timeline shortcut", () => {
  expect(
    recordSplit([
      node("section"),
      node("section", { class: "payment-timeline" }),
    ]),
  ).toBeNull();
});

function FadeProbe() {
  const ref = useRef<HTMLDivElement>(null);
  useEdgeFade(ref, ".current", []);
  return (
    <div ref={ref} style={{ overflow: "auto" }}>
      <span className="current">item</span>
    </div>
  );
}

test("the edge fade degrades when the platform has no ResizeObserver", () => {
  vi.stubGlobal("ResizeObserver", undefined);
  render(<FadeProbe />);
  expect(screen.getByText("item")).toBeTruthy();
});
