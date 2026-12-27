import type { IconName } from './marks.ts'

/** One choice of a menu, as on the page element `Menu`. */
export type SurfaceEntry = {
  readonly id: string
  readonly label: string
  readonly icon?: IconName
  readonly danger?: boolean
  readonly checked?: boolean
  readonly disabled?: boolean
  /** The key that does the same, shown beside it: written as for `Hotkey`, such as `r` or `mod+c`. You listen for it yourself. */
  readonly keys?: string
  /** A line above this entry. */
  readonly separator?: boolean
}

/** Where a menu opens: the event of the click or key, the thing it belongs to, or a point. */
export type SurfaceAnchor = MouseEvent | KeyboardEvent | Element | { readonly x: number; readonly y: number }

export type SurfaceField<Answer> = {
  readonly kind: 'text' | 'textarea' | 'number' | 'select' | 'checkbox' | 'date' | 'time' | 'colour'
  readonly label: string
  readonly value?: string | number | boolean | null
  readonly required?: boolean
  readonly maxLength?: number
  readonly options?: readonly { readonly value: string; readonly label: string }[]
  readonly suggestions?: readonly string[]
  readonly unit?: string
  readonly least?: number
  readonly most?: number
  readonly step?: number
  readonly none?: string
  /** Only for the type of the answer; never set. */
  readonly answer?: Answer
}

type SectionFields = { readonly [key: string]: SurfaceField<unknown> }

export type SurfaceSection<Fields extends SectionFields = SectionFields> = { readonly kind: 'section'; readonly title: string; readonly fields: Fields }

export type SurfaceFields = { readonly [key: string]: SurfaceField<unknown> | SurfaceSection }

export type SurfaceTab<Fields extends SurfaceFields = SurfaceFields> = { readonly title: string; readonly fields: Fields }

type All<Union> = (Union extends unknown ? (one: Union) => void : never) extends (all: infer Every) => void ? Every : never
type Plain<Value> = { [Key in keyof Value]: Value[Key] }
type Own<Fields> = { -readonly [Key in keyof Fields as Fields[Key] extends SurfaceField<unknown> ? Key : never]: Fields[Key] extends SurfaceField<infer Answer> ? Answer : never }
type Inner<Fields> = { [Key in keyof Fields]: Fields[Key] extends SurfaceSection<infer Within> ? Own<Within> : never }[keyof Fields]
type Values<Fields> = Own<Fields> & ([Inner<Fields>] extends [never] ? unknown : All<Inner<Fields>>)

/** The answers of all fields in one object, also of those in sections and on tabs. */
export type SurfaceValues<Fields> = Plain<Values<Fields>>
export type SurfaceTabValues<Tabs extends readonly SurfaceTab[]> = Plain<All<Tabs[number] extends infer Tab ? (Tab extends SurfaceTab<infer Fields> ? Values<Fields> : never) : never>>

/** `changed` names the fields the person touched, in the order of the dialog. */
export type SurfaceAnswer<Answers> = { readonly values: Answers; readonly changed: readonly (keyof Answers & string)[] }

type Asked<Answers> = {
  readonly title: string
  readonly description?: string
  /** The word on the button that answers. */
  readonly confirm: string
  readonly danger?: boolean
  /** Two fields side by side where there is room. */
  readonly columns?: 2
  /** What to say under a field, when you ask again. */
  readonly errors?: { readonly [Key in keyof Answers]?: string }
}

export type SurfaceDialog<Fields extends SurfaceFields> = Asked<SurfaceValues<Fields>> & { readonly fields: Fields; readonly tabs?: never }
export type SurfaceTabDialog<Tabs extends readonly SurfaceTab[]> = Asked<SurfaceTabValues<Tabs>> & { readonly tabs: Tabs; readonly fields?: never }

export type AskDialog = {
  <Fields extends SurfaceFields>(dialog: SurfaceDialog<Fields>): Promise<SurfaceAnswer<SurfaceValues<Fields>> | null>
  <const Tabs extends readonly SurfaceTab[]>(dialog: SurfaceTabDialog<Tabs>): Promise<SurfaceAnswer<SurfaceTabValues<Tabs>> | null>
}

