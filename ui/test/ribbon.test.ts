import { createElement } from 'react'
import { safeParse } from 'valibot'
import { expect, test } from 'vitest'
import { applyCommit, emptyTree } from '../src/check.ts'
import { Button, Page, Ribbon } from '../src/components.ts'
import { contract } from '../src/contract.ts'
import { useState } from '../src/index.ts'
import { missing } from '../src/level.ts'
import type { HostMessage, WireNode } from '../src/protocol.ts'
import { definePlugin, servePlugin } from '../src/runtime.ts'
import { wordHome } from './wordHome.ts'

const tabs = [wordHome]

function Editor() {
  const [bold, setBold] = useState(false)
  return createElement(
    Page,
    { title: 'x' },
    createElement(Ribbon, { label: 'Formatting', tabs: structuredClone(tabs), values: { bold: { pressed: bold } }, onCommand: () => setBold((before) => !before) }),
    createElement(Button, { onPress: () => undefined, children: 'other' }),
  )
}

definePlugin({ views: { home: Editor } })

test('the Word Home tab in full is a ribbon', () => {
  const parsed = safeParse(contract.Ribbon.props, { label: 'Formatting', tabs, file: 'File' })
  expect(parsed.issues).toBeUndefined()
  expect(wordHome.groups.map((group) => group.id)).toEqual(['clipboard', 'font', 'paragraph', 'styles', 'editing'])
})

test('the structure is sent once; what is chosen or pressed afterwards is sent alone', async () => {
  const { port1, port2 } = new MessageChannel()
  const commits: WireNode[][] = []
  const arrived = async (count: number) => {
    while (commits.length < count) await new Promise((resolve) => setTimeout(resolve, 5))
  }
  port1.onmessage = ({ data }: MessageEvent<string>) => {
    const message = JSON.parse(data) as { t: string; nodes?: WireNode[] }
    if (message.t === 'commit' && message.nodes && message.nodes.length > 0) commits.push(message.nodes)
  }
  const post = (message: HostMessage) => port1.postMessage(message)
  servePlugin({ views: { home: Editor } }, port2)
  post({ t: 'mount', i: 1, view: 'home', data: {}, errors: {}, locale: 'en', kit: 66 })
  await arrived(1)
  const ribbon = commits[0]?.find(([, type]) => type === 'Ribbon')
  expect(ribbon).toBeDefined()

  for (let seq = 1; seq <= 3; seq += 1) post({ t: 'event', i: 1, node: ribbon?.[0] ?? 0, name: 'command', detail: { id: 'bold' }, seq })
  await arrived(4)

  expect(commits.slice(1).map((nodes) => nodes.map(([, type]) => type))).toEqual([['RibbonState'], ['RibbonState'], ['RibbonState']])
  port1.close()
  port2.close()
})

test('a ribbon stands directly in its page, and a server without it says so', () => {
  const nodes: WireNode[] = [[1, 'Page', { title: 'x' }, [], [2]], [2, 'Ribbon', { label: 'r', tabs: [] }, ['command'], [3]], [3, 'RibbonState', {}, [], []]]
  const commit = (wires: WireNode[]) => applyCommit(emptyTree, { nodes: wires, roots: [1] }, () => true, 'strict')
  expect(() => commit(nodes)).not.toThrow()
  expect(() => commit([[1, 'Page', { title: 'x' }, [], [4]], [4, 'Stack', {}, [], [2]], ...nodes.slice(1)])).toThrow('Ribbon is not allowed here')
  expect(() => commit([[1, 'Page', { title: 'x' }, [], [3]], [3, 'RibbonState', {}, [], []]])).toThrow('RibbonState is not allowed here')
  expect(missing(nodes, 65)).toBe('Ribbon')
})

test('a menu holds entries, colours and a field of squares; a sample is text and short', () => {
  const tab = (control: object) => ({ label: 'r', tabs: [{ id: 't', label: 'T', groups: [{ id: 'g', label: 'G', icon: 'table', shrink: 0, controls: [control] }] }] })
  const menu = { kind: 'menu', id: 'm', label: 'M', icon: 'table' }
  const accepts = (control: object) => safeParse(contract.Ribbon.props, tab(control)).success

  expect(accepts({ ...menu, squares: { columns: 10, rows: 8 }, menu: [{ id: 'i', label: 'Insert', sample: '\u2022', swatch: '#ff0000' }], colours: { swatches: [] } })).toBe(true)
  expect(accepts({ ...menu, squares: { columns: 11, rows: 8 } })).toBe(false)
  expect(accepts({ ...menu, menu: [{ id: 'i', label: 'x', sample: 'a'.repeat(41) }] })).toBe(false)
  expect(accepts({ ...menu, menu: [{ id: 'i', label: 'x', html: '<b>' }] })).toBe(false)
  expect(accepts({ kind: 'select', id: 's', label: 'S', options: [], free: 'number' })).toBe(true)
  expect(accepts({ kind: 'stepper', id: 'w', label: 'W', min: 0, max: 50, step: 0.25, unit: 'cm' })).toBe(true)
  expect(safeParse(contract.RibbonState.props, { values: { m: { off: ['i'] } } }).success).toBe(true)
})
