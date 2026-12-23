import { safeParse } from 'valibot'
import { expect, test } from 'vitest'
import { contract } from '../src/contract.ts'
import { missing, UI_LEVEL } from '../src/level.ts'
import { mark } from '../src/marks.ts'

test('a day, a time, a timestamp and seconds are moments', () => {
  for (const value of ['2027-01-03', '14:30', '2027-01-03T14:30:00Z', '2027-01-03 14:30:00.25+01:00', 1_798_988_400]) {
    expect(safeParse(mark, { kind: 'date', value }).success, String(value)).toBe(true)
    expect(safeParse(contract.DateText.props, { value, show: 'relative' }).success, String(value)).toBe(true)
  }
})

test('words are not a moment', () => {
  for (const value of ['', 'Feb 3, 2027', '2027-13-01', '25:00']) {
    expect(safeParse(mark, { kind: 'date', value }).success, value).toBe(false)
  }
})

test('a page may be filled by its content', () => {
  expect(safeParse(contract.Page.props, { title: 'Calendar', fill: true }).success).toBe(true)
})

test('the rows of a list may line up their end marks', () => {
  expect(safeParse(contract.List.props, { aligned: true }).success).toBe(true)
  expect(missing([[2, 'List', { aligned: true }, [], []]], 47)).toBe('List.aligned')
})

test('a cloud without them says so', () => {
  expect(missing([[2, 'DateText', { value: '2027-01-03' }, [], []]], 47)).toBe('DateText')
  expect(missing([[2, 'Table', { rows: [{ id: 'a', cells: [{ kind: 'date', value: '14:30' }] }] }, [], []]], 47)).toBe('mark:date')
  expect(missing([[2, 'Page', { title: 'x', fill: true }, [], []]], 47)).toBe('Page.fill')
  expect(UI_LEVEL).toBeGreaterThanOrEqual(49)
})
