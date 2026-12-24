import { createElement } from 'react'
import { safeParse } from 'valibot'
import { expect, test } from 'vitest'
import { Page, Text } from '../src/components.ts'
import { contract } from '../src/contract.ts'
import { useState } from '../src/index.ts'
import { missing } from '../src/level.ts'
import type { WireNode } from '../src/protocol.ts'
import { definePlugin } from '../src/runtime.ts'
import { openPage } from '../src/testing.ts'

function Inbox({ query = '' }: { query?: string }) {
  const [heard, setHeard] = useState<string[]>([])
  const hear = (line: string) => setHeard((all) => [...all, line])
  return createElement(
    Page,
    {
      title: 'Inbox',
      search: { placeholder: 'Search mail', value: query, filter: 'Filter mail', commands: [{ id: 'write', label: 'Write', icon: 'edit' }] },
      onSearch: (text) => hear(`search ${text}`),
      onSearchChange: (text) => hear(`typing ${text}`),
      onFilter: () => hear('filter'),
      onCommand: (id) => hear(`run ${id}`),
    },
    createElement(Text, null, heard.join(', ')),
  )
}

definePlugin({ views: { Inbox } })

test('a page puts its search into the bar of a.cloud and hears what is typed there', async () => {
  const page = await openPage({ view: 'Inbox', data: { query: 'harbour' } })
  const bar = page.find('Page')
  expect(bar.props.search?.value).toBe('harbour')

  await page.fire(bar, 'searchchange', 'tide')
  await page.fire(bar, 'search', 'tides')
  await page.fire(bar, 'filter', null)
  await page.fire(bar, 'command', 'write')
  expect(page.find('Text').children).toEqual(['typing tide, search tides, filter, run write'])
  page.close()
})

test('a search needs its placeholder, and an older cloud says what it lacks', () => {
  const accepts = (search: object) => safeParse(contract.Page.props, { title: 'x', search }).success
  const page: WireNode[] = [[1, 'Page', { title: 'x', search: { placeholder: 'Search mail' } }, [], []]]

  expect([accepts({ placeholder: 'Search mail' }), accepts({ value: 'x' })]).toEqual([true, false])
  expect([missing(page, 80), missing(page, 81)]).toEqual(['Page.search', null])
})

test('the fields at the head of a letter are lines, which an older cloud draws as boxes', () => {
  const head: WireNode[] = [
    [1, 'Page', { title: 'x' }, [], [2, 3]],
    [2, 'PeopleField', { label: 'To', value: [], variant: 'line' }, [], []],
    [3, 'TextField', { label: 'Subject', value: '', variant: 'line' }, [], []],
  ]
  expect(safeParse(contract.TextField.props, { label: 'Subject', value: '', variant: 'line' }).success).toBe(true)
  expect(safeParse(contract.TextField.props, { label: 'Subject', value: '', variant: 'round' }).success).toBe(false)
  expect([missing(head, 80), missing(head, 81)]).toEqual(['PeopleField.variant', null])
})
