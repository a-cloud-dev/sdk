import * as v from 'valibot'
import type { BegunMessage } from './begin.ts'

export type Json = null | boolean | number | string | Json[] | { [key: string]: Json }

/** What one saved document holds, in bytes of its JSON: a request carries 256 KiB, and the rest of it needs room. */
export const DOCUMENT_BYTES = 230 * 1024
export const MESSAGE_CHARS = 8 * DOCUMENT_BYTES
export const TOO_LARGE: Errors = { call: 'failed 413' }

export const METHODS = ['get', 'post', 'put', 'patch', 'delete'] as const

const json: v.GenericSchema<Json> = v.lazy(() => v.union([v.null(), v.boolean(), v.number(), v.string(), v.array(json), v.record(v.string(), json)]))

const id = v.pipe(v.number(), v.integer(), v.minValue(1))
const count = v.pipe(v.number(), v.integer(), v.minValue(0))

const names = v.pipe(v.array(v.pipe(v.string(), v.maxLength(100))), v.maxLength(50))
const path = v.pipe(v.string(), v.maxLength(2000))
const input = v.optional(v.record(v.string(), json))
const request = { i: count, id: count, method: v.picklist(METHODS), path, data: input, only: v.optional(names), files: v.optional(names) }

const node = v.strictTuple([id, v.string(), v.record(v.string(), v.unknown()), v.array(v.string()), v.array(v.union([id, v.string()]))])

export const guestMessage = v.variant('t', [
  v.strictObject({ t: v.literal('ready') }),
  v.strictObject({ t: v.literal('pong') }),
  v.strictObject({ t: v.literal('error'), message: v.pipe(v.string(), v.maxLength(2000)) }),
  v.strictObject({ t: v.literal('commit'), i: count, nodes: v.array(node), roots: v.array(id), ack: count }),
  v.strictObject({ t: v.literal('visit'), ...request, background: v.optional(v.boolean()), download: v.optional(v.pipe(v.string(), v.maxLength(100))), kept: v.optional(v.boolean()), asks: v.optional(v.literal(true)) }),
  v.strictObject({ t: v.literal('call'), ...request, kept: v.optional(v.boolean()) }),
  v.strictObject({ t: v.literal('remember'), i: count, key: v.pipe(v.string(), v.maxLength(100)), value: json }),
  v.strictObject({ t: v.literal('surface'), i: count, node: id, type: v.pipe(v.string(), v.maxLength(200)), data: json }),
  v.strictObject({ t: v.literal('surfaceFocus'), i: count, node: id }),
  v.strictObject({ t: v.literal('show'), i: count, node: id }),
  v.strictObject({ t: v.literal('flush'), i: count, id: count, node: id }),
])

export type GuestMessage = v.InferOutput<typeof guestMessage>
export type WireNode = v.InferOutput<typeof node>
export type Method = (typeof METHODS)[number]

export type Errors = Record<string, string>

export type HostMessage =
  | { t: 'mount'; i: number; view: string; data: Json; errors: Errors; locale: string; remembered?: Record<string, Json>; kit?: number; narrow?: boolean; begun?: BegunMessage }
  | { t: 'narrow'; narrow: boolean }
  | { t: 'update'; i: number; data: Json; errors: Errors }
  | { t: 'event'; i: number; node: number; name: string; detail: Json; seq: number }
  | { t: 'visited'; i: number; id: number; errors: Errors; value?: Json }
  | { t: 'ping' }
