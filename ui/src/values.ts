import * as v from 'valibot'
import { beginEntry } from './begin.ts'
import { instant } from './calendar.ts'
import { isDay } from './day.ts'
import { link, several, shown } from './limits.ts'
import { ICONS, mark, marks, MARK_LIMITS, trailMark, SIGNALS } from './marks.ts'

/** The longest text a press may put on the clipboard. */
export const COPIED_CHARS = 100_000
export const LIMITS = { options: 500, columns: 20, cards: 2000, files: 20, tabs: 20, lanes: 100, limit: 9999, chosen: 100, entries: 50, actions: 5, images: 100, hits: 20, rows: 2000, branches: 10_000 }

export const mediaType = v.pipe(v.string(), v.maxLength(127), v.regex(/^[\w.+-]+\/([\w.+-]+|\*)$/))
export const short = shown(500)
export const exact = v.pipe(v.string(), v.maxLength(500))
export const long = v.pipe(v.string(), v.maxLength(20_000))
export const flag = v.optional(v.boolean())
export const key = v.pipe(v.string(), v.maxLength(200))
export const address = link
export const icon = v.picklist(ICONS)
export const windowSize = v.picklist(['small', 'normal', 'large'])
export const gap = v.optional(v.picklist([0, 1, 2, 3, 4, 6]))
export const upload = v.strictObject({ id: key, name: exact, size: v.pipe(v.number(), v.integer(), v.minValue(0)) })

export const isDate = (value: string): boolean => value === '' || isDay(value)
export const date = v.pipe(v.string(), v.maxLength(10), v.check(isDate, 'not a date'))
export const time = v.pipe(v.string(), v.regex(/^(([01]\d|2[0-3]):[0-5]\d)?$/, 'not a time of day'))
export const option = v.strictObject({ value: exact, label: short, signal: v.optional(v.picklist(SIGNALS)), mark: v.optional(mark) })
export const options = several(option, LIMITS.options)

/** The keys a page may take; any other can only be told. */
export const PRESSED_KEYS = /^(escape|(mod\+(shift\+)?)?enter|mod\+(shift\+)?z|mod\+p|[a-zA-Z0-9/?.,#!*[\]_+]( [a-z0-9])?)$/

export const nodeId = v.pipe(v.number(), v.integer(), v.minValue(1))
export const chosen = v.pipe(v.array(exact), v.maxLength(LIMITS.chosen))
export const toldKeys = v.pipe(v.string(), v.regex(/^((mod\+)?((alt\+)?(shift\+)?|shift\+alt\+)(enter|escape|tab|space|delete|arrows|up|down|left|right|f\d{1,2}|[^\s+])|\+)( [a-z0-9])?$/, 'not a key'))
export const ticked = v.union([v.boolean(), v.literal('some')])
/** A path of the plugin is copied as the whole link, `{ text }` as it stands, whatever it begins with. */
export const copied = v.optional(v.union([address, v.strictObject({ text: v.pipe(v.string(), v.maxLength(COPIED_CHARS)) })]))
export const menuEntry = { id: key, label: short, icon: v.optional(icon), signal: v.optional(v.picklist(SIGNALS)), signalLabel: v.optional(short), danger: flag, checked: flag, disabled: flag, separator: flag, keys: v.optional(toldKeys), copy: copied, to: v.optional(address) }
export const menuItem = v.union([v.strictObject({ ...menuEntry, items: v.optional(several(v.union([v.strictObject(menuEntry), beginEntry]), LIMITS.entries, 'menu')) }), beginEntry])
export const wantedFiles = v.optional(v.strictObject({ accept: v.optional(exact), multiple: flag }))
export const choosing = { ...menuEntry, file: wantedFiles }
export const choice = v.union([v.strictObject({ ...choosing, items: v.optional(several(v.union([v.strictObject(choosing), beginEntry]), LIMITS.entries, 'menu')) }), beginEntry])
export const soon = v.union([v.strictObject({ label: short, at: instant }), v.strictObject({ label: short, in: v.pipe(v.number(), v.integer(), v.minValue(1), v.maxValue(527_040)) })])
export const turned = v.picklist(['previous', 'next'])
export const pixels = v.pipe(v.number(), v.integer(), v.minValue(20), v.maxValue(4000))
export const uploads = v.pipe(v.array(upload), v.minLength(1), v.maxLength(LIMITS.files))
export const picked = v.strictObject({ id: key, files: uploads })
export const action = v.strictObject({ id: key, icon, label: short, text: v.optional(v.pipe(shown(40), v.minLength(1))), pressed: flag, disabled: flag, danger: flag })
export const hit = v.strictObject({ id: nodeId, label: short, text: short })
export const found = v.strictObject({ kind: v.picklist(['mention', 'issue']), query: exact, hits: several(hit, LIMITS.hits) })
export const picture = v.strictObject({ src: v.pipe(v.string(), v.maxLength(2000)), file: key })
export const pages = v.strictObject({ query: exact, hits: several(v.strictObject({ title: short, to: address }), LIMITS.hits) })
export const passageId = v.pipe(v.number(), v.integer())
export const passage = v.strictObject({ id: passageId, quote: long, block: v.optional(exact), active: flag })

export const choices = v.optional(options)
export const cell = v.union([short, mark, marks, v.strictObject({ text: short, below: short }), v.strictObject({ text: exact, edit: v.literal(true) }), v.strictObject({ value: exact, marks: v.optional(marks), choices }), v.strictObject({ day: v.nullable(date), marks: v.optional(marks) })])
export const ofRow = { key, hideOnNarrow: flag }
/** A mark after a row that is chosen or typed where it stands. */
export const rowMark = v.union([
  v.strictObject({ ...ofRow, value: exact, marks: v.optional(marks), choices }),
  v.strictObject({ ...ofRow, day: v.nullable(date), marks: v.optional(marks) }),
  v.strictObject({ ...ofRow, text: exact, edit: v.literal(true) }),
])
export const rowMarks = several(v.union([trailMark, rowMark]), MARK_LIMITS.marks, 'marks')
export const sorting = v.strictObject({ column: key, descending: v.boolean() })
export const count = v.pipe(v.number(), v.integer(), v.minValue(0))
export const pageShown = v.strictObject({ from: count, to: count, total: count })
export const column = v.strictObject({ key, title: short, align: v.optional(v.picklist(['start', 'end'])), grow: v.optional(v.union([v.boolean(), v.literal('small')])), sortable: flag, hideOnNarrow: flag, choices })
export const row = v.strictObject({ id: key, cells: several(cell, LIMITS.columns), to: v.optional(address), struck: flag, actions: v.optional(several(action, LIMITS.actions)) })
export const branch = v.strictObject({ key, parent: v.optional(key), title: short, mark: v.optional(shown(8)), icon: v.optional(icon), children: flag, muted: flag, to: v.optional(address), actions: v.optional(several(action, LIMITS.actions)) })
export const move = v.strictObject({ key, parent: v.nullable(key), before: v.nullable(key) })
export const rowKeys = v.pipe(v.array(key), v.maxLength(LIMITS.rows))
