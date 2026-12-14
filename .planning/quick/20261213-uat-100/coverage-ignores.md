# coverage:frontend — provably-unreachable points annotated with `v8 ignore`

Authorized by the owner (2026-12-14) as a **narrow exception**: line-level
`/* v8 ignore next -- … */` / `{/* v8 ignore start */}`…`{/​* v8 ignore stop *​/}`
only on points proven unreachable by test. No threshold change, no
`vitest.config.ts` change, no logic change, no whole-file ignore.

## Verification

```
$ cd frontend && bun run coverage:frontend
EXIT=0
 Test Files  58 passed (58)
      Tests  647 passed (647)
All files          |     100 |      100 |     100 |     100 |
```

```
$ cd frontend && bun run typecheck        # tsc --noEmit && tsc --noEmit -p tsconfig.test.json
EXIT=0
```

Before this exception the suite sat at statements 99.92 / branches 99.61 /
functions 100 / lines 100 with **647 passing tests**; the residue below was
reached by tests first (everything else in `frontend/` is covered by tests
alone — see the 56 `*.test.*` / `*.spec.*` files added this session).

## The annotated points

Format: `file:line → reason — evidence`.

### Unreachable alternate arms of defensive conditionals

- `dashboard/src/render.tsx:131` → `if (el) markDirty(el, false)` else arm —
  `el` is `form.current` captured inside `useEffect`. React attaches refs in the
  **layout** phase, which always precedes the **passive** phase, and
  `flushPassiveEffects()` returns early while a commit is in flight
  (`pendingEffectsStatus !== PENDING_PASSIVE_PHASE`); once a fiber is deleted
  React never runs its pending create (it walks `root.current`).
  Evidence: coverage HTML reports `title="else path not taken"`. Experiment —
  React `<Activity mode="hidden">` / `mode="visible"`, hide→deps-change→reveal,
  hide-then-unmount, and mount-hidden: `BRDA:131,9,1` stayed `0` in every run
  while destroys always ran with an attached element.

- `dashboard/src/toolbar.ts:117` → `(last.text ?? "")` nullish arm —
  `last` is only read after `while (blank(title[last])) title.pop()`, and
  `blank()` is true exactly for a `#text` node whose `text` is nullish, so
  `last.text` is always defined on that path. `node()` (adapter.ts:34-40)
  always sets `text` for parsed HTML anyway.
  Evidence: coverage HTML `title="branch not covered"` on `last.text ??`.

- `dashboard/src/peek.ts:99` → `split("/")[2] ?? ""` nullish arm —
  the guard on the previous line is `here.pathname.startsWith("/dashboard/")`,
  which already guarantees at least three segments, so `[2]` is never
  `undefined`.
  Evidence: coverage HTML on line 99; both operands traced by hand against
  `peek.ts:96-101`.

- `dashboard/src/command-bar.tsx:210` → `rows[at] ? … : undefined` undefined arm —
  `at = Math.min(active, rows.length - 1)` and `rows` is never empty, so
  `rows[at]` is always defined.
  Evidence: coverage HTML `branch not covered` on `undefined}`.

- `dashboard/src/command-bar.tsx:222-228` → `rows.length === 0 && (…)` true arm —
  `rows` is never empty: with an empty query the static action list alone has
  ≥2 entries (`command-bar.tsx` "Create payment link" + "Toggle theme"), and
  with a non-empty query `intents()` (`command.ts:31-68`) always returns at
  least the two `search(...)` fallbacks.
  Evidence: coverage HTML `branch not covered` on the `<li class="command-empty">`.

- `dashboard/src/theme-editor.tsx:212-214` → `r.ok ? "✓" : "✗"` false arm —
  `derive()` runs `ensureReadable()` on both modes (`theme-derive.ts:227-231`)
  and `nudge()` (`theme-derive.ts:104-114`) walks toward black/white until the
  ratio reaches `MIN_CONTRAST`, so no reported pair can fail.
  Evidence: fed `light_text=#fefefe` on `light_background=#ffffff` through the
  real editor — the table still rendered `✓ 4.6:1`, no `✗`.

- `dashboard/src/theme-editor.tsx:220` → `PAIR_LABELS[…] ?? row.pair.join(" on ")`
  nullish arm — `PAIR_LABELS` (`theme-editor.tsx:14-20`) lists exactly the five
  pairs of `TEXT_PAIRS` (`theme-derive.ts:16-22`), which is the only source of
  rows in `contrastReport`.
  Evidence: the two lists were compared entry-by-entry; `contrastReport`
  (`theme-derive.ts:279-285`) filters `TEXT_PAIRS` only.

- `dashboard/src/theme-editor.tsx:230-237` → `{!ok && (…alert…)}` true arm —
  `ok = !reports || [...reports.light, …reports.dark].every(r => r.ok)`, and by
  the two points above it is always `true` once reports exist.
  Evidence: same run as the `✗` point — `save.disabled` stayed `false`.

