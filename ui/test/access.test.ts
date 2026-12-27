import { safeParse } from 'valibot'
import { expect, test } from 'vitest'
import { contract } from '../src/contract.ts'
import { missing, UI_LEVEL } from '../src/level.ts'

const { props, events } = contract.Access
const pia = { id: 'user:2', title: 'Pia Nord' }

test('access takes people and groups, with roles or without', () => {
  expect(safeParse(props, { entries: [pia] }).success).toBe(true)
  expect(safeParse(props, { roles: [{ value: 'read', label: 'Can read' }], owner: pia, entries: [{ ...pia, role: 'read' }, { id: 'group:1', title: 'Crew', group: true, role: 'read' }], found: { query: 'le', people: [{ id: 'user:3', title: 'Lea' }] } }).success).toBe(true)
  expect(safeParse(props, { entries: Array.from({ length: 201 }, () => pia) }).success).toBe(false)
})

test('it says who and as what', () => {
  expect(safeParse(events.add, { id: 'user:3', role: 'read' }).success).toBe(true)
  expect(safeParse(events.add, { id: 'user:3' }).success).toBe(true)
  expect(safeParse(events.role, { id: 'user:3' }).success).toBe(false)
})

test('a cloud without it says so', () => {
  expect(missing([[2, 'Access', { entries: [] }, [], []]], 109)).toBe('Access')
  expect(missing([[2, 'Access', { entries: [] }, [], []]], UI_LEVEL)).toBeNull()
})
