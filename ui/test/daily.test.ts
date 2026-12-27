import { safeParse } from 'valibot'
import { expect, test } from 'vitest'
import { contract } from '../src/contract.ts'
import { missing, UI_LEVEL } from '../src/level.ts'
import type { WireNode } from '../src/protocol.ts'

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

test('a time field may be told the clock, and an older cloud is asked for a newer level', () => {
  const field = { label: 'At', value: '16:00', clock: '24' }
  expect(safeParse(contract.TimeField.props, field).success).toBe(true)
  expect(safeParse(contract.TimeField.props, { ...field, clock: '13' }).success).toBe(false)
  expect(missing([[2, 'TimeField', field, [], []]], 100)).toBe('TimeField.clock')
  expect(missing([[2, 'TimeField', { label: 'At', value: '', compact: true }, [], []]], 100)).toBe('TimeField.compact')
})

test('a panel may have a main action and a form a formatted text, and an older cloud is asked for a newer level', () => {
  const panel = { label: 'Event', actions: [{ id: 'save', label: 'Save', primary: true }] }
  const more = { label: 'Event', menu: [{ id: 'delete', label: 'Delete', danger: true }] }
  const text = { label: 'Notes', value: null, variant: 'field' }
  expect(safeParse(contract.SidePanel.props, panel).success).toBe(true)
  expect(safeParse(contract.RichText.props, text).success).toBe(true)
  expect(safeParse(contract.SidePanel.props, more).success).toBe(true)
  expect([missing([[2, 'SidePanel', more, ['choose'], []]], 100), missing([[2, 'Button', { variant: 'quiet' }, [], ['More']]], 100), missing([[2, 'Button', { expanded: false }, [], ['More']]], 100)]).toEqual(['SidePanel.menu', 'Button.quiet', 'Button.expanded'])
  expect([missing([[2, 'SidePanel', panel, [], []]], 100), missing([[2, 'RichText', text, [], []]], 100)]).toEqual(['SidePanel.primary', 'RichText.variant'])
})

test.each(['+', 'mod+p', 'mod+z', 'mod+shift+z'])('a page may listen for %s on a server that knows it', (keys) => {
  const wire: WireNode = [2, 'Hotkey', { keys, label: 'Do' }, ['press'], []]
  expect(safeParse(contract.Hotkey.props, wire[2]).success).toBe(true)
  expect([missing([wire], 100), missing([wire], 101)]).toEqual(['Hotkey.edits', null])
})
