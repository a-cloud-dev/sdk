import { createElement, useState } from 'react'
import { describe, expect, test } from 'vitest'
import { safeParse } from 'valibot'
import { contract } from '../src/contract.ts'
import { applyCommit, emptyTree } from '../src/check.ts'
import { NavItem, NavSection, Page } from '../src/components.ts'
import { definePlugin } from '../src/runtime.ts'
import { openPage } from '../src/testing.ts'
import { missing } from '../src/level.ts'
import type { Json } from '../src/protocol.ts'

describe('side bar', () => {
  test('a page chooses a strip or no side bar, an entry counts and stands out', () => {
    expect(safeParse(contract.Page.props, { title: 'Chat', nav: 'strip' }).success).toBe(true)
    expect(safeParse(contract.Page.props, { title: 'Chat', nav: 'wide' }).success).toBe(false)
    expect(safeParse(contract.NavItem.props, { label: 'Teams', to: '/teams', count: 3, strong: true }).success).toBe(true)
    expect(safeParse(contract.NavItem.props, { label: 'Teams', to: '/teams', count: -1 }).success).toBe(false)
  })

  test('an entry may be a coloured tick with a menu, and a small month stands beside it', () => {
    expect(safeParse(contract.NavItem.props, { label: 'Ferries', signal: 'teal', pressed: true, menu: [{ id: 'edit', label: 'Edit' }] }).success).toBe(true)
    expect(safeParse(contract.MonthPicker.props, { label: 'Go to a day', value: '2026-12-28', weekStart: 7, weekNumbers: true }).success).toBe(true)
    expect(safeParse(contract.MonthPicker.props, { label: 'Go to a day', value: '2026-13-28' }).success).toBe(false)
    expect(missing([[1, 'NavItem', { label: 'Ferries', signal: 'teal' }, ['press'], []]], 96)).toBe('NavItem.signal')
  })

  test('an entry may carry a problem with something to do about it', () => {
    expect(safeParse(contract.NavItem.props, { label: 'Ferries', signal: 'teal', problem: { text: 'The address does not answer', action: 'Try again' } }).success).toBe(true)
    expect(safeParse(contract.NavItem.props, { label: 'Ferries', problem: { action: 'Try again' } }).success).toBe(false)
    expect(missing([[1, 'NavItem', { label: 'Ferries', problem: { text: 'gone' } }, ['problem'], []]], 98)).toBe('NavItem.problem')
  })

  test('an older server is told what it lacks', () => {
    expect(missing([[1, 'Page', { title: 'Chat', nav: 'strip' }, [], []]], 58)).toBe('Page.nav')
    expect(missing([[1, 'NavItem', { label: 'Calls', to: '/calls', icon: 'phone' }, [], []]], 58)).toBe('icon:phone')
  })
})

describe('an entry that stays on the page', () => {
  function Tides() {
    const [on, setOn] = useState(false)
    const [asking, setAsking] = useState(false)
    return createElement(
      Page,
      { title: asking ? 'Asking' : 'Tides', onSettings: () => setAsking(true) },
      createElement(NavSection, null, createElement(NavItem, { label: 'Low water', pressed: on, onPress: () => setOn(!on) })),
    )
  }
  definePlugin({ views: { Tides } })

  test('acts without an address, and so does the gear', async () => {
    const page = await openPage({ view: 'Tides', server: 91 })
    await page.fire(page.find('NavItem'), 'press', null)
    expect(page.find('NavItem').props).toMatchObject({ label: 'Low water', pressed: true })
    await page.fire(page.find('Page'), 'settings', null)
    expect(page.find('Page').props.title).toBe('Asking')
    page.close()
  })

  test('is named to a cloud before level 91', () => {
    const entry: Parameters<typeof missing>[0] = [[1, 'NavItem', { label: 'Low water' }, ['press'], []]]
    const gear: Parameters<typeof missing>[0] = [[1, 'Page', { title: 'Tides' }, ['settings'], []]]
    expect([missing(entry, 90), missing(entry, 91)]).toEqual(['NavItem.press', null])
    expect([missing(gear, 90), missing(gear, 91)]).toEqual(['Page.onSettings', null])
  })
})

describe('counts of a side bar', () => {
  const page = (count: unknown): [number, string, Record<string, Json>, string[], number[]][] => [
    [1, 'Page', { title: 'x' }, [], [2]],
    [2, 'NavSection', { title: 'Mail' }, [], [3]],
    [3, 'NavItem', { label: 'Inbox', to: '/', count: count as Json }, [], []],
  ]
  const drawn = (count: unknown, placement?: 'strict') => applyCommit(emptyTree, { nodes: page(count), roots: [1] }, () => true, placement).nodes.get(3)?.props

  test('any whole number is taken', () => {
    expect(drawn(12345, 'strict')).toEqual({ label: 'Inbox', to: '/', count: 12345 })
    expect(safeParse(contract.IconButton.props, { icon: 'comment', label: 'x', count: 10_000 }).success).toBe(true)
  })

  test('a server leaves out a count it cannot show and keeps the page', () => {
    for (const count of [-1, 1.5, null, '7']) expect(drawn(count)).toEqual({ label: 'Inbox', to: '/' })
    expect(() => drawn(-1, 'strict')).toThrow()
  })
})
