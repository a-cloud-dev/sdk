import { safeParse } from 'valibot'
import { expect, test } from 'vitest'
import { applyCommit, emptyTree, Refused } from '../src/check.ts'
import { contract } from '../src/contract.ts'
import { missing } from '../src/level.ts'
import type { WireNode } from '../src/protocol.ts'

const node = (type: string, props: Record<string, unknown>): WireNode => [1, type, props, [], []]

const takes = (keys: string, events: string[] = ['press'], group?: string) => {
  try {
    applyCommit(emptyTree, { nodes: [[1, 'Page', { title: 'x' }, [], [2]], [2, 'Hotkey', { keys, label: 'Send', ...(group && { group }) }, events, []]], roots: [1] }, () => true, 'strict')
    return true
  } catch (cause) {
    if (cause instanceof Refused) return false
    throw cause
  }
}

test('sending keys are enter with the command key, with or without shift', () => {
  expect(['enter', 'mod+enter', 'mod+shift+enter'].map((keys) => takes(keys))).toEqual([true, true, true])
  expect(['mod+s', 'shift+enter', 'mod+'].map((keys) => takes(keys))).toEqual([false, false, false])
})

test('a table has a current row and a second line in a cell', () => {
  const props = { label: 'Issues', columns: [{ key: 'name', title: 'Name' }], rows: [{ id: '1', cells: [{ text: 'Login', below: 'Open' }] }], current: '1' }

  expect(safeParse(contract.Table.props, props).success).toBe(true)
})

test('an older server is named what it lacks', () => {
  expect(missing([node('Hotkey', { keys: 'mod+enter' })], 16)).toBe('Hotkey.mod')
  expect(missing([[1, 'Hotkey', { keys: 'g b' }, ['press'], []]], 16)).toBeNull()
  expect(missing([node('Table', { current: '1' })], 16)).toBe('Table.current')
  expect(missing([node('Table', { rows: [{ cells: [{ text: 'a', below: 'b' }] }] })], 16)).toBe('Table.below')
  expect(missing([node('Table', { current: '1' })], 18)).toBeNull()
})

test('a key that is only told may be any key, one that is pressed only those a page may take', () => {
  const told = ['c', '#', '* a', 'mod+shift+x', 'alt+n', 'alt+shift+down', 'shift+alt+a', 'shift+enter', 'delete', 'arrows', 'f2', 'mod+alt+u', 'mod+.']
  expect(told.filter((keys) => !takes(keys, []))).toEqual([])
  expect(told.filter((keys) => takes(keys))).toEqual(['c', '#', '* a'])
  expect(takes('g b', ['press'], 'Go')).toBe(true)
  expect(['', 'mod+', 'abc', 'hyper+a', 'shift+mod+a', '<b>', 'a b c'].filter((keys) => takes(keys, []))).toEqual([])
})

test('an older server does not get keys that are only told, nor a dialog that asks', () => {
  expect(missing([node('Hotkey', { keys: 'c' })], 106)).toBe('Hotkey.told')
  expect(missing([[1, 'Hotkey', { keys: 'c' }, ['press'], []]], 106)).toBeNull()
  expect(missing([[1, 'Hotkey', { keys: 'c', group: 'Go' }, ['press'], []]], 106)).toBe('Hotkey.group')
  expect(missing([node('Menu', { label: 'x', items: [{ id: 'a', label: 'A', keys: 'r' }] })], 106)).toBe('Menu.keys')
  expect(missing([node('Dialog', { title: 'x', open: true, confirm: { label: 'Delete' } })], 106)).toBe('Dialog.confirm')
})
