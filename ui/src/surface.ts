import type { Json } from './protocol.ts'

export type SurfaceTheme = { dark: boolean; locale: string; tokens: Record<string, string> }
export type SurfaceMessage = { type: string; data: Json }

type Listen<Value> = (listener: (value: Value) => void) => () => void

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
}

export type DrawSurface<Data extends Json = Json> = (surface: SurfaceArea<Data>) => void | Promise<void>
