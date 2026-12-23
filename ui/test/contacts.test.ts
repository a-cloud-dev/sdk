import { safeParse } from 'valibot'
import { expect, test } from 'vitest'
import { contract } from '../src/contract.ts'
import { missing } from '../src/level.ts'

test('a value may be linked and copied, a face may be a picture in three sizes', () => {
  expect(safeParse(contract.Property.props, { label: 'Mail', to: 'mailto:pia@example.org', copy: 'pia@example.org' }).success).toBe(true)
  expect(safeParse(contract.ListItem.props, { title: 'Pia', copy: '+49 30 1234' }).success).toBe(true)
  expect(safeParse(contract.Avatar.props, { name: 'Pia', file: 'photo', size: 'large' }).success).toBe(true)
})

test('a cloud without them says so', () => {
  expect(missing([[2, 'Menu', { label: 'More', items: [{ id: 'a', label: 'Copy', copy: '+49 30' }] }, [], []]], 55)).toBe('Menu.value')
  expect(missing([[2, 'Menu', { label: 'More', items: [{ id: 'a', label: 'Copy', copy: '/a' }] }, [], []]], 55)).toBeNull()
  expect(missing([[2, 'Property', { label: 'Mail', copy: 'x' }, [], []]], 52)).toBe('Property.copy')
  expect(missing([[2, 'ListItem', { title: 'Pia', leading: [{ kind: 'avatar', name: 'Pia', file: 'photo' }] }, [], []]], 52)).toBe('mark:avatar.picture')
})
