import { expect, test } from 'vitest'
import * as v from 'valibot'
import { contract } from '../src/contract.ts'
import { missing, UI_LEVEL } from '../src/level.ts'
import type { WireNode } from '../src/protocol.ts'

const board = (mark: object) => ({ label: 'Board', columns: [{ id: 'a', title: 'A' }], cards: [{ id: 'c', column: 'a', title: 'C', marks: [mark] }] })
const face = { kind: 'avatar', name: 'Lea Berg', end: true }

const NEW: [string, WireNode][] = [
  ['checked:some', [2, 'ListItem', { title: 'Weekly', checked: 'some' }, ['check'], []]],
  ['checked:some', [2, 'Checkbox', { label: 'Read', checked: 'some' }, ['change'], []]],
  ['ListItem.expanded', [2, 'ListItem', { title: 'Weekly', expanded: false }, ['press'], []]],
  ['Row.cross', [2, 'Row', { cross: 'end' }, [], []]],
  ['icon:smile', [2, 'IconButton', { icon: 'smile', label: 'Add reaction' }, ['press'], []]],
  ['icon:muted', [2, 'ListItem', { title: 'Harbour crew', trailing: [{ kind: 'icon', icon: 'muted', label: 'Muted' }] }, [], []]],
  ['mark:end', [2, 'Board', board(face), [], []]],
]

test.each(NEW)('%s is known from level 123 on', (name, node) => {
  const [, type, props] = node
  const known = Object.entries(contract).find(([one]) => one === type)?.[1]
  expect(known && v.is(known.props, props)).toBe(true)
  expect(missing([node], 122)).toBe(name)
  expect(missing([node], UI_LEVEL)).toBeNull()
})

const NEWER: [string, WireNode][] = [
  ['KeyHelp', [2, 'KeyHelp', { open: true }, ['close'], []]],
  ['PeopleField.most', [2, 'PeopleField', { label: 'Assignee', value: [], most: 1 }, ['change'], []]],
  ['ListItem.lines', [2, 'ListItem', { title: 'Report', lines: 2 }, [], []]],
]

test.each(NEWER)('%s is known from level 124 on', (name, node) => {
  expect(missing([node], 123)).toBe(name)
  expect(missing([node], UI_LEVEL)).toBeNull()
})

test('only true, false and some are ticks, and a mark stands at the end only on a card', () => {
  expect(v.is(contract.Checkbox.props, { label: 'Read', checked: 'all' })).toBe(false)
  expect(v.is(contract.ListItem.props, { title: 'Weekly', trailing: [face] })).toBe(false)
  expect(v.is(contract.Board.props, board(face))).toBe(true)
})
