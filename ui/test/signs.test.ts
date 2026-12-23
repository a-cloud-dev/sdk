import { safeParse } from 'valibot'
import { expect, test } from 'vitest'
import { contract } from '../src/contract.ts'
import { missing } from '../src/level.ts'

test.each(['#', '!', '*', '[', ']', '_', 'U'])('%s is a key of a page', (keys) => {
  expect(safeParse(contract.Hotkey.props, { keys, label: 'x' }).success).toBe(true)
  expect(missing([[2, 'Hotkey', { keys, label: 'x' }, [], []]], 55)).toBe('Hotkey.signs')
})

test.each(['<', '##', 'mod+#', 'mod+A', 'ü'])('%s is not', (keys) => {
  expect(safeParse(contract.Hotkey.props, { keys, label: 'x' }).success).toBe(false)
})
