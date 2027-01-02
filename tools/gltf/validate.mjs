#!/usr/bin/env node
// Khronos glTF Validator runner for Aztek glTF exports and the synthetic fixture corpus.
// Needs the pinned gltf-validator package under tools/gltf/node_modules (see tools/gltf/README.md).
// Aztek's normal build and test tools never load Node.

import fs from 'node:fs';
import path from 'node:path';
import { createRequire } from 'node:module';

const require = createRequire(import.meta.url);
const SEVERITY = ['error', 'warning', 'info', 'hint'];
const SETUP =
  'Install the pinned validator from the repository root (Node.js 20 or newer):\n' +
  '  npm ci --prefix tools/gltf\n' +
  'Then run this script, or tools/gltf/validate.sh, again. See tools/gltf/README.md.';

let validator;
try {
  validator = require('gltf-validator');
} catch (err) {
  console.error('gltf-validator: the pinned package is not installed under tools/gltf/node_modules.');
  console.error(SETUP);
  process.exit(2);
}

function usage() {
  return [
    'Usage: tools/gltf/validate.sh [options] <file.glb|file.gltf|directory|glob>...',
    '       tools/gltf/validate.sh --manifest <fixture-manifest.json>',
    '',
    'Validates each file with the Khronos glTF Validator. With --manifest, each fixture must match',
    'the manifest validator.outcome (pass: no errors, fail: one or more errors) and any validator.codes.',
    'Directories are searched for .glb and .gltf files recursively; quoted globs are expanded.',
    '',
    'Options:',
    '  --manifest <path>  Validate the files listed in a fixture manifest and check expectations.',
    '  --json             Print one structured JSON report instead of text.',
    '  -h, --help         Show this help.',
  ].join('\n');
}

function isGltfFile(file) {
  const ext = path.extname(file).toLowerCase();
  return ext === '.glb' || ext === '.gltf';
}

function hasGlob(text) {
  return /[*?[\]{}]/.test(text);
}

function byName(a, b) {
  return a < b ? -1 : a > b ? 1 : 0;
}

function displayPath(file) {
  const rel = path.relative(process.cwd(), file);
  return rel && !rel.startsWith('..') ? rel.replaceAll(path.sep, '/') : file.replaceAll(path.sep, '/');
}

async function walkDirectory(dir) {
  const entries = await fs.promises.readdir(dir, { withFileTypes: true });
  entries.sort((a, b) => byName(a.name, b.name));
  const out = [];
  for (const entry of entries) {
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) {
      out.push(...(await walkDirectory(full)));
    } else if (entry.isFile() && isGltfFile(full)) {
      out.push(full);
    }
  }
  return out;
}

async function expandGlob(pattern) {
  if (typeof fs.globSync !== 'function') {
    throw new Error('this Node.js has no fs.globSync; pass files or directories instead of a glob');
  }
  let matches;
  try {
    matches = fs.globSync(pattern, { cwd: process.cwd() });
  } catch (err) {
    throw new Error(`bad glob ${pattern}: ${err.message}`);
  }
  const files = [];
  for (const match of matches) {
    const full = path.resolve(process.cwd(), match);
    try {
      if ((await fs.promises.stat(full)).isFile() && isGltfFile(full)) {
        files.push(full);
      }
    } catch {
      // A match that disappeared between glob and stat is left out.
    }
  }
  files.sort(byName);
  if (files.length === 0) {
    throw new Error(`no .glb or .gltf files matched ${pattern}`);
  }
  return files;
}

async function collectInputs(args) {
  const files = [];
  const seen = new Set();
  const add = (file) => {
    const full = path.resolve(file);
    if (!seen.has(full)) {
      seen.add(full);
      files.push(full);
    }
  };
  for (const arg of args) {
    const full = path.resolve(arg);
    let stat = null;
    try {
      stat = await fs.promises.stat(full);
    } catch {
      stat = null;
    }
    if (stat?.isFile()) {
      if (!isGltfFile(full)) {
        throw new Error(`not a .glb or .gltf file: ${arg}`);
      }
      add(full);
    } else if (stat?.isDirectory()) {
      const found = await walkDirectory(full);
      if (found.length === 0) {
        throw new Error(`no .glb or .gltf files in ${arg}`);
      }
      found.forEach(add);
    } else if (hasGlob(arg)) {
      (await expandGlob(arg)).forEach(add);
    } else {
      throw new Error(`no such file or directory: ${arg}`);
    }
  }
  return files;
}

