import { describe, expect, test } from 'vitest'
import { applyCommit, emptyTree } from '../src/check.ts'
import { missing } from '../src/level.ts'
import type { WireNode } from '../src/protocol.ts'

const nodes: WireNode[] = [
  [1, 'Banner', { colour: '#4f5bd5', file: 'cover', alt: 'The harbour at dawn' }, [], []],
  [2, 'Crumbs', { label: 'Where this page is', items: [{ label: 'Harbour', to: '/s/1' }, { label: 'Berths' }] }, [], []],
  [3, 'Diff', { label: 'Changes to the text', before: 'a b', after: 'a c' }, [], []],
  [4, 'Callout', { tone: 'success' }, [], []],
  [5, 'TitleField', { label: 'Title', value: 'Berths', mark: '⚓' }, ['mark'], []],
  [6, 'IconButton', { icon: 'comment', label: 'Comments', count: 3 }, ['press'], []],
]
const page = (children: WireNode[]) => [...children, [99, 'Page', { title: 'x' }, [], children.map(([id]) => id)] as WireNode]

describe('what a wiki page needs', () => {
  test('is taken by the contract', () => {
    const tree = applyCommit(emptyTree, { nodes: page(nodes), roots: [99] }, () => true)

    expect(nodes.map(([id]) => tree.nodes.get(id)?.props)).toEqual(nodes.map((node) => node[2]))
  })

  test('refuses a cover colour that is no colour', () => {
    expect(() => applyCommit(emptyTree, { nodes: page([[1, 'Banner', { colour: 'url(x)' }, [], []]]), roots: [99] }, () => true)).toThrow()
  })

  test('needs a host that knows it', () => {
    expect(nodes.map((node) => missing([node], 27))).toEqual(['Banner', 'Crumbs', 'Diff', 'Callout.success', 'TitleField.mark', 'IconButton.count'])
    expect(missing([[1, 'Icon', { icon: 'comment', label: 'x' }, [], []]], 27)).toBe('icon:comment')
    expect(missing(nodes, 29)).toBeNull()
  })
})
