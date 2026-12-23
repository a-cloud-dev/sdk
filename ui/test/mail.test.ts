import { safeParse } from 'valibot'
import { expect, test } from 'vitest'
import { contract } from '../src/contract.ts'
import { missing } from '../src/level.ts'

test('a mail body takes the id of a message and nothing to draw itself', () => {
  expect(safeParse(contract.MailBody.props, { message: '12' }).success).toBe(true)
  expect(safeParse(contract.MailBody.props, { message: '12', html: '<b>x</b>' }).success).toBe(false)
  expect(missing([[2, 'MailBody', { message: '12' }, [], []]], 41)).toBe('MailBody')
})
