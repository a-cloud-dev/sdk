import { existsSync, readFileSync } from 'node:fs'
import { dirname, resolve } from 'node:path'

const NAME = /^([^*]+)\/\*$/

function written(file) {
  try {
    return JSON.parse(readFileSync(file, 'utf8'))
  } catch (cause) {
    throw new Error(`page/tsconfig.json: ${cause instanceof Error ? cause.message : String(cause)}; leave out comments and trailing commas`)
  }
}

export function pathsOf(root) {
  const file = resolve(root, 'page', 'tsconfig.json')
  if (!existsSync(file)) return {}
  const paths = written(file).compilerOptions?.paths ?? {}
  return Object.fromEntries(
    Object.entries(paths).map(([from, to]) => {
      const [name] = NAME.exec(from)?.slice(1) ?? []
      const [folder] = NAME.exec(to[0] ?? '')?.slice(1) ?? []
      if (name === undefined || folder === undefined || to.length !== 1) throw new Error(`page/tsconfig.json: paths: ${from}: write it as "name/*": ["folder/*"]`)
      return [name, resolve(dirname(file), folder)]
    }),
  )
}
