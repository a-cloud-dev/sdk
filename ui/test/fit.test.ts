import * as v from 'valibot'
import { expect, test } from 'vitest'
import { applyCommit, emptyTree, type OverLimit, type Placement } from '../src/check.ts'
import { contract, isComponentName } from '../src/contract.ts'
import { cutAt, fit, limitOf } from '../src/fit.ts'

const isRecord = (value: unknown): value is Record<string, unknown> => typeof value === 'object' && value !== null
const part = (value: unknown, key: string): unknown => (isRecord(value) ? value[key] : undefined)
const listed = (value: unknown): readonly unknown[] => (Array.isArray(value) ? value : [])

type Found = { path: string; schema: unknown }

function limitsIn(schema: unknown, path: string): Found[] {
  const here = limitOf(schema) === null ? [] : [{ path, schema }]
  const wrapped = part(schema, 'wrapped')
  const entries = part(schema, 'entries')
  return [
    ...here,
    ...(wrapped === undefined ? [] : limitsIn(wrapped, path)),
    ...(part(schema, 'item') === undefined ? [] : limitsIn(part(schema, 'item'), `${path}[]`)),
    ...listed(part(schema, 'options')).flatMap((option) => limitsIn(option, path)),
    ...(isRecord(entries) ? Object.entries(entries).flatMap(([key, entry]) => limitsIn(entry, `${path}.${key}`)) : []),
  ]
}

const all = Object.entries(contract).flatMap(([name, { props }]) => limitsIn(props, name))

