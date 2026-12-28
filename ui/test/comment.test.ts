import { safeParse } from 'valibot'
import { expect, test } from 'vitest'
import { contract } from '../src/contract.ts'
import { missing, UI_LEVEL } from '../src/level.ts'

const { props } = contract.Comment

test('a comment has an author, and may have a time, marks, a quote and actions', () => {
  const full = { author: 'Mira', avatar: { file: 'mira' }, at: 1_798_000_000, edited: true, marks: [{ kind: 'tag', label: 'Team only' }], quote: 'the north quay', current: true, actions: [{ id: 'edit', icon: 'edit', label: 'Edit' }] }
  expect(safeParse(props, full).success).toBe(true)
  expect(safeParse(props, {}).success).toBe(false)
  expect(safeParse(props, { author: 'Mira', at: 'yesterday' }).success).toBe(false)
})

test('a cloud without comments says so', () => {
  expect(missing([[2, 'Comment', { author: 'Mira' }, [], []]], 127)).toBe('Comment')
  expect(missing([[2, 'Comment', { author: 'Mira' }, [], []]], UI_LEVEL)).toBeNull()
})
