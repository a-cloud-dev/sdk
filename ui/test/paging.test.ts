import { safeParse } from 'valibot'
import { expect, test } from 'vitest'
import { contract } from '../src/contract.ts'
import { missing, UI_LEVEL } from '../src/level.ts'

test('a list says which rows it shows and hears which page is wanted', () => {
  const page = { from: 51, to: 100, total: 213 }
  expect(safeParse(contract.List.props, { page }).success).toBe(true)
  expect(safeParse(contract.List.props, { page: { from: 51 } }).success).toBe(false)
  expect(safeParse(contract.List.events.page, 'next').success).toBe(true)
  expect(safeParse(contract.List.events.page, 3).success).toBe(false)
  expect(missing([[2, 'List', { page }, [], []]], 134)).toBe('List.page')
  expect(missing([[2, 'List', { page }, [], []]], UI_LEVEL)).toBeNull()
})

test('wrapping rows and fitting selects need level 136', () => {
  expect(safeParse(contract.ListItem.props, { title: 'Meeting', wrap: true }).output).toMatchObject({ wrap: true })
  expect(safeParse(contract.Select.props, { label: 'Day', value: 'a', options: [{ label: 'Today', value: 'a' }], fit: true }).output).toMatchObject({ fit: true })
  expect(missing([[1, 'ListItem', { wrap: true }, [], []]], 135)).toBe('ListItem.wrap')
  expect(missing([[1, 'Select', { fit: true }, [], []]], 135)).toBe('Select.fit')
})
