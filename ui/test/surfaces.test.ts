import { mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { afterEach, beforeEach, expect, test } from 'vitest'
// @ts-expect-error a script without types
import { surfaceBundler } from '../bin/surfaces.mjs'

const here = fileURLToPath(new URL('.', import.meta.url))
let root = ''

const put = (path: string, text: string) => {
  mkdirSync(dirname(join(root, path)), { recursive: true })
  writeFileSync(join(root, path), text)
}
let bundler: { bundle: () => Promise<Record<string, { script: string }>>; dispose: () => Promise<void> }
const run = () => bundler.bundle()
const built = (path: string) => readFileSync(join(root, 'out/assets', path), 'utf8')

beforeEach(() => {
  root = mkdtempSync(join(here, '.surfaces-'))
  bundler = surfaceBundler(root, join(root, 'out'))
})
afterEach(async () => {
  await bundler.dispose()
  rmSync(root, { recursive: true, force: true })
})

test('a plugin without a surface folder has no surfaces', async () => {
  expect(await run()).toEqual({})
})

test('every script directly in the folder is a surface, tests and shared code are not', async () => {
  put('surface/editor.ts', "import { one } from './shared/one.ts'\nexport default () => one")
  put('surface/shared/one.ts', 'export const one = 1')
  put('surface/editor.test.ts', '')
  put('surface/types.d.ts', '')
  put('surface/viewer.tsx', 'export default () => <b>x</b>')

  expect(await run()).toEqual({ editor: { script: 'editor.js' }, viewer: { script: 'viewer.js' } })
  expect(readdirSync(join(root, 'out/assets')).sort()).toEqual(['editor.js', 'viewer.js'])
})

test('styles are loaded before the script draws, and keep the address of their assets', async () => {
  put('surface/editor.ts', "import './editor.css'\nexport default () => 1")
  put('surface/editor.css', "b { background: url('assets/pictures/a.png') }")
  put('surface/assets/pictures/a.png', 'x')
  await run()

  expect(built('editor.css')).toContain('url(./pictures/a.png)')
  expect(built('editor.js')).toMatch(/^await new Promise.*"editor\.css"/)
})

test('a dynamic import stays in the one script', async () => {
  put('surface/editor.ts', "export default async () => (await import('./shared/late.ts')).late")
  put('surface/shared/late.ts', "export const late = 'late'")
  await run()

  expect(readdirSync(join(root, 'out/assets'))).toEqual(['editor.js'])
})

test('what an earlier build left is removed', async () => {
  put('out/assets/old.js', '')
  put('surface/editor.ts', 'export default 1')
  await run()

  expect(readdirSync(join(root, 'out/assets'))).toEqual(['editor.js'])
})

test.each([
  ['a name the page could not use', { 'surface/My.ts': 'export default 1' }, 'small letters'],
  ['two scripts with one name', { 'surface/a.ts': 'export default 1', 'surface/a.tsx': 'export default 1' }, 'already a script named a'],
  ['a script that draws nothing', { 'surface/a.ts': 'export const b = 1' }, 'default export'],
  ['styles with a file that is not there', { 'surface/a.ts': "import './a.css'\nexport default 1", 'surface/a.css': 'b{background:url(c.png)}' }, 'c.png is not a file in surface/assets/'],
  ['too many', Object.fromEntries(Array.from({ length: 9 }, (_, at) => [`surface/a${at}.ts`, 'export default 1'])), 'the most is 8'],
])('%s is refused with the reason', async (_, files, reason) => {
  Object.entries(files).forEach(([path, text]) => put(path, text))
  await expect(run()).rejects.toThrow(reason)
})

test('asked again it reads what changed, what came and what went', async () => {
  put('surface/editor.ts', "import { word } from './shared/word.ts'\nexport default () => word")
  put('surface/shared/word.ts', "export const word = 'first'")
  await run()
  put('surface/shared/word.ts', "export const word = 'second'")
  put('surface/viewer.ts', 'export default 1')

  expect(await run()).toEqual({ editor: { script: 'editor.js' }, viewer: { script: 'viewer.js' } })
  expect(built('editor.js')).toContain('second')

  rmSync(join(root, 'surface/viewer.ts'))
  expect(await run()).toEqual({ editor: { script: 'editor.js' } })
  expect(readdirSync(join(root, 'out/assets'))).toEqual(['editor.js'])
})

test('a mistake names its file and line, and the repaired script is built', async () => {
  put('surface/editor.ts', 'export default 1\nconst = 2')
  await expect(run()).rejects.toThrow(/surface\/editor\.ts:2:/)

  put('surface/editor.ts', 'export default 2')
  expect(await run()).toEqual({ editor: { script: 'editor.js' } })
})

test('the look of a.cloud stands before the styles of the app and needs no file of its own', async () => {
  put('surface/list.ts', "import '@a-cloud/ui/surface.css'\nimport './list.css'\nimport { icon } from '@a-cloud/ui/surface'\nexport default () => icon('star')")
  put('surface/list.css', '.mine { color: var(--primary) }')
  await run()

  const styles = built('list.css')
  expect(styles.indexOf('.ac-button')).toBeGreaterThan(-1)
  expect(styles.indexOf('.mine')).toBeGreaterThan(styles.indexOf('.ac-button'))
  expect(readdirSync(join(root, 'out/assets')).sort()).toEqual(['list.css', 'list.js'])
})

test('a linked kit draws with the React of the plugin, not with its own', async () => {
  for (const [folder, whose] of [['node_modules', 'plugin'], ['kit/node_modules', 'kit']]) {
    put(`${folder}/react/package.json`, '{ "name": "react", "main": "index.js" }')
    put(`${folder}/react/index.js`, `export const whose = 'react of the ${whose}'`)
  }
  put('kit/bar.js', "import { whose } from 'react'\nexport const bar = () => whose")
  put('surface/editor.ts', "import { whose } from 'react'\nimport { bar } from '../kit/bar.js'\nexport default () => [whose, bar()]")
  await run()

  expect(built('editor.js')).toContain('react of the plugin')
  expect(built('editor.js')).not.toContain('react of the kit')
})
