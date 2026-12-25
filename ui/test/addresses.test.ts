import { expect, test } from 'vitest'
import { applyCommit, emptyTree } from '../src/check.ts'
import type { WireNode } from '../src/protocol.ts'
import { missing } from '../src/level.ts'

const taken = (wire: WireNode) => {
  try {
    applyCommit(emptyTree, { nodes: [wire], roots: [wire[0]] }, (path) => path.startsWith('/') && !path.startsWith('//'))
    return 'taken'
  } catch (cause) {
    return String(cause)
  }
}

test('a row, a property and a mark may lead outside, and a value that is no path is copied', () => {
  expect(taken([1, 'ListItem', { title: 'Pia', to: 'mailto:pia@example.org', copy: 'pia@example.org' }, [], []])).toBe('taken')
  expect(taken([1, 'Property', { label: 'Web', to: 'https://example.org', copy: '+49 30 1234567' }, [], []])).toBe('taken')
  expect(taken([1, 'ListItem', { title: 'Pia', trailing: [{ kind: 'text', text: 'call', to: 'tel:+4930' }] }, [], []])).toBe('taken')
  expect(taken([1, 'Menu', { label: 'More', items: [{ id: 'a', label: 'Copy', copy: 'x@example.org' }] }, [], []])).toBe('taken')
})

test('anything else stays refused', () => {
  for (const wire of [
    [1, 'ListItem', { title: 'x', to: 'javascript:alert(1)' }, [], []],
    [1, 'ListItem', { title: 'x', to: 'http://example.org' }, [], []],
    [1, 'ListItem', { title: 'x', copy: '//example.org' }, [], []],
    [1, 'NavItem', { label: 'x', to: 'http://example.org' }, [], []],
    [1, 'Tabs', { label: 'x', items: [{ id: 'a', label: 'x', to: 'https://example.org' }] }, [], []],
  ] satisfies WireNode[]) {
    expect(taken(wire)).toContain('link leaves the plugin')
  }
})

const buttons = (to: string): WireNode[] => [
  [1, 'IconButton', { icon: 'phone', label: 'Call', to }, [], []],
  [1, 'Button', { to }, [], ['Call']],
  [1, 'Tag', { label: 'Call', to }, [], []],
  [1, 'StatusChip', { label: 'Call', to }, [], []],
]

test('a button may lead outside as a mark does, and a tag or a chip with such an address is taken', () => {
  for (const to of ['mailto:pia@example.org', 'tel:+4930', 'https://example.org', 'MailTo:pia@example.org', 'HTTPS://example.org']) {
    expect(buttons(to).map(taken)).toEqual(['taken', 'taken', 'taken', 'taken'])
  }
})

test('nothing else leaves the plugin through a button, a tag or a chip', () => {
  for (const to of ['javascript:alert(1)', 'JavaScript:alert(1)', ' javascript:alert(1)', 'data:text/html,x', 'DATA:text/html,x', ' https://example.org', ' mailto:pia@example.org', '\ttel:+4930', 'http://example.org', 'https:example.org', '//example.org', 'file:///etc/hosts']) {
    for (const wire of buttons(to)) expect(taken(wire), `${wire[1]} ${JSON.stringify(to)}`).toContain('link leaves the plugin')
  }
})

test('a button may lead to a page of the plugin, if the plugin may name it', () => {
  expect(taken([1, 'Button', { to: '/issues/4' }, [], ['Open']])).toBe('taken')
  expect(taken([1, 'Button', { to: '//example.org' }, [], ['Open']])).toContain('link leaves the plugin')
})

test('a cloud that would refuse them says it is too old', () => {
  const on = (type: string, props: Record<string, unknown>) => missing([[1, type, props, [], []]], 74)
  expect([on('Button', { to: '/a' }), on('IconButton', { to: 'tel:+4930' }), on('Tag', { to: 'mailto:a@example.org' }), on('StatusChip', { to: 'https://example.org' })]).toEqual(['Button.to', 'IconButton.outside', 'Tag.outside', 'StatusChip.outside'])
  expect([on('IconButton', { to: '/a' }), on('Tag', { to: '/a' })]).toEqual([null, null])
})

test('an entry of the side bar may lead outside, and a cloud before that says it is too old', () => {
  const entry = (to: string): WireNode => [1, 'NavItem', { label: 'Tide tables', to }, [], []]
  expect(['https://example.org/tides', 'mailto:pia@example.org', '/tides'].map((to) => taken(entry(to)))).toEqual(['taken', 'taken', 'taken'])
  expect(['javascript:alert(1)', '//example.org'].map((to) => taken(entry(to)).includes('link leaves the plugin'))).toEqual([true, true])
  expect([missing([entry('https://example.org')], 92), missing([entry('https://example.org')], 93), missing([entry('/tides')], 92)]).toEqual(['NavItem.outside', null, null])
})