async function loadManifest(file) {
  const full = path.resolve(file);
  let doc;
  try {
    doc = JSON.parse(await fs.promises.readFile(full, 'utf8'));
  } catch (err) {
    throw new Error(`cannot read manifest ${file}: ${err.message}`);
  }
  if (!doc || !Array.isArray(doc.fixtures)) {
    throw new Error(`manifest ${file} has no fixtures array`);
  }
  const base = path.dirname(full);
  const entries = [];
  const seen = new Set();
  for (const fixture of doc.fixtures) {
    if (!fixture || typeof fixture.file !== 'string' || fixture.file.length === 0) {
      throw new Error(`manifest ${file} has a fixture without a file name`);
    }
    const target = path.resolve(base, fixture.file);
    if (!isGltfFile(target)) {
      throw new Error(`manifest fixture is not .glb or .gltf: ${fixture.file}`);
    }
    if (seen.has(target)) {
      throw new Error(`manifest lists the same fixture twice: ${fixture.file}`);
    }
    seen.add(target);
    if (!fs.existsSync(target)) {
      throw new Error(`manifest fixture not found: ${fixture.file}`);
    }
    const expected = fixture.validator && typeof fixture.validator === 'object' ? fixture.validator : {};
    if (expected.outcome !== undefined && !['pass', 'fail'].includes(expected.outcome)) {
      throw new Error(`manifest fixture ${fixture.file}: validator.outcome must be "pass" or "fail"`);
    }
    if (expected.codes !== undefined && !Array.isArray(expected.codes)) {
      throw new Error(`manifest fixture ${fixture.file}: validator.codes must be an array`);
    }
    entries.push({ path: target, expected });
  }
  return { manifest: full, entries };
}

async function loadExternal(assetPath, uri) {
  if (/^[a-z][a-z0-9+.-]*:/i.test(uri)) {
    throw new Error(`unsupported external resource URI: ${uri}`);
  }
  const decoded = decodeURIComponent(uri);
  const full = path.resolve(path.dirname(assetPath), decoded);
  return await fs.promises.readFile(full);
}

function messagesOf(report) {
  const issues = report.issues || {};
  const messages = Array.isArray(issues.messages) ? issues.messages : [];
  return messages.map((m) => ({
    severity: SEVERITY[m.severity] || String(m.severity),
    code: m.code || '',
    pointer: m.pointer || '',
    message: m.message || '',
  }));
}

function countsOf(report) {
  const issues = report.issues || {};
  return {
    errors: issues.numErrors || 0,
    warnings: issues.numWarnings || 0,
    infos: issues.numInfos || 0,
    hints: issues.numHints || 0,
  };
}

async function validateOne(entry) {
  const bytes = await fs.promises.readFile(entry.path);
  const format = path.extname(entry.path).toLowerCase() === '.glb' ? 'glb' : 'gltf';
  let report;
  try {
    report = await validator.validateBytes(new Uint8Array(bytes), {
      uri: path.basename(entry.path),
      format,
      writeTimestamp: false,
      maxIssues: 0,
      externalResourceFunction: (uri) => loadExternal(entry.path, uri),
    });
  } catch (err) {
    const message = String(err && err.message ? err.message : err);
    return {
      path: displayPath(entry.path),
      format,
      expected: entry.expected?.outcome,
      actual: 'error',
      passed: false,
      counts: { errors: 1, warnings: 0, infos: 0, hints: 0 },
      messages: [{ severity: 'error', code: 'VALIDATOR_ERROR', pointer: '', message }],
      details: [`validator could not read the file: ${message}`],
      truncated: false,
    };
  }
  const counts = countsOf(report);
  const actual = counts.errors === 0 ? 'pass' : 'fail';
  const want = entry.expected?.outcome || 'pass';
  const details = [];
  let passed = actual === want;
  if (!passed) {
    details.push(`expected ${want}, got ${actual}`);
  }
  const messages = messagesOf(report);
  if (Array.isArray(entry.expected?.codes)) {
    const present = new Set(messages.map((m) => m.code));
    const missing = entry.expected.codes.filter((code) => !present.has(code));
    if (missing.length > 0) {
      passed = false;
      details.push(`missing expected issue code(s): ${missing.join(', ')}`);
    }
  }
  return {
    path: displayPath(entry.path),
    format,
    expected: entry.expected?.outcome,
    actual,
    passed,
    counts,
    messages,
    details,
    truncated: Boolean(report.issues?.truncated),
  };
}