test('every limit of the contract says whether its content is shown or decides something', () => {
  const kept = [...new Set(all.filter(({ schema }) => limitOf(schema)?.over === undefined).map(({ path }) => path))]
  expect(kept).toMatchInlineSnapshot(`
    [
      "Surface.name",
      "Page.search.commands[].id",
      "Page.search.hits[].id",
      "Page.search.value",
      "Tabs.items[].id",
      "Tabs.active",
      "NavItem.menu[].id",
      "NavItem.menu[].copy.text",
      "NavItem.menu[].items[].id",
      "NavItem.menu[].items[].copy.text",
      "MonthPicker.value",
      "NavAction.items[].id",
      "NavAction.items[].copy.text",
      "NavAction.items[].file.accept",
      "NavAction.items[].items[].id",
      "NavAction.items[].items[].copy.text",
      "NavAction.items[].items[].file.accept",
      "SidePanel.actions[].id",
      "SidePanel.menu[].id",
      "SidePanel.menu[].copy.text",
      "SidePanel.menu[].items[].id",
      "SidePanel.menu[].items[].copy.text",
      "Ribbon.tabs[].id",
      "Ribbon.tabs[].tip",
      "Ribbon.tabs[].groups[].id",
      "Ribbon.tabs[].groups[].corner.id",
      "Ribbon.tabs[].groups[].controls[].id",
      "Ribbon.tabs[].groups[].controls[].tip",
      "Ribbon.tabs[].groups[].controls[].menu[].id",
      "Ribbon.tabs[].groups[].controls[].options[].value",
      "Ribbon.tabs[].groups[].controls[].options[].font",
      "Ribbon.tabs[].groups[].controls[].items[].id",
      "Ribbon.tabs[].groups[].controls[].items[].font",
      "Ribbon.tabs[].groups[].controls[].items[].file",
      "Ribbon.tabs[].groups[].controls[].rows[][].id",
      "Ribbon.tabs[].groups[].controls[].rows[][].tip",
      "Ribbon.tabs[].groups[].controls[].rows[][].menu[].id",
      "Ribbon.tabs[].groups[].controls[].rows[][].options[].value",
      "Ribbon.tabs[].groups[].controls[].rows[][].options[].font",
      "RibbonState.shown[]",
      "RibbonState.tab",
      "FileBar.icon.asset",
      "FileBar.start[].id",
      "FileBar.start[].items[].id",
      "FileBar.end",
      "FileBar.end[].id",
      "FileBar.end[].items[].id",
      "FileBar.search.commands[].id",
      "FileBarState.title",
      "IconButton.copy.text",
      "Section.facts[].file",
      "Section.facts[].value",
      "Section.actions[].id",
      "List.id",
      "List.group",
      "List.selected",
      "List.selected[]",
      "List.choices[].key",
      "List.choices[].choices[].value",
      "List.choices[].choices[].mark.file",
      "List.choices[].choices[].mark.value",
      "ListItem.id",
      "ListItem.file",
      "ListItem.version",
      "ListItem.pick.accept",
      "ListItem.leading[].file",
      "ListItem.leading[].value",
      "ListItem.leading[].version",
      "ListItem.leading[].asset",
      "ListItem.trailing[].file",
      "ListItem.trailing[].value",
      "ListItem.trailing[].key",
      "ListItem.trailing[].marks[].file",
      "ListItem.trailing[].marks[].value",
      "ListItem.trailing[].choices[].value",
      "ListItem.trailing[].choices[].mark.file",
      "ListItem.trailing[].choices[].mark.value",
      "ListItem.trailing[].day",
      "ListItem.trailing[].text",
      "ListItem.actions[].id",
      "Avatar.file",
      "DateText.value",
      "TextField.value",
      "Select.value",
      "Select.options[].value",
      "Select.options[].mark.file",
      "Select.options[].mark.value",
      "MultiSelectField.values",
      "MultiSelectField.values[]",
      "MultiSelectField.some",
      "MultiSelectField.some[]",
      "MultiSelectField.options[].value",
      "MultiSelectField.options[].mark.file",
      "MultiSelectField.options[].mark.value",
      "DateField.value",
      "DateField.min",
      "MomentPicker.choices[].at",
      "SearchField.value",
      "ToggleChip.mark.file",
      "ToggleChip.mark.value",
      "Menu.items[].id",
      "Menu.items[].copy.text",
      "Menu.items[].file.accept",
      "Menu.items[].items[].id",
      "Menu.items[].items[].copy.text",
      "Menu.items[].items[].file.accept",
      "RichText.session.kind",
      "RichText.session.id",
      "RichText.pages.query",
      "RichText.passages[].quote",
      "RichText.passages[].block",
      "RichText.found.query",
      "RichText.images[].src",
      "RichText.images[].file",
      "CommandPicker.options[].id",
      "FileField.accept",
      "Image.file",
      "FileLink.file",
      "FileLink.name",
      "FilePicker.accept",
      "FilePicker.accept[]",
      "Board.columns[].id",
      "Board.cards[].id",
      "Board.cards[].column",
      "Board.cards[].lane",
      "Board.cards[].leading[].file",
      "Board.cards[].leading[].value",
      "Board.cards[].trailing[].file",
      "Board.cards[].trailing[].value",
      "Board.cards[].marks[].file",
      "Board.cards[].marks[].value",
      "Board.lanes[].id",
      "Board.lanes[].marks[].file",
      "Board.lanes[].marks[].value",
      "Board.selected",
      "Table.columns[].key",
      "Table.columns[].choices[].value",
      "Table.columns[].choices[].mark.file",
      "Table.columns[].choices[].mark.value",
      "Table.rows[].id",
      "Table.rows[].cells[].file",
      "Table.rows[].cells[].value",
      "Table.rows[].cells[][].file",
      "Table.rows[].cells[][].value",
      "Table.rows[].cells[].text",
      "Table.rows[].cells[].marks[].file",
      "Table.rows[].cells[].marks[].value",
      "Table.rows[].cells[].choices[].value",
      "Table.rows[].cells[].choices[].mark.file",
      "Table.rows[].cells[].choices[].mark.value",
      "Table.rows[].cells[].day",
      "Table.rows[].actions[].id",
      "Table.sort.column",
      "Table.selected",
      "Table.selected[]",
      "Table.current",
      "TitleField.value",
      "TitleField.mark",
      "Banner.file",
      "DropArea.accept",
      "Tree.nodes[].key",
      "Tree.nodes[].parent",
      "Tree.nodes[].actions[].id",
      "Tree.current",
      "ListColumn.actions[].id",
      "Notice.avatar.file",
      "Notice.actions[].id",
      "FileActions.node",
      "FileActions.actions",
      "Chart.x.values[]",
      "Chart.series[].id",
      "Timeline.rows[].id",
      "Timeline.rows[].parent",
      "Timeline.rows[].start",
      "Timeline.rows[].end",
      "Timeline.links[].source",
      "Timeline.links[].target",
      "Timeline.markers[].date",
      "Graph.nodes[].id",
      "Graph.edges[].source",
      "Graph.edges[].target",
      "Calendar.date",
      "Calendar.entries[].id",
      "Calendar.entries[].start",
      "Calendar.entries[].end",
      "Calendar.entries[].lanes",
      "Calendar.entries[].lanes[]",
      "Calendar.selected",
      "Calendar.draft.start",
      "Calendar.draft.end",
      "Calendar.suggestion.start",
      "Calendar.suggestion.end",
      "Calendar.lanes[].id",
      "Calendar.lanes[].busy[].start",
      "Calendar.lanes[].busy[].end",
      "Calendar.lanes[].open[].start",
      "Calendar.lanes[].open[].end",
      "Calendar.timeZone",
      "Calendar.secondTimeZone",
      "Calendar.hiddenWeekdays",
      "Calendar.workHours.weekdays",
      "Calendar.workHours",
      "Calendar.workHours[].weekdays",
      "Calendar.menu[].id",
      "Calendar.menu[].copy.text",
      "Calendar.menu[].items[].id",
      "Calendar.menu[].items[].copy.text",
      "PeopleField.value",
      "PeopleField.value[].id",
      "PeopleField.value[].title",
      "PeopleField.value[].description",
      "PeopleField.value[].file",
      "PeopleField.found.query",
      "PeopleField.found.people[].id",
      "PeopleField.found.people[].file",
      "Comment.avatar.file",
      "Comment.at",
      "Comment.marks[].file",
      "Comment.marks[].value",
      "Comment.actions[].id",
      "Reactions.given[].sign",
      "Attachments.files[].id",
      "Attachments.files[].type",
      "Attachments.files[].picture",
      "Attachments.files[].file",
      "Attachments.files[].version",
      "Attachments.open",
      "Attachments.menu[].id",
      "Attachments.menu[].copy.text",
      "Attachments.menu[].items[].id",
      "Attachments.menu[].items[].copy.text",
      "Access.first",
      "Access.roles[].value",
      "Access.owner.id",
      "Access.owner.file",
      "Access.entries[].id",
      "Access.entries[].file",
      "Access.entries[].role",
      "Access.found.query",
      "Access.found.people[].id",
      "Access.found.people[].file",
      "BegunFiles.files",
      "BegunFiles.files[].id",
      "BegunFiles.files[].name",
      "BegunFiles.files[].type",
      "NameField.initial",
    ]
  `)
})

