import { safeParse } from 'valibot'
import { expect, test } from 'vitest'
import { contract } from '../src/contract.ts'
import { missing, UI_LEVEL } from '../src/level.ts'

const uploaded = [{ id: 'a1', name: 'plan.pdf', size: 1200 }]

test('a page takes files dropped anywhere on it', () => {
  expect(safeParse(contract.DropArea.props, { label: 'Attach to WEB-3', accept: 'image/*' }).success).toBe(true)
  expect(safeParse(contract.DropArea.events.drop, uploaded).success).toBe(true)
})

test('a cover picture is chosen, moved and removed', () => {
  expect(safeParse(contract.Banner.props, { file: 'cover', position: 30 }).success).toBe(true)
  expect(safeParse(contract.Banner.props, { position: 101 }).success).toBe(false)
  expect(Object.keys(contract.Banner.events)).toEqual(['choose', 'move', 'remove'])
  expect(safeParse(contract.Banner.events.choose, uploaded[0]).success).toBe(true)
  expect(safeParse(contract.Banner.events.move, 72).success).toBe(true)
})

test('an older cloud names what it lacks', () => {
  expect(missing([[2, 'DropArea', { label: 'Attach' }, ['drop'], []]], 36)).toBe('DropArea')
  expect(missing([[2, 'Banner', { colour: '#336699' }, ['choose'], []]], 36)).toBe('Banner.choose')
  expect(missing([[2, 'Banner', { file: 'cover', position: 30 }, [], []]], 36)).toBe('Banner.position')
  expect(UI_LEVEL).toBeGreaterThanOrEqual(37)
})
