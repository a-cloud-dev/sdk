import { safeParse } from 'valibot'
import { expect, test } from 'vitest'
import { contract } from '../src/contract.ts'
import { missing, UI_LEVEL } from '../src/level.ts'

test('a section may be folded, and says in short what is in it', () => {
  expect(safeParse(contract.Section.props, { title: 'Sprint 3', open: false, short: 'Payments and refunds' }).success).toBe(true)
  expect(safeParse(contract.Section.events.fold, true).success).toBe(true)
  expect(safeParse(contract.Section.events.fold, 'open').success).toBe(false)
})

test('attached files may be opened from the page', () => {
  expect(safeParse(contract.Attachments.props, { files: [], open: '3' }).success).toBe(true)
  expect(safeParse(contract.Attachments.events.close, null).success).toBe(true)
  expect(missing([[2, 'Attachments', { files: [] }, ['close'], []]], 129)).toBe('Attachments.close')
})

test('a surface may be as low as one line, not lower', () => {
  const height = (value: number) => safeParse(contract.Surface.props, { name: 'mail', label: 'Mail', height: value }).success
  expect([height(20), height(19)]).toEqual([true, false])
})

test('a cloud without folds or low surfaces says so', () => {
  expect(missing([[2, 'Section', { title: 'Sprint 3' }, ['fold'], []]], 129)).toBe('Section.fold')
  expect(missing([[2, 'Surface', { name: 'mail', label: 'Mail', height: 21 }, [], []]], 129)).toBe('Surface.low')
  expect(missing([[2, 'Surface', { name: 'mail', label: 'Mail', height: 80 }, [], []]], 129)).toBeNull()
  expect(missing([[2, 'Surface', { name: 'mail', label: 'Mail', height: 'content' }, [], []]], 133)).toBe('Surface.content')
  expect(missing([[2, 'Surface', { name: 'mail', label: 'Mail', height: 'content', most: 600 }, [], []]], UI_LEVEL)).toBeNull()
  expect(missing([[2, 'Section', { title: 'Sprint 3' }, ['fold'], []]], UI_LEVEL)).toBeNull()
})

test('a mark of a row with a sign may keep only that, a text may not', () => {
  const trailing = (mark: object) => safeParse(contract.ListItem.props, { title: 'Berth', trailing: [mark] }).success
  expect(trailing({ kind: 'tag', label: 'Harbour', signal: 'blue', signOnNarrow: true })).toBe(true)
  expect(trailing({ kind: 'text', text: 'Harbour', signOnNarrow: true })).toBe(false)
  const row: [number, string, Record<string, unknown>, string[], number[]] = [2, 'ListItem', { title: 'Berth', trailing: [{ kind: 'tag', label: 'Harbour', signOnNarrow: true }] }, [], []]
  expect([missing([row], 130), missing([row], UI_LEVEL)]).toEqual(['ListItem.signOnNarrow', null])
})
