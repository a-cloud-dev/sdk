import { safeParse } from 'valibot'
import { expect, test } from 'vitest'
import { contract } from '../src/contract.ts'
import { missing } from '../src/level.ts'

const fits = (actions: unknown) => safeParse(contract.FileActions.props, { node: '42', actions }).success

test('the actions of a file are a list of at least one of five', () => {
  expect([fits(['share', 'versions', 'rename', 'download']), fits([]), fits(['delete'])]).toEqual([true, false, false])
})

test('a cloud without them says so', () => {
  expect(missing([[2, 'FileActions', { node: '42', actions: ['share'] }, [], []]], 57)).toBe('FileActions')
})

test('a cloud that cannot put a file into the trash for an app says so', () => {
  expect(missing([[2, 'FileActions', { node: '42', actions: ['trash'] }, [], []]], 137)).toBe('FileActions.trash')
})

test('the button that only shares a file draws without actions', () => {
  expect(safeParse(contract.FileActions.props, { node: '42', only: 'share' }).success).toBe(true)
  expect(missing([[2, 'FileActions', { node: '42', only: 'share' }, [], []]], 141)).toBeNull()
})
