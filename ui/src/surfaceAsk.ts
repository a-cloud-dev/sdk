import type { IconName } from './marks.ts'

/** One choice of a menu, as on the page element `Menu`. */
export type SurfaceEntry = {
  readonly id: string
  readonly label: string
  readonly icon?: IconName
  readonly danger?: boolean
  readonly checked?: boolean
  readonly disabled?: boolean
  /** A line above this entry. */
  readonly separator?: boolean
}

/** Where a menu opens: the event of the click or key, the thing it belongs to, or a point. */
export type SurfaceAnchor = MouseEvent | KeyboardEvent | Element | { readonly x: number; readonly y: number }

export type SurfaceField<Answer> = {
  readonly kind: 'text' | 'textarea' | 'number' | 'select' | 'checkbox' | 'date' | 'time'
  readonly label: string
  readonly value?: string | number | boolean
  readonly required?: boolean
  readonly maxLength?: number
  readonly options?: readonly { readonly value: string; readonly label: string }[]
  /** Only for the type of the answer; never set. */
  readonly answer?: Answer
}

type Written = { value?: string; required?: boolean; maxLength?: number }
type Counted = { value?: number; required?: boolean }

export type SurfaceDialog<Fields> = {
  readonly title: string
  readonly description?: string
  /** The word on the button that answers. */
  readonly confirm: string
  readonly danger?: boolean
  readonly fields: Fields
  /** What to say under a field, when you ask again. */
  readonly errors?: { readonly [Key in keyof Fields]?: string }
}

export type SurfaceAnswers<Fields> = { -readonly [Key in keyof Fields]: Fields[Key] extends SurfaceField<infer Answer> ? Answer : never }

export const text = (label: string, more: Written = {}): SurfaceField<string> => ({ kind: 'text', label, ...more })

export const textarea = (label: string, more: Written = {}): SurfaceField<string> => ({ kind: 'textarea', label, ...more })

/** Without `required` an empty field answers `null`. */
export function number(label: string, more: Counted & { required: true }): SurfaceField<number>
export function number(label: string, more?: Counted): SurfaceField<number | null>
export function number(label: string, more: Counted = {}): SurfaceField<number | null> {
  return { kind: 'number', label, ...more }
}

export const checkbox = (label: string, more: { value?: boolean } = {}): SurfaceField<boolean> => ({ kind: 'checkbox', label, ...more })

/** A day as `2026-12-27`, or empty. */
export const date = (label: string, more: { value?: string; required?: boolean } = {}): SurfaceField<string> => ({ kind: 'date', label, ...more })

/** A time as `14:30`, or empty. */
export const time = (label: string, more: { value?: string; required?: boolean } = {}): SurfaceField<string> => ({ kind: 'time', label, ...more })

/** `select('Colour', { red: 'Red', green: 'Green' })` answers `'red' | 'green'`; without `value` the first is chosen. */
export function select<Choice extends string>(label: string, choices: Readonly<Record<Choice, string>>, more: { value?: NoInfer<Choice> } = {}): SurfaceField<Choice> {
  const options = Object.entries<string>(choices).map(([value, shown]) => ({ value, label: shown }))
  return { kind: 'select', label, options, ...more }
}
