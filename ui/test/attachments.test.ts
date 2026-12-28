import { safeParse } from 'valibot'
import { expect, test } from 'vitest'
import { contract } from '../src/contract.ts'
import { missing, UI_LEVEL } from '../src/level.ts'

const { props, events } = contract.Attachments

test('attached files have a name, and may have a size, a kind, a picture and a menu', () => {
  const file = { id: '7', name: 'Quay.jpg', size: 48_000, type: 'image/jpeg', picture: '7-picture', file: '7', note: 'Pia Nord' }
  expect(safeParse(props, { files: [file, { id: '8', name: 'Plan' }], as: 'rows', menu: [{ id: 'keep', label: 'Save to Files' }] }).success).toBe(true)
  expect(safeParse(props, { files: [{ id: '7', name: 'Quay.jpg', size: -1 }] }).success).toBe(false)
  expect(safeParse(props, { files: [], as: 'cards' }).success).toBe(false)
  expect(safeParse(events.choose, { id: 'keep', file: '7' }).success).toBe(true)
})

test('a cloud without them says so', () => {
  expect(missing([[2, 'Attachments', { files: [] }, [], []]], 126)).toBe('Attachments')
  expect(missing([[2, 'Attachments', { files: [] }, [], []]], UI_LEVEL)).toBeNull()
})
