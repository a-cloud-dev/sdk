import { describe, expect, test } from 'vitest'
import { applyCommit, emptyTree } from '../src/check.ts'
import { missing } from '../src/level.ts'
import type { WireNode } from '../src/protocol.ts'

const tree: WireNode[] = [[1, 'Tree', { label: 'Pages', nodes: [{ key: 'a', title: 'A', actions: [{ id: 'x', icon: 'trash', label: 'Remove' }] }] }, ['action'], []]]

describe('the menu of a tree entry', () => {
  test('is named to a server that is too old for it', () => {
    expect(missing(tree, 14)).toBe('Tree.actions')
    expect(missing(tree, 15)).toBeNull()
  })
})

test('a tree of 5,000 pages is taken as a whole, one of 10,001 is refused', () => {
  const pages = (amount: number): WireNode[] => [[1, 'Page', { title: 'Wiki' }, [], [2]], [2, 'Tree', { label: 'Pages', current: '4999', nodes: Array.from({ length: amount }, (_, at) => ({ key: String(at), title: `Page ${at}` })) }, ['open'], []]]
  const drawn = applyCommit(emptyTree, { nodes: pages(5000), roots: [1] }, () => true, 'strict')
  expect(drawn.nodes.get(2)?.props).toMatchObject({ nodes: { length: 5000 }, current: '4999' })
  expect(() => applyCommit(emptyTree, { nodes: pages(10_001), roots: [1] }, () => true, 'strict')).toThrow('Tree')
})
