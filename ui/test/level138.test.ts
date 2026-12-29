import * as v from 'valibot'
import { expect, test } from 'vitest'
import { contract } from '../src/contract.ts'
import { missing, UI_LEVEL } from '../src/level.ts'
import type { WireNode } from '../src/protocol.ts'

const NEW: [string, WireNode][] = [
  ['NavItem.stays', [2, 'NavItem', { label: 'More labels', stays: true }, ['press'], []]],
  ['Dialog.cancel', [2, 'Dialog', { title: 'Cancel the event?', open: true, confirm: { label: 'Cancel the event', danger: true }, cancel: 'Keep it' }, ['close', 'confirm'], []]],
]

test.each(NEW)('%s is known from level 138 on', (name, node) => {
  const [, type, props] = node
  const known = Object.entries(contract).find(([one]) => one === type)?.[1]
  expect(known && v.is(known.props, props)).toBe(true)
  expect(missing([node], 137)).toBe(name)
  expect(missing([node], UI_LEVEL)).toBeNull()
})
