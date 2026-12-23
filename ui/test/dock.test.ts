import { safeParse } from 'valibot'
import { expect, test } from 'vitest'
import { applyCommit, emptyTree } from '../src/check.ts'
import { contract } from '../src/contract.ts'
import { missing } from '../src/level.ts'
import type { WireNode } from '../src/protocol.ts'

const window: WireNode = [2, 'DockWindow', { title: 'New message', size: 'small' }, ['close', 'size'], []]

test('a docked window has a title and one of three sizes', () => {
  expect(safeParse(contract.DockWindow.props, window[2]).success).toBe(true)
  expect(safeParse(contract.DockWindow.props, { title: 'x', size: 'huge' }).success).toBe(false)
  expect(safeParse(contract.DockWindow.events.size, 'large').success).toBe(true)
})

test('it belongs to the windows that stay while views change', () => {
  const commit = (nodes: WireNode[], roots: number[]) => applyCommit(emptyTree, { nodes, roots }, () => true, 'strict')
  expect(() => commit([[1, 'Page', { title: 'x' }, [], []], [3, 'Windows', {}, [], [2]], window], [1, 3])).not.toThrow()
  expect(() => commit([[1, 'Page', { title: 'x' }, [], [2]], window], [1])).toThrow('DockWindow is not allowed here')
})

test('a cloud without it says so', () => {
  expect(missing([window], 55)).toBe('DockWindow')
})
