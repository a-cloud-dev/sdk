import { expect, test } from 'vitest'
import { applyCommit, emptyTree, Refused } from '../src/check.ts'
import type { WireNode } from '../src/protocol.ts'

const local = (path: string) => path.startsWith('/') && !path.startsWith('//')

const row = (props: Record<string, unknown>): WireNode[] => [
  [1, 'Page', { title: 'x' }, [], [2]],
  [2, 'List', {}, [], [3]],
  [3, 'ListItem', { title: 'x', ...props }, [], []],
]

const apply = (props: Record<string, unknown>) => applyCommit(emptyTree, { nodes: row(props), roots: [1] }, local)

test('a mark of every kind is taken', () => {
  const trailing = [
    { kind: 'text', text: 'HAR-4', tone: 'subtle', to: '/issues/4' },
    { kind: 'icon', icon: 'bug', label: 'Bug', signal: 'red' },
    { kind: 'avatar', label: 'Unassigned' },
    { kind: 'chip', label: 'To Do', signal: 'gray' },
    { kind: 'tag', label: 'ports', icon: 'calendar' },
    { kind: 'progress', value: 0.5, label: 'half' },
  ]

  expect(apply({ trailing }).nodes.size).toBe(3)
})

test.each([
  ['a link out of the plugin', [{ kind: 'tag', label: 'x', to: 'https://evil.example' }]],
  ['a protocol-relative link', [{ kind: 'text', text: 'x', to: '//evil.example' }]],
  ['a colour that is not #rrggbb', [{ kind: 'avatar', name: 'x', colour: 'url(https://evil.example)' }]],
  ['an unknown property', [{ kind: 'text', text: 'x', className: 'fixed' }]],
  ['an unknown kind', [{ kind: 'html', html: '<b>x</b>' }]],
  ['a text over its limit', [{ kind: 'text', text: 'x'.repeat(201) }]],
  ['more marks than the limit', Array.from({ length: 13 }, () => ({ kind: 'text', text: 'x' }))],
])('%s is refused', (_, leading) => {
  expect(() => apply({ leading })).toThrow(Refused)
})
