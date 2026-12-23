import { safeParse } from 'valibot'
import { expect, test } from 'vitest'
import { contract } from '../src/contract.ts'
import { missing } from '../src/level.ts'
import type { WireNode } from '../src/protocol.ts'

const takes = (keys: string) => safeParse(contract.Hotkey.props, { keys, label: 'Send' }).success
const node = (type: string, props: Record<string, unknown>): WireNode => [1, type, props, [], []]

test('sending keys are enter with the command key, with or without shift', () => {
  expect(['enter', 'mod+enter', 'mod+shift+enter'].map(takes)).toEqual([true, true, true])
  expect(['mod+s', 'shift+enter', 'mod+'].map(takes)).toEqual([false, false, false])
})

test('a table has a current row and a second line in a cell', () => {
  const props = { label: 'Issues', columns: [{ key: 'name', title: 'Name' }], rows: [{ id: '1', cells: [{ text: 'Login', below: 'Open' }] }], current: '1' }

  expect(safeParse(contract.Table.props, props).success).toBe(true)
})

test('an older server is named what it lacks', () => {
  expect(missing([node('Hotkey', { keys: 'mod+enter' })], 16)).toBe('Hotkey.mod')
  expect(missing([node('Hotkey', { keys: 'g b' })], 16)).toBeNull()
  expect(missing([node('Table', { current: '1' })], 16)).toBe('Table.current')
  expect(missing([node('Table', { rows: [{ cells: [{ text: 'a', below: 'b' }] }] })], 16)).toBe('Table.below')
  expect(missing([node('Table', { current: '1' })], 18)).toBeNull()
})
