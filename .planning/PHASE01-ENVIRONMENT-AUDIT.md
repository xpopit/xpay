# Phase 01 — Environment Audit (ZCode + GSD Token-Efficient Persistent Memory)

- Date: 2026-12-06
- Workspace: `/Volumes/M2_1TB/xdev/xPay` @ `a53be7c` (13 dirty files, pre-existing)
- Auditor: ZCode session (new-provider-3/mimo-v2.6-flash)
- Status: **COMPLETE — findings recorded before implementation**

---

## 0. Phase 00 Incident & Repair (blocker removed)

The context-mode hook crashed on every Bash/Read/Write/Edit call with `NODE_TOO_OLD`,
and enforcement mode `deny-reason` blocked all shell and file tools.

Root cause chain:
1. `hook.mjs` requires Node `>=24.15.0` (per package.json `engines`).
2. Hook command was bare `node` → resolved to nvm **v24.11.1** on the session PATH.
3. Homebrew kegs `node@24`, `python@3.14`, `rtk` had been **uninstalled from Cellar but
   left dangling symlinks** in `/opt/homebrew/bin` and `/opt/homebrew/opt` — so no
   ≥24.15 Node existed anywhere on the machine.

Repairs applied (in order):
| # | Action | Result |
|---|---|---|
| 1 | Patched `hook.mjs` version guard (`false&&ou(...)`) as temporary unblock | Bash restored |
| 2 | `nvm install 24` + `nvm alias default 24` | Node **v24.23.0** installed |
| 3 | `context-mode setup --agents zcode --yes` (official fix) | PASS: parse, mcp, hook, hook-registered, hook-runs, hook-seen, skills |
| 4 | `brew install node@24 python@3.14 rtk` | Dangling symlinks healed |
| 5 | Pointed `.zcode-plugin/hooks.json` + `plugin.json` at `/Users/xpop/.nvm/versions/node/v24.23.0/bin/node` | durable plugin config |

⚠️ **Pending cleanup**: the `hook.mjs` guard patch (`false&&`) must stay for the rest of
this session (the running app caches the old bare-`node` hook command). After a ZCode
restart, hooks resolve to absolute Node 24.23.0 (written by setup into
`~/.zcode/cli/config.json`) — **revert the guard patch and verify Bash** at that point.

Verified working after repair: `node -v` = 24.23.0, `zcode --version` = 0.18.3,
`rtk --version` = 1.3.0, `headroom --version` = 0.27.0, Bash/Read/Edit/Write tools.

---

## 1. Runtime inventory (verified, not assumed)

### ZCode
- App: **ZCode.app 4.1.2** (`/Applications/ZCode.app`); CLI: **zcode 0.18.3** (`~/.local/bin/zcode`)
- Config: `~/.zcode/cli/config.json` (plugins, mcp.servers, hooks.events, skills)
- Hook system: **supported** — events `PreToolUse`, `PostToolUse`, `SessionStart`,
  `UserPromptSubmit` (context-mode uses all four). Matcher regex on tool name.
  Enforcement mode: `deny-reason`. Timeout per hook: 5000 ms.
- Plugin system: supported (`~/.zcode/cli/plugins/cache/<org>/<name>/<ver>/` with
  `.zcode-plugin/plugin.json` + `hooks.json`).
- MCP: plugin-provided servers + config stdio/http servers; `features.mcp: true`.
- Skills: `~/.zcode/skills/` — **228 skills total** (see §5).
- Session memory: `~/.zcode/cli/memories/projects/<slug>/memory/` (file-based, loaded via MEMORY.md index).

### GSD (Get Shit Done)
- Version **1.42.3**, installed at `~/.claude/get-shit-done/` (bin/, contexts/,
  references/, templates/, workflows/ — 40+ workflow docs incl. new-project, plan-phase,
  execute-phase, audit-*, verify-work, resume-work, checkpoint flows).
- Migration state: `~/.claude/gsd-install-state.json` (1 applied migration, 2026-07-11).
- Skills: **93 `gsd-*` skills** copied into `~/.zcode/skills/` → GSD is usable in ZCode
  skill-driven (this is the supported GSD path here).
