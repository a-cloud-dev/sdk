import { safeParse } from 'valibot'
import { expect, test } from 'vitest'
import { contract } from '../src/contract.ts'
import { missing, UI_LEVEL } from '../src/level.ts'

const needing: Parameters<typeof missing>[0] = [[1, 'FilePicker', { label: 'Sign', open: true, write: 'needed' }, ['choose'], []]]

test('a picker may need to change what is chosen, and is told the answer', () => {
  const { props, events } = contract.FilePicker
  expect(safeParse(props, { label: 'Sign', open: true, write: 'needed' }).success).toBe(true)
  expect(safeParse(props, { label: 'Sign', open: true, write: 'always' }).success).toBe(false)
  expect(safeParse(events.choose, { id: 4, write: false }).success).toBe(true)
})

test('a cloud before it says what it lacks', () => {
  expect(missing(needing, 73)).toBe('FilePicker.needed')
  expect(missing(needing, UI_LEVEL)).toBeNull()
})
