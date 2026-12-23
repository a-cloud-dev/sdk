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

describe('a search field and dots', () => {
  const nodes: WireNode[] = [
    [1, 'SearchField', { label: 'Query', value: '', wide: true }, [], []],
    [2, 'ListItem', { title: 'x', trailing: [{ kind: 'dots', count: 4, label: '4 days in this column' }] }, [], []],
  ]

  test('are taken by the contract', () => {
    const tree = applyCommit(emptyTree, { nodes: [...nodes, [3, 'Page', { title: 'x' }, [], [1, 2]]], roots: [3] }, () => true)

    expect([tree.nodes.get(1)?.props, tree.nodes.get(2)?.props]).toEqual([nodes[0]?.[2], nodes[1]?.[2]])
  })

  test('need a host that knows them', () => {
    expect([missing(nodes.slice(0, 1), 25), missing(nodes.slice(1), 25), missing(nodes, 27)]).toEqual(['SearchField.wide', 'mark:dots', null])
  })
})
