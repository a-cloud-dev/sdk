import { spawn } from 'node:child_process'
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { createInterface } from 'node:readline'
import { fileURLToPath } from 'node:url'
import { afterEach, beforeEach, expect, test } from 'vitest'

const here = fileURLToPath(new URL('.', import.meta.url))
const program = fileURLToPath(new URL('../bin/build.mjs', import.meta.url))
let root = ''

beforeEach(() => {
  root = mkdtempSync(join(here, '.build-'))
  mkdirSync(join(root, 'page'))
})
afterEach(() => rmSync(root, { recursive: true, force: true }))

test('a builder that stays answers every line and ends with whoever asks', async () => {
  writeFileSync(join(root, 'page/page.json'), JSON.stringify({ icon: 'note', nav: [] }))
  writeFileSync(join(root, 'page/index.tsx'), 'const = 1')
  const running = spawn('node', [program, '.', 'out', '--stay'], { cwd: root, stdio: ['pipe', 'pipe', 'inherit'] })
  const ended = new Promise((resolve) => running.on('exit', resolve))
  const answers = createInterface({ input: running.stdout })[Symbol.asyncIterator]()
  const answer = async () => JSON.parse(String((await answers.next()).value))

  expect((await answer()).error).toMatch(/page\/index\.tsx:1:/)
  writeFileSync(join(root, 'page/index.tsx'), "console.log('repaired')")
  running.stdin.write('\n')
  expect((await answer()).bytes).toBeGreaterThan(0)
  expect(readFileSync(join(root, 'out/page.js'), 'utf8')).toContain('repaired')
  running.stdin.end()

  expect(await ended).toBe(0)
})

test('a name in page.json is refused with the place where it stands', async () => {
  writeFileSync(join(root, 'page/page.json'), JSON.stringify({ name: 'Notes', icon: 'note', nav: [] }))
  writeFileSync(join(root, 'page/index.tsx'), '')
  const running = spawn('node', [program, '.', 'out'], { cwd: root, stdio: ['ignore', 'ignore', 'pipe'] })
  let said = ''
  running.stderr.on('data', (text) => (said += text))

  expect(await new Promise((resolve) => running.on('close', resolve))).toBe(1)
  expect(said).toContain('name: delete it, the name of your plugin stands in listing.toml')
})
