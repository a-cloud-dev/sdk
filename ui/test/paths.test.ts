import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { afterEach, beforeEach, expect, test } from 'vitest'
// @ts-expect-error a script without types
import { pathsOf } from '../bin/paths.mjs'

const here = fileURLToPath(new URL('.', import.meta.url))
let root = ''

const put = (text: string) => {
  mkdirSync(join(root, 'page'), { recursive: true })
  writeFileSync(join(root, 'page/tsconfig.json'), text)
}

beforeEach(() => {
  root = mkdtempSync(join(here, '.paths-'))
})
afterEach(() => rmSync(root, { recursive: true, force: true }))

test('a page without paths has none', () => {
  expect(pathsOf(root)).toEqual({})
  put('{}')
  expect(pathsOf(root)).toEqual({})
})

test('a name leads to its folder, as the editor sees it', () => {
  put('{ "compilerOptions": { "paths": { "@/*": ["../shared/*"] } } }')
  expect(pathsOf(root)).toEqual({ '@': join(root, 'shared') })
})

test('what the build could not follow is refused in words', () => {
  put('{ "compilerOptions": { "paths": { "one": ["./one.ts"] } } }')
  expect(() => pathsOf(root)).toThrow('write it as "name/*": ["folder/*"]')
  put('{ // a word\n}')
  expect(() => pathsOf(root)).toThrow('leave out comments')
})