function printText(results, summary, manifest) {
  console.log(`Khronos glTF Validator ${validatorVersion}`);
  if (manifest) {
    console.log(`Fixtures: ${displayPath(manifest)}`);
  }
  for (const r of results) {
    const c = r.counts;
    const expected = r.expected ? `, expected ${r.expected}` : '';
    console.log(
      `${r.passed ? 'PASS' : 'FAIL'} ${r.path} (${c.errors} error${c.errors === 1 ? '' : 's'}, ${c.warnings} warning${c.warnings === 1 ? '' : 's'}, ${c.infos} info, ${c.hints} hint${c.hints === 1 ? '' : 's'}${expected})`,
    );
    for (const detail of r.details) {
      console.log(`  ${detail}`);
    }
    for (const m of r.messages) {
      const at = m.pointer ? ` ${m.pointer}` : '';
      console.log(`  ${m.severity.toUpperCase()} ${m.code}${at}: ${m.message}`);
    }
  }
  console.log(
    `Summary: ${summary.total} file${summary.total === 1 ? '' : 's'}, ${summary.passed} passed, ${summary.failed} failed.`,
  );
}

const validatorVersion = typeof validator.version === 'function' ? validator.version() : String(validator.version);

async function main() {
  const args = process.argv.slice(2);
  let json = false;
  let manifestPath = null;
  const inputs = [];
  for (let i = 0; i < args.length; i += 1) {
    const arg = args[i];
    if (arg === '--help' || arg === '-h') {
      console.log(usage());
      return 0;
    } else if (arg === '--json') {
      json = true;
    } else if (arg === '--manifest') {
      if (i + 1 >= args.length) {
        throw new Error('--manifest needs a path');
      }
      manifestPath = args[++i];
    } else if (arg.startsWith('--manifest=')) {
      manifestPath = arg.slice('--manifest='.length);
    } else if (arg.startsWith('-')) {
      throw new Error(`unknown option ${arg}\n${usage()}`);
    } else {
      inputs.push(arg);
    }
  }
  if (manifestPath && inputs.length > 0) {
    throw new Error('pass either --manifest or files/directories/globs, not both');
  }
  if (!manifestPath && inputs.length === 0) {
    throw new Error(`nothing to validate\n${usage()}`);
  }

  let manifest = null;
  let entries;
  if (manifestPath) {
    const loaded = await loadManifest(manifestPath);
    manifest = loaded.manifest;
    entries = loaded.entries;
  } else {
    entries = (await collectInputs(inputs)).map((file) => ({ path: file, expected: {} }));
  }

  const results = [];
  for (const entry of entries) {
    results.push(await validateOne(entry));
  }
  const summary = {
    total: results.length,
    passed: results.filter((r) => r.passed).length,
    failed: results.filter((r) => !r.passed).length,
  };
  const ok = summary.failed === 0;
  if (json) {
    const report = {
      validator: validatorVersion,
      mode: manifest ? 'manifest' : 'files',
      ...(manifest ? { manifest: displayPath(manifest) } : {}),
      ok,
      summary,
      files: results,
    };
    console.log(JSON.stringify(report, null, 2));
  } else {
    printText(results, summary, manifest);
  }
  return ok ? 0 : 1;
}

main()
  .then((code) => {
    process.exitCode = code;
  })
  .catch((err) => {
    console.error(`gltf-validator: ${err.message || err}`);
    process.exitCode = 2;
  });
