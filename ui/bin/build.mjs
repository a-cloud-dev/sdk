#!/usr/bin/env node
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { createRequire } from 'node:module'
import { dirname, join, resolve } from 'node:path'
import { gzipSync } from 'node:zlib'
import { pageManifest } from '@a-cloud/ui/manifest'
import { build } from 'esbuild'
import * as v from 'valibot'

const require = createRequire(import.meta.url)
const [project = '.', output = 'target/acloud'] = process.argv.slice(2)
const root = resolve(project)

function manifest() {
  const file = join(root, 'page', 'page.json')
  const parsed = v.safeParse(pageManifest, JSON.parse(readFileSync(file, 'utf8')))
  if (parsed.success) return parsed.output
  const [issue] = parsed.issues
  throw new Error(`page/page.json: ${v.getDotPath(issue) ?? 'file'}: ${issue.message}`)
}

async function bundle() {
  const described = manifest()
  const result = await build({
    absWorkingDir: root,
    entryPoints: ['page/index.tsx'],
    bundle: true,
    write: false,
    format: 'iife',
    target: 'es2023',
    jsx: 'automatic',
    jsxImportSource: '@a-cloud/ui',
    minify: true,
    legalComments: 'none',
    tsconfigRaw: {},
    alias: { react: dirname(require.resolve('react/package.json')) },
    define: { 'process.env.NODE_ENV': '"production"' },
    logLevel: 'silent',
  })
  const [file] = result.outputFiles
  const target = resolve(root, output)
  mkdirSync(target, { recursive: true })
  writeFileSync(join(target, 'page.js'), file.contents)
  writeFileSync(join(target, 'page.json'), JSON.stringify(described))
  return { bytes: file.contents.byteLength, compressed: gzipSync(file.contents).byteLength }
}

try {
  process.stdout.write(`${JSON.stringify(await bundle())}\n`)
} catch (failure) {
  process.stderr.write(`${failure instanceof Error ? failure.message : String(failure)}\n`)
  process.exitCode = 1
}
