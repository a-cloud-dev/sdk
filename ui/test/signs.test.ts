import { expect, test } from 'vitest'
import { PRESSED_KEYS } from '../src/contract.ts'
import { missing } from '../src/level.ts'

test.each(['#', '!', '*', '[', ']', '_', 'U'])('%s is a key of a page', (keys) => {
  expect(PRESSED_KEYS.test(keys)).toBe(true)
  expect(missing([[2, 'Hotkey', { keys, label: 'x' }, [], []]], 55)).toBe('Hotkey.signs')
})

test.each(['<', '##', 'mod+#', 'mod+A', 'ü'])('%s is not', (keys) => {
  expect(PRESSED_KEYS.test(keys)).toBe(false)
})
