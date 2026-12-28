#!/usr/bin/env node
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { createRequire } from 'node:module'
import { dirname, join, resolve } from 'node:path'
import { createInterface } from 'node:readline'
import { gzipSync } from 'node:zlib'
import { pageDescription } from '@a-cloud/ui/manifest'
import { context } from 'esbuild'
import * as v from 'valibot'
import { pathsOf } from './paths.mjs'
import { declaredSide } from './side.mjs'
import { surfaceBundler } from './surfaces.mjs'

const require = createRequire(import.meta.url)
const STAY = '--stay'
const given = process.argv.slice(2)
const [project = '.', output = 'target/acloud'] = given.filter((argument) => argument !== STAY)
const root = resolve(project)
const target = resolve(root, output)
const surfaces = surfaceBundler(root, target)
let page = null

function manifest() {
  const file = join(root, 'page', 'page.json')
  const written = JSON.parse(readFileSync(file, 'utf8'))
  if (written.surfaces) throw new Error('page/page.json: surfaces: leave it out, every script in surface/ gets its entry by itself')
  if ('name' in written) throw new Error('page/page.json: name: delete it, the name of your plugin stands in listing.toml under [names]')
  const parsed = v.safeParse(pageDescription, written)
  if (parsed.success) return parsed.output
  const [issue] = parsed.issues
  throw new Error(`page/page.json: ${v.getDotPath(issue) ?? 'file'}: ${issue.message}`)
}

const compiler = () =>
  context({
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

async function bundlePage() {
  page ??= await compiler()
  return page.rebuild()
}

async function bundle() {
  const described = manifest()
  const both = await Promise.allSettled([surfaces.bundle(), bundlePage()])
  const failed = both.find(({ status }) => status === 'rejected')
  if (failed) throw failed.reason
  const [drawn, result] = both.map(({ value }) => value)
  const [file] = result.outputFiles
  mkdirSync(target, { recursive: true })
  writeFileSync(join(target, 'page.js'), file.contents)
  const own = Object.keys(result.metafile.inputs).filter((path) => /\.[jt]sx$/.test(path) && !path.includes('node_modules'))
  const side = described.side ?? declaredSide(own.map((path) => readFileSync(resolve(root, path), 'utf8')))
  writeFileSync(join(target, 'page.json'), JSON.stringify({ ...described, ...(side ? { side } : {}), ...(Object.keys(drawn).length > 0 ? { surfaces: drawn } : {}) }))
  return { bytes: file.contents.byteLength, compressed: gzipSync(file.contents).byteLength }
}

const reason = (failure) => (failure instanceof Error ? failure.message : String(failure))
const say = (answer) => process.stdout.write(`${JSON.stringify(answer)}\n`)

async function once() {
  try {
    say(await bundle())
  } catch (failure) {
    process.stderr.write(`${reason(failure)}\n`)
    process.exitCode = 1
  }
}

/** Answers with one line at once and one more for every line it is sent, until nobody can send any. */
async function stay() {
  const answer = async () => say(await bundle().catch((failure) => ({ error: reason(failure) })))
  await answer()
  for await (const _ of createInterface({ input: process.stdin })) await answer()
}

await (given.includes(STAY) ? stay() : once())
await Promise.all([page?.dispose(), surfaces.dispose()])
