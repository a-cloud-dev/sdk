import { createElement } from 'react'
import { safeParse } from 'valibot'
import { expect, test } from 'vitest'
import { contract } from '../src/contract.ts'
import { Access, Page } from '../src/components.ts'
import { missing, UI_LEVEL } from '../src/level.ts'
import { definePlugin } from '../src/runtime.ts'
import { openPage } from '../src/testing.ts'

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
  expect(missing([[2, 'Access', { entries: [], first: 'read' }, [], []]], 118)).toBe('Access.first')
  expect(missing([[2, 'Table', { label: 'People', rows: [], columns: [{ key: 'mail', title: 'Mail', grow: 'small' }] }, [], []]], 118)).toBe('Table.small')
  expect(missing([[2, 'Table', { label: 'People', rows: [], columns: [{ key: 'mail', title: 'Mail', grow: true }] }, [], []]], 118)).toBeNull()
})

const crowd = Array.from({ length: 300 }, (_, at) => ({ id: `user:${at}`, title: `Person ${at}` }))
definePlugin({ views: { Crowd: ({ total }: { total?: number }) => createElement(Page, { title: 'Harbour' }, createElement(Access, { label: 'Can see', entries: crowd, total })) } })

test('of three hundred people the first two hundred are shown and all are counted', async () => {
  const page = await openPage({ view: 'Crowd' })
  expect(page.find('Access').props).toMatchObject({ total: 300, entries: crowd.slice(0, 200) })
  page.close()
  const counted = await openPage({ view: 'Crowd', data: { total: 1200 } })
  expect(counted.find('Access').props.total).toBe(1200)
  counted.close()
})
