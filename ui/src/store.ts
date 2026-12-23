export type Store = { has: (key: string) => boolean; get: (key: string) => unknown; set: (key: string, value: unknown) => void; subscribe: (listener: () => void) => () => void }

export function createStore(): Store {
  let values: ReadonlyMap<string, unknown> = new Map()
  const listeners = new Set<() => void>()
  return {
    has: (key) => values.has(key),
    get: (key) => values.get(key),
    set: (key, value) => {
      values = new Map(values).set(key, value)
      listeners.forEach((listener) => listener())
    },
    subscribe: (listener) => {
      listeners.add(listener)
      return () => listeners.delete(listener)
    },
  }
}
