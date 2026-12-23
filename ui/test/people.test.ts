import { safeParse } from 'valibot'
import { expect, test } from 'vitest'
import { contract } from '../src/contract.ts'
import { missing } from '../src/level.ts'

const field = contract.PeopleField
const anna = { id: 'c-1', title: 'Anna Berg', description: 'anna@example.com', file: 'face' }
const props = { label: 'Guests', value: [anna, { id: 'x', title: 'x', typed: true, invalid: true }], found: { query: 'an', people: [anna] }, suggestedOnly: true }

test('a field for people takes entries and the suggestions for what was typed', () => {
  expect(safeParse(field.props, props).success).toBe(true)
  expect(safeParse(field.events.change, [anna]).success).toBe(true)
  expect(safeParse(field.events.search, 'an').success).toBe(true)
})

test('it refuses what it does not know and more than it holds', () => {
  expect(safeParse(field.props, { ...props, value: [{ ...anna, html: '<b>' }] }).success).toBe(false)
  expect(safeParse(field.props, { ...props, value: Array.from({ length: 101 }, (_, at) => ({ id: `${at}`, title: 't' })) }).success).toBe(false)
  expect(safeParse(field.props, { ...props, found: { query: 'a', people: Array.from({ length: 21 }, () => anna) } }).success).toBe(false)
})

test('a cloud without it says so', () => {
  expect(missing([[2, 'PeopleField', props, [], []]], 55)).toBe('PeopleField')
})
