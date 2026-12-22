import { use, useState } from 'react'
import { SessionContext, type Session, type VisitOptions } from './runtime.ts'
import type { Errors, Json, Method } from './protocol.ts'

function useSession(): Session {
  const session = use(SessionContext)
  if (!session) throw new Error('used outside a plugin view')
  return session
}

export function useT(): (key: string) => string {
  const { messages, locale } = useSession()
  return (key) => messages[locale]?.[key] ?? messages.en?.[key] ?? key
}

export function useVisit(): Session['visit'] {
  return useSession().visit
}

export function useCall(): Session['call'] {
  return useSession().call
}

type Widened<T> = T extends number ? number : T extends string ? string : T extends boolean ? boolean : T

export function useRemember<T extends Json>(initial: T, key: string): [Widened<T>, (next: Widened<T>) => void] {
  const session = useSession()
  const [value, setValue] = useState(() => (session.remembered(key) ?? initial) as Widened<T>)
  const change = (next: Widened<T>) => {
    setValue(() => next)
    session.remember(key, next as Json)
  }
  return [value, change]
}

type Options = VisitOptions & { onSuccess?: () => void }

export function useForm<T extends object>(initial: T) {
  const session = useSession()
  const [data, setData] = useState(initial)
  const [errors, setErrors] = useState<Errors>({})
  const [processing, setProcessing] = useState(false)
  const [chosen, setChosen] = useState<string[]>([])

  const submit = (method: Method) => (path: string, options: Options = {}) => {
    if (processing) return
    setProcessing(true)
    const sent = chosen.length > 0 ? { files: chosen, ...options } : options
    void session.visit(method, path, data, sent).then((failures) => {
      setProcessing(false)
      setErrors(failures)
      if (Object.keys(failures).length > 0) return
      setChosen([])
      options.onSuccess?.()
    })
  }

  return {
    data,
    errors,
    error: errors[''],
    processing,
    setData: (changes: Partial<T>) => setData((before) => ({ ...before, ...changes })),
    reset: () => {
      setData(initial)
      setChosen([])
    },
    files: {
      error: errors.files,
      onChange: (picked: readonly { id: string }[]) => setChosen(picked.map((file) => file.id)),
    },
    field: (name: keyof T & string) => ({
      value: String(data[name]),
      error: errors[name],
      onChange: (value: string) => setData((before) => ({ ...before, [name]: value })),
    }),
    post: submit('post'),
    put: submit('put'),
    patch: submit('patch'),
    delete: submit('delete'),
  }
}