test('every shown text once over its limit is cut to it, a link is left out, a list shows its first ones', () => {
  expect(all.length).toBeGreaterThan(300)
  for (const { path, schema } of all) {
    const limit = limitOf(schema)
    if (limit === null || limit.over === undefined) continue
    const cuts: unknown[] = []
    const isText = part(schema, 'type') === 'string'
    const long = isText ? 'x'.repeat(limit.most + 1) : Array.from({ length: limit.most + 1 }, () => null)
    const next = fit(schema, long, 'it', (cut) => cuts.push(cut))
    expect(cuts, path).toContainEqual({ prop: 'it', length: limit.most + 1, limit: limit.most, is: isText ? 'text' : limit.over === 'first' ? 'list' : 'counted' })
    if (limit.over === 'cut') expect(next, path).toBe(limit.most === 1 ? '…' : `${'x'.repeat(limit.most - 1)}…`)
    else if (isText) expect(typeof next, path).toBe('symbol')
    else expect(listed(next).length, path).toBe(limit.most)
  }
})

const draw = (type: string, props: Record<string, unknown>, placement: Placement = 'lenient', children: number[] = []) => {
  const told: OverLimit[] = []
  const inside = type === 'ListItem' ? [2, 'List', {}, [], [3]] as const : null
  const id = inside ? 3 : 2
  const nodes = [[1, 'Page', { title: 'x' }, [], [2]], ...(inside ? [[inside[0], inside[1], {}, [], [3]]] : []), [id, type, props, [], children]]
  const tree = applyCommit(emptyTree, { nodes: v.parse(v.array(v.strictTuple([v.number(), v.string(), v.record(v.string(), v.unknown()), v.array(v.string()), v.array(v.number())])), nodes), roots: [1] }, () => true, placement, (over) => told.push(over))
  return { node: tree.nodes.get(id), told }
}

