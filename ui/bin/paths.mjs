import { existsSync, readFileSync } from 'node:fs'
import { createRequire } from 'node:module'
import { dirname, resolve } from 'node:path'

const NAME = /^([^*]+)\/\*$/

function typescriptOf(root, cause) {
  try {
    return createRequire(resolve(root, 'package.json'))('typescript')
  } catch {
    throw new Error(`page/tsconfig.json: ${cause instanceof Error ? cause.message : String(cause)}; install typescript or leave out comments and trailing commas`)
  }
}

function written(root, file) {
  const text = readFileSync(file, 'utf8')
  try {
    return JSON.parse(text)
  } catch (cause) {
    const ts = typescriptOf(root, cause)
    const { config, error } = ts.readConfigFile(file, () => text)
    if (error) throw new Error(`page/tsconfig.json: ${ts.flattenDiagnosticMessageText(error.messageText, ' ')}`)
    return config
  }
}

function folderOf(from, to) {
  const name = NAME.exec(from)?.[1]
  const folder = Array.isArray(to) && to.length === 1 ? NAME.exec(String(to[0]))?.[1] : undefined
  return name === undefined || folder === undefined ? [] : [[name, folder]]
}

export function pathsOf(root) {
  const file = resolve(root, 'page', 'tsconfig.json')
  if (!existsSync(file)) return {}
  const paths = written(root, file)?.compilerOptions?.paths ?? {}
  return Object.fromEntries(Object.entries(paths).flatMap(([from, to]) => folderOf(from, to).map(([name, folder]) => [name, resolve(dirname(file), folder)])))
}
