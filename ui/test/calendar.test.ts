import { safeParse } from 'valibot'
import { describe, expect, test } from 'vitest'
import { contract } from '../src/contract.ts'
import { missing } from '../src/level.ts'
import type { WireNode } from '../src/protocol.ts'

const entry = { id: 'survey', title: 'Survey', start: '2026-06-17T08:00:00Z', end: '2026-06-17T11:00:00+02:00' }
const day = { id: 'week', title: 'Dock', start: '2026-06-16', end: '2026-06-20', allDay: true }
const calendar = (props: object) => safeParse(contract.Calendar.props, { label: 'Tides', view: 'week', date: '2026-06-17', entries: [entry, day], ...props })
const said = (props: object) => calendar(props).issues?.map((issue) => issue.message).join('; ') ?? ''

describe('what a calendar is given', () => {
  test('is a real instant or day and a known zone', () => {
    expect(calendar({ timeZone: 'Europe/Berlin', secondTimeZone: 'Asia/Tokyo' }).success).toBe(true)
  })

  test.each(['timeZone', 'secondTimeZone'])('names an unknown %s', (field) => {
    expect(said({ [field]: 'Mars/Olympus' })).toContain('Mars/Olympus')
  })

  test.each([
    ['text for a time', { start: 'tomorrow' }],
    ['a time without a zone', { start: '2026-06-17T08:00:00' }],
    ['a day for a timed entry', { start: '2026-06-17' }],
    ['a month that does not exist', { start: '2026-13-17T08:00:00Z' }],
    ['an end before the start', { end: '2026-06-16T09:00:00Z' }],
    ['a year far away', { end: '+200000-01-01T00:00:00Z' }],
    ['a year before 1900', { start: '1800-01-01T00:00:00Z' }],
  ])('refuses %s and names the entry', (_, wrong) => {
    expect(said({ entries: [{ ...entry, ...wrong }] })).toContain('survey')
  })

  test('may be ticked, unanswered and in several calendars, with hours per weekday', () => {
    expect(calendar({ entries: [{ ...entry, state: 'unanswered', also: ['teal', 'red'], check: 'open' }], days: 4, phoneDays: 7, pager: false, clock: '24', workHours: [{ from: 540, to: 720, weekdays: [1] }, { from: 780, to: 1020, weekdays: [1, 2] }] }).success).toBe(true)
    expect(calendar({ view: 'list', days: 42 }).success).toBe(true)
    expect(calendar({ days: 367 }).success).toBe(false)
    expect(calendar({ workHours: { from: 540, to: 1020, weekdays: [1] } }).success).toBe(true)
  })

  test('shows a year with how much there is on a day, and people side by side', () => {
    expect(calendar({ view: 'year', counts: { '2026-06-17': 3 } }).success).toBe(true)
    expect(calendar({ counts: { '2026-13-17': 3 } }).success).toBe(false)
    expect(calendar({ counts: { '2026-06-17': -1 } }).success).toBe(false)
    expect(calendar({ view: 'day', sideBySide: true, lanes: [{ id: 'mia', name: 'Mia', note: 'Unknown', busy: [] }], entries: [{ ...entry, lanes: ['mia'] }] }).success).toBe(true)
  })

  test('has a menu for the selected entry, and what it draws can be printed', () => {
    expect(calendar({ selected: 'survey', menu: [{ id: 'edit', label: 'Edit' }] }).success).toBe(true)
    expect(safeParse(contract.Print.props, { title: 'June 2026' }).success).toBe(true)
  })

  test.each([
    ['Print', [2, 'Print', { title: 'June' }, ['close'], []]],
    ['Calendar.year', [2, 'Calendar', { view: 'year' }, [], []]],
    ['Calendar.menu', [2, 'Calendar', { menu: [] }, [], []]],
    ['Calendar.sideBySide', [2, 'Calendar', { entries: [{ lanes: ['mia'] }] }, [], []]],
    ['Calendar.edit', [2, 'Calendar', {}, ['edit'], []]],
  ] satisfies Array<[string, WireNode]>)('a server without %s is told so', (name, wire) => {
    expect([missing([wire], 101), missing([wire], 102)]).toEqual([name, null])
  })

  test('tells that the end of its list is near, and a server without it is told so', () => {
    const wire: WireNode = [2, 'Calendar', { view: 'list' }, ['end'], []]
    expect(safeParse(contract.Calendar.events.end, null).success).toBe(true)
    expect([missing([wire], 102), missing([wire], 103)]).toEqual(['Calendar.end', null])
  })

  test('has an hour as tall as asked, within bounds', () => {
    expect(calendar({ hourHeight: 72 }).success).toBe(true)
    expect(calendar({ hourHeight: 12 }).success).toBe(false)
    expect(calendar({ hourHeight: 400 }).success).toBe(false)
  })

  test('holds days, drafts, suggestions and busy times to the same', () => {
    expect(calendar({ entries: [{ ...day, start: '2026-06-16T00:00:00Z' }] }).success).toBe(false)
    expect(calendar({ draft: { title: 'x', start: 'soon', end: 'later' } }).success).toBe(false)
    expect(calendar({ suggestion: { start: entry.end, end: '2026-06-01T00:00:00Z' } }).success).toBe(false)
    expect(calendar({ lanes: [{ id: 'a', name: 'A', busy: [{ start: 'x', end: 'y' }] }] }).success).toBe(false)
    expect(calendar({ date: '2300-01-01' }).success).toBe(false)
  })
})

test('the file a window is for may be a filled link, and a server without it is told so', () => {
  const wire: WireNode = [2, 'FileLink', { label: 'Save', file: 'export', variant: 'filled' }, [], []]
  expect(safeParse(contract.FileLink.props, wire[2]).success).toBe(true)
  expect([missing([wire], 102), missing([wire], 103)]).toEqual(['FileLink.variant', null])
})
