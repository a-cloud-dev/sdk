import { expect, test } from 'vitest'
import { applyCommit, emptyTree, Refused } from '../src/check.ts'
import { missing } from '../src/level.ts'
import type { WireNode } from '../src/protocol.ts'

const local = (path: string) => path.startsWith('/') && !path.startsWith('//')

const row = (props: Record<string, unknown>): WireNode[] => [
  [1, 'Page', { title: 'x' }, [], [2]],
  [2, 'List', {}, [], [3]],
  [3, 'ListItem', { title: 'x', ...props }, [], []],
]

const apply = (props: Record<string, unknown>) => applyCommit(emptyTree, { nodes: row(props), roots: [1] }, local, 'strict')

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
  ['a link out of the plugin', [{ kind: 'tag', label: 'x', to: 'http://evil.example' }]],
  ['a protocol-relative link', [{ kind: 'text', text: 'x', to: '//evil.example' }]],
  ['a colour that is not #rrggbb', [{ kind: 'avatar', name: 'x', colour: 'url(https://evil.example)' }]],
  ['an unknown property', [{ kind: 'text', text: 'x', className: 'fixed' }]],
  ['an unknown kind', [{ kind: 'html', html: '<b>x</b>' }]],
  ['a text over its limit', [{ kind: 'text', text: 'x'.repeat(201) }]],
  ['a preview of something that is no file id', [{ kind: 'preview', file: '../admin', version: 'a' }]],
  ['a preview without the version of the file', [{ kind: 'preview', file: '4' }]],
  ['more marks than the limit', Array.from({ length: 13 }, () => ({ kind: 'text', text: 'x' }))],
])('%s is refused', (_, leading) => {
  expect(() => apply({ leading })).toThrow(Refused)
})

test('the picture of a file stands before a row, and nowhere else', () => {
  const picture = [{ kind: 'preview', file: '41', version: 'a1' }]
  expect(apply({ leading: picture }).nodes.size).toBe(3)
  expect(() => apply({ trailing: picture })).toThrow(Refused)
})

test('a cloud before level 114 says that it lacks the picture and the tiles', () => {
  const nodes = row({ leading: [{ kind: 'preview', file: '41', version: 'a1' }] })
  expect([missing(nodes, 113), missing(nodes, 114)]).toEqual(['mark:preview', null])
  expect(missing([[2, 'List', { tiles: true }, [], []]], 113)).toBe('List.tiles')
})

test('a picture of the package lies below its assets, and a sign has a colour of the cloud', () => {
  const taken = (mark: object) => apply({ leading: [mark] }).nodes.size
  expect([taken({ kind: 'picture', asset: 'letters/pitch.webp', whole: true }), taken({ kind: 'sign', icon: 'upload', signal: 'red' })]).toEqual([3, 3])
  for (const asset of ['../page.js', '/files/1', 'https://example.com/a.png', 'a//b.png', 'a?b']) expect(() => taken({ kind: 'picture', asset })).toThrow(Refused)
  expect(() => taken({ kind: 'sign', icon: 'upload', signal: '#ff0000' })).toThrow(Refused)
})

test('a cloud before level 116 says that it lacks the line of tiles and what stands on them', () => {
  const before = (nodes: WireNode[]) => missing(nodes, 115)
  expect([before(row({ leading: [{ kind: 'picture', asset: 'a.webp' }] })), before(row({ leading: [{ kind: 'sign', icon: 'upload' }] })), before(row({ pick: {} })), before([[2, 'List', { tiles: 'row' }, [], []]])]).toEqual(['mark:cover', 'mark:cover', 'ListItem.pick', 'List.row'])
  expect(missing(row({ leading: [{ kind: 'sign', icon: 'upload' }], pick: {} }), 116)).toBe(null)
})

test('the place of a file stands behind a row, and a cloud before level 117 lacks it', () => {
  const trailing = [{ kind: 'place', file: '41', hideOnNarrow: true }]
  expect(apply({ trailing }).nodes.size).toBe(3)
  expect(() => apply({ leading: trailing })).toThrow(Refused)
  expect(() => apply({ trailing: [{ kind: 'place', file: '../41' }] })).toThrow(Refused)
  expect([missing(row({ trailing }), 116), missing(row({ trailing }), 117)]).toEqual(['mark:place', null])
})

const elements = (nodes: WireNode[]) => applyCommit(emptyTree, { nodes: [[1, 'Page', { title: 'x' }, [], [2]], ...nodes], roots: [1] }, local, 'strict')

test.each<[string, WireNode[]]>([
  ['a navigation item outside a section', [[2, 'NavItem', { label: 'x', to: '/' }, [], []]]],
  ['something else inside a navigation section', [[2, 'NavSection', {}, [], [3]], [3, 'Text', {}, [], ['x']]]],
  ['a header that is not directly in the page', [[2, 'Stack', {}, [], [3]], [3, 'AppHeader', { title: 'x' }, [], []]]],
  ['a tab that leads out of the plugin', [[2, 'Tabs', { label: 'x', items: [{ id: 'a', label: 'a', to: '//evil' }] }, [], []]]],
  ['a settings gear that leads out of the plugin', [[2, 'IconButton', { icon: 'star', label: 'x', to: 'http://evil.example' }, [], []]]],
])('%s is refused', (_, nodes) => {
  expect(() => elements(nodes)).toThrow(Refused)
})

const board = (card: object): WireNode[] => [[2, 'Board', { label: 'x', columns: [{ id: 'a', title: 'A' }], cards: [{ id: '1', column: 'a', title: 't', ...card }] }, ['move'], []]]

test('a card takes marks above and below its title', () => {
  expect(elements(board({ leading: [{ kind: 'icon', icon: 'bug', label: 'Bug' }], marks: [{ kind: 'tag', label: 'x' }] })).nodes.size).toBe(2)
})

test('a link out of the plugin in a card mark is refused', () => {
  expect(() => elements(board({ marks: [{ kind: 'tag', label: 'x', to: 'http://evil.example' }] }))).toThrow(Refused)
})
