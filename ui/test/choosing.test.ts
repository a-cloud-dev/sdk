import { createElement, type ReactNode } from 'react'
import { expect, test } from 'vitest'
import { List, ListItem, Page, SelectionBar, Text } from '../src/components.ts'
import { missing } from '../src/level.ts'
import { definePlugin } from '../src/runtime.ts'
import { openPage } from '../src/testing.ts'

const over = (resting?: ReactNode) => () => createElement(Page, { title: 'x' }, createElement(SelectionBar, { count: 0, ...(resting === undefined ? {} : { resting }) }, createElement(Text, null, 'Archive')))
const Held = () => createElement(Page, { title: 'x' }, createElement(List, null, createElement(ListItem, { title: 'Lea', onHold: () => {} })))

definePlugin({ views: { Plain: over(), Here: over(createElement(Text, null, 'Filters')), Title: over(null), Held } })

test('what rests in the place of the bar is told apart from its actions', async () => {
  for (const [view, rests, children] of [['Plain', undefined, 1], ['Here', 'here', 3], ['Title', 'title', 1]] as const) {
    const page = await openPage({ view })
    const bar = page.find('SelectionBar')
    expect([bar.props.rests, bar.children.length], view).toEqual([rests, children])
    page.close()
  }
})

test('a row tells of a long press', async () => {
  const page = await openPage({ view: 'Held' })
  expect(page.find('ListItem').events).toEqual(['hold'])
  page.close()
})

test('a cloud that does not know them yet is told', () => {
  expect(missing([[1, 'SelectionBar', { count: 1, rests: 'here' }, [], []]], 121)).toBe('SelectionBar.rests')
  expect(missing([[1, 'ListItem', { title: 'Lea' }, ['hold'], []]], 121)).toBe('ListItem.hold')
  expect(missing([[1, 'ListItem', { title: 'Lea' }, ['press'], []]], 121)).toBeNull()
})
