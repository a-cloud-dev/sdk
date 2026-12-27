import { safeParse } from 'valibot'
import { expect, test } from 'vitest'
import { contract } from '../src/contract.ts'
import { missing, UI_LEVEL } from '../src/level.ts'

const { props, events, children } = contract.SelectionBar

test('the bar for chosen rows takes a number, all there are, and its actions', () => {
  expect(safeParse(props, { count: 3, total: 1200 }).success).toBe(true)
  expect(safeParse(props, { count: 0 }).success).toBe(true)
  expect(safeParse(props, { count: -1 }).success).toBe(false)
  expect(safeParse(props, { count: 1.5 }).success).toBe(false)
  expect(children).toBe('nodes')
  expect(Object.keys(events)).toEqual(['all', 'clear'])
})

test('a cloud without it says so', () => {
  expect(missing([[2, 'SelectionBar', { count: 1 }, [], []]], 108)).toBe('SelectionBar')
  expect(missing([[2, 'SelectionBar', { count: 1 }, [], []]], UI_LEVEL)).toBeNull()
})
