import { existsSync, mkdirSync, readdirSync, rmSync, writeFileSync } from 'node:fs'
import { createRequire } from 'node:module'
import { basename, dirname, join, relative } from 'node:path'
import { context } from 'esbuild'

const SOURCE = 'surface'
const NAME = /^[a-z][a-z0-9-]{0,31}$/
const MAX_SURFACES = 8

function scripts(root) {
  const folder = join(root, SOURCE)
  if (!existsSync(folder)) return []
  return readdirSync(folder, { withFileTypes: true })
    .filter((entry) => entry.isFile() && /\.tsx?$/.test(entry.name) && !/\.(test|d)\.tsx?$/.test(entry.name))
    .map((entry) => ({ name: entry.name.replace(/\.tsx?$/, ''), file: `${SOURCE}/${entry.name}` }))
}

function requireNames(found) {
  const wrong = found.find(({ name }) => !NAME.test(name))
  if (wrong) throw new Error(`${wrong.file}: name it with small letters, digits and hyphens, at most 32; the name is the one of the Surface element`)
  const twice = found.find(({ name }, at) => found.findIndex((other) => other.name === name) !== at)
  if (twice) throw new Error(`${twice.file}: there is already a script named ${twice.name}`)
  if (found.length > MAX_SURFACES) throw new Error(`surface/ has ${found.length} scripts, the most is ${MAX_SURFACES}; what they share belongs into a folder inside surface/`)
}

const assetsOfStyles = (root) => ({
  name: 'assets-of-styles',
  setup(run) {
    run.onResolve({ filter: /.*/ }, ({ path, kind, resolveDir }) => {
      if (kind !== 'url-token' || /^(data:|#)/.test(path)) return undefined
      const file = join(resolveDir, path)
      const inside = relative(join(root, SOURCE, 'assets'), file)
      if (inside.startsWith('..') || !existsSync(file)) return { errors: [{ text: `${path} is not a file in surface/assets/` }] }
      return { path: `./${inside.split('\\').join('/')}`, external: true }
    })
  },
})

const withStyles = (style) =>
  `await new Promise((done,failed)=>{const link=document.createElement("link");link.rel="stylesheet";link.href=new URL(${JSON.stringify(style)},import.meta.url).href;link.onload=done;link.onerror=()=>failed(new Error("the styles did not load"));document.head.append(link)});\n`

/** The React of the plugin for everything in a surface, also for a kit that is linked and brings one of its own. */
function oneReact(root) {
  const { resolve } = createRequire(join(root, 'package.json'))
  return Object.fromEntries(
    ['react', 'react-dom'].flatMap((name) => {
      try {
        return [[name, dirname(resolve(`${name}/package.json`))]]
      } catch {
        return []
      }
    }),
  )
}

const compiler = (root, target, found) =>
  context({
    absWorkingDir: root,
    entryPoints: Object.fromEntries(found.map(({ name, file }) => [name, file])),
    outdir: target,
    bundle: true,
    write: false,
    metafile: true,
    format: 'esm',
    target: 'es2023',
    jsx: 'automatic',
    jsxImportSource: 'react',
    alias: oneReact(root),
    minify: true,
    legalComments: 'none',
    define: { 'process.env.NODE_ENV': '"production"' },
    plugins: [assetsOfStyles(root)],
    logLevel: 'silent',
  })

function requireDefaults(outputs) {
  const silent = Object.entries(outputs).find(([path, output]) => path.endsWith('.js') && !output.exports.includes('default'))
  if (silent) throw new Error(`${silent[1].entryPoint}: it needs a default export that draws; what other scripts import belongs into a folder inside surface/`)
}

function write(root, target, found, compiled) {
  const { outputFiles, metafile } = compiled
  requireDefaults(metafile.outputs)
  mkdirSync(target, { recursive: true })
  const styled = new Set(outputFiles.filter(({ path }) => path.endsWith('.css')).map(({ path }) => basename(path, '.css')))
  for (const { path, text } of outputFiles) {
    const name = basename(path, '.js')
    mkdirSync(dirname(path), { recursive: true })
    writeFileSync(path, path.endsWith('.js') && styled.has(name) ? withStyles(`${name}.css`) + text : text)
  }
  return Object.fromEntries(found.map(({ name }) => [name, { script: `${name}.js` }]))
}

/** Bundles the scripts in surface/ as often as asked; after the first time only what changed is read again. */
export function surfaceBundler(root, output) {
  const target = join(output, 'assets')
  let names = ''
  let kept = null
  const dispose = async () => {
    await kept?.dispose()
    kept = null
  }
  const bundle = async () => {
    rmSync(target, { recursive: true, force: true })
    const found = scripts(root)
    requireNames(found)
    const wanted = found.map(({ file }) => file).join()
    if (wanted !== names) await dispose()
    names = wanted
    if (found.length === 0) return {}
    kept ??= await compiler(root, target, found)
    return write(root, target, found, await kept.rebuild())
  }
  return { bundle, dispose }
}
