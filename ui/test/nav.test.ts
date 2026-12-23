import { describe, expect, test } from 'vitest'
import { safeParse } from 'valibot'
import { contract } from '../src/contract.ts'
import { applyCommit, emptyTree } from '../src/check.ts'
import { missing } from '../src/level.ts'
import type { Json } from '../src/protocol.ts'

describe('side bar', () => {
  test('a page chooses a strip or no side bar, an entry counts and stands out', () => {
    expect(safeParse(contract.Page.props, { title: 'Chat', nav: 'strip' }).success).toBe(true)
    expect(safeParse(contract.Page.props, { title: 'Chat', nav: 'wide' }).success).toBe(false)
    expect(safeParse(contract.NavItem.props, { label: 'Teams', to: '/teams', count: 3, strong: true }).success).toBe(true)
    expect(safeParse(contract.NavItem.props, { label: 'Teams', to: '/teams', count: -1 }).success).toBe(false)
  })

  test('an older server is told what it lacks', () => {
    expect(missing([[1, 'Page', { title: 'Chat', nav: 'strip' }, [], []]], 58)).toBe('Page.nav')
    expect(missing([[1, 'NavItem', { label: 'Calls', to: '/calls', icon: 'phone' }, [], []]], 58)).toBe('icon:phone')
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
