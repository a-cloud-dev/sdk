import { describe, expect, test } from 'vitest'
import { missing } from '../src/level.ts'
import type { WireNode } from '../src/protocol.ts'

const tree: WireNode[] = [[1, 'Tree', { label: 'Pages', nodes: [{ key: 'a', title: 'A', actions: [{ id: 'x', icon: 'trash', label: 'Remove' }] }] }, ['action'], []]]

describe('the menu of a tree entry', () => {
  test('is named to a server that is too old for it', () => {
    expect(missing(tree, 14)).toBe('Tree.actions')
    expect(missing(tree, 15)).toBeNull()
  })
})
