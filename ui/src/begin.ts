import * as v from 'valibot'
import { shown } from './limits.ts'

/** What can begin in an app. Another word belongs to an app: `cases:case`. */
export const BEGIN_WORDS = ['event', 'task', 'message', 'mail', 'issue', 'page', 'contact', 'call'] as const

export const BEGIN_TYPES = ['line', 'text', 'moment', 'people', 'link', 'files', 'copies'] as const

/** What one opening carries at most. a.cloud cuts a longer text, and says when there are too many people or files. */
export const BEGIN_LIMITS = { line: 300, text: 20_000, address: 2000, people: 50, files: 20, fields: 12, bytes: 64 * 1024 }

const OWN_WORD = /^[a-z][a-z0-9-]{0,31}:[a-z][a-z0-9-]{0,31}$/
const FIELD = /^[a-z][a-zA-Z0-9]{0,31}$/
const AT = /^\d{4}-(0[1-9]|1[0-2])-(0[1-9]|[12]\d|3[01])T([01]\d|2[0-3]):[0-5]\d$/
const DAY = /^\d{4}-(0[1-9]|1[0-2])-(0[1-9]|[12]\d|3[01])$/
const ZONE = /^[A-Za-z0-9_+/-]{1,64}$/

const ownWord = v.custom<`${string}:${string}`>((value) => typeof value === 'string' && OWN_WORD.test(value), 'not a word like cases:case')
const what = v.union([v.picklist(BEGIN_WORDS), ownWord])

const text = v.string()
const moment = v.union([v.strictObject({ at: v.pipe(text, v.regex(AT)), zone: v.pipe(text, v.regex(ZONE)) }), v.strictObject({ day: v.pipe(text, v.regex(DAY)) })])
const people = v.array(text)
const about = v.strictObject({ title: text, to: text })
const node = v.union([v.pipe(v.number(), v.safeInteger(), v.minValue(1)), v.pipe(text, v.regex(/^[1-9]\d{0,14}$/))])
const files = v.array(v.strictObject({ node }))

const known = {
  title: v.optional(text),
  text: v.optional(text),
  people: v.optional(people),
  from: v.optional(moment),
  to: v.optional(moment),
  due: v.optional(moment),
  place: v.optional(text),
  phone: v.optional(text),
  about: v.optional(about),
  files: v.optional(files),
}
const values = v.pipe(
  v.objectWithRest(known, v.optional(v.union([text, moment, about, people, files]))),
  v.check((given) => Object.keys(given).every((name) => FIELD.test(name)), 'a field has a name like caseNumber'),
)

const wanted = v.strictObject({ what: v.optional(what), with: values })

export const beginProps = {
  what: v.optional(what),
  label: v.optional(shown(500)),
  with: values,
  variant: v.optional(v.picklist(['filled', 'outlined', 'text', 'quiet'])),
  disabled: v.optional(v.boolean()),
}

const id = v.pipe(text, v.maxLength(200))

/** An entry of a menu that a.cloud names itself and leaves out when nothing fits. */
export const beginEntry = v.strictObject({ id, begin: wanted, separator: v.optional(v.boolean()) })

const begunFile = v.strictObject({ id, name: v.pipe(text, v.maxLength(500)), size: v.pipe(v.number(), v.safeInteger(), v.minValue(0)), type: v.pipe(text, v.maxLength(127)) })

export const begunFilesProps = { label: v.optional(shown(500)), files: v.pipe(v.array(begunFile), v.maxLength(BEGIN_LIMITS.files)), disabled: v.optional(v.boolean()) }
export const begunFilesEvents = { remove: id }

export type BeginWhat = v.InferOutput<typeof what>
export type BeginType = (typeof BEGIN_TYPES)[number]
export type BeginWanted = v.InferOutput<typeof wanted>
export type BeginValues = v.InferOutput<typeof values>
/** A day, or a time as the clock shows it in a zone. */
export type BegunMoment = v.InferOutput<typeof moment>
/** `id` stands for the file until the person saves: send it, and your server gets the file for it. */
export type BegunFile = v.InferOutput<typeof begunFile>

/** What another app gave for a form. Every field may be missing. */
export type Begun = {
  title?: string
  text?: string
  /** Ids of people here, or mail addresses. Look them up: whoever is not here is a stranger. */
  people?: string[]
  from?: BegunMoment
  to?: BegunMoment
  due?: BegunMoment
  place?: string
  phone?: string
  /** What it is about, in the app that gave it. */
  about?: { title: string; to: string }
  files?: BegunFile[]
}

export type BegunMessage = { what: string; values: { [field: string]: string | string[] | BegunMoment | { title: string; to: string } | BegunFile[] } }