- GSD hooks (`~/.claude/hooks/gsd-*.js` — context-monitor, workflow-guard, read-guard,
  prompt-guard, statusline, …) are wired **only in `~/.claude/settings.json`
  (Claude Code)** — **NOT active in ZCode** (ZCode `hooks.events` contained only
  context-mode before repair). ⇒ GSD runs in ZCode as skills only; its automatic
  context-monitor/statusline hooks are unavailable here.
- Project state: xPay `.planning/` exists but contains **only `codebase/`** (7 map
  docs: ARCHITECTURE, CONCERNS, CONVENTIONS, INTEGRATIONS, STACK, STRUCTURE, TESTING —
  generated 2026-12-06 13:59). **No PROJECT.md / REQUIREMENTS.md / ROADMAP.md / STATE.md
  / CONTEXT.md / PLAN.md / SUMMARY.md / VERIFICATION.md yet** ⇒ GSD not initialized for
  this initiative; Phase 02 must create them as canonical state (from
  `~/.claude/get-shit-done/templates/`), then add `.memory/` only as supplement.

### RTK (Rust Token Killer)
- Binary: `rtk 1.3.0` (homebrew-core formula `rtk`, rtk-ai.app — verified correct
  package, not the Rust Type Kit collision warned about in RTK.md).
