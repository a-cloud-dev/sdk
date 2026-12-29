import { useRef, useState } from 'react'
import { useCall, useLocale, useT, useVisit } from './hooks.ts'
import type { Errors, Json, Method } from './protocol.ts'
import { reasonOf } from './reason.ts'
import type { Attach, VisitOptions } from './runtime.ts'

export type ActOptions = Omit<VisitOptions, 'download'> & {
  /** What to say once it is done: a key of your messages, or the words themselves. */
  done?: string
}

export type Act = {
  /** Changes something as `useVisit` does and answers whether it was done. The same change is not sent twice at once. */
  run: (method: Method, path: string, data?: object, options?: ActOptions) => Promise<boolean>
  /** Asks as `useCall` does; `undefined` when there was no answer, and `message` says why. */
  ask: <T extends Json>(method: Method, path: string, data?: object, options?: Attach) => Promise<T | undefined>
  busy: boolean
  /** What to show, for example in a `Toast`: what was done or why not. Empty when there is nothing to say. */
  message: string
  say: (message: string) => void
}

export function useAct(): Act {
  const visit = useVisit()
  const call = useCall()
  const t = useT()
  const locale = useLocale()
  const [message, setMessage] = useState('')
  const [running, setRunning] = useState(0)
  const underway = useRef(new Map<string, Promise<boolean>>())

  const during = async <T>(work: () => Promise<T>): Promise<T> => {
    setRunning((count) => count + 1)
    try {
      return await work()
    } finally {
      setRunning((count) => count - 1)
    }
  }

  const told = (errors: Errors, done = ''): boolean => {
    const reason = reasonOf(errors, locale, t)
    const isDone = Object.keys(errors).length === 0
    if (reason !== undefined || (isDone && done !== '')) setMessage(reason ?? t(done))
    return isDone
  }

  const run: Act['run'] = (method, path, data, { done, ...options } = {}) => {
    const name = JSON.stringify([method, path, data, options.files])
    const same = underway.current.get(name)
    if (same) return same
    setMessage('')
    const sent = during(async () => told(await visit(method, path, data, options), done)).finally(() => underway.current.delete(name))
    underway.current.set(name, sent)
    return sent
  }

  const ask = <T extends Json>(method: Method, path: string, data?: object, options?: Attach): Promise<T | undefined> =>
    during(async () => {
      const answer = await call(method, path, data, options)
      return told(answer.errors) ? (answer.data as T | undefined) : undefined
    })

  return { run, ask, busy: running > 0, message, say: (words) => setMessage(t(words)) }
}
