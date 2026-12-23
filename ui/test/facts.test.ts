import { safeParse } from 'valibot'
import { expect, test } from 'vitest'
import { contract } from '../src/contract.ts'
import { missing, UI_LEVEL } from '../src/level.ts'

const facts = [{ kind: 'avatar', name: 'Pia Nord' }, { kind: 'text', text: '11' }]

test('a section states facts beside its buttons', () => {
  expect(safeParse(contract.Section.props, { title: 'Sprint 2', facts }).success).toBe(true)
})

test('a cloud without them says so', () => {
  expect(missing([[2, 'Section', { title: 'Sprint 2', facts }, [], []]], 30)).toBe('Section.facts')
  expect(UI_LEVEL).toBeGreaterThanOrEqual(31)
})
