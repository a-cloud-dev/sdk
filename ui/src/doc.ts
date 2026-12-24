import * as v from 'valibot'

export type DocValue = string | number | boolean | null | DocValue[] | { [key: string]: DocValue }
export type DocMark = { type: string; attrs?: { [key: string]: DocValue } }
export type Doc = { type: string; attrs?: { [key: string]: DocValue }; content?: Doc[]; marks?: DocMark[]; text?: string }

const isDoc = (value: unknown): value is Doc => typeof value === 'object' && value !== null && 'type' in value && value.type === 'doc'

export const doc = v.custom<Doc>(isDoc, 'not a document')