test('a subject of 600 letters stands in its row, and the author hears of it', () => {
  const { node, told } = draw('ListItem', { title: 'x'.repeat(600), to: `/${'y'.repeat(1999)}` })
  expect(node?.type === 'ListItem' && node.props.title).toBe(`${'x'.repeat(499)}…`)
  expect(node?.type === 'ListItem' && node.props.to?.length).toBe(2000)
  expect(told).toEqual([{ type: 'ListItem', prop: 'title', length: 600, limit: 500, is: 'text' }])
})

test('it stays an error where an author checks a page', () => {
  expect(() => draw('ListItem', { title: 'x'.repeat(600) }, 'strict')).toThrow('ListItem')
})

test('a link that is too long is left out and its text stays', () => {
  const { node } = draw('Table', { label: 'Mail', columns: [{ key: 'who', title: 'Who' }], rows: [{ id: '1', to: `/${'y'.repeat(2000)}`, cells: [[{ kind: 'text', text: 'Lea', to: `https://${'y'.repeat(2000)}` }]] }] })
  expect(node?.type === 'Table' && node.props.rows).toEqual([{ id: '1', cells: [[{ kind: 'text', text: 'Lea' }]] }])
})

test('what a person can type and what names something is never cut', () => {
  for (const [type, props] of [
    ['TextField', { label: 'Name', value: 'x'.repeat(20_001) }],
    ['TitleField', { label: 'Name', value: 'x'.repeat(501) }],
    ['ListItem', { id: 'x'.repeat(201), title: 'Lea' }],
    ['Select', { label: 'Who', value: 'x'.repeat(501), options: [] }],
  ] as const)
    expect(() => draw(type, props), type).toThrow(type)
})

test('a list shows its first ones and says how many there are', () => {
  const rows = Array.from({ length: 2100 }, (_, at) => ({ id: String(at), cells: ['Lea'] }))
  const { node } = draw('Table', { label: 'Mail', columns: [{ key: 'who', title: 'Who' }], rows })
  expect(node?.type === 'Table' && node.props.rows.length).toBe(2000)
  expect(node?.more).toEqual({ shown: 2000, all: 2100 })
})

test('a choice beyond the limit stays when it is the chosen one', () => {
  const options = Array.from({ length: 510 }, (_, at) => ({ value: String(at), label: `Port ${at}` }))
  const { node } = draw('Select', { label: 'Port', value: '505', options })
  expect(node?.type === 'Select' && [node.props.options.length, node.props.options.at(-1)?.value]).toEqual([500, '505'])
})

test('marks and entries of a menu end with how many more there are', () => {
  const trailing = Array.from({ length: 15 }, (_, at) => ({ kind: 'tag', label: `Label ${at}` }))
  const { node } = draw('ListItem', { title: 'Lea', trailing })
  expect(node?.type === 'ListItem' && node.props.trailing?.length).toBe(12)
  expect(node?.type === 'ListItem' && node.props.trailing?.at(-1)).toEqual({ kind: 'text', text: '+4' })
  const items = Array.from({ length: 53 }, (_, at) => ({ id: String(at), label: `Port ${at}` }))
  const menu = draw('Menu', { label: 'Ports', items }).node
  expect(menu?.type === 'Menu' && menu.props.items.at(-1)).toEqual({ id: '', label: '+4', disabled: true })
})

test('a list of 6,000 rows stands with its first 2,000', () => {
  const rows = Array.from({ length: 6000 }, (_, at): [number, string, Record<string, unknown>, string[], number[]] => [at + 10, 'ListItem', { title: 'Lea' }, [], []])
  const tree = applyCommit(emptyTree, { nodes: [[1, 'Page', { title: 'x' }, [], [2]], [2, 'List', {}, [], rows.map(([id]) => id)], ...rows], roots: [1] }, () => true)
  expect(tree.nodes.get(2)?.children.length).toBe(2000)
  expect(tree.nodes.get(2)?.more).toEqual({ shown: 2000, all: 6000 })
})

test('a sign made of two halves is never cut in its middle', () => {
  expect(cutAt('ab😀cd', 4)).toBe('ab…')
  expect(cutAt('ab😀cd', 5)).toBe('ab😀…')
})

test('every part is known by its name', () => {
  expect(Object.keys(contract).every(isComponentName)).toBe(true)
})
