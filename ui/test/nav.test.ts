import { describe, expect, test } from 'vitest'
import { safeParse } from 'valibot'
import { contract } from '../src/contract.ts'
import { missing } from '../src/level.ts'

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
