import { createElement } from 'react'
import { expect, test } from 'vitest'
import { applyCommit, emptyTree, Refused } from '../src/check.ts'
import { ColourField, Page, Section, Timeline, useState } from '../src/index.ts'
import { definePlugin } from '../src/runtime.ts'
import { openPage } from '../src/testing.ts'
import type { WireNode } from '../src/protocol.ts'

const rows = [
  { id: 'E1', title: 'Harbour', start: '2026-03-02', end: '2026-03-20', signal: 'violet' as const, progress: 0.5 },
  { id: 'H4', parent: 'E1', title: 'Arrivals' },
]

function Roadmap() {
  const [dates, setDates] = useState('')
  const [signal, setSignal] = useState<'blue' | 'teal'>('blue')
  return createElement(
    Page,
    { title: 'Roadmap' },
    createElement(Section, { title: dates || 'Plan', actions: [{ id: 'add', label: 'Add epic' }], onAction: setDates }, createElement(Timeline, { label: 'Roadmap', column: 'Issue', scale: 'month', rows, onMove: (move) => setDates(`${move.id} ${move.start} ${move.end}`) })),
    createElement(ColourField, { label: 'Colour', value: signal, options: [{ value: 'blue', label: 'Blue' }, { value: 'teal', label: 'Teal' }], onChange: (next) => setSignal(next === 'teal' ? 'teal' : 'blue') }),
  )
}

function Plan() {
  const [said, setSaid] = useState('Issue')
  const [scale, setScale] = useState<'week' | 'quarter'>('week')
  return createElement(
    Page,
    { title: 'Plan' },
    createElement(Timeline, {
      label: 'Plan',
      column: said,
      scale,
      rows,
      onReorder: (move) => setSaid(`${move.id} ${move.parent} ${move.before}`),
      onUnlink: (link) => setSaid(`${link.from}-${link.to}`),
      onScale: (next) => setScale(next === 'quarter' ? 'quarter' : 'week'),
    }),
  )
}

definePlugin({ views: { Roadmap, Plan } })

test('a moved bar, a section button and a colour reach the page', async () => {
  const page = await openPage({ view: 'Roadmap' })

  await page.fire(page.find('Timeline', 'Roadmap'), 'move', { id: 'H4', start: '2026-03-09', end: '2026-03-13' })
  expect(page.find('Section').props.title).toBe('H4 2026-03-09 2026-03-13')
  await page.fire(page.find('Section'), 'action', 'add')
  expect(page.find('Section').props.title).toBe('add')
  await page.change(page.find('ColourField', 'Colour'), 'teal')
  expect(page.find('ColourField').props.value).toBe('teal')
  page.close()
})

const timeline = (extra: object): WireNode[] => [
  [1, 'Page', { title: 'x' }, [], [2]],
  [2, 'Timeline', { label: 'x', column: 'x', scale: 'week', rows, ...extra }, [], []],
]

const apply = (nodes: WireNode[]) => applyCommit(emptyTree, { nodes, roots: [1] }, (path) => path.startsWith('/'), 'strict')

test('a thousand rows with links and releases are taken', () => {
  const many = Array.from({ length: 1000 }, (_, at) => ({ id: `${at}`, title: `Issue ${at}` }))
  const links = Array.from({ length: 999 }, (_, at) => ({ source: `${at}`, target: `${at + 1}` }))

  expect(apply(timeline({ rows: many, links, markers: [{ date: '2026-04-01', label: '1.0' }] })).nodes.size).toBe(2)
})

test.each([
  ['more rows than the limit', { rows: Array.from({ length: 2001 }, (_, at) => ({ id: `${at}`, title: 'x' })) }],
  ['a day that is none', { rows: [{ id: 'a', title: 'a', start: '2026-02-30' }] }],
  ['a colour of its own', { rows: [{ id: 'a', title: 'a', signal: '#000000' }] }],
  ['progress beyond all', { rows: [{ id: 'a', title: 'a', progress: 1.5 }] }],
  ['an unknown scale', { scale: 'year' }],
])('%s is refused', (_, extra) => {
  expect(() => apply(timeline(extra))).toThrow(Refused)
})

test.each<[string, string, object]>([
  ['a colour that is no name', 'ColourField', { label: 'x', value: '#ffffff', options: [] }],
  ['more section buttons than five', 'Section', { title: 'x', actions: Array.from({ length: 6 }, (_, at) => ({ id: `${at}`, label: 'x' })) }],
])('%s is refused', (_, type, props) => {
  expect(() => apply([[1, 'Page', { title: 'x' }, [], [2]], [2, type, { ...props }, [], []]])).toThrow(Refused)
})

test('an older server says that it lacks section buttons', async () => {
  const page = await openPage({ view: 'Roadmap', server: 18 })

  expect(page.all('Section')).toEqual([])
  page.close()
})

test('a removed dependency, a moved row and a chosen scale reach the page', async () => {
  const page = await openPage({ view: 'Plan' })

  await page.fire(page.find('Timeline', 'Plan'), 'reorder', { id: 'H4', parent: null, before: 'E1' })
  expect(page.find('Timeline').props.column).toBe('H4 null E1')
  await page.fire(page.find('Timeline', 'Plan'), 'unlink', { from: 'E1', to: 'H4' })
  expect(page.find('Timeline').props.column).toBe('E1-H4')
  await page.fire(page.find('Timeline', 'Plan'), 'scale', 'quarter')
  expect(page.find('Timeline').props.scale).toBe('quarter')
  page.close()
})
