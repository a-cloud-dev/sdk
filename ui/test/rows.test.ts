import { safeParse } from 'valibot'
import { expect, test } from 'vitest'
import { applyCommit, emptyTree } from '../src/check.ts'
import type { WireNode } from '../src/protocol.ts'
import { contract } from '../src/contract.ts'
import { missing } from '../src/level.ts'

test('a row can be ticked, a chip tinted, a button copy and a panel have buttons', () => {
  expect(safeParse(contract.ListItem.props, { title: 'Task', checked: false }).success).toBe(true)
  expect(safeParse(contract.StatusChip.props, { label: 'Done', signal: 'green', tinted: true }).success).toBe(true)
  expect(safeParse(contract.IconButton.props, { icon: 'link', label: 'Copy link', copy: '/issues/4' }).success).toBe(true)
  expect(safeParse(contract.SidePanel.props, { label: 'HAR-4', actions: [{ id: 'open', label: 'Open' }] }).success).toBe(true)
})

test('a number to send a message to leads outside like one to call', () => {
  const row: WireNode = [1, 'ListItem', { title: 'Mira', to: 'sms:+43660000000' }, [], []]
  expect(applyCommit(emptyTree, { nodes: [row], roots: [1] }, () => false).nodes.size).toBe(1)
})

test('a button that copies a page of the plugin asks whether it may name it', () => {
  const button: WireNode = [1, 'IconButton', { icon: 'link', label: 'Copy link', copy: '/issues/4' }, [], []]
  expect(() => applyCommit(emptyTree, { nodes: [button], roots: [1] }, () => false)).toThrow('link leaves the plugin')
})

test('a cloud without them says so', () => {
  const on = (type: string, props: Record<string, unknown>) => missing([[1, type, props, [], []]], 67)
  expect([on('ListItem', { checked: true }), on('StatusChip', { tinted: true }), on('IconButton', { copy: '/a' }), on('SidePanel', { actions: [] })]).toEqual(['ListItem.checked', 'StatusChip.tinted', 'IconButton.copy', 'SidePanel.actions'])
  expect(on('Table', { rows: [{ cells: [{ kind: 'chip', tinted: true }] }] })).toBe('StatusChip.tinted')
})

const row = (props: Record<string, unknown>): WireNode => [1, 'ListItem', { title: 'Task', ...props }, [], []]
const takes = (wire: WireNode) => applyCommit(emptyTree, { nodes: [wire], roots: [1] }, () => true).nodes.size === 1

test('a row keeps one line when asked, and its marks may go while the list is narrow', () => {
  expect(takes(row({ oneLine: true, leading: [{ kind: 'icon', icon: 'bug', label: 'Bug', hideOnNarrow: true }], trailing: [{ kind: 'tag', label: 'ports', hideOnNarrow: true }, { kind: 'text', text: 'HAR-4' }] }))).toBe(true)
})

test('only a mark of a row can go away', () => {
  expect(() => takes([1, 'Section', { title: 'x', facts: [{ kind: 'tag', label: 'ports', hideOnNarrow: true }] }, [], []])).toThrow('Section')
})

test('an older cloud says that rows cannot do that yet', () => {
  const on = (props: Record<string, unknown>) => missing([row(props)], 74)
  expect([on({ oneLine: true }), on({ trailing: [{ kind: 'tag', label: 'a', hideOnNarrow: true }] }), on({ trailing: [{ kind: 'tag', label: 'a' }] })]).toEqual(['ListItem.oneLine', 'ListItem.hideOnNarrow', null])
  expect(missing([[1, 'Table', { columns: [{ key: 'a', title: 'A', hideOnNarrow: true }] }, [], []]], 74)).toBeNull()
})
