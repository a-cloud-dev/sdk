import { safeParse } from 'valibot'
import { expect, test } from 'vitest'
import { contract } from '../src/contract.ts'
import { missing } from '../src/level.ts'
import type { WireNode } from '../src/protocol.ts'

const menu = (items: object[]): WireNode[] => [[1, 'Menu', { label: 'More', items }, ['choose'], []]]
const page = (search: object): WireNode[] => [[1, 'Page', { title: 'Inbox', search: { placeholder: 'Search', ...search } }, [], []]]

test('an entry of a menu shows a colour and may open further entries', () => {
  const colours = [{ id: 'colour', label: 'Colour', items: [{ id: 'red', label: 'Red', signal: 'red', checked: true }] }]
  const accepts = (items: object[]) => safeParse(contract.Menu.props, { label: 'More', items }).success

  expect(accepts(colours)).toBe(true)
  expect(accepts([{ id: 'work', label: 'Copy to Work', signal: 'blue', signalLabel: 'Work' }])).toBe(true)
  expect(accepts([{ id: 'red', label: 'Red', signal: '#ff0000' }])).toBe(false)
  expect(accepts([{ id: 'a', label: 'A', items: [{ id: 'b', label: 'B', items: [] }] }])).toBe(false)
  expect([missing(menu(colours), 105), missing(menu([{ id: 'red', label: 'Red', signal: 'red' }]), 105), missing(menu(colours), 106)]).toEqual(['Menu.entries', 'Menu.signal', null])
  expect(missing(menu([{ id: 'red', label: 'Red' }]), 105)).toBeNull()
})

test('the main action of an app may offer a choice, and an older cloud says that it cannot show it', () => {
  const kinds = [{ id: 'document', label: 'Document', icon: 'document' }, { id: 'sheet', label: 'Spreadsheet', icon: 'spreadsheet' }]
  const action = (props: object): WireNode[] => [[1, 'NavAction', { label: 'New', ...props }, ['choose'], []]]

  expect(safeParse(contract.NavAction.props, { label: 'New', items: kinds }).success).toBe(true)
  expect(safeParse(contract.NavAction.events.choose, 'sheet').success).toBe(true)
  expect([missing(action({ items: kinds }), 107), missing(action({ items: kinds }), 108), missing(action({}), 107)]).toEqual(['NavAction.items', null, null])
})

test('an entry of a menu may ask for a file of the device, and an older cloud says that it cannot', () => {
  const items = [{ id: 'add', label: 'Add pages', file: { accept: '.pdf', multiple: true } }]
  const files = [{ id: 'u1', name: 'a.pdf', size: 3 }]
  const nodes: WireNode[] = [[1, 'Menu', { label: 'New', items }, ['file'], []]]

  expect(safeParse(contract.Menu.props, { label: 'New', items }).success).toBe(true)
  expect(safeParse(contract.NavAction.events.file, { id: 'add', files }).success).toBe(true)
  expect(safeParse(contract.NavItem.props, { label: 'New', menu: items }).success).toBe(false)
  expect([missing(nodes, 113), missing(nodes, 114)]).toEqual(['Menu.file', null])
})

test('a search hands over what it found, and an older cloud says that it cannot show it', () => {
  const hits = [{ id: 'hit:1', label: 'Lunch', note: 'Friday, with Ben', icon: 'calendar', signal: 'green' }]

  expect(safeParse(contract.Page.props, { title: 'Inbox', search: { placeholder: 'Search', hits } }).success).toBe(true)
  expect(safeParse(contract.Page.props, { title: 'Inbox', search: { placeholder: 'Search', hits: Array.from({ length: 21 }, () => hits[0]) } }).success).toBe(false)
  expect([missing(page({ hits }), 105), missing(page({ hits }), 106), missing(page({}), 105)]).toEqual(['Page.hits', null, null])
})
