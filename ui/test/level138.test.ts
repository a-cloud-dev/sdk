import * as v from 'valibot'
import { expect, test } from 'vitest'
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
