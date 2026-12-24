import { createElement, useState } from 'react'
import { expect, test } from 'vitest'
import { AppHeader, IconButton, Page, Tabs } from '../src/components.ts'
import { definePlugin } from '../src/runtime.ts'
import { openPage } from '../src/testing.ts'
import { missing } from '../src/level.ts'
import { ICONS } from '../src/marks.ts'

const reply = createElement(IconButton, { icon: 'reply', label: 'Reply', onPress: () => {} })
const tabs = createElement(Tabs, { label: 'Views', items: [{ id: 'all', label: 'All' }] })

const Acting = () => createElement(Page, { title: 'Mail' }, createElement(AppHeader, { title: 'Inbox', actions: reply }, tabs))
const Plain = () => createElement(Page, { title: 'Mail' }, createElement(AppHeader, { title: 'Inbox', actions: false }, tabs))

function Talk() {
  const [open, setOpen] = useState(true)
  return createElement(Page, { title: 'Talks', fill: true }, open ? createElement(AppHeader, { title: 'Mira', back: 'Chats', onBack: () => setOpen(false) }) : null)
}

definePlugin({ views: { Acting, Plain, Talk } })

const inHeader = async (view: string) => {
  const page = await openPage({ view })
  const types = page.find('AppHeader').children.map((child) => (typeof child === 'number' ? page.all('Tabs').concat(page.all('Spacer') as never, page.all('IconButton') as never).find((node) => node.id === child)?.type : child))
  page.close()
  return types
}

test('the actions of a header stand behind a gap, at its right edge', async () => {
  expect(await inHeader('Acting')).toEqual(['Tabs', 'Spacer', 'IconButton'])
})

test('a header without actions has no gap', async () => {
  expect(await inHeader('Plain')).toEqual(['Tabs'])
})

test('the icons of mail and lists are offered', () => {
  expect(ICONS).toEqual(expect.arrayContaining(['archive', 'reply', 'reply-all', 'forward', 'send', 'spam', 'arrow-left', 'arrow-right', 'arrow-up', 'arrow-down', 'refresh', 'pin']))
})

test('a cloud before them says what it lacks', () => {
  const spaced: Parameters<typeof missing>[0] = [[1, 'AppHeader', { title: 'Inbox' }, [], [2]], [2, 'Spacer', {}, [], []]]
  const icon: Parameters<typeof missing>[0] = [[1, 'IconButton', { icon: 'reply', label: 'Reply' }, ['press'], []]]

  expect([missing(spaced, 72), missing(spaced, 73)]).toEqual(['AppHeader.actions', null])
  expect([missing(icon, 72), missing(icon, 73)]).toEqual(['icon:actions', null])
})

test('a header leads back to the list the page draws itself', async () => {
  const page = await openPage({ view: 'Talk' })
  expect(page.find('AppHeader').props.back).toBe('Chats')

  await page.fire(page.find('AppHeader'), 'back', null)

  expect(page.all('AppHeader')).toEqual([])
  page.close()
})

test('a cloud before level 90 is told that it has no way back in a header', () => {
  const nameless: Parameters<typeof missing>[0] = [[1, 'AppHeader', { title: 'Mira' }, ['back'], []]]
  const named: Parameters<typeof missing>[0] = [[1, 'AppHeader', { title: 'Mira', back: 'Chats' }, ['back'], []]]

  expect([missing(nameless, 89), missing(named, 89), missing(named, 90)]).toEqual(['AppHeader.back', 'AppHeader.back', null])
})
