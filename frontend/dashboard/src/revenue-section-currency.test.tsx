import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { cleanup, screen } from "@testing-library/react";
import { handlers, mount, pageHtml, resetHost } from "./host.test.helpers";

// The axis formatter refuses an empty currency code; this file is about the
// tile formatter's own fallback, so the chart is stood aside.
vi.mock("./revenue-chart", () => ({ default: () => null }));

beforeEach(resetHost);
afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

const kpis = `
<dl class="revenue-summary">
  <div><dt>Gross</dt><dd>100.00 INR <span class="change" data-metric="gross">+10%</span></dd></div>
</dl>`;

const table = `
<table id="revenue-data" data-currency="" data-exp="2" data-bucket="day" data-converted="false" data-estimated="false">
  <thead></thead>
  <tbody>
    <tr data-start="2026-10-01T00:00:00+05:30" data-gross="100000" data-refunds="0" data-prev-gross="50000" data-prev-refunds="0"></tr>
  </tbody>
</table>`;

test("a table with no currency still formats the tiles", async () => {
  handlers["/dashboard/overview"] = () =>
    pageHtml(
      "Overview",
      `<section id="revenue" aria-label="Revenue"><h2>Revenue</h2>${kpis}${table}</section>`,
    );
  await mount("/dashboard/overview?range=12m");
  const value = document.querySelector(".revenue-kpi .kpi-value")!;
  expect(value).not.toBeNull();
  expect(value.textContent).toMatch(/[\d.,]/);
});
