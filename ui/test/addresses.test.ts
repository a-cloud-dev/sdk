import { expect, test } from 'vitest'
import { applyCommit, emptyTree } from '../src/check.ts'
import type { WireNode } from '../src/protocol.ts'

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
    [1, 'NavItem', { label: 'x', to: 'https://example.org' }, [], []],
  ] satisfies WireNode[]) {
    expect(taken(wire)).toContain('link leaves the plugin')
  }
})
