import * as v from 'valibot'
import { day } from './day.ts'
import { SIGNALS } from './marks.ts'

export const TIMELINE_LIMITS = { rows: 2000, links: 2000, markers: 100 }

const short = v.pipe(v.string(), v.maxLength(500))
const id = v.pipe(v.string(), v.maxLength(200))
const signal = v.optional(v.picklist(SIGNALS))

const row = v.strictObject({
  id,
  parent: v.optional(id),
  title: short,
  start: v.optional(day),
  end: v.optional(day),
  signal,
  progress: v.optional(v.pipe(v.number(), v.minValue(0), v.maxValue(1))),
  folded: v.optional(v.boolean()),
})

const link = v.strictObject({ source: id, target: id })
const marker = v.strictObject({ date: day, label: short })

export const timelineProps = {
  label: short,
  column: short,
  scale: v.picklist(['week', 'month', 'quarter']),
  rows: v.pipe(v.array(row), v.maxLength(TIMELINE_LIMITS.rows)),
  links: v.optional(v.pipe(v.array(link), v.maxLength(TIMELINE_LIMITS.links))),
  markers: v.optional(v.pipe(v.array(marker), v.maxLength(TIMELINE_LIMITS.markers))),
  empty: v.optional(short),
}

export const timelineEvents = {
  move: v.strictObject({ id, start: day, end: day }),
  open: id,
  link: v.strictObject({ from: id, to: id }),
  unlink: v.strictObject({ from: id, to: id }),
  reorder: v.strictObject({ id, parent: v.nullable(id), before: v.nullable(id) }),
  scale: v.picklist(['week', 'month', 'quarter']),
}

export const colourFieldProps = {
  label: short,
  value: v.union([v.picklist(SIGNALS), v.literal('')]),
  options: v.pipe(v.array(v.strictObject({ value: v.picklist(SIGNALS), label: short })), v.maxLength(SIGNALS.length)),
  disabled: v.optional(v.boolean()),
}

export const colourFieldEvents = { change: v.picklist(SIGNALS) }

export const sectionActions = v.optional(
  v.pipe(v.array(v.strictObject({ id, label: short, disabled: v.optional(v.boolean()), primary: v.optional(v.boolean()) })), v.maxLength(5)),
)
