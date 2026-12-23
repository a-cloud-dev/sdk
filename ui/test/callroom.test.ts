import { safeParse } from 'valibot'
import { expect, test } from 'vitest'
import { contract } from '../src/contract.ts'
import { missing } from '../src/level.ts'

test('a call takes a room and no ticket, address or token', () => {
  expect(safeParse(contract.CallRoom.props, { room: '!a', title: 'A', to: '/room/1' }).success).toBe(true)
  expect(safeParse(contract.CallRoom.props, { room: '!a', title: 'A', token: 'x' }).success).toBe(false)
  expect(missing([[2, 'CallRoom', { room: '!a', title: 'A' }, [], []]], 42)).toBe('CallRoom')
})
