import { expect, test } from 'vitest'
import { avatarLook } from '../src/surface.ts'

test('a surface draws a person as the pages do', () => {
  expect(avatarLook('Mira Okafor')).toMatchObject({ initials: 'MO', radius: '50%' })
  expect(avatarLook('Mira Okafor')).toEqual(avatarLook('Mira Okafor'))
  expect(avatarLook('Harbour app', true)).toMatchObject({ initials: 'H', radius: '6px' })
  expect(avatarLook('Mira Okafor').background).toMatch(/var\(--signal-[a-z]+\)/)
  expect(avatarLook('').initials).toBe('?')
  expect(avatarLook("Ada O'Berg (Harbour)").initials).toBe('AO')
})
