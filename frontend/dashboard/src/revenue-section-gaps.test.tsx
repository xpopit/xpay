import { afterEach, beforeEach, expect, test, vi } from "vitest";
import {
  cleanup,
  fireEvent,
  screen,
  waitFor,
} from "@testing-library/react";
import { handlers, mount, pageHtml, resetHost } from "./host.test.helpers";

beforeEach(resetHost);
afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

const table = (currency = "INR") => `
<table id="revenue-data" data-currency="${currency}" data-exp="2" data-bucket="day" data-converted="false" data-estimated="false">
  <thead></thead>
  <tbody>
    <tr data-start="2026-10-01T00:00:00+05:30" data-gross="100000" data-refunds="0" data-prev-gross="50000" data-prev-refunds="0"></tr>
    <tr data-start="2026-10-02T00:00:00+05:30" data-gross="200000" data-refunds="10000" data-prev-gross="150000" data-prev-refunds="0"></tr>
  </tbody>
</table>`;

const kpis = `
<dl class="revenue-summary">
  <div><dt>Gross</dt><dd>300.00 INR <span class="change" data-metric="gross">+10%</span></dd></div>
  <div><dt>Refunds</dt><dd>100.00 INR <span class="change" data-metric="refunds">+5%</span></dd></div>
  <div><dt>Net</dt><dd>200.00 INR</dd></div>
  <div><dt>Something else</dt><dd>not a number</dd></div>
</dl>`;

async function overview(body: string, url = "/dashboard/overview?range=12m") {
  handlers["/dashboard/overview"] = () =>
    pageHtml("Overview", `<section id="revenue" aria-label="Revenue">${body}</section>`);
  const router = await mount(url);
  await screen.findByRole("figure", { name: "Revenue chart" });
  return router;
}

test("a section with no filter form and no presets still draws", async () => {
  await overview(`<h2>Revenue</h2>${kpis}${table()}`);
  expect(document.querySelector(".revenue-toolbar")).toBeTruthy();
  expect(document.querySelector(".revenue-kpis")).toBeTruthy();
  expect(document.querySelector(".revenue-select")).toBeNull();
});

test("a filter form without a wrapper label still reads its selects", async () => {
  await overview(
    `<h2>Revenue</h2>
     <form class="revenue-filters" method="get" action="/dashboard/overview">
       <select name="app"><option value="">Any</option><option>Legacy</option></select>
       <select name="bucket"></select>
       <input name="from">
       <input name="to" value="2026-10-25">
     </form>
     ${table()}`,
  );
  const selects = screen.getAllByRole("combobox");
  expect(selects.length).toBeGreaterThanOrEqual(2);
  // The option with no value keeps its own text as the value.
  const app = screen.getByRole("combobox", { name: "app" }) as HTMLSelectElement;
  expect(app.options[1].value).toBe("Legacy");
  expect(app.value).toBe("");
});

test("a non-rupee currency formats the tiles in its own locale", async () => {
  await overview(`<h2>Revenue</h2>${kpis}${table("USD")}`);
  const value = document.querySelector(".revenue-kpi .kpi-value")!;
  expect(value.textContent).toMatch(/\$|USD/);
});

test("a KPI without a change and a metric with no total are tolerated", async () => {
  await overview(`<h2>Revenue</h2>${kpis}${table()}`);
  const tiles = [...document.querySelectorAll(".revenue-kpi")];
  const net = tiles.find((t) => t.textContent.includes("Net"))!;
  expect(net.querySelector(".kpi-chip")).toBeNull();
  const other = tiles.find((t) => t.textContent.includes("Something else"))!;
  expect(other.querySelector(".kpi-value")!.textContent).toBeTruthy();
});

test("the bucket select maps its empty choice back to no filter", async () => {
  const router = await overview(
    `<h2>Revenue</h2>
     <form class="revenue-filters" method="get" action="/dashboard/overview">
       <select name="bucket" aria-label="Bucket">
         <option value="auto">Auto</option>
         <option value="day" selected>Day</option>
         <option value="week">Week</option>
       </select>
     </form>
     ${table()}`,
  );
  const bucket = screen.getByRole("combobox", {
    name: "bucket",
  }) as HTMLSelectElement;
  fireEvent.change(bucket, { target: { value: "week" } });
  await waitFor(() =>
    expect(
      new URLSearchParams(router.state.location.searchStr).get("bucket"),
    ).toBe("week"),
  );
  const again = screen.getByRole("combobox", {
    name: "bucket",
  }) as HTMLSelectElement;
  fireEvent.change(again, { target: { value: "auto" } });
  await waitFor(() =>
    expect(
      new URLSearchParams(router.state.location.searchStr).get("bucket"),
    ).toBeNull(),
  );
});

test("the table toggle hides and shows the data table", async () => {
  await overview(`<h2>Revenue</h2>${table()}`);
  const toggle = screen.getByRole("button", { name: "View as table" });
  expect(toggle.getAttribute("aria-expanded")).toBe("false");
  fireEvent.click(toggle);
  expect(
    screen.getByRole("button", { name: "Hide table" }).getAttribute("aria-expanded"),
  ).toBe("true");
  expect(document.querySelector("#revenue-data")).not.toBeNull();
  fireEvent.click(screen.getByRole("button", { name: "Hide table" }));
  expect(
    screen.getByRole("button", { name: "View as table" }).getAttribute("aria-expanded"),
  ).toBe("false");
});

test("a section with no data table keeps the server layout", async () => {
  handlers["/dashboard/overview"] = () =>
    pageHtml(
      "Overview",
      '<section id="revenue" aria-label="Revenue"><h2>Revenue</h2><p>No numbers yet</p></section>',
    );
  await mount("/dashboard/overview?range=12m");
  expect(await screen.findByText("No numbers yet")).toBeTruthy();
  expect(document.querySelector(".revenue-chart")).toBeNull();
});
