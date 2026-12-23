import { safeParse } from 'valibot'
import { expect, test } from 'vitest'
import { contract } from '../src/contract.ts'
import { missing, UI_LEVEL } from '../src/level.ts'

test('a time of day is hours and minutes, or nothing', () => {
  expect(['09:30', '23:59', '', '24:00', '9:30'].map((value) => safeParse(contract.TimeField.props, { label: 'At', value }).success)).toEqual([true, true, true, false, false])
})

test('a cloud without the new parts says so', () => {
  const used = [
    ['TimeField', { label: 'At', value: '' }],
    ['Table', { label: 'Work', columns: [], rows: [], adding: 'Add' }],
    ['Toast', { message: 'Moved', action: 'Undo' }],
    ['SidePanel', { label: 'Issue', linked: true }],
    ['Tag', { label: 'Epic', filled: true }],
  ] as const

  expect(used.map(([type, props]) => missing([[2, type, props, [], []]], 39))).toEqual(['TimeField', 'Table.adding', 'Toast.action', 'SidePanel.linked', 'mark:filled'])
  expect(UI_LEVEL).toBeGreaterThanOrEqual(41)
})
