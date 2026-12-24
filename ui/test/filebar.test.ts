import { createElement } from 'react'
import { safeParse } from 'valibot'
import { expect, test } from 'vitest'
import { applyCommit, emptyTree } from '../src/check.ts'
import { FileBar, Page, Ribbon, Surface } from '../src/components.ts'
import { contract, UI_LEVEL } from '../src/contract.ts'
import { useState } from '../src/index.ts'
import { missing } from '../src/level.ts'
import type { HostMessage, WireNode } from '../src/protocol.ts'
import { definePlugin, servePlugin } from '../src/runtime.ts'
import { openPage } from '../src/testing.ts'

function Letter() {
  const [steps, setSteps] = useState(0)
  const [name, setName] = useState('letter.docx')
  const [said, setSaid] = useState('')
  return createElement(
    Page,
    { title: name, fill: true },
    createElement(FileBar, {
      title: name,
      icon: 'document',
      back: { label: 'All documents' },
      status: steps === 0 ? { text: 'Saved', icon: 'accept' } : { text: 'Saving', icon: 'refresh' },
      start: [{ id: 'undo', label: 'Undo', icon: 'undo', keys: 'mod+z', disabled: steps === 0 }],
      end: [
        { id: 'comments', label: 'Comments', icon: 'comment', count: steps, pressed: said === 'comments' },
        { id: 'more', label: 'More', icon: 'more', items: [{ id: 'ruler', label: 'Ruler', checked: said === 'ruler' }, { id: 'lock', label: 'Lock', disabled: true }] },
      ],
      search: { placeholder: 'Search in this file', commands: [{ id: 'words', label: 'Count words', keys: 'mod+shift+c', disabled: steps === 0 }] },
      onAction: (id) => {
        setSaid(id)
        if (id === 'undo') setSteps(0)
      },
      onRename: setName,
      onSearch: (text) => setSaid(`find ${text}`),
      onBack: () => setSaid('left'),
    }),
    createElement(Surface, { name: 'editor', label: 'Letter', height: 'fill', onMessage: () => setSteps((count) => count + 1) }),
  )
}

const plugin = { views: { Letter } }
definePlugin(plugin)

test('what stands in the bar is sent once, what changes while typing is sent alone', async () => {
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
  servePlugin(plugin, port2)
  post({ t: 'mount', i: 1, view: 'Letter', data: {}, errors: {}, locale: 'en', remembered: {}, kit: UI_LEVEL, narrow: false })
  await arrived(1)
  const first = commits[0] ?? []
  const structure = first.find(([, type]) => type === 'FileBar')
  const surface = first.find(([, type]) => type === 'Surface')
  expect(JSON.stringify(structure?.[2])).not.toMatch(/disabled|pressed|checked|count":|Saved|letter\.docx/)

  for (let seq = 1; seq <= 2; seq += 1) post({ t: 'event', i: 1, node: surface?.[0] ?? 0, name: 'message', detail: { type: 'typed', data: null }, seq })
  await arrived(3)
  expect(commits.slice(1).map((nodes) => nodes.map(([, type]) => type))).toEqual([['FileBarState'], ['FileBarState']])
  port1.close()
  port2.close()
})

test('a test reads and presses the bar as a person does', async () => {
  const page = await openPage({ view: 'Letter' })
  const bar = page.fileBar()
  expect(bar.title()).toBe('letter.docx')
  expect(bar.status()).toBe('Saved')
  expect(bar.action('undo')).toEqual({ id: 'undo', label: 'Undo', disabled: true, pressed: false, count: 0 })
  await expect(bar.press('undo')).rejects.toThrow('undo is disabled')
  await expect(bar.press('nothing')).rejects.toThrow('no nothing in the bar')

  await page.fire(page.find('Surface'), 'message', { type: 'typed', data: null })
  expect([bar.status(), bar.action('undo').disabled, bar.action('comments').count]).toEqual(['Saving', false, 1])
  await bar.press('ruler')
  expect(bar.action('ruler').pressed).toBe(true)
  await bar.press('undo')
  expect(bar.status()).toBe('Saved')

  await page.fire(page.find('FileBar'), 'rename', 'note.docx')
  expect(bar.title()).toBe('note.docx')
  page.close()
})

const state: WireNode = [3, 'FileBarState', { title: 'a.pdf' }, [], []]
const bar: WireNode = [2, 'FileBar', { icon: 'pdf' }, ['action'], [3]]
const commit = (wires: WireNode[]) => applyCommit(emptyTree, { nodes: wires, roots: [1] }, (path) => path.startsWith('/'), 'strict')

test('the bar stands directly in its page, once, and beside a ribbon', () => {
  const ribbon: WireNode[] = [[5, 'Ribbon', { label: 'r', tabs: [] }, [], [6]], [6, 'RibbonState', {}, [], []]]
  const page = (...children: number[]): WireNode => [1, 'Page', { title: 'x', fill: true }, [], children]

  expect(Ribbon).toBeTypeOf('function')
  expect(() => commit([page(2, 5), bar, state, ...ribbon])).not.toThrow()
  expect(() => commit([page(4), [4, 'Stack', {}, [], [2]], bar, state])).toThrow('FileBar is not allowed here')
  expect(() => commit([page(3), state])).toThrow('FileBarState is not allowed here')
  expect(() => commit([page(2, 7), bar, state, [7, 'FileBar', { icon: 'pdf' }, [], [8]], [8, 'FileBarState', { title: 'b' }, [], []]])).toThrow('FileBar is not allowed here')
  expect(() => commit([page(2), [2, 'FileBar', { icon: 'pdf', back: { label: 'Back', to: 'https://elsewhere.test' } }, [], [3]], state])).toThrow('link leaves the plugin')
})

test('an icon is a file type of a.cloud or a picture of the plugin, and keys are written one way', () => {
  const accepts = (props: object) => safeParse(contract.FileBar.props, { icon: 'pdf', ...props }).success
  const action = (keys: string) => ({ end: [{ id: 'a', label: 'A', icon: 'print', keys }] })

  expect(['document', 'spreadsheet', 'presentation', 'pdf', 'picture', 'file'].every((icon) => accepts({ icon }))).toBe(true)
  expect([accepts({ icon: { asset: 'drawing.svg' } }), accepts({ icon: { asset: '../x.svg' } }), accepts({ icon: 'note' })]).toEqual([true, false, false])
  expect(['mod+z', 'mod+shift+z', 'f7', 'alt+enter'].every((keys) => accepts(action(keys)))).toBe(true)
  expect(['Ctrl+Z', 'z+mod', 'mod+'].some((keys) => accepts(action(keys)))).toBe(false)
})

test('at most one button at the right is the main one', () => {
  const button = (id: string, main?: boolean) => ({ id, label: id, icon: 'share', ...(main && { main }) })
  const accepts = (props: object) => safeParse(contract.FileBar.props, { icon: 'pdf', ...props }).success

  expect(accepts({ end: [button('print'), button('share', true)] })).toBe(true)
  expect(accepts({ end: [button('send', true), button('share', true)] })).toBe(false)
  expect(accepts({ start: [button('undo', true)] })).toBe(false)
})

test('a cloud before the bar says what it lacks', () => {
  const button: WireNode[] = [[1, 'IconButton', { icon: 'undo', label: 'Undo' }, ['press'], []]]
  expect([missing([bar, state], 79), missing([bar, state], 80)]).toEqual(['FileBar', null])
  expect([missing(button, 79), missing(button, 80)]).toEqual(['icon:files', null])
})
