import { safeParse } from 'valibot'
import { expect, test } from 'vitest'
import { contract } from '../src/contract.ts'
import { fit } from '../src/fit.ts'
import { missing, UI_LEVEL } from '../src/level.ts'

const table = { label: 'Hours', columns: [{ key: 'mon', title: 'Mon' }], rows: [{ id: 'a', cells: [{ text: '2', edit: true }] }] }

test('a cell of a table may be typed into', () => {
  expect(safeParse(contract.Table.props, table).success).toBe(true)
  expect(safeParse(contract.Table.events.edit, { row: 'a', column: 'mon', text: '3' }).success).toBe(true)
})

const STATES = [{ value: 'open', label: 'Open', signal: 'blue' }, { value: 'done', label: 'Done', mark: { kind: 'chip', label: 'Done', signal: 'green' } }]
const chosen = (cells: unknown[], choices?: unknown) => ({ label: 'Tasks', columns: [{ key: 'state', title: 'State', ...(choices === undefined ? {} : { choices }) }], rows: [{ id: 'a', cells }] })

test.each([
  ['a value, with the choices at the column', chosen([{ value: 'open' }], STATES)],
  ['a value with its own look and its own choices', chosen([{ marks: [{ kind: 'chip', label: 'Open', signal: 'blue' }], value: 'open', choices: STATES }])],
  ['a day', chosen([{ day: '2027-01-09' }])],
  ['no day', chosen([{ marks: [{ kind: 'text', text: 'later' }], day: null }])],
])('a cell may be chosen in place: %s', (_, props) => {
  expect(safeParse(contract.Table.props, props).success).toBe(true)
  expect(missing([[2, 'Table', props, [], []]], 122)).toBe('Table.choices')
})

test.each([[{ day: '9 January' }], [{ value: 7 }], [{ value: 'open', day: null }], [{ value: 'open', text: 'x' }]])('%j is no cell', (cell) => {
  expect(safeParse(contract.Table.props, chosen([cell])).success).toBe(false)
})

test('a mark that has a value is not taken for one', () => {
  expect(missing([[2, 'Table', chosen([{ kind: 'progress', value: 0.3, label: 'Three' }]), [], []]], 122)).toBeNull()
})

test('too many choices are cut and never stop the page', () => {
  const many = Array.from({ length: 600 }, (_, at) => ({ value: String(at), label: `Choice ${at}` }))
  const cuts: unknown[] = []
  const fitted = fit(contract.Table.props, chosen([{ value: '3' }], many), '', (cut) => cuts.push(cut))
  expect(safeParse(contract.Table.props, fitted).success).toBe(true)
  expect(cuts).toHaveLength(1)
})

test('a chip may show a face in place of its words', () => {
  expect(safeParse(contract.ToggleChip.props, { label: 'Pia Nord', pressed: true, mark: { kind: 'avatar', name: 'Pia Nord' } }).success).toBe(true)
})

test('a cloud without them says so', () => {
  expect(missing([[2, 'Table', table, [], []]], 51)).toBe('Table.edit')
  expect(missing([[2, 'ToggleChip', { label: 'x', pressed: false, mark: { kind: 'avatar', name: 'x' } }, [], []]], 51)).toBe('ToggleChip.mark')
  expect(UI_LEVEL).toBeGreaterThanOrEqual(52)
})
