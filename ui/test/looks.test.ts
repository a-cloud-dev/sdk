import { readFileSync } from 'node:fs'
import { createElement } from 'react'
import { expect, test } from 'vitest'
import { GLYPHS } from '../src/glyphs.ts'
import { iconAttributes, iconMarkup } from '../src/icon.ts'
import { ICONS } from '../src/marks.ts'
import { Icon } from '../src/surfaceReact.ts'

const styles = readFileSync(new URL('../src/surface.css', import.meta.url), 'utf8').replace(/url\("[^"]*"\)/g, '')

test('the look of a surface names no colour and no size of its own, only those a.cloud hands over', () => {
  expect(styles.match(/#[0-9a-f]{3,8}\b|rgba?\(|\d(rem|em)\b/gi)).toBeNull()
  expect([...new Set(styles.match(/\d+px/g))].sort()).toEqual(['1px', '2px', '3px'])
})

test('one class of an app is enough to change a part', () => {
  const selectors = [...styles.matchAll(/(?:^|[}\n])\s*(\.ac-[^{]+)\{/g)].flatMap(([, list = '']) => list.replace(/:where\([^)]*\)/g, '').split(','))
  const strong = selectors.map((one) => one.trim()).filter((one) => (one.match(/\./g) ?? []).length > 1)
  expect(strong.sort()).toEqual(['.ac-icon-button.ac-large', '.ac-row + .ac-row'])
})

test('every icon a page knows is drawn in a surface', () => {
  expect(Object.keys(GLYPHS).sort()).toEqual([...ICONS].sort())
  for (const name of ICONS) expect(iconMarkup(name), name).toMatch(/^<(path|circle|rect|line|polyline|polygon|ellipse) /)
})

test('an icon has the stroke of the pages, a mark of a file its own colours', () => {
  expect(iconAttributes('star', { filled: true })).toMatchObject({ width: 16, viewBox: '0 0 24 24', fill: 'currentColor', stroke: 'currentColor', 'stroke-width': 1.75 })
  expect(iconAttributes('pdf', { size: 20 })).toMatchObject({ width: 20, viewBox: '0 0 64 64', stroke: 'none' })
})

test('a surface that draws with React gets the same picture', () => {
  const { type, props } = Icon({ name: 'star', size: 18 })
  expect(type).toBe('svg')
  expect(props).toEqual(createElement('svg', { width: 18, height: 18, viewBox: '0 0 24 24', fill: 'none', stroke: 'currentColor', strokeWidth: 1.75, strokeLinecap: 'round', strokeLinejoin: 'round', 'aria-hidden': true, focusable: false, dangerouslySetInnerHTML: { __html: GLYPHS.star } }).props)
})

test('a finger finds 44 pixels where a.cloud draws, and an app says where else', () => {
  const [, coarse = ''] = /@media \(pointer: coarse\) \{\n([\s\S]*?)\n\}/.exec(styles) ?? []
  const roomy = coarse.split('\n').filter((line) => line.includes('min-height: calc(var(--spacing) * 11)'))
  expect(roomy.map((line) => line.split('{')[0]?.trim())).toEqual(['.ac-touch', '.ac-row', '.ac-selection-bar :where(button)'])
  expect(styles.replace(coarse, '')).not.toContain('.ac-touch')
})
