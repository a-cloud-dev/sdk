import * as v from 'valibot'
import { ICONS, SIGNALS } from './marks.ts'

export const FILE_TYPES = ['document', 'spreadsheet', 'presentation', 'pdf', 'picture', 'file'] as const

export const FILE_BAR_LIMITS = { start: 6, end: 12, items: 60, commands: 300, values: 500, hits: 20 }

const id = v.pipe(v.string(), v.minLength(1), v.maxLength(100))
const label = v.pipe(v.string(), v.maxLength(200))
const text = v.pipe(v.string(), v.maxLength(500))
const flag = v.optional(v.boolean())
const icon = v.picklist(ICONS)
const upTo = <T extends v.GenericSchema>(entry: T, most: number) => v.optional(v.pipe(v.array(entry), v.maxLength(most)))
const keys = v.pipe(v.string(), v.regex(/^(mod\+)?(shift\+)?(alt\+)?([a-z0-9]|[,.;'/\\[\]=-]|enter|escape|delete|f([1-9]|1[0-2]))$/))
const asset = v.pipe(v.string(), v.maxLength(200), v.regex(/^[\w-][\w.-]*(\/[\w-][\w.-]*)*$/))

const press = { id, label, keys: v.optional(keys), cloud: v.optional(v.picklist(['share', 'versions', 'rename', 'download'])) }
const item = v.strictObject({ ...press, icon: v.optional(icon), danger: flag, separator: flag })
const action = v.strictObject({ ...press, icon, items: upTo(item, FILE_BAR_LIMITS.items) })
const endAction = v.strictObject({ ...action.entries, main: flag })
const command = v.strictObject({ id, label, icon: v.optional(icon), keys: v.optional(keys) })
const value = v.strictObject({ disabled: flag, pressed: flag, count: v.optional(v.pipe(v.number(), v.integer(), v.minValue(0))) })

const search = { placeholder: label, commands: upTo(command, FILE_BAR_LIMITS.commands) }

const hit = v.strictObject({ id, label: text, note: v.optional(text), icon: v.optional(icon), signal: v.optional(v.picklist(SIGNALS)) })

export const pageSearch = v.strictObject({ ...search, hits: upTo(hit, FILE_BAR_LIMITS.hits), value: v.optional(text), filter: v.optional(label) })

export const fileBarProps = {
  icon: v.union([v.picklist(FILE_TYPES), v.strictObject({ asset })]),
  node: v.optional(v.pipe(v.string(), v.regex(/^\d{1,15}$/))),
  back: v.optional(v.strictObject({ label, to: v.optional(v.pipe(v.string(), v.maxLength(2000))) })),
  start: upTo(action, FILE_BAR_LIMITS.start),
  end: v.optional(
    v.pipe(
      v.array(endAction),
      v.maxLength(FILE_BAR_LIMITS.end),
      v.check((actions) => actions.filter(({ main }) => main).length <= 1, 'only one button is the main one'),
    ),
  ),
  search: v.optional(v.strictObject(search)),
}
export const fileBarEvents = { back: v.null(), action: id, title: v.null(), rename: text, search: text }
export const fileBarStateProps = {
  title: text,
  status: v.optional(v.strictObject({ text: label, icon: v.optional(icon), signal: v.optional(v.picklist(SIGNALS)) })),
  values: v.optional(v.pipe(v.record(id, value), v.check((values) => Object.keys(values).length <= FILE_BAR_LIMITS.values, 'too many values'))),
}

type Structure = v.InferOutput<v.StrictObjectSchema<typeof fileBarProps, undefined>>
type State = v.InferOutput<v.StrictObjectSchema<typeof fileBarStateProps, undefined>>

export type FileType = (typeof FILE_TYPES)[number]
export type FileBarValue = v.InferOutput<typeof value>
export type FileBarStatus = NonNullable<State['status']>
export type FileBarPlainAction = v.InferOutput<typeof endAction>
export type FileBarPlainItem = v.InferOutput<typeof item>
export type FileBarPlainCommand = v.InferOutput<typeof command>

export type FileBarItem = FileBarPlainItem & { disabled?: boolean; checked?: boolean }
export type FileBarAction = Omit<FileBarPlainAction, 'items'> & FileBarValue & { items?: FileBarItem[] }
export type FileBarCommand = FileBarPlainCommand & { disabled?: boolean }
export type FileBarTold = Omit<Structure, 'start' | 'end' | 'search'> &
  Omit<State, 'values'> & { start?: Omit<FileBarAction, 'main'>[]; end?: FileBarAction[]; search?: { placeholder: string; commands?: FileBarCommand[] } }

type Live = { id: string; disabled?: boolean; pressed?: boolean; checked?: boolean; count?: number; items?: Live[] }

const live = ({ disabled, pressed, checked, count }: Live): FileBarValue => {
  const on = pressed ?? checked
  return { ...(disabled && { disabled }), ...(on !== undefined && { pressed: on }), ...(count && { count }) }
}

const valuesOf = (told: readonly Live[]): [string, FileBarValue][] => told.flatMap((one) => [...(Object.keys(live(one)).length > 0 ? [[one.id, live(one)] as [string, FileBarValue]] : []), ...valuesOf(one.items ?? [])])

const still = (one: Live): object => {
  const { disabled: _disabled, pressed: _pressed, checked: _checked, count: _count, items, ...rest } = one
  return items ? { ...rest, items: items.map(still) } : rest
}

/** Splits what an author writes in one place into what stands and what changes while a person works. */
export function apart({ icon, node, back, start, end, search, title, status }: FileBarTold): { structure: object; state: object } {
  const values = Object.fromEntries(valuesOf([...(start ?? []), ...(end ?? []), ...(search?.commands ?? [])]))
  return {
    structure: { icon, node, back, start: start?.map(still), end: end?.map(still), search: search && { ...search, commands: search.commands?.map(still) } },
    state: { title, status, values },
  }
}
