import { describe, expect, test } from 'vitest'
import { applyCommit, emptyTree } from '../src/check.ts'
import { missing } from '../src/level.ts'
import type { WireNode } from '../src/protocol.ts'

describe('a page', () => {
  test('takes a title of its own for the browser tab', () => {
    const tree = applyCommit(emptyTree, { nodes: [[1, 'Page', { title: 'Harbour website', tabTitle: 'Backlog of Harbour website' }, [], []]], roots: [1] }, () => true)

    expect(tree.nodes.get(1)?.props).toMatchObject({ tabTitle: 'Backlog of Harbour website' })
  })

  test('needs a host that knows it', () => {
    const nodes: WireNode[] = [[1, 'Page', { title: 'x', tabTitle: 'y' }, [], []]]

    expect([missing(nodes, 23), missing(nodes, 25)]).toEqual(['Page.tabTitle', null])
  })
})
