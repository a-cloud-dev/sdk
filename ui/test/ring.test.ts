import { safeParse } from 'valibot'
import { expect, test } from 'vitest'
import { contract } from '../src/contract.ts'
import { missing } from '../src/level.ts'

const chart = { label: 'Status', kind: 'ring', x: { kind: 'words', label: 'Status', values: ['Open', 'Done'] }, series: [{ id: 'n', label: 'Issues', values: [3, 5] }] }

test('a chart is a ring of one series, or a line in steps', () => {
  expect(safeParse(contract.Chart.props, chart).success).toBe(true)
  expect(safeParse(contract.Chart.props, { ...chart, kind: 'line', curve: 'step' }).success).toBe(true)
  expect(safeParse(contract.Chart.props, { ...chart, kind: 'pie' }).success).toBe(false)
})

test('a cloud without them says so', () => {
  expect(missing([[1, 'Chart', chart, [], []]], 66)).toBe('Chart.ring')
  expect(missing([[1, 'Chart', { ...chart, kind: 'line', curve: 'step' }, [], []]], 66)).toBe('Chart.curve')
})
