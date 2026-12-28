import { expect, test } from 'vitest'
import * as v from 'valibot'
import { applyCommit, emptyTree } from '../src/check.ts'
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

const row = (mark: object): WireNode => [2, 'ListItem', { id: 'a', title: 'Berth', trailing: [mark] }, [], []]
const menu = (copy: unknown): WireNode => [2, 'Menu', { label: 'More', items: [{ id: 'a', label: 'Copy', copy }] }, [], []]

test.each([{ value: 'open' }, { day: null }, { day: '2026-07-01', marks: [] }, { text: '3', edit: true }])('a mark of a row is chosen in place, %o', (told) => {
  expect(applyCommit(emptyTree, { nodes: [row({ key: 'state', ...told })], roots: [2] }, () => true).nodes.size).toBe(1)
  expect(missing([row({ key: 'state', ...told })], 124)).toBe('ListItem.edit')
})

test('a row of actions that stays is known from level 126 on', () => {
  expect(missing([[2, 'Row', { stays: true }, [], []]], 125)).toBe('Row.stays')
  expect(missing([[2, 'Row', { stays: true }, [], []]], UI_LEVEL)).toBeNull()
})

test('the contents beside a text are known from level 126 on', () => {
  const text: WireNode = [2, 'RichText', { label: 'Page', value: null, readOnly: true, contents: 'beside' }, [], []]
  expect(missing([text], 125)).toBe('RichText.contents')
  expect(missing([text], UI_LEVEL)).toBeNull()
})

test('tabs beside a title are known from level 126 on', () => {
  expect(missing([[2, 'AppHeader', { title: 'Crew', tabs: 'beside' }, [], []]], 125)).toBe('AppHeader.tabs')
  expect(missing([[2, 'AppHeader', { title: 'Crew', tabs: 'beside' }, [], []]], UI_LEVEL)).toBeNull()
})

test('tools only for marked text are known from level 126 on', () => {
  const short: WireNode = [2, 'RichText', { label: 'Comment', value: null, variant: 'field', tools: 'marked' }, ['change'], []]
  expect(missing([short], 125)).toBe('tools:marked')
  expect(missing([short], UI_LEVEL)).toBeNull()
})

test('words are copied as they stand, also a long text and one that begins like an address', () => {
  const long = { text: `/not an address ${'x'.repeat(50_000)}` }
  expect(applyCommit(emptyTree, { nodes: [menu(long)], roots: [2] }, () => false).nodes.get(2)?.props).toMatchObject({ items: [{ copy: long }] })
  expect(missing([menu(long)], 124)).toBe('copy:text')
})

test('an address that is too long to copy is left out and its entry stays', () => {
  expect(applyCommit(emptyTree, { nodes: [menu(`/${'x'.repeat(2500)}`)], roots: [2] }, () => true, 'lenient', () => undefined).nodes.get(2)?.props).toEqual({ label: 'More', items: [{ id: 'a', label: 'Copy' }] })
})

test('only true, false and some are ticks, and a mark stands at the end only on a card', () => {
  expect(v.is(contract.Checkbox.props, { label: 'Read', checked: 'all' })).toBe(false)
  expect(v.is(contract.ListItem.props, { title: 'Weekly', trailing: [face] })).toBe(false)
  expect(v.is(contract.Board.props, board(face))).toBe(true)
})
