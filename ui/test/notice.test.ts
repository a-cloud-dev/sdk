import { safeParse } from 'valibot'
import { expect, test } from 'vitest'
import { applyCommit, emptyTree } from '../src/check.ts'
import { contract } from '../src/contract.ts'
import { missing } from '../src/level.ts'

const call = {
  title: 'Mira Okafor',
  text: 'calls you',
  avatar: { name: 'Mira Okafor' },
  actions: [
    { id: 'take', label: 'Answer', icon: 'phone', tone: 'primary' },
    { id: 'refuse', label: 'Decline', tone: 'danger' },
  ],
}

test('a notice asks for an answer with up to four actions', () => {
  const taken = applyCommit(emptyTree, { nodes: [[1, 'Notice', call, ['action', 'close'], []]], roots: [1] }, () => true)
  expect(taken.nodes.get(1)?.type).toBe('Notice')
  const five = Array.from({ length: 5 }, (_, at) => ({ id: `a${at}`, label: 'x' }))
  expect([safeParse(contract.Notice.props, { title: 'x', actions: five }).success, safeParse(contract.Notice.props, {}).success]).toEqual([false, false])
})

test('an answer may be an address, an older cloud says that it cannot open it', () => {
  const join = { title: 'Harbour', actions: [{ id: 'join', label: 'Join', to: 'https://call.example.test/a' }] }
  expect(safeParse(contract.Notice.props, join).success).toBe(true)
  expect([missing([[1, 'Notice', join, [], []]], 104), missing([[1, 'Notice', call, [], []]], 104)]).toEqual(['Notice.to', null])
})

test('an answer leads out of the cloud as a button does, never to a script or another part of the cloud', () => {
  const taking = (to: string) => () => applyCommit(emptyTree, { nodes: [[1, 'Notice', { title: 'x', actions: [{ id: 'join', label: 'Join', to }] }, ['action'], []]], roots: [1] }, () => false)
  expect(taking('https://call.example.test/a')).not.toThrow()
  for (const to of ['javascript:alert(1)', '//example.org', '/settings']) expect(taking(to)).toThrow('link leaves the plugin')
})

test('a cloud without notices says so', () => {
  expect(missing([[1, 'Notice', call, [], []]], 65)).toBe('Notice')
})
