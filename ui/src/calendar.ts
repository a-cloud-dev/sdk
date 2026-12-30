import * as v from 'valibot'
import { day, isDay } from './day.ts'
import { several, shown } from './limits.ts'
import { ICONS, SIGNALS } from './marks.ts'

export const CALENDAR_LIMITS = { entries: 2000, lanes: 50, spans: 500, counts: 366 }
const HOUR_HEIGHTS = { least: 24, most: 120 }

const short = shown(500)
const id = v.pipe(v.string(), v.maxLength(200))
const YEARS = { first: '1900', last: '2200' }
const INSTANT = /^\d{4}-\d{2}-\d{2}T([01]\d|2[0-3]):[0-5]\d(:[0-5]\d(\.\d{1,9})?)?(Z|[+-]([01]\d|2[0-3]):[0-5]\d)$/

const inYears = (value: string): boolean => value.slice(0, 4) >= YEARS.first && value.slice(0, 4) <= YEARS.last
const isInstant = (value: string): boolean => INSTANT.test(value) && isDay(value.slice(0, 10)) && inYears(value)
/** A moment with its zone, such as `2027-01-04T08:00:00Z` or what `toISOString()` gives. */
export const instant = v.pipe(v.string(), v.maxLength(40), v.check(isInstant, 'not an instant with a zone'))
const isShownDay = (value: string): boolean => isDay(value) && inYears(value)

const isZone = (value: string): boolean => {
  try {
    new Intl.DateTimeFormat('en', { timeZone: value })
    return true
  } catch {
    return false
  }
}

const when = v.pipe(v.string(), v.maxLength(40))
export const shownDay = v.pipe(v.string(), v.maxLength(10), v.check(isShownDay, `not a date between ${YEARS.first} and ${YEARS.last}`))
const zone = v.pipe(v.string(), v.maxLength(200), v.check(isZone, (issue) => `unknown time zone ${issue.input}`))

type Span = { start: string; end: string; allDay?: boolean | undefined }

function fault({ start, end, allDay }: Span): string | null {
  const [fits, wanted] = allDay ? [isShownDay, 'days'] : [isInstant, 'instants with a zone']
  if (!fits(start) || !fits(end)) return `start and end are ${wanted} between ${YEARS.first} and ${YEARS.last}, got ${start} and ${end}`
  return (allDay ? end >= start : Date.parse(end) >= Date.parse(start)) ? null : `it ends at ${end}, before it starts at ${start}`
}

const holds = (span: Span) => fault(span) === null
const signal = v.picklist(SIGNALS)
export const clock = v.optional(v.picklist(['auto', '12', '24']))
const minute = v.pipe(v.number(), v.integer(), v.minValue(0), v.maxValue(1440))
export const weekday = v.pipe(v.number(), v.integer(), v.minValue(1), v.maxValue(7))
const span = { start: when, end: when, allDay: v.optional(v.boolean()) }
const moment = { start: when, end: when }

const entry = v.strictObject({
  id,
  title: short,
  icon: v.optional(v.picklist(ICONS)),
  ...span,
  signal: v.optional(signal),
  state: v.optional(v.picklist(['firm', 'tentative', 'unanswered', 'free'])),
  editable: v.optional(v.boolean()),
  declined: v.optional(v.boolean()),
  detail: v.optional(short),
  also: v.optional(several(signal, 10)),
  check: v.optional(v.picklist(['open', 'done'])),
  lanes: v.optional(v.pipe(v.array(id), v.maxLength(CALENDAR_LIMITS.lanes))),
})

const soundEntry = v.pipe(entry, v.check((input: v.InferOutput<typeof entry>) => holds(input), (issue) => `entry "${issue.input.id}": ${fault(issue.input)}`))
const draft = v.strictObject({ ...span, title: short, signal: v.optional(signal) })
const suggestion = v.strictObject(span)
const busy = v.pipe(v.strictObject({ ...moment, tentative: v.optional(v.boolean()) }), v.check((input: Span & { tentative?: boolean | undefined }) => holds(input), (issue) => `busy time: ${fault(issue.input)}`))
const open = v.pipe(v.strictObject(moment), v.check(holds, (issue) => `open time: ${fault(issue.input)}`))

const lane = v.strictObject({
  id,
  name: short,
  note: v.optional(short),
  signal: v.optional(signal),
  busy: several(busy, CALENDAR_LIMITS.spans),
  open: v.optional(several(open, CALENDAR_LIMITS.spans)),
})

const shownDays = v.pipe(v.number(), v.integer(), v.minValue(1), v.maxValue(7))
const hourHeight = v.pipe(v.number(), v.integer(), v.minValue(HOUR_HEIGHTS.least), v.maxValue(HOUR_HEIGHTS.most))
const hours = v.strictObject({ from: minute, to: minute, weekdays: v.pipe(v.array(weekday), v.maxLength(7)) })

const counts = v.pipe(v.record(shownDay, v.pipe(v.number(), v.integer(), v.minValue(0))), v.check((days: Record<string, number>) => Object.keys(days).length <= CALENDAR_LIMITS.counts, `counts are for ${CALENDAR_LIMITS.counts} days at most`))

export const calendarProps = {
  label: short,
  view: v.picklist(['day', 'week', 'month', 'list', 'year']),
  date: shownDay,
  entries: several(soundEntry, CALENDAR_LIMITS.entries),
  selected: v.optional(id),
  draft: v.optional(v.pipe(draft, v.check((input: v.InferOutput<typeof draft>) => holds(input), (issue) => `draft: ${fault(issue.input)}`))),
  suggestion: v.optional(v.pipe(suggestion, v.check((input: v.InferOutput<typeof suggestion>) => holds(input), (issue) => `suggestion: ${fault(issue.input)}`))),
  lanes: v.optional(several(lane, CALENDAR_LIMITS.lanes)),
  sideBySide: v.optional(v.boolean()),
  counts: v.optional(counts),
  newSignal: v.optional(signal),
  timeZone: v.optional(zone),
  secondTimeZone: v.optional(zone),
  weekStart: v.optional(weekday),
  hiddenWeekdays: v.optional(v.pipe(v.array(weekday), v.maxLength(6))),
  workHours: v.optional(v.union([hours, v.pipe(v.array(hours), v.maxLength(50))])),
  weekNumbers: v.optional(v.boolean()),
  days: v.optional(v.pipe(v.number(), v.integer(), v.minValue(1), v.maxValue(366))),
  phoneDays: v.optional(shownDays),
  pager: v.optional(v.boolean()),
  hourHeight: v.optional(hourHeight),
  linked: v.optional(v.boolean()),
  clock,
}

export const calendarEvents = {
  select: v.nullable(id),
  open: id,
  create: v.strictObject({ start: when, end: when, allDay: v.boolean() }),
  change: v.strictObject({ id, start: when, end: when, allDay: v.boolean(), kind: v.picklist(['move', 'resize']), copy: v.boolean() }),
  delete: id,
  check: id,
  date: day,
  day: day,
  month: day,
  edit: id,
  choose: v.strictObject({ id, item: id }),
  zoom: hourHeight,
  end: v.null(),
  close: v.null(),
}
