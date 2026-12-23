import { safeParse } from 'valibot'
import { expect, test } from 'vitest'
import { contract } from '../src/contract.ts'
import { missing, UI_LEVEL } from '../src/level.ts'

const kept: Parameters<typeof missing>[0] = [[1, 'DockWindow', { title: 'Tea', keep: { to: '/timer' } }, [], []]]

test('a window says where its pill leads, and nothing else', () => {
  const props = contract.DockWindow.props
  expect(safeParse(props, { title: 'Tea', keep: { to: '/timer' } }).success).toBe(true)
  expect(safeParse(props, { title: 'Tea', keep: { to: '/timer', size: 'large' } }).success).toBe(false)
  expect(safeParse(props, { title: 'Tea', keep: true }).success).toBe(false)
})

test('a cloud before it says what it lacks', () => {
  expect(missing(kept, 65)).toBe('DockWindow.keep')
  expect(missing(kept, UI_LEVEL)).toBeNull()
})
