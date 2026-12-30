import * as v from 'valibot'
import { several, shown } from './limits.ts'
import { fileId } from './marks.ts'

export const ATTACHMENT_LIMITS = { files: 200 }

const key = v.pipe(v.string(), v.maxLength(200))
const short = shown(500)

const file = v.strictObject({
  id: key,
  name: short,
  size: v.optional(v.pipe(v.number(), v.safeInteger(), v.minValue(0))),
  type: v.optional(v.pipe(v.string(), v.maxLength(127))),
  picture: v.optional(key),
  file: v.optional(key),
  node: v.optional(fileId),
  version: v.optional(key),
  note: v.optional(short),
})

export const attachmentProps = { label: v.optional(short), files: several(file, ATTACHMENT_LIMITS.files), as: v.optional(v.picklist(['tiles', 'rows'])), disabled: v.optional(v.boolean()), open: v.optional(key) }

export const attachmentEvents = { open: key, close: v.null(), remove: key, choose: v.strictObject({ id: key, file: key }) }
