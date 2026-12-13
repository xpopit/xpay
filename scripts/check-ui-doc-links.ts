import { readFile, readdir, stat } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { guides } from "../frontend/home/src/docs/catalog";

// Phase 11 HELP-03: every help link the UI can render resolves.
// check-docs.ts covers markdown inside the catalog; this covers the links
// templates and TSX actually ship. Five assertions, exit 1 with file:line.

const errors: string[] = [];
const THAI_SECTION = "คู่มือภาษาไทย";
const HELP_TEMPLATES = [
  "web/templates/dash_payments.html",
  "web/templates/dash_providers.html",
  "web/templates/dash_apps.html",
  "web/templates/dash_settings.html",
];
// HELP-02 placement table: these four must exist so a link cannot be
// dropped by accident.
const REQUIRED_TEMPLATE_SLUGS = [
  "th-console",
  "th-providers",
  "th-apps",
  "th-settings",
];
const DOC_BASE = "{{.DocsBaseURL}}";
const HELP_HREF = new RegExp(
  `${DOC_BASE.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")}/docs/(th-[a-z0-9-]+)`,
);
const TEMPLATE_PAGE_HELP =
  /<p class="page-help"><a href="([^"]+)">([^<]*)<\/a><\/p>/g;

const thaiSlugs = new Set(
  guides
    .filter((guide) => guide.section === THAI_SECTION && guide.slug)
    .map((guide) => guide.slug),
);

// -- 1 + 5: template href shape, no hardcoded origin, required slugs present.
const templateSlugs = new Set<string>();
for (const file of HELP_TEMPLATES) {
  const body = await readFile(file, "utf8");
  const lines = body.split("\n");
  let found = 0;
  lines.forEach((line, index) => {
    if (!line.includes("page-help")) return;
    found += 1;
    let matched = false;
    for (const match of line.matchAll(TEMPLATE_PAGE_HELP)) {
      matched = true;
      const href = match[1];
      if (href.startsWith("http://") || href.startsWith("https://"))
        errors.push(`${file}:${index + 1}: hardcoded origin in help href: ${href}`);
      const shape = href.match(HELP_HREF);
      if (!shape)
        errors.push(
          `${file}:${index + 1}: help href must be ${DOC_BASE}/docs/th-slug, got: ${href}`,
        );
      else templateSlugs.add(shape[1]);
    }
    if (!matched)
      errors.push(`${file}:${index + 1}: malformed page-help link`);
  });
  if (!found) errors.push(`${file}: no <p class="page-help"> link`);
}
for (const slug of REQUIRED_TEMPLATE_SLUGS) {
  if (!templateSlugs.has(slug))
    errors.push(`missing required HELP-02 slug in templates: ${slug}`);
}

// -- 2 + 4: literal /docs/th-* hrefs in home TSX are relative and in catalog.
const homeSrc = resolve("frontend/home/src");
async function tsxFiles(dir: string): Promise<string[]> {
  const out: string[] = [];
  for (const entry of await readdir(dir, { withFileTypes: true })) {
    const full = join(dir, entry.name);
    if (entry.isDirectory()) out.push(...(await tsxFiles(full)));
    else if (entry.name.endsWith(".tsx")) out.push(full);
  }
  return out;
}
const tsxSlugs = new Set<string>();
for (const file of await tsxFiles(homeSrc)) {
  const body = await readFile(file, "utf8");
  body.split("\n").forEach((line, index) => {
    for (const match of line.matchAll(/href=["'`](\/?docs\/th-[a-z0-9-]+)["'`]/g)) {
      const href = match[1];
      if (/^https?:/.test(href))
        errors.push(`${file}:${index + 1}: hardcoded origin: ${href}`);
      if (!href.startsWith("/docs/"))
        errors.push(`${file}:${index + 1}: help href must be root-relative: ${href}`);
      tsxSlugs.add(href.slice("/docs/".length));
    }
  });
}

// -- 2 + 3: every collected slug is a Thai catalog guide with a file on disk
//    (catalog => route registered by cmd/xpay-home/main.go pages map).
const allSlugs = [...new Set([...templateSlugs, ...tsxSlugs])];
if (!allSlugs.length) errors.push("no help slugs found in templates or TSX");
for (const slug of allSlugs) {
  if (!thaiSlugs.has(slug))
    errors.push(`slug not in catalog under ${THAI_SECTION}: ${slug}`);
  const source = `docs/${slug}.md`;
  try {
    const file = await stat(source);
    if (!file.isFile()) errors.push(`${source}: not a file`);
  } catch {
    errors.push(`${source}: missing on disk (route would 404)`);
  }
}

if (errors.length) {
  for (const error of errors) console.error(error);
  process.exitCode = 1;
} else {
  console.log(
    `Checked ${allSlugs.length} UI help links across ${HELP_TEMPLATES.length} templates and home TSX: ` +
      `shape, catalog membership, files on disk, all ${REQUIRED_TEMPLATE_SLUGS.length} HELP-02 slugs present.`,
  );
}
