import type { Json } from './protocol.ts'
import type { AskDialog, SurfaceAnchor, SurfaceEntry } from './surfaceAsk.ts'

export { avatarLook, type AvatarLook } from './avatar.ts'
export { selectionBar, type SurfaceBar, type SurfaceBarAction, type SurfaceBarHandle } from './surfaceBar.ts'
export { icon, type IconLook, type IconName } from './icon.ts'
export {
  checkbox, colour, date, fact, number, password, section, select, text, textarea, time, when,
  type SurfaceAnchor, type SurfaceAnswer, type SurfaceChoice, type SurfaceDialog, type SurfaceEntry, type SurfaceFact, type SurfaceField, type SurfaceFields, type SurfaceSection, type SurfaceTab, type SurfaceTabDialog, type SurfaceTabValues, type SurfaceValues, type SurfaceWhen,
} from './surfaceAsk.ts'

export type SurfaceTheme = { dark: boolean; locale: string; tokens: Record<string, string>; words?: Record<string, string> }
export type SurfaceMessage = { type: string; data: Json }

type Listen<Value> = (listener: (value: Value) => void) => () => void

export type LiveOperation = { seq: number; by: string; batch: string; data: string }
export type LiveMember = { member: string; person: string; name: string; state: string | null }
export type LiveSnapshot = { version: number; write: boolean; snapshot: { version: number; data: string | null } | null }
export type LiveSent = { outcome: 'stored' | 'behind' | 'full'; version: number; batch: string }

/**
 * Why a room ended: `revoked` without the right to read, `updated` when the page has to be loaded again, as after an update of the plugin,
 * `reverted` when your code took it back or emptied it, so join again, `full` without a free seat.
 */
export type LiveEnd = 'revoked' | 'updated' | 'reverted' | 'full'

export type LiveHandlers = {
  /** After each join, also after a lost connection. `snapshot` is set when the whole state comes. */
  readonly onSnapshot?: (state: LiveSnapshot) => void
  readonly onOps?: (ops: readonly LiveOperation[]) => void
  readonly onPresence?: (members: readonly LiveMember[]) => void
  readonly onSignal?: (from: string, data: Json) => void
  /** Writing was withdrawn or given back. */
  readonly onRights?: (write: boolean) => void
  /** The room is over and nothing more goes out: keep what was not sent. */
  readonly onClosed?: (reason: LiveEnd) => void
}

export type LiveRoom = {
  /** `after` is the last version seen. Keep the name of a batch until it is answered. */
  readonly send: (ops: readonly string[], options: { after: number; batch?: string }) => Promise<LiveSent>
  /** What should still go out if the page ends now, behind a bundle that is not answered yet. Replaces what was held before; `[]` or the next `send` takes it back. */
  readonly last: (more: readonly string[]) => Promise<void>
  readonly presence: (state: Json) => Promise<void>
  readonly signal: (data: Json) => Promise<void>
  readonly snapshot: (version: number, data: string) => Promise<void>
  readonly leave: () => Promise<void>
}

/**
 * Why the store refused: `invalid` name or value, `too-large`, `full`, `emptied` by the browser, `unavailable` for now or without the right,
 * `ended` with the sign-in or the app, `damaged` value. It is the `code` of the error.
 */
export type SurfaceStoreCode = 'invalid' | 'too-large' | 'full' | 'emptied' | 'unavailable' | 'ended' | 'damaged'

export type SurfaceStoreChange = {
  /** A `Map` when a name could be `__proto__`. */
  readonly put?: Readonly<Record<string, Uint8Array>> | ReadonlyMap<string, Uint8Array>
  readonly delete?: Iterable<string>
}

