#!/usr/bin/env node
// goclaw stdio entry for the e2e MCP server.
//
// goclaw spawns stdio MCP servers with its own cwd (/Users/xpop) and a PATH
// that has no bun, and its arg validator rejects `--config`, so this wrapper
// resolves the frontend project from its own location (no hardcoded repo
// path), puts bun on PATH for the app.command the runner starts, and hands
// stdio to `e2e mcp`.
import { spawn } from 'node:child_process';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const projectDir = dirname(dirname(fileURLToPath(import.meta.url))); // scripts/ -> frontend/
const e2eBin = join(projectDir, 'node_modules/e2e/dist/cli/bin.js');
const bunBin = '/Users/xpop/.bun/bin';

process.chdir(projectDir);
const pathParts = (process.env.PATH || '').split(':');
if (!pathParts.includes(bunBin)) {
  process.env.PATH = `${bunBin}:${process.env.PATH || ''}`;
}

const child = spawn(process.execPath, [e2eBin, 'mcp'], {
  cwd: projectDir,
  env: process.env,
  stdio: 'inherit',
});

child.on('exit', (code, signal) => {
  process.exit(code ?? (signal ? 1 : 0));
});
