import { createElement } from 'react'
import { expect, test } from 'vitest'
import { applyCommit, emptyTree, Refused } from '../src/check.ts'
import { Graph, Page, useState } from '../src/index.ts'
import { definePlugin } from '../src/runtime.ts'
import { openPage } from '../src/testing.ts'
import type { WireNode } from '../src/protocol.ts'

const nodes = [
  { id: 'todo', label: 'To do', signal: 'gray' as const, x: 0, y: 0 },
  { id: 'done', label: 'Done', signal: 'green' as const },
]

function Workflow() {
  const [said, setSaid] = useState('Workflow')
  return createElement(
    Page,
    { title: 'Workflow' },
    createElement(Graph, {
      label: said,
      nodes,
      edges: [{ source: 'todo', target: 'done', label: 'Finish' }],
      onMove: ({ id, x, y }) => setSaid(`${id} ${x} ${y}`),
      onConnect: ({ from, to }) => setSaid(`${from}>${to}`),
      onDisconnect: ({ from, to }) => setSaid(`${from}|${to}`),
      onOpen: (id) => setSaid(id),
      onAdd: ({ x, y }) => setSaid(`+${x} ${y}`),
    }),
  )
}

definePlugin({ views: { Workflow } })

test('what is done with a workflow reaches the page', async () => {
  const page = await openPage({ view: 'Workflow' })
  const said = () => page.find('Graph').props.label

  for (const [event, detail, heard] of [
    ['move', { id: 'done', x: 240, y: -16 }, 'done 240 -16'],
    ['connect', { from: 'done', to: 'todo' }, 'done>todo'],
    ['disconnect', { from: 'todo', to: 'done' }, 'todo|done'],
    ['open', 'todo', 'todo'],
    ['add', { x: 8, y: 0 }, '+8 0'],
  ] as const) {
    await page.fire(page.find('Graph'), event, detail)
    expect(said()).toBe(heard)
  }
  page.close()
})

const apply = (props: object) => {
  const wire: WireNode[] = [
    [1, 'Page', { title: 'x' }, [], [2]],
    [2, 'Graph', { label: 'x', nodes, edges: [], ...props }, [], []],
  ]
  return applyCommit(emptyTree, { nodes: wire, roots: [1] }, (path) => path.startsWith('/'), 'strict')
}

test.each([
  ['more states than the limit', { nodes: Array.from({ length: 201 }, (_, at) => ({ id: `${at}`, label: 'x' })) }],
  ['more transitions than the limit', { edges: Array.from({ length: 501 }, () => ({ source: 'todo', target: 'done' })) }],
  ['a place that is no number', { nodes: [{ id: 'a', label: 'a', x: 'left' }] }],
  ['a place far away', { nodes: [{ id: 'a', label: 'a', x: 1e9, y: 0 }] }],
  ['a colour of its own', { nodes: [{ id: 'a', label: 'a', signal: '#000000' }] }],
])('%s is refused', (_, extra) => {
  expect(() => apply(extra)).toThrow(Refused)
})

test('an older server says that it lacks the graph', async () => {
  const page = await openPage({ view: 'Workflow', server: 22 })

  expect(page.all('Graph')).toEqual([])
  page.close()
})
