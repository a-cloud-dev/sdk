import { safeParse } from 'valibot'
import { expect, test } from 'vitest'
import { contract } from '../src/contract.ts'
import { missing } from '../src/level.ts'
import type { WireNode } from '../src/protocol.ts'

const node = (type: string, props: Record<string, unknown>): WireNode => [1, type, props, [], []]

test('a board takes a title inside a column and colours its cards', () => {
  const props = { label: 'Sprint', columns: [{ id: 'todo', title: 'To do', add: 'Add an issue' }], cards: [{ id: '1', column: 'todo', title: 'Login', signal: 'red' }] }

  expect(safeParse(contract.Board.props, props).success).toBe(true)
  expect(safeParse(contract.Board.events.quickAdd, { column: 'todo', title: 'Login' }).success).toBe(true)
})

test('a read text is ticked and a text can ask for the focus', () => {
  expect(safeParse(contract.RichText.props, { label: 'Page', value: null, readOnly: true, autoFocus: true }).success).toBe(true)
  expect(safeParse(contract.RichText.events.check, null).success).toBe(true)
})

test('an older server is named what it lacks', () => {
  expect(missing([node('RichText', { autoFocus: true })], 22)).toBe('RichText.autoFocus')
  expect(missing([node('Board', { cards: [{ id: '1', signal: 'red' }] })], 22)).toBe('Board.cardSignal')
  expect(missing([node('Board', { columns: [{ signal: 'red' }], cards: [] })], 22)).toBeNull()
})
