import { safeParse } from 'valibot'
import { expect, test } from 'vitest'
import { contract } from '../src/contract.ts'
import { missing, UI_LEVEL } from '../src/level.ts'

const { props, events } = contract.Reactions

test('reactions say who gave which sign', () => {
  expect(safeParse(props, { given: [{ sign: '👍', count: 2, mine: true, people: ['Mira', 'Pia'] }] }).success).toBe(true)
  expect(safeParse(props, { given: [{ sign: '👍', count: 0 }] }).success).toBe(false)
  expect(safeParse(props, { given: [{ sign: '', count: 1 }] }).success).toBe(false)
  expect(safeParse(events.react, { sign: '👩‍💻', given: true }).success).toBe(true)
})

test('a cloud without them says so', () => {
  expect(missing([[2, 'Reactions', { given: [] }, [], []]], 110)).toBe('Reactions')
  expect(missing([[2, 'Reactions', { given: [] }, [], []]], UI_LEVEL)).toBeNull()
})
