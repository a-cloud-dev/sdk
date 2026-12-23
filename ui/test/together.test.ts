import { safeParse } from 'valibot'
import { expect, test } from 'vitest'
import { contract } from '../src/contract.ts'
import { missing, UI_LEVEL } from '../src/level.ts'

const session = { kind: 'page', id: '7' }

test('a text is edited together in a live room of the plugin', () => {
  expect(safeParse(contract.RichText.props, { label: 'Text', value: null, session }).success).toBe(true)
  expect(safeParse(contract.RichText.props, { label: 'Text', value: null, session: { kind: 'page' } }).success).toBe(false)
})

test('a cloud without it says so', () => {
  expect(missing([[2, 'RichText', { label: 'Text', value: null, session }, ['change'], []]], 34)).toBe('RichText.session')
  expect(UI_LEVEL).toBeGreaterThanOrEqual(35)
})