type Started<Value> = { value?: Value; required?: boolean }
type Written = Started<string> & { maxLength?: number }
type Measured = {
  /** The unit of `value` and of the answer. `mm`, `cm`, `in` and `pt` are converted into each other as the person types them. */
  unit?: string
  least?: number
  most?: number
  /** How far an arrow key goes, 1 when left out. Without a unit of length nothing between two steps is taken. */
  step?: number
}

/** `value: null` says that what is selected differs: the field stays empty, says so, and answers `null` until it is touched. */
type Mixed<More> = Omit<More, 'value'> & { value: string | null }

type Suggested = Written & { suggestions?: readonly string[] }
type Coloured = Started<string> & { none?: string }

/** `suggestions` are offered while typing; any other text is as good. */
export function text(label: string, more?: Suggested): SurfaceField<string>
export function text(label: string, more: Mixed<Suggested>): SurfaceField<string | null>
export function text(label: string, more: object = {}): SurfaceField<string | null> {
  return { kind: 'text', label, ...more }
}

export function textarea(label: string, more?: Written): SurfaceField<string>
export function textarea(label: string, more: Mixed<Written>): SurfaceField<string | null>
export function textarea(label: string, more: object = {}): SurfaceField<string | null> {
  return { kind: 'textarea', label, ...more }
}

/** Without `required` an empty field answers `null`. */
export function number(label: string, more: Measured & Started<number> & { required: true }): SurfaceField<number>
export function number(label: string, more?: Measured & { value?: number | null; required?: boolean }): SurfaceField<number | null>
export function number(label: string, more: object = {}): SurfaceField<number | null> {
  return { kind: 'number', label, ...more }
}

export function checkbox(label: string, more?: { value?: boolean }): SurfaceField<boolean>
export function checkbox(label: string, more: { value: boolean | null }): SurfaceField<boolean | null>
export function checkbox(label: string, more: object = {}): SurfaceField<boolean | null> {
  return { kind: 'checkbox', label, ...more }
}

/** A day as `2026-12-27`, or empty. */
export function date(label: string, more?: Started<string>): SurfaceField<string>
export function date(label: string, more: Mixed<Started<string>>): SurfaceField<string | null>
export function date(label: string, more: object = {}): SurfaceField<string | null> {
  return { kind: 'date', label, ...more }
}

/** A time as `14:30`, or empty. */
export function time(label: string, more?: Started<string>): SurfaceField<string>
export function time(label: string, more: Mixed<Started<string>>): SurfaceField<string | null>
export function time(label: string, more: object = {}): SurfaceField<string | null> {
  return { kind: 'time', label, ...more }
}

/** A colour as `#1a73e8`. `none` is the word for no colour, such as `No fill`: it offers that choice, which answers an empty text. */
export function colour(label: string, more?: Coloured): SurfaceField<string>
export function colour(label: string, more: Mixed<Coloured>): SurfaceField<string | null>
export function colour(label: string, more: object = {}): SurfaceField<string | null> {
  return { kind: 'colour', label, ...more }
}

/** `select('Colour', { red: 'Red', green: 'Green' })` answers `'red' | 'green'`; without `value` the first is chosen. */
export function select<Choice extends string>(label: string, choices: Readonly<Record<Choice, string>>, more?: { value?: NoInfer<Choice> }): SurfaceField<Choice>
export function select<Choice extends string>(label: string, choices: Readonly<Record<Choice, string>>, more: { value: NoInfer<Choice> | null }): SurfaceField<Choice | null>
export function select<Choice extends string>(label: string, choices: Readonly<Record<Choice, string>>, more: object = {}): SurfaceField<Choice | null> {
  const options = Object.entries<string>(choices).map(([value, shown]) => ({ value, label: shown }))
  return { kind: 'select', label, options, ...more }
}

/** Fields under a heading. Their answers stand beside those of all others. */
export const section = <Fields extends SectionFields>(title: string, fields: Fields): SurfaceSection<Fields> => ({ kind: 'section', title, fields })
