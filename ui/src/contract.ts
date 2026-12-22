import * as v from 'valibot'
import { avatarProps, chipProps, iconProps, marks, progressProps, tagProps, tones } from './marks.ts'

export const LIMITS = { options: 500, columns: 20, cards: 2000, files: 20 }

const short = v.pipe(v.string(), v.maxLength(500))
const long = v.pipe(v.string(), v.maxLength(20_000))
const flag = v.optional(v.boolean())
const key = v.pipe(v.string(), v.maxLength(200))
const gap = v.optional(v.picklist([0, 1, 2, 3, 4, 6]))
const upload = v.strictObject({ id: key, name: short, size: v.pipe(v.number(), v.integer(), v.minValue(0)) })

type Children = 'none' | 'nodes' | 'text'

const component = <P extends v.ObjectEntries, E extends Record<string, v.GenericSchema>, C extends Children>(children: C, props: P, events: E) => ({
  children,
  props: v.strictObject(props),
  events,
})

export const contract = {
  Page: component('nodes', { title: short, lead: v.optional(short) }, {}),
  Section: component('nodes', { title: short, hint: v.optional(short) }, {}),
  List: component('nodes', { label: v.optional(short), empty: v.optional(short) }, {}),
  ListItem: component(
    'none',
    { title: short, description: v.optional(short), meta: v.optional(short), to: v.optional(short), leading: v.optional(marks), trailing: v.optional(marks), struck: flag, selected: flag },
    { press: v.null() },
  ),
  Stack: component('nodes', { gap, columns: v.optional(v.picklist([1, 2, 3])), aside: flag }, {}),
  Row: component('nodes', { gap, align: v.optional(v.picklist(['start', 'end', 'between'])), wrap: flag }, {}),
  Text: component('text', { tone: v.optional(v.picklist(tones)), size: v.optional(v.picklist(['small', 'normal', 'large'])), struck: flag }, {}),
  Icon: component('none', iconProps, {}),
  Avatar: component('none', avatarProps, {}),
  StatusChip: component('none', chipProps, {}),
  Tag: component('none', tagProps, {}),
  ProgressBar: component('none', progressProps, {}),
  TextField: component(
    'none',
    {
      label: short,
      value: long,
      error: v.optional(short),
      multiline: flag,
      disabled: flag,
      required: flag,
      maxLength: v.optional(v.pipe(v.number(), v.integer(), v.minValue(1), v.maxValue(20_000))),
    },
    { change: long },
  ),
  Select: component(
    'none',
    { label: short, value: short, options: v.pipe(v.array(v.strictObject({ value: short, label: short })), v.maxLength(LIMITS.options)), disabled: flag },
    { change: short },
  ),
  Checkbox: component('none', { label: short, checked: v.boolean(), disabled: flag }, { change: v.boolean() }),
  Button: component(
    'text',
    { variant: v.optional(v.picklist(['filled', 'outlined', 'text', 'danger'])), type: v.optional(v.picklist(['button', 'submit'])), disabled: flag },
    { press: v.null() },
  ),
  Form: component('nodes', { label: v.optional(short), error: v.optional(short) }, { submit: v.null() }),
  Dialog: component('nodes', { title: short, description: v.optional(short), open: v.boolean() }, { close: v.null() }),
  FileField: component('none', { label: short, accept: v.optional(short), multiple: flag, disabled: flag, error: v.optional(short) }, { change: v.pipe(v.array(upload), v.maxLength(LIMITS.files)) }),
  Image: component('none', { file: key, alt: short }, {}),
  FileLink: component('none', { file: key, label: short }, {}),
  WhenVisible: component('nodes', {}, { visible: v.null() }),
  Hotkey: component('none', { keys: v.pipe(v.string(), v.regex(/^[a-z0-9/?.,]( [a-z0-9])?$/)), label: short }, { press: v.null() }),
  Popover: component('nodes', { label: short }, { close: v.null() }),
  Board: component(
    'none',
    {
      label: short,
      columns: v.pipe(v.array(v.strictObject({ id: short, title: short })), v.maxLength(LIMITS.columns)),
      cards: v.pipe(v.array(v.strictObject({ id: short, column: short, title: short, meta: v.optional(short) })), v.maxLength(LIMITS.cards)),
    },
    { move: v.strictObject({ card: short, column: short, index: v.pipe(v.number(), v.integer(), v.minValue(0)) }) },
  ),
}

export type Contract = typeof contract
export type ComponentName = keyof Contract

export const isComponentName = (name: string): name is ComponentName => Object.hasOwn(contract, name)

export type PropsOf<K extends ComponentName> = v.InferOutput<Contract[K]['props']>

export type Detail<K extends ComponentName, E extends keyof Contract[K]['events']> = Contract[K]['events'][E] extends v.GenericSchema
  ? v.InferOutput<Contract[K]['events'][E]>
  : never