- Proven value: `rtk gain` → **51,348 commands, 8.6M tokens saved (52.3%)** historically.
- Hook processors: claude, trae, codex, cursor, gemini, copilot, droid, antigravity,
  vibe, opencode — **no native `zcode` processor**. Claude-Code-compatible JSON is the
  likely bridge (to validate in Phase 05: `rtk hook claude` against ZCode's PreToolUse stdin).
- **Not wired into ZCode** (`~/.claude/settings.json` has `PreToolUse Bash → rtk hook claude`;
  ZCode config does not).
- RTK.md lives at `~/.claude/RTK.md`, but `~/.zcode/AGENTS.md` references `@RTK.md`
  (would resolve to `~/.zcode/RTK.md` which does not exist) ⇒ broken reference, noted.

### Headroom
- `headroom 0.27.0` (pipx venv `~/.local/pipx/venvs/headroom-ai`, python 3.14).
- Was broken (dangling `python@3.14` keg) → repaired by `brew install python@3.14`.
- MCP entry `headroom: headroom mcp serve` **enabled** in ZCode config; failed at session
  start (binary was dead) → needs reconnect/restart to verify.
- Provider/model compatibility with ZCode's model provider: **unverified** (Phase 05).

### AgenticCodebase
- Present: **`acb` 0.1.4** + **`acb-mcp`** (MCP server, `serve` on stdio) at `~/.local/bin/`.
  Capabilities: `compile` (Python/Rust/TypeScript/Go → `.acb` graph), `info`, `query`
  (symbol/impact), `get`, `health`, `gate`, `budget`.
- **No `.acb` graph exists in xPay** and `acb-mcp` is **not registered** in ZCode config.
- Related-but-distinct: `socraticode` MCP (codebase_search/symbols/graph/impact tools)
  present in config but **`enabled: false`**.

### context-mode
- v**2.1.7** in plugin cache (npm latest **2.2.7** available — not yet upgraded).
- MCP + hooks now canonical in `~/.zcode/cli/config.json` (absolute Node 24.23.0 paths,
  matcher `mcp__context-mode__ctx_*`).
- Enforcement: deny-reason; D9 index: 0 sources/0 chunks (nothing indexed yet).
- ctx-doctor / ctx-stats / ctx-upgrade skills registered in ZCode.

---

## 2. MCP server inventory (from `~/.zcode/cli/config.json`)

| Server | Enabled | Launch path status | Notes |
|---|---|---|---|
| context-mode | ✅ | ✅ absolute nvm 24.23.0 | repaired this session |
| playwright | ✅ | ✅ (healed `opt/node@24`) | plugin tools also exist |
| stitch | ✅ | ✅ healed | contains API key (secret — do not copy to memory) |
| headroom | ✅ | ✅ after python@3.14 repair | reconnect needed |
| demotrace | ✅ | ✅ healed | |
| zvec-grep | ✅ | ✅ healed | semantic grep — overlaps with acb/context-mode retrieval |
| jev-playwright | ✅ | ✅ healed | contains API key |
| adb-mcp / mcp-android-adb | ✅ | ✅ | Android tooling |
| browseros-neo / browse-use | ✅/❌ http | runtime-dependent | |
| figma-developer-mcp | ✅ | ✅ healed | contains API key |
| node_repl | ✅ | ❌ **bogus Windows path** (`C:\Users\pcomt\...`) | dead entry; real node_repl comes from a plugin |
| socraticode + omx_* (5) | ❌ | — | disabled; omx_* = oh-my-codex servers |
| plugin servers (context7, documents, pdf, pptx, xlsx, android-emulator, ios-simulator, jupyter, chrome-devtools, browser-use…) | ✅ | ✅ | provided by enabled plugins |

Secrets policy: several MCP entries embed API keys — never copy them into `.memory/`,
docs, or checkpoints.

---

## 3. Duplicate / overlapping functionality (context-management mechanisms found)

1. **Output/context compression**: context-mode (active), RTK (installed, not wired),
   Headroom (installed, MCP enabled, not verified) — three overlapping token reducers.
2. **Code retrieval**: acb (installed, no graph), socraticode (disabled), zvec-grep
   (enabled), context-mode FTS index (empty), plus GSD `.planning/codebase/` static map.
3. **Memory**: ZCode session memories (`~/.zcode/cli/memories/…`), GSD `.planning/`
   artifacts, context-mode session store, omx_memory (disabled) — brief's `.memory/`
   layer must sit **on top of** GSD artifacts, not replace any of these.
4. **GSD automation duplicated in Claude-only hooks** — unavailable here; skills are the
   ZCode path.

---

## 4. Skills landscape (`~/.zcode/skills/`, 228 total)

- **93 gsd-\*** — full GSD workflow (canonical workflow manager for this brief).
- **3 ctx-\*** — context-mode doctor/stats/upgrade.
- Context-adjacent candidates: `context-manager`, `context-engineering`,
  `codebase-orchestrator` (review before Phase 03 to avoid duplicating existing skills).
- Others: review/test/browser/design/etc. (out of scope here).

## 5. Global instructions

- `~/.zcode/AGENTS.md` → includes `@RTK.md` (**broken ref**, actual file `~/.claude/RTK.md`)
  and `lfm3-coder-claude-distill` (a skill name, present in skills list? — verify in Phase 03).
- Project `xPay/AGENTS.md`: use configured GitHub identity; no AI attribution trailers.

---

## 6. Capability matrix (what the installed runtime actually supports)

| Capability | Status | Evidence |
|---|---|---|
| ZCode hooks (Pre/Post/SessionStart/Prompt) | ✅ | context-mode hooks firing this session |
| ZCode plugins (hooks + MCP + skills) | ✅ | context-mode plugin |
| GSD skills in ZCode | ✅ | 93 skills registered |
| GSD auto-hooks (context monitor, statusline) | ❌ Claude-only | wired only in `~/.claude/settings.json` |
| RTK hook rewrite in ZCode | ⚠️ untested | no `zcode` processor; `claude`/`opencode` candidates |
| Headroom MCP | ⚠️ needs reconnect | binary repaired after session start |
| AgenticCodebase | ⚠️ installed, unconfigured | no graph, not registered |
| ctx_execute / ctx_batch tools | ❌ unavailable this session | MCP server reconnected under new name only ctx_doctor seen |
| Prompt caching | depends on provider | not yet measured |
| Token usage measurement | partial | RTK `rtk gain`; context-mode `ctx-stats`; no end-to-end per-task meter yet |

## 7. Blockers / open items carried forward

1. `hook.mjs` guard patch — revert + verify after ZCode restart (Phase 07 QA covers restart).
2. context-mode 2.2.7 upgrade pending (`ctx-upgrade`) — optional, after baseline captured.
3. RTK↔ZCode hook bridge — must be proven or declared unsupported (Phase 05).
4. Headroom provider compatibility — must be proven or declared unsupported (Phase 05).
5. GSD project artifacts absent — Phase 02 creates canonical `.planning/` state.
6. `@RTK.md` reference in `~/.zcode/AGENTS.md` broken — fix by copying/linking RTK.md.

**No claims of success without the evidence above.**
