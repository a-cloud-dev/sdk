import { createElement } from 'react'
import { expect, test } from 'vitest'
import { Callout, Page, Table } from '../src/components.ts'
import { definePlugin } from '../src/runtime.ts'
import { openPage } from '../src/testing.ts'

const columns = [{ key: 'name', title: 'Name', sortable: true }]

function Backlog({ count = 1000 }: { count?: number }) {
  const rows = Array.from({ length: count }, (_, at) => ({ id: `${at}`, cells: [`Issue ${at}`] }))
  return createElement(Page, { title: 'Backlog' }, createElement(Table, { label: 'Issues', columns, rows }))
}

definePlugin({ views: { Backlog, Noted: () => createElement(Noted) } })

test('a thousand rows go to the server in one table', async () => {
  const page = await openPage({ view: 'Backlog' })

  expect(page.find('Table', 'Issues').props.rows).toHaveLength(1000)
  page.close()
})

test('an older server says which element it lacks', async () => {
  const page = await openPage({ view: 'Backlog', server: 13 })

  expect(page.all('Table')).toEqual([])
  expect(page.find('Empty').props).toEqual({
    title: 'This page needs a newer a.cloud',
    body: 'It uses Table, which this server does not have yet. Ask your administrator to update it.',
  })
  page.close()
})

function Noted() {
  return createElement(Page, { title: 'Notes' }, createElement(Callout, { children: 'Two issues are open' }))
}

test('plain words stand in a callout', async () => {
  const page = await openPage({ view: 'Noted' })

  expect(page.find('Callout').children).toEqual(['Two issues are open'])
  page.close()
})
