#!/usr/bin/env node
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { createRequire } from 'node:module'
import { dirname, join, resolve } from 'node:path'
import { gzipSync } from 'node:zlib'
import { pageManifest } from '@a-cloud/ui/manifest'
import { build } from 'esbuild'
import * as v from 'valibot'
import { pathsOf } from './paths.mjs'
import { declaredSide } from './side.mjs'
import { bundleSurfaces } from './surfaces.mjs'

const require = createRequire(import.meta.url)
const [project = '.', output = 'target/acloud'] = process.argv.slice(2)
const root = resolve(project)

function manifest() {
  const file = join(root, 'page', 'page.json')
  const written = JSON.parse(readFileSync(file, 'utf8'))
  if (written.surfaces) throw new Error('page/page.json: surfaces: leave it out, every script in surface/ gets its entry by itself')
  const parsed = v.safeParse(pageManifest, written)
  if (parsed.success) return parsed.output
  const [issue] = parsed.issues
  throw new Error(`page/page.json: ${v.getDotPath(issue) ?? 'file'}: ${issue.message}`)
}

async function bundle() {
  const described = manifest()
  const target = resolve(root, output)
  const surfaces = await bundleSurfaces(root, target)
  const result = await build({
    absWorkingDir: root,
    entryPoints: ['page/index.tsx'],
    bundle: true,
    write: false,
    metafile: true,
    format: 'iife',
    target: 'es2023',
    jsx: 'automatic',
    jsxImportSource: '@a-cloud/ui',
    minify: true,
    legalComments: 'none',
    tsconfigRaw: {},
    alias: { ...pathsOf(root), react: dirname(require.resolve('react/package.json')) },
    define: { 'process.env.NODE_ENV': '"production"' },
    logLevel: 'silent',
  })
  const [file] = result.outputFiles
  mkdirSync(target, { recursive: true })
  writeFileSync(join(target, 'page.js'), file.contents)
  const own = Object.keys(result.metafile.inputs).filter((path) => /\.[jt]sx$/.test(path) && !path.includes('node_modules'))
  const side = described.side ?? declaredSide(own.map((path) => readFileSync(resolve(root, path), 'utf8')))
  writeFileSync(join(target, 'page.json'), JSON.stringify({ ...described, ...(side ? { side } : {}), ...(Object.keys(surfaces).length > 0 ? { surfaces } : {}) }))
  return { bytes: file.contents.byteLength, compressed: gzipSync(file.contents).byteLength }
}

try {
  process.stdout.write(`${JSON.stringify(await bundle())}\n`)
} catch (failure) {
  process.stderr.write(`${failure instanceof Error ? failure.message : String(failure)}\n`)
  process.exitCode = 1
}
