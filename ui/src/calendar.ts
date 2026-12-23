import * as v from 'valibot'
import { day } from './day.ts'
import { SIGNALS } from './marks.ts'

export const CALENDAR_LIMITS = { entries: 2000, lanes: 50, spans: 500 }

const short = v.pipe(v.string(), v.maxLength(500))
const id = v.pipe(v.string(), v.maxLength(200))
const when = v.pipe(v.string(), v.maxLength(40))
const signal = v.picklist(SIGNALS)
const minute = v.pipe(v.number(), v.integer(), v.minValue(0), v.maxValue(1440))
const weekday = v.pipe(v.number(), v.integer(), v.minValue(1), v.maxValue(7))
const span = { start: when, end: when, allDay: v.optional(v.boolean()) }
const moment = { start: when, end: when }

const entry = v.strictObject({
  id,
  title: short,
  ...span,
  signal: v.optional(signal),
  state: v.optional(v.picklist(['firm', 'tentative', 'free'])),
  editable: v.optional(v.boolean()),
  declined: v.optional(v.boolean()),
  detail: v.optional(short),
})

const lane = v.strictObject({
  id,
  name: short,
  signal: v.optional(signal),
  busy: v.pipe(v.array(v.strictObject({ ...moment, tentative: v.optional(v.boolean()) })), v.maxLength(CALENDAR_LIMITS.spans)),
  open: v.optional(v.pipe(v.array(v.strictObject(moment)), v.maxLength(CALENDAR_LIMITS.spans))),
})

export const calendarProps = {
  label: short,
  view: v.picklist(['day', 'week', 'month', 'list']),
  date: day,
  entries: v.pipe(v.array(entry), v.maxLength(CALENDAR_LIMITS.entries)),
  selected: v.optional(id),
  draft: v.optional(v.strictObject({ ...span, title: short, signal: v.optional(signal) })),
  suggestion: v.optional(v.strictObject(span)),
  lanes: v.optional(v.pipe(v.array(lane), v.maxLength(CALENDAR_LIMITS.lanes))),
  newSignal: v.optional(signal),
  timeZone: v.optional(id),
  secondTimeZone: v.optional(id),
  weekStart: v.optional(weekday),
  hiddenWeekdays: v.optional(v.pipe(v.array(weekday), v.maxLength(6))),
  workHours: v.optional(v.strictObject({ from: minute, to: minute, weekdays: v.pipe(v.array(weekday), v.maxLength(7)) })),
  weekNumbers: v.optional(v.boolean()),
}

export const calendarEvents = {
  select: v.nullable(id),
  open: id,
  create: v.strictObject({ start: when, end: when, allDay: v.boolean() }),
  change: v.strictObject({ id, start: when, end: when, allDay: v.boolean(), kind: v.picklist(['move', 'resize']), copy: v.boolean() }),
  delete: id,
  date: day,
  day: day,
  close: v.null(),
}
