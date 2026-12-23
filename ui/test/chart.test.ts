import { createElement } from 'react'
import { expect, test } from 'vitest'
import { applyCommit, emptyTree, Refused } from '../src/check.ts'
import { Chart, Page } from '../src/components.ts'
import { useState } from 'react'
import { definePlugin } from '../src/runtime.ts'
import { openPage } from '../src/testing.ts'
import type { WireNode } from '../src/protocol.ts'

const days = { kind: 'days' as const, label: 'Day', values: ['2026-03-02', '2026-03-03'] }
const burndown = {
  label: 'Burndown',
  kind: 'line' as const,
  x: days,
  series: [{ id: 'left', label: 'Remaining', signal: 'blue' as const, values: [8, null] }],
  target: { label: 'Ideal', values: [8, 0] },
}

function Sprint() {
  const [pressed, setPressed] = useState('')
  return createElement(Page, { title: pressed || 'Sprint' }, createElement(Chart, { ...burndown, onPress: ({ series, at }) => setPressed(`${series} ${at}`) }))
}

definePlugin({ views: { Sprint } })

const chart = (extra: object): WireNode[] => [
  [1, 'Page', { title: 'x' }, [], [2]],
  [2, 'Chart', { ...burndown, ...extra }, [], []],
]

const apply = (extra: object) => applyCommit(emptyTree, { nodes: chart(extra), roots: [1] }, () => true, 'strict')

test('a chart goes to the server as data', async () => {
  const page = await openPage({ view: 'Sprint' })

  expect(page.find('Chart', 'Burndown').props.series[0]?.values).toEqual([8, null])
  page.close()
})

test('a full year of eight series is taken', () => {
  const values = Array.from({ length: 366 }, (_, at) => at)
  const series = Array.from({ length: 8 }, (_, at) => ({ id: `${at}`, label: `${at}`, values }))
  const x = { kind: 'words' as const, label: 'x', values: values.map(String) }

  expect(apply({ x, series, stacked: true, average: { label: 'Average', value: 3.5 } }).nodes.size).toBe(2)
})

test.each([
  ['a ninth series', { series: Array.from({ length: 9 }, (_, at) => ({ id: `${at}`, label: 'x', values: [1] })) }],
  ['a 367th point', { series: [{ id: 'a', label: 'a', values: Array.from({ length: 367 }, () => 1) }] }],
  ['a colour of its own', { series: [{ id: 'a', label: 'a', signal: '#ff0000', values: [1] }] }],
  ['a number that is none', { series: [{ id: 'a', label: 'a', values: [Number.POSITIVE_INFINITY] }] }],
  ['a day that is none', { x: { kind: 'days', label: 'Day', values: ['soon'] } }],
  ['an unknown kind', { kind: 'pie' }],
  ['a style', { series: [{ id: 'a', label: 'a', values: [1], style: 'x' }] }],
])('%s is refused', (_, extra) => {
  expect(() => apply(extra)).toThrow(Refused)
})

test('an older server says that it lacks the chart', async () => {
  const page = await openPage({ view: 'Sprint', server: 16 })

  expect(page.all('Chart')).toEqual([])
  page.close()
})

test('a pressed point reaches the page', async () => {
  const page = await openPage({ view: 'Sprint' })

  await page.fire(page.find('Chart'), 'press', { series: 'left', at: 1 })

  expect(page.find('Page').props.title).toBe('left 1')
  page.close()
})
