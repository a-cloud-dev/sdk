import * as v from 'valibot'
import { day } from './day.ts'
import { several, shown } from './limits.ts'
import { SIGNALS } from './marks.ts'

export const CHART_LIMITS = { points: 366, series: 8 }

const exact = v.pipe(v.string(), v.maxLength(500))
const short = shown(500)
const number = v.pipe(v.number(), v.finite())
const values = several(v.nullable(number), CHART_LIMITS.points)
const notes = several(short, CHART_LIMITS.points)

const axis = v.variant('kind', [
  v.strictObject({ kind: v.literal('days'), label: short, values: several(day, CHART_LIMITS.points), notes: v.optional(notes) }),
  v.strictObject({ kind: v.literal('words'), label: short, values: several(short, CHART_LIMITS.points), notes: v.optional(notes), signals: v.optional(several(v.picklist(SIGNALS), CHART_LIMITS.points)) }),
])

const series = v.strictObject({ id: exact, label: short, signal: v.optional(v.picklist(SIGNALS)), values })

export const chartProps = {
  label: short,
  kind: v.picklist(['line', 'bar', 'area', 'points', 'ring']),
  curve: v.optional(v.picklist(['step'])),
  stacked: v.optional(v.boolean()),
  x: axis,
  series: several(series, CHART_LIMITS.series),
  target: v.optional(v.strictObject({ label: short, values })),
  average: v.optional(v.strictObject({ label: short, value: number })),
  empty: v.optional(short),
  whole: v.optional(v.strictObject({ label: short, text: short })),
}

export const chartEvents = { press: v.strictObject({ series: exact, at: v.pipe(v.number(), v.integer(), v.minValue(0), v.maxValue(CHART_LIMITS.points - 1)) }) }
