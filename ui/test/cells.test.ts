import { safeParse } from 'valibot'
import { expect, test } from 'vitest'
import { contract } from '../src/contract.ts'
import { missing, UI_LEVEL } from '../src/level.ts'

const table = { label: 'Hours', columns: [{ key: 'mon', title: 'Mon' }], rows: [{ id: 'a', cells: [{ text: '2', edit: true }] }] }

test('a cell of a table may be typed into', () => {
  expect(safeParse(contract.Table.props, table).success).toBe(true)
  expect(safeParse(contract.Table.events.edit, { row: 'a', column: 'mon', text: '3' }).success).toBe(true)
})

test('a chip may show a face in place of its words', () => {
  expect(safeParse(contract.ToggleChip.props, { label: 'Pia Nord', pressed: true, mark: { kind: 'avatar', name: 'Pia Nord' } }).success).toBe(true)
})

test('a cloud without them says so', () => {
  expect(missing([[2, 'Table', table, [], []]], 51)).toBe('Table.edit')
  expect(missing([[2, 'ToggleChip', { label: 'x', pressed: false, mark: { kind: 'avatar', name: 'x' } }, [], []]], 51)).toBe('ToggleChip.mark')
  expect(UI_LEVEL).toBeGreaterThanOrEqual(52)
})
