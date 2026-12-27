import { safeParse } from 'valibot'
import { expect, test } from 'vitest'
import { createElement } from 'react'
import { ListColumn, Page, Text } from '../src/components.ts'
import { contract } from '../src/contract.ts'
import { applyCommit, emptyTree } from '../src/check.ts'
import { useNarrow } from '../src/hooks.ts'
import { missing } from '../src/level.ts'
import type { WireNode } from '../src/protocol.ts'
import { definePlugin } from '../src/runtime.ts'
import { openPage } from '../src/testing.ts'

test('a page hears whether its window is narrow, and hears it change', async () => {
  const Width = () => createElement(Page, { title: 'x' }, createElement(Text, null, useNarrow() ? 'narrow' : 'wide'))
  definePlugin({ views: { Width } })
  const page = await openPage({ view: 'Width', narrow: true })
  expect(page.all('Text')[0]?.children).toEqual(['narrow'])
  await page.resize(false)
  expect(page.all('Text')[0]?.children).toEqual(['wide'])
  page.close()
})

test('a page has a column for its list, and a row says there is something new', () => {
  expect(safeParse(contract.ListColumn.props, { label: 'Rooms', open: true }).success).toBe(true)
  expect(safeParse(contract.ListItem.props, { title: 'Harbour', strong: true }).success).toBe(true)
  const inside = { nodes: [[1, 'Page', { title: 'x' }, [], [2]], [2, 'Stack', {}, [], [3]], [3, 'ListColumn', { label: 'Rooms' }, [], []]] as const, roots: [1] }
  expect(() => applyCommit(emptyTree, { roots: [1], nodes: inside.nodes.map((node) => [node[0], node[1], { ...node[2] }, [...node[3]], [...node[4]]]) }, () => true, 'strict')).toThrow('ListColumn is not allowed here')
  expect([missing([[1, 'ListColumn', { label: 'Rooms' }, [], []]], 69), missing([[1, 'ListItem', { title: 'x', strong: true }, [], []]], 69), typeof ListColumn]).toEqual(['ListColumn', 'ListItem.strong', 'function'])
})

test('a small month stands in the side bar of a page, and nothing else but entries does', () => {
  const held = (wire: WireNode) => applyCommit(emptyTree, { roots: [1], nodes: [[1, 'Page', { title: 'x' }, [], [2]], [2, 'NavSection', {}, [], [3]], wire] }, () => true, 'strict')
  expect(() => held([3, 'MonthPicker', { label: 'Go to a date', value: '2027-06-14' }, ['change'], []])).not.toThrow()
  expect(() => held([3, 'Text', {}, [], ['June']])).toThrow('Text is not allowed here')
})
