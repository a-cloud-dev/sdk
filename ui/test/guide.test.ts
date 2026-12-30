import { execFileSync } from 'node:child_process'
import { mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
import * as v from 'valibot'
import { afterAll, describe, expect, test } from 'vitest'
import { contract } from '../src/contract.ts'
import { pageDescription } from '../src/manifest.ts'
import { openPage, type Options } from '../src/testing.ts'

const here = (path: string) => fileURLToPath(new URL(path, import.meta.url))
const folder = here('../.checks/guide/')

const GENERATED = `export type Note = { id: number; title: string; done: boolean }
export const post = (path: '/notes' | \`/cards/\${string}/move\` | \`/drafts/\${string}\` | \`/letters/\${string}/answer\`) => path
export const remove = (path: \`/notes/\${string}\`) => path
`

const OPENED: Record<string, Options> = {
  'workflow.tsx': { view: 'Workflow' },
  'list.tsx': { view: 'Notes', data: { notes: [{ id: 1, title: 'Milk', done: false }] } },
  'form.tsx': { view: 'Create' },
  'dialog.tsx': { view: 'Note', data: { id: 1 } },
  'board.tsx': { view: 'Tasks', data: { cards: [{ id: '1', column: 'todo', title: 'Milk' }] } },
  'links.tsx': { view: 'Start' },
  'marks.tsx': { view: 'Release' },
  'begin.tsx': { view: 'Begin', data: {} },
  'start.tsx': { view: 'Start', data: { recent: [{ file: '4', version: 'a1', name: 'Plan.docx', seen: '2026-03-02' }] } },
  'shell.tsx': { view: 'Project' },
  'sprint.tsx': { view: 'Sprint' },
  'details.tsx': { view: 'Details' },
  'place.tsx': { view: 'Voyage' },
  'several.tsx': { view: 'Labels', data: { labels: ['Harbour', 'Bills'], chosen: [{ id: '1', labels: ['Harbour', 'Bills'] }, { id: '2', labels: ['Harbour'] }] } },
  'attach.tsx': { view: 'Attachments' },
  'actions.tsx': { view: 'Releases' },
  'commands.tsx': { view: 'Commands' },
  'writing.tsx': { view: 'Writing' },
  'burndown.tsx': { view: 'Report' },
  'roadmap.tsx': { view: 'Roadmap' },
  'surface.tsx': { view: 'Sketch' },
  'filebar.tsx': { view: 'Letter' },
  'search.tsx': { view: 'Inbox' },
  'narrow.tsx': { view: 'Backlog' },
  'backlog.tsx': { view: 'Backlog' },
  'subtasks.tsx': { view: 'Subtasks' },
  'rowfiles.tsx': { view: 'Files', data: { files: [{ node: '7', name: 'Quay.jpg', version: 'a1' }] } },
  'passages.tsx': { view: 'Passages' },
  'blocks.tsx': { view: 'Blocks' },
  'together.tsx': { view: 'Draft', data: { id: 1, text: null } },
  'heading.tsx': { view: 'Berth' },
  'wayback.tsx': { view: 'Talk', data: { name: 'Mira' } },
  'comments.tsx': { view: 'Remarks', data: { remarks: [{ id: '1', author: 'Mira', at: '2027-01-09T08:00:00Z', edited: true, mine: true, text: { type: 'doc', content: [] }, answers: [] }] } },
  'attached.tsx': { view: 'Letter', data: { may: true, files: [{ id: '1', name: 'Berths.pdf', size: 48_000 }] } },
  'reactions.tsx': { view: 'Notice', data: { may: true, given: [{ sign: '👍', count: 2, mine: true, people: ['Mira', 'Pia'] }] } },
  'access.tsx': { view: 'Harbour', data: { owner: { id: '1', title: 'Mira' }, entries: [{ id: '2', title: 'Pia', role: 'read' }] } },
  'chosen.tsx': { view: 'Letters', data: { ids: ['1', '2'], rows: [{ id: '1', subject: 'The north quay' }] } },
  'stay.tsx': { view: 'Year', data: { year: 2027 } },
  'chosenInPlace.tsx': { view: 'Tasks', data: { tasks: [{ id: '1', title: 'Paint the quay', state: 'open', due: '2027-01-09' }] } },
  'event.tsx': { view: 'NewEvent', begun: { what: 'event', values: { title: 'Offer', files: [{ id: 'begun-1', name: 'Offer.pdf', size: 48_000, type: 'application/pdf' }] } } },
  'mail.tsx': { view: 'NewMail' },
  'letter.tsx': { view: 'Letter', data: { id: '5', subject: 'Offer', sender: 'lena@example.com' } },
  'unsaved.tsx': { view: 'Answer', data: { id: 1 } },
}

const guide = readFileSync(here('../../guide/pages.md'), 'utf8') + readFileSync(here('../../guide/beginning.md'), 'utf8')
const fences = [...guide.matchAll(/^```(.*)\n([\s\S]*?)^```$/gm)].map((match) => ({ kind: match[1] ?? '', text: match[2] ?? '' }))
const named = (language: string) => fences.filter((fence) => fence.kind.startsWith(`${language} file=`)).map((fence) => ({ file: fence.kind.slice(`${language} file=`.length), text: fence.text }))
const pages = named('tsx')

rmSync(folder, { recursive: true, force: true })
mkdirSync(folder, { recursive: true })
writeFileSync(`${folder}generated.ts`, GENERATED)
mkdirSync(`${folder}surface`)
;[...pages, ...named('ts')].forEach((page) => writeFileSync(`${folder}${page.file}`, page.text))
writeFileSync(
  `${folder}tsconfig.json`,
  JSON.stringify({ extends: '../../tsconfig.json', compilerOptions: { types: [] }, include: ['.'] }),
)

afterAll(() => rmSync(folder, { recursive: true, force: true }))

describe('the guide for pages', () => {
  test('has no block that nobody checks', () => {
    const unknown = fences.map((fence) => fence.kind).filter((kind) => kind !== 'sh' && kind !== 'toml' && kind !== 'rust,ignore' && !/^(tsx|ts|json) file=/.test(kind))

    expect(unknown).toEqual([])
    expect(pages.map((page) => page.file).sort()).toEqual(Object.keys(OPENED).sort())
  })

  test('has a line for every element', () => {
    expect(Object.keys(contract).filter((name) => !guide.includes(`| \`${name}\` |`))).toEqual([])
  })

  test('has only examples that type-check', () => {
    expect(() => execFileSync(here('../node_modules/.bin/tsc'), ['-p', folder], { stdio: 'pipe' })).not.toThrow()
  })

  test.each(named('json'))('has a valid $file', ({ text }) => {
    expect(v.safeParse(pageDescription, JSON.parse(text)).success).toBe(true)
  })

  test.each(pages)('draws $file', async ({ file }) => {
    await import(`${folder}${file}`)
    const options = OPENED[file]
    if (!options) throw new Error(`no data for ${file}`)
    const page = await openPage(options)

    expect(page.all('Page')).toHaveLength(1)
    page.close()
  })
})