export type SurfaceStore = {
  /** The values in the order of `names`, `undefined` for one that is not there. */
  readonly get: (names: Iterable<string>) => Promise<(Uint8Array | undefined)[]>
  readonly keys: (prefix?: string) => Promise<string[]>
  /** All or nothing, and answered only once it is kept on the disk. */
  readonly change: (change: SurfaceStoreChange) => Promise<void>
  /** Runs `work` while no other tab of the person holds `name`. The end of the page frees it. */
  readonly lock: <Answer>(name: string, work: () => Answer | Promise<Answer>) => Promise<Answer>
  /**
   * What the person should know before they sign out and the store is emptied, `null` when there is nothing to know.
   * One line of plain text, at most 200 characters. The cloud shows it with the name of the plugin while the store holds something, also when no page of the plugin is open.
   */
  readonly beforeSignOut: (sentence: string | null) => Promise<void>
  /** Throws everything away and begins anew. The only call that is answered after `emptied`. */
  readonly clear: () => Promise<void>
}

/** What the default export of a script in `surface/` gets. */
export type SurfaceArea<Data extends Json = Json> = {
  /** The `data` property of the element. */
  readonly data: Data
  readonly theme: SurfaceTheme
  /** The names of the files the element hands over. */
  readonly files: readonly string[]
  /** The address of what lies in `surface/assets/`. */
  readonly assets: string
  readonly onData: Listen<Data>
  readonly onTheme: Listen<SurfaceTheme>
  readonly onFiles: Listen<readonly string[]>
  /** Hears what the page sends. Messages sent before the first listener wait for it. */
  readonly onMessage: Listen<SurfaceMessage>
  readonly send: (type: string, data?: Json) => void
  readonly read: (name: string) => Promise<ArrayBuffer>
  /** Stores a file for the next visit of the page and gives its id. */
  readonly upload: (name: string, blob: Blob) => Promise<string>
  readonly print: () => void
  /** Hears that the page put the keyboard here; focus your own field then. */
  readonly onFocus: Listen<null>
  /**
   * Hears that somebody was asked whether to leave the page with something unsaved, and stayed: save now.
   * Not on a cloud below level 115, where it is `undefined`.
   */
  readonly onStay: Listen<null>
  /** Opens a `https:`, `mailto:`, `tel:` or `sms:` address. Only right after a click or key press here. */
  readonly open: (address: string) => Promise<void>
  /** Saves one of `files` to the person's device. Only right after a click or key press here. */
  readonly download: (name: string, blob?: Blob) => Promise<void>
  /**
   * A small picture of one of `files`, at most `size` pixels wide and high, as Files shows it; `null` where Files has none, such as for an archive.
   * Quicker than `read` for a list of many. Not on a cloud below level 138, where it is `undefined`.
   */
  readonly preview: (name: string, options: { size: number }) => Promise<Blob | null>
  /** The menu of the cloud at `at`; answers the chosen id, or `null`. Only right after a click or key press here. */
  readonly menu: <const Entries extends readonly SurfaceEntry[]>(entries: Entries, options: { at: SurfaceAnchor; label: string }) => Promise<Entries[number]['id'] | null>
  /**
   * The emoji picker of the cloud at `at`, with its search; answers the sign, or `null`. Only right after a click or key press here.
   * Not on a cloud below level 112, where it is `undefined`.
   */
  readonly emoji: (options: { at: SurfaceAnchor }) => Promise<string | null>
  /**
   * Tells of a finger or pen held on `element` for half a second, once it is lifted: `surface.menu` may open then.
   * Meanwhile the element has `data-held` for you to style, and no click follows. Gives what ends it.
   */
  readonly onHold: (element: Element, held: (event: PointerEvent) => void) => () => void
  /**
   * A dialog of the cloud with `fields` or `tabs`; answers `{ values, changed }`, or `null` when cancelled.
   * The same key twice is an error. Only right after a click or key press here.
   */
  readonly dialog: AskDialog
  /** Channels in which several people work on one subject at once. */
  readonly live: { readonly join: (kind: string, id: string, handlers: LiveHandlers) => Promise<LiveRoom> }
  /**
   * Bytes kept on this device for this person and this plugin, sealed, until they sign out. Never the only place of something.
   * Not on a cloud below level 137, where it is `undefined`.
   */
  readonly store: SurfaceStore
}

export type DrawSurface<Data extends Json = Json> = (surface: SurfaceArea<Data>) => void | Promise<void>