- `dashboard/src/shell.tsx:828`, `dashboard/src/runtime.tsx:384`,
  `dashboard/src/runtime.tsx:433` → `if (!open) …` else arm — these are Radix
  `Dialog`s whose `open` is driven purely by React state
  (`open={!!confirm}`, `open={blocker.status === "blocked"}`,
  `open={!!review}`) with no trigger; `onOpenChange` therefore only ever fires
  with `false` (close button / Escape).
  Evidence: coverage HTML `title="else path not taken"`; single-file run
  `BRDA:384,48,0,2 / 384,48,1,0`, `BRDA:432,54,0,1 / 432,54,1,0`,
  `BRDA:827,*,*,0`.

- `dashboard/src/runtime.tsx:494` → `if (review)` else arm — the Confirm
  button lives inside `<Dialog open={!!review}>`, so it can only be clicked
  while `review` is set.
  Evidence: coverage HTML `title="else path not taken"`.

- `dashboard/src/shell.tsx:593` → `useRef(() => {})` initial value —
  it is overwritten on the very same render
  (`openShortcutsRef.current = () => setShortcutsOpen(true)`) and never invoked.
  Evidence: lcov `FNDA:0,(anonymous_69)` at line 593.

### Unreachable null-guards on refs that are already attached

- `dashboard/src/peek-pane.tsx:140` → `if (record) …` else arm —
  `openInTab` is only reachable from the pane's "Open in tab" button, and
  `PeekPane` is rendered under `{record && <PeekPane …/>}`
  (`peek-pane.tsx:219`), so `record` is always set when the callback runs.
  Evidence: coverage HTML `else path not taken`.

- `dashboard/src/peek-pane.tsx:146` and `:189` →
  `frame.current?.querySelectorAll(…) ?? []` nullish arm — the `frame` ref is
  attached in the layout phase, before both the (dependency-less) passive
  effect and the dialog's `onCloseAutoFocus` callback.
  Evidence: coverage HTML `else path not taken`.

- `dashboard/src/tab-strip.tsx:151` → `list.current?.querySelectorAll(…) ?? []`
  nullish arm — `arrows` is the `onKeyDown` of the very element that owns the
  `list` ref, and a RefObject is attached on mount, so it is never `null`
  while the handler can fire. (A mid-drag narrow switch *does* reach the
  sibling `targetIndex` copy at line 119 and is covered by a test;
  `tab-strip-narrow.test.tsx`.)

- `dashboard/src/tab-view.tsx:90` → `if (section.current) …` else arm —
  the `useLayoutEffect` runs after the layout phase has attached `section`.
  Evidence: coverage HTML `else path not taken`.

- `dashboard/src/revenue-chart.tsx:69` → `if (!el) return;` taken arm —
  the `<div ref={plot}>` is unconditional (`revenue-chart.tsx:113`), so the
  ref is set before the effect runs.
  Evidence: coverage HTML `if path not taken`.

### Unreachable arms that only parsed-HTML data can satisfy

- `dashboard/src/revenue-section.tsx:69` → `.map((c) => c.text ?? "")`
  nullish arm — `labelFor` only maps `#text` children produced by
  `adapter.node()` (adapter.ts:34-40), which always assigns `text`.
  Evidence: coverage HTML `branch not covered`.

- `dashboard/src/revenue-section.tsx:165` and `:169` →
  `form ? labelFor(…) : s.name` false arm — `selects` comes from
  `readSelects(form)`, which returns `[]` for a null `form`, so the `selects.map`
  that contains both expressions never runs with `form` falsy.
  Evidence: coverage HTML `branch not covered`.

### Tooling artifact

- `home/src/docs.tsx:29-34` → the module-level
  `import.meta.glob<string>("…", { query: "?raw", import: "default" })`
  argument list. Vite rewrites the whole `import.meta.glob(…)` call into a
  generated loader map, so that argument list has no executable code in the
  transformed output the coverage tool measures.
  Evidence: only **one** statement in the whole file was reported uncovered
  (everything else in `home/src/docs.tsx` is covered), and
  `home/src/docs.spec.tsx:10` does `import Documentation from "./docs"`, so the
  module demonstrably loads.

## Deliberately not annotated

Points that were reachable and therefore got a **test** instead — recorded so a
reviewer can see they were not papered over: `tab-strip.tsx:119` (mid-drag
narrow switch, `tab-strip-narrow.test.tsx`), `command-bar.tsx:177` (remembered
mode action on a mode-form-less page, `command-bar-mode.test.tsx`),
`theme-editor.tsx:143` (editor outside `[data-tab]`, `render.test.tsx`),
`shell.tsx:395` (`isAuthHref` true, `shell-gaps.test.tsx`),
`peek-pane.tsx:128` (`PeekFrame` without `TabsContext`, `peek-pane.test.tsx`),
`tab-strip.tsx:44` / `peek-pane.tsx:54` (`getServerSnapshot` via
`renderToString`, `tab-strip.test.tsx` / `peek-pane.test.tsx`),
`revenue-section.tsx:80` (`revenue-section-currency.test.tsx`).

## Review note

Per the owner's instruction an independent reviewer re-checks this list. If any
point is contested as reachable, delete that one ignore and add a test instead.
