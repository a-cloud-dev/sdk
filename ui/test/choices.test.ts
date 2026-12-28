import { safeParse } from 'valibot'
import { expect, test } from 'vitest'
import { contract } from '../src/contract.ts'
import { missing, UI_LEVEL } from '../src/level.ts'

test('a choice of several may make a new one, with a name', () => {
  expect(safeParse(contract.MultiSelectField.events.create, 'Harbour').success).toBe(true)
  expect(safeParse(contract.MultiSelectField.events.create, '').success).toBe(false)
})

test('a cloud that makes no new choices says so', () => {
  const field = (events: string[]) => [[2, 'MultiSelectField', { label: 'Labels', values: [], options: [] }, events, []] satisfies [number, string, object, string[], number[]]]
  expect(missing(field(['change', 'create']), 131)).toBe('MultiSelectField.create')
  expect(missing(field(['change', 'create']), UI_LEVEL)).toBeNull()
  expect(missing(field(['change']), 131)).toBeNull()
})
