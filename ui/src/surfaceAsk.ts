import type { BeginValues, BeginWhat } from './begin.ts'
import type { IconName } from './marks.ts'

/** Begins something in another app: a.cloud names the entry, leaves it out where nothing fits, and the menu answers as if it was closed. */
export type SurfaceBegin = {
  readonly id: string
  readonly begin: { readonly what?: BeginWhat; readonly with: BeginValues }
  readonly separator?: boolean
}

/** One choice of a menu, as on the page element `Menu`. */
export type SurfaceEntry = SurfaceChoice | SurfaceBegin

export type SurfaceChoice = {
  readonly id: string
  readonly label: string
  readonly icon?: IconName
  readonly danger?: boolean
  readonly checked?: boolean
  readonly disabled?: boolean
  /** The key that does the same, shown beside it: written as for `Hotkey`, such as `r` or `mod+c`. You listen for it yourself. */
  readonly keys?: string
  /** Puts the whole link of an address of yours that begins with `/` on the clipboard in the press itself, or with `{ text }` these words as they stand, up to 100,000 characters. a.cloud says that it is copied; the `id` is told as always. */
  readonly copy?: string | { readonly text: string }
  /** Leads to an address in the press itself, a path of yours or one outside (`https:`, `mailto:`, `tel:`, `sms:`): a link, so the middle button or Ctrl opens it in a new tab. The answer is `null`. Since level 138. */
  readonly to?: string
  /** A line above this entry. */
  readonly separator?: boolean
}

/** Where a menu opens: the event of the click or key, the thing it belongs to, or a point. */
export type SurfaceAnchor = MouseEvent | KeyboardEvent | Element | { readonly x: number; readonly y: number }

type Chosen = string | number | boolean

/** Shows a field or section only while another field of the dialog has this value, or one of these. */
export type SurfaceWhen = { readonly field: string; readonly is: Chosen | readonly Chosen[] }

export type SurfaceField<Answer> = {
  readonly kind: 'text' | 'textarea' | 'password' | 'number' | 'select' | 'checkbox' | 'date' | 'time' | 'colour'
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
  readonly between?: boolean
  readonly example?: string
  readonly none?: string
  readonly when?: SurfaceWhen
  /** Only for the type of the answer; never set. */
  readonly answer?: Answer
}

/** A name and its value, only to read. It has no answer. */
export type SurfaceFact = { readonly kind: 'fact'; readonly label: string; readonly value: string; readonly when?: SurfaceWhen }

type SectionFields = { readonly [key: string]: SurfaceField<unknown> | SurfaceFact }

export type SurfaceSection<Fields extends SectionFields = SectionFields> = { readonly kind: 'section'; readonly title: string; readonly fields: Fields; readonly when?: SurfaceWhen }

export type SurfaceFields = { readonly [key: string]: SurfaceField<unknown> | SurfaceFact | SurfaceSection }

export type SurfaceTab<Fields extends SurfaceFields = SurfaceFields> = { readonly title: string; readonly fields: Fields }

type All<Union> = (Union extends unknown ? (one: Union) => void : never) extends (all: infer Every) => void ? Every : never
type Plain<Value> = { [Key in keyof Value]: Value[Key] }
type Conditional = { readonly when: SurfaceWhen }
type AnswerOf<Field> = Field extends SurfaceField<infer Answer> ? Answer : never
type Always<Fields> = { -readonly [Key in keyof Fields as Fields[Key] extends SurfaceField<unknown> ? (Fields[Key] extends Conditional ? never : Key) : never]: AnswerOf<Fields[Key]> }
type Sometimes<Fields> = { -readonly [Key in keyof Fields as Fields[Key] extends SurfaceField<unknown> & Conditional ? Key : never]?: AnswerOf<Fields[Key]> }
type Own<Fields> = Always<Fields> & Sometimes<Fields>
type Inner<Fields> = { [Key in keyof Fields]: Fields[Key] extends SurfaceSection<infer Within> ? (Fields[Key] extends Conditional ? Partial<Own<Within>> : Own<Within>) : never }[keyof Fields]
type Values<Fields> = Own<Fields> & ([Inner<Fields>] extends [never] ? unknown : All<Inner<Fields>>)

/** The answers of all fields in one object, also of those in sections and on tabs. One with `when` is missing while it is hidden. */
export type SurfaceValues<Fields> = Plain<Values<Fields>>
export type SurfaceTabValues<Tabs extends readonly SurfaceTab[]> = Plain<All<Tabs[number] extends infer Tab ? (Tab extends SurfaceTab<infer Fields> ? Values<Fields> : never) : never>>

/** `changed` names the fields the person touched, in the order of the dialog. */
export type SurfaceAnswer<Answers> = { readonly values: Answers; readonly changed: readonly (keyof Answers & string)[] }

type Asked<Answers> = {
  readonly title: string
  readonly description?: string
  /** The word on the button that answers. Without it the dialog only says something: it has one button, Close, and the answer is `null`. */
  readonly confirm?: string
  readonly danger?: boolean
  /** Two fields side by side where there is room. */
  readonly columns?: 2
  /** What went wrong with the dialog as a whole, when you ask again. */
  readonly error?: string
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
type Example = {
  /** What such an answer looks like, shown while the field is empty. It is no answer. */
  example?: string
}
type Written = Started<string> & Example & { maxLength?: number }
type Measured = Example & {
  /** The unit of `value` and of the answer. `mm`, `cm`, `in` and `pt` are converted into each other as the person types them. */
  unit?: string
  least?: number
  most?: number
  /** How far an arrow key goes, 1 when left out. Without a unit of length nothing between two steps is taken, unless `between` says so. */
  step?: number
  /** Takes any number between two steps too, so that `step` is only for the arrow keys. */
  between?: boolean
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

/**
 * A password. It stands only in `values`: `changed` does not name it, and it has no `value` to start with.
 * The browser fills nothing in: what it knows for this address is the password of the cloud, which is none of yours.
 */
export const password = (label: string, more: { required?: boolean; maxLength?: number } & Example = {}): SurfaceField<string> => ({ kind: 'password', label, ...more })

/** A name and its value, only to read, such as `fact('Pages', '12')`. */
export const fact = (label: string, value: string): SurfaceFact => ({ kind: 'fact', label, value })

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

/**
 * Shows `part` only while the field `field` has the value `is`, or one of several:
 * `when({ field: 'how', is: 'count' }, number('Pages per file'))`. While hidden it is not checked and not in `values`.
 */
export const when = <Part extends SurfaceField<unknown> | SurfaceFact | SurfaceSection>(condition: SurfaceWhen, part: Part): Part & Conditional => ({ ...part, when: condition })
