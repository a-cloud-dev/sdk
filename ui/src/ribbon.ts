import * as v from 'valibot'
import { colour, ICONS, SIGNALS } from './marks.ts'

export const RIBBON_LIMITS = { tabs: 16, groups: 12, controls: 24, rows: 3, row: 12, items: 200, options: 500, tiles: 200, swatches: 100, values: 500, columns: 10, lines: 8 }

const id = v.pipe(v.string(), v.maxLength(100))
const label = v.pipe(v.string(), v.maxLength(200))
const flag = v.optional(v.boolean())
const icon = v.picklist(ICONS)
const number = v.pipe(v.number(), v.finite())
const upTo = <T extends v.GenericSchema>(item: T, most: number) => v.pipe(v.array(item), v.maxLength(most))

const item = v.strictObject({ id, label, icon: v.optional(icon), sample: v.optional(v.pipe(v.string(), v.maxLength(40))), swatch: v.optional(colour), shortcut: v.optional(label), separator: flag, group: v.optional(label) })
const items = upTo(item, RIBBON_LIMITS.items)
const option = v.strictObject({ value: id, label, font: v.optional(label) })
const swatch = v.strictObject({ colour, label, group: v.optional(label) })
const palette = { swatches: upTo(swatch, RIBBON_LIMITS.swatches), none: v.optional(label), custom: v.optional(label) }
const colours = v.strictObject(palette)
const span = (most: number) => v.pipe(v.number(), v.integer(), v.minValue(1), v.maxValue(most))
const squares = v.strictObject({ columns: span(RIBBON_LIMITS.columns), rows: span(RIBBON_LIMITS.lines) })
const sections = { menu: v.optional(items), colours: v.optional(colours), squares: v.optional(squares), grid: flag }

const tile = { id, label, group: v.optional(label) }
const tiles = v.union([
  v.strictObject({ ...tile, sample: label, font: v.optional(label), size: v.optional(number), bold: flag, italic: flag, underline: flag, colour: v.optional(colour) }),
  v.strictObject({ ...tile, file: v.pipe(v.string(), v.maxLength(200)) }),
  v.strictObject({ ...tile, icon }),
  v.strictObject({ ...tile, colours: upTo(colour, 8) }),
])

const base = { id, label, hint: v.optional(label), shortcut: v.optional(label), tip: v.optional(v.pipe(v.string(), v.maxLength(3))) }
const face = { ...base, icon, size: v.optional(v.picklist(['large', 'small'])), text: flag }

const button = v.strictObject({ ...face, kind: v.literal('button') })
const toggle = v.strictObject({ ...face, kind: v.literal('toggle') })
const split = v.strictObject({ ...face, kind: v.literal('split'), ...sections })
const menu = v.strictObject({ ...face, kind: v.literal('menu'), ...sections })
const check = v.strictObject({ ...base, kind: v.literal('check') })
const select = v.strictObject({ ...base, kind: v.literal('select'), options: upTo(option, RIBBON_LIMITS.options), width: v.optional(v.picklist(['narrow', 'wide'])), typing: flag, free: v.optional(v.picklist(['text', 'number'])) })
const hue = v.strictObject({ ...base, kind: v.literal('colour'), icon, ...palette })
const gallery = v.strictObject({ ...base, kind: v.literal('gallery'), items: upTo(tiles, RIBBON_LIMITS.tiles), visible: v.optional(v.pipe(v.number(), v.integer(), v.minValue(1), v.maxValue(12))) })
const stepper = v.strictObject({ ...base, kind: v.literal('stepper'), min: number, max: number, step: v.optional(number), unit: v.optional(v.pipe(v.string(), v.maxLength(8))) })
const gapMark = v.strictObject({ kind: v.literal('gap') })

const small = v.variant('kind', [button, toggle, split, menu, check, select, hue, stepper, gapMark])
const rows = v.strictObject({ kind: v.literal('rows'), rows: upTo(upTo(small, RIBBON_LIMITS.row), RIBBON_LIMITS.rows) })
const control = v.variant('kind', [button, toggle, split, menu, check, select, hue, gallery, stepper, rows])

const group = v.strictObject({
  id,
  label,
  icon,
  shrink: v.pipe(v.number(), v.integer()),
  corner: v.optional(v.strictObject({ id, label })),
  controls: upTo(control, RIBBON_LIMITS.controls),
})

const tab = v.strictObject({
  id,
  label,
  tip: v.optional(v.pipe(v.string(), v.maxLength(3))),
  context: v.optional(v.strictObject({ name: label, colour: v.picklist(SIGNALS) })),
  groups: upTo(group, RIBBON_LIMITS.groups),
})

const state = v.strictObject({ pressed: flag, value: v.optional(label), mixed: flag, disabled: flag, hidden: flag, label: v.optional(label), off: v.optional(upTo(id, RIBBON_LIMITS.items)) })

const command = v.strictObject({ id, value: v.optional(label) })

const tabList: v.GenericSchema<RibbonTab[]> = upTo(tab, RIBBON_LIMITS.tabs)

export const ribbonProps = { label, tabs: tabList, file: v.optional(label) }
export const ribbonEvents = { command, preview: v.strictObject({ id, value: v.nullable(label) }), file: v.null(), tab: id }
export const ribbonStateProps = {
  values: v.optional(v.pipe(v.record(id, state), v.check((values) => Object.keys(values).length <= RIBBON_LIMITS.values, 'too many values'))),
  shown: v.optional(upTo(id, RIBBON_LIMITS.tabs)),
  tab: v.optional(id),
}

export type RibbonTab = v.InferOutput<typeof tab>
export type RibbonGroup = v.InferOutput<typeof group>
export type RibbonControl = v.InferOutput<typeof control>
export type RibbonSmall = v.InferOutput<typeof small>
export type RibbonItem = v.InferOutput<typeof item>
export type RibbonTile = v.InferOutput<typeof tiles>
export type RibbonValue = v.InferOutput<typeof state>
