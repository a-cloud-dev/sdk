import { safeParse } from 'valibot'
import { expect, test } from 'vitest'
import { contract } from '../src/contract.ts'
import { missing, UI_LEVEL } from '../src/level.ts'
import type { WireNode } from '../src/protocol.ts'

const accepts = (choice: object) => safeParse(contract.MomentPicker.props, { label: 'Send later', choices: [choice] }).success

test('a named moment is an instant with a zone or some minutes ahead, never both', () => {
  expect([{ label: 'Tomorrow', at: '2027-01-04T07:00:00.000Z' }, { label: 'Tomorrow', at: '2027-01-04T08:00:00+01:00' }, { label: 'In 20 minutes', in: 20 }].map(accepts)).toEqual([true, true, true])
  expect([{ label: 'Tomorrow', at: '2027-01-04' }, { label: 'Tomorrow', at: '2027-01-04T08:00' }, { label: 'Now', in: 0 }, { label: 'Both', in: 5, at: '2027-01-04T08:00:00Z' }, { label: 'None' }].map(accepts)).toEqual([false, false, false, false, false])
})

test('a cloud without it says so', () => {
  const page: WireNode[] = [[2, 'MomentPicker', { label: 'Send later' }, ['choose'], []]]
  expect(missing(page, 132)).toBe('MomentPicker')
  expect(missing(page, UI_LEVEL)).toBeNull()
})
