import { createElement as h } from 'react'
import { expect, test } from 'vitest'
import { Page, PeopleField, definePlugin, useFound, type Person } from '../src/index.ts'
import { openPage } from '../src/testing.ts'

const waiting = new Map<string, (people: Person[] | undefined) => void>()
const people = (query: string) => new Promise<Person[] | undefined>((resolve) => waiting.set(query, resolve))

function Share() {
  const { found, onSearch } = useFound(async (query: string) => {
    const hits = await people(query)
    return hits && { query, people: hits }
  })
  return h(Page, { title: 'Share' }, h(PeopleField, { label: 'People', value: [], found, onSearch }))
}

definePlugin({ views: { Share } })

test('only the newest question is answered, and an answer that failed leaves the last', async () => {
  const page = await openPage({ view: 'Share' })
  const field = () => page.find('PeopleField')
  const answer = async (query: string, found: Person[] | undefined) => {
    waiting.get(query)?.(found)
    await page.resize(false)
  }
  expect(field().props.found).toBeUndefined()

  await page.fire(field(), 'search', 'a')
  await page.fire(field(), 'search', 'an')
  await answer('an', [{ id: '1', title: 'Anna' }])
  await answer('a', [{ id: '2', title: 'Ada' }])
  expect(field().props.found).toEqual({ query: 'an', people: [{ id: '1', title: 'Anna' }] })

  await page.fire(field(), 'search', 'ann')
  await answer('ann', undefined)
  expect(field().props.found).toEqual({ query: 'an', people: [{ id: '1', title: 'Anna' }] })
  page.close()
})
