import * as v from 'valibot'
import { expect, test } from 'vitest'
import { applyCommit, emptyTree } from '../src/check.ts'
import { contract } from '../src/contract.ts'
import { missing, UI_LEVEL } from '../src/level.ts'
import type { WireNode } from '../src/protocol.ts'

const NEW: [string, WireNode][] = [
  ['NavItem.stays', [2, 'NavItem', { label: 'More labels', stays: true }, ['press'], []]],
  ['Dialog.cancel', [2, 'Dialog', { title: 'Cancel the event?', open: true, confirm: { label: 'Cancel the event', danger: true }, cancel: 'Keep it' }, ['close', 'confirm'], []]],
  ['MultiSelectField.compact', [2, 'MultiSelectField', { label: 'Labels', values: [], options: [], compact: true }, ['change'], []]],
  ['MultiSelectField.some', [2, 'MultiSelectField', { label: 'Labels', values: ['a'], some: ['b'], options: [{ value: 'a', label: 'A' }, { value: 'b', label: 'B' }] }, ['turn'], []]],
  ['MultiSelectField.turn', [2, 'MultiSelectField', { label: 'Labels', values: [], options: [] }, ['turn'], []]],
  ['MultiSelectField.open', [2, 'MultiSelectField', { label: 'Labels', values: [], options: [], open: false }, ['change', 'close'], []]],
  ['MultiSelectField.autoFocus', [2, 'MultiSelectField', { label: 'Labels', values: [], options: [], autoFocus: true }, ['change'], []]],
  ['DateField.autoFocus', [2, 'DateField', { label: 'Due', value: '', autoFocus: true }, ['change'], []]],
  ['ListItem.indent', [2, 'ListItem', { title: 'Paint the pier', indent: true }, [], []]],
  ['ListItem.indent', [2, 'ListItem', { title: 'Paint the pier' }, ['indent'], []]],
  ['ListItem.rename', [2, 'ListItem', { title: 'Paint the pier' }, ['rename'], []]],
  ['ListItem.node', [2, 'ListItem', { title: 'Quay.pdf', node: '7', version: 'a1' }, [], []]],
  ['ListItem.remove', [2, 'ListItem', { title: 'Quay.pdf' }, ['remove'], []]],
  ['Attachments.node', [2, 'Attachments', { files: [{ id: 'a', name: 'Quay.pdf', node: '7', version: 'a1' }] }, [], []]],
  ['Calendar.icon', [2, 'Calendar', { label: 'Harbour', view: 'week', date: '2026-12-30', entries: [{ id: 'a', title: 'Lea is on leave', icon: 'bookmark', start: '2026-12-30', end: '2026-12-31', allDay: true }] }, [], []]],
  ['PeopleField.blocked', [2, 'PeopleField', { label: 'Guests', value: [], found: { query: 'cr', people: [{ id: 'crew', title: 'Crew', blocked: '104 people, at most 99' }] } }, ['change', 'search'], []]],
  ['Menu.to', [2, 'Menu', { label: 'More', items: [{ id: 'map', label: 'Map', to: 'https://maps.example.org/' }] }, [], []]],
  ['Menu.to', [2, 'Menu', { label: 'More', items: [{ id: 'go', label: 'Go to', items: [{ id: 'quay', label: 'Quay', to: '/quay' }] }] }, [], []]],
  ['Menu.to', [2, 'NavAction', { label: 'New', items: [{ id: 'quay', label: 'Quay', to: '/quay/new' }] }, [], []]],
  ['FileActions.only', [2, 'FileActions', { node: '42', only: 'share' }, [], []]],
  ['TextField.secret', [2, 'TextField', { label: 'Password', value: '', secret: true }, ['change'], []]],
]

test.each(NEW)('%s is known from level 138 on', (name, node) => {
  const [, type, props] = node
  const known = Object.entries(contract).find(([one]) => one === type)?.[1]
  expect(known && v.is(known.props, props)).toBe(true)
  expect(missing([node], 137)).toBe(name)
  expect(missing([node], UI_LEVEL)).toBeNull()
})

test('a title that was typed is never empty, and a file of Files has a number', () => {
  const { props, events } = contract.ListItem
  expect(v.is(events.rename, 'Paint the pier')).toBe(true)
  expect(v.is(events.rename, '')).toBe(false)
  expect(v.is(events.indent, false)).toBe(true)
  expect(v.is(props, { title: 'Quay.pdf', node: 'quay' })).toBe(false)
})

test('an entry of a menu leads to the plugin or out of a.cloud, and nowhere else', () => {
  const led = (to: string) => () => applyCommit(emptyTree, { nodes: [[2, 'Menu', { label: 'More', items: [{ id: 'go', label: 'Go', to }] }, [], []]], roots: [2] }, (path) => path.startsWith('/'))
  expect(led('/quay')).not.toThrow()
  expect(led('https://maps.example.org/')).not.toThrow()
  expect(led('javascript:alert(1)')).toThrow('link leaves the plugin')
})
