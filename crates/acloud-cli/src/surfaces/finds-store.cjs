const { createRequire } = require('node:module')
const { realpathSync } = require('node:fs')
const path = require('node:path')

const root = realpathSync(process.cwd())
const ts = createRequire(path.join(root, 'package.json'))('typescript')
const settings = path.resolve(root, process.argv[1])
const { config } = ts.readConfigFile(settings, ts.sys.readFile)
const { fileNames, options } = ts.parseJsonConfigFileContent(config, ts.sys, path.dirname(settings))
const program = ts.createProgram(fileNames, options)
const checker = program.getTypeChecker()
const placeOf = (file) => path.relative(root, realpathSync(file.fileName))
const isOwn = (file) => !file.isDeclarationFile && !/^\.\.|(^|[\\/])node_modules[\\/]/.test(placeOf(file)) && !/\.test\.tsx?$/.test(file.fileName)
const isStore = (node) => (ts.isIdentifier(node) || ts.isElementAccessExpression(node)) && checker.getTypeAtLocation(node).aliasSymbol?.name === 'SurfaceStore'
const find = (node) => (isStore(node) ? node : ts.forEachChild(node, find))

for (const file of program.getSourceFiles().filter(isOwn)) {
  const found = find(file)
  if (!found) continue
  const { line } = file.getLineAndCharacterOfPosition(found.getStart())
  console.log(`${placeOf(file)}:${line + 1}`)
  break
}
