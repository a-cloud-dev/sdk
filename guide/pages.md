# Pages

A page is what people see of your plugin. You write it in TypeScript with the
building blocks of a.cloud. It looks and behaves like the rest of a.cloud.

**Not finished:** pages can be written, tested and built. No released server
shows them yet. Until then your tests hand over the data.

## How a page gets its data

A page handler in Rust answers each visit. It does one of these.

| Answer | What the person sees |
| --- | --- |
| show a view | the view with the same name in `definePlugin`, with the fields as properties |
| redirect | another page of your plugin |
| invalid | the reason at the field; with an empty field name, at the form |
| not found, denied, failed | the page a.cloud shows for that |

To load only some properties again, name them:
`visit('get', '/', undefined, { only: ['notes'] })`.

You need Node 22.18 or newer. Until `@a-cloud/ui` is published, run
`pnpm install` once in the `ui` folder of the SDK.

## Your first page

`acloud new notes` creates these files.

| File | What it is |
| --- | --- |
| `page/index.tsx` | your page |
| `page/page.json` | name, icon and navigation |
| `page/generated.ts` | the addresses and rows of your plugin, written by `acloud build` |
| `page/page.test.ts` | a test |

```tsx file=list.tsx
import { definePlugin, List, ListItem, Page } from '@a-cloud/ui'
import type { Note } from './generated.ts'

function Notes({ notes = [] }: { notes?: Note[] }) {
  return (
    <Page title="Notes">
      <List empty="No notes yet">
        {notes.map((note) => <ListItem key={note.id} title={note.title} />)}
      </List>
    </Page>
  )
}

definePlugin({ views: { Notes } })
```

A view gets its data as properties. `definePlugin` names the views.

```sh
acloud build
npm test
```

`acloud build` writes `page/generated.ts` and puts the finished page in
`target/acloud`. `npm test` checks the types and runs your tests. A page may be
100 KB when compressed. React and these building blocks take about half of it.

## A form

`useForm` keeps what was typed. Sending it goes to a route of your plugin.
If the route refuses, the reason appears at its field.

```tsx file=form.tsx
import { Button, Checkbox, definePlugin, Form, Page, Select, TextField, useForm } from '@a-cloud/ui'
import { post } from './generated.ts'

function Create() {
  const form = useForm({ title: '', kind: 'task', urgent: false })
  return (
    <Page title="New note">
      <Form error={form.error} onSubmit={() => form.post(post('/notes'), { onSuccess: form.reset })}>
        <TextField label="Title" required {...form.field('title')} />
        <Select
          label="Kind"
          value={form.data.kind}
          options={[{ value: 'task', label: 'Task' }, { value: 'idea', label: 'Idea' }]}
          onChange={(kind) => form.setData({ kind })}
        />
        <Checkbox label="Urgent" checked={form.data.urgent} onChange={(urgent) => form.setData({ urgent })} />
        <Button type="submit" variant="filled" disabled={form.processing}>Add</Button>
      </Form>
    </Page>
  )
}

definePlugin({ views: { Create } })
```

`post` marks an address of your plugin. `acloud build` reads the addresses of
your page handlers, so `npm test` finds a typing mistake in them.

To ask before something is removed, use a dialog.

```tsx file=dialog.tsx
import { Button, definePlugin, Dialog, Page, useState, useVisit } from '@a-cloud/ui'
import { remove } from './generated.ts'

function Note({ id = 0 }: { id?: number }) {
  const [asking, setAsking] = useState(false)
  const visit = useVisit()
  return (
    <Page title="Note">
      <Button variant="danger" onPress={() => setAsking(true)}>Delete</Button>
      <Dialog title="Delete this note?" open={asking} onClose={() => setAsking(false)}>
        <Button variant="danger" onPress={() => void visit('delete', remove(`/notes/${id}`))}>Delete for good</Button>
      </Dialog>
    </Page>
  )
}

definePlugin({ views: { Note } })
```

## A board

Cards move by dragging or with the keyboard. You only say what a move means.

```tsx file=board.tsx
import { Board, definePlugin, Page, useVisit } from '@a-cloud/ui'
import { post } from './generated.ts'

type Card = { id: string; column: string; title: string }

const columns = [{ id: 'todo', title: 'To do' }, { id: 'done', title: 'Done' }]

function Tasks({ cards = [] }: { cards?: Card[] }) {
  const visit = useVisit()
  return (
    <Page title="Tasks">
      <Board
        label="Tasks"
        columns={columns}
        cards={cards}
        onMove={({ card, column, index }) => void visit('post', post(`/cards/${card}/move`), { column, index })}
      />
    </Page>
  )
}

definePlugin({ views: { Tasks } })
```

## Navigation

The entries in the side bar are in `page/page.json`. They are shown before your
code runs. Icons are `app`, `note`, `board`, `list`, `check`, `inbox`,
`calendar`, `people`, `folder`, `chart`, `tag` and `settings`.

```json file=page.json
{
  "name": "Notes",
  "icon": "note",
  "nav": [
    { "label": "All notes", "icon": "note", "path": "/" },
    { "label": "Tasks", "icon": "board", "path": "/tasks" }
  ]
}
```

Every address starts with `/` and means a place inside your plugin. A list
entry with `to` is a link.

```tsx file=links.tsx
import { definePlugin, List, ListItem, Page, useT } from '@a-cloud/ui'

function Start() {
  const t = useT()
  return (
    <Page title={t('notes')}>
      <List>
        <ListItem title={t('tasks')} to="/tasks" />
      </List>
    </Page>
  )
}

definePlugin({
  views: { Start },
  messages: { en: { notes: 'Notes', tasks: 'Tasks' }, de: { notes: 'Notizen', tasks: 'Aufgaben' } },
})
```

`useT` gives the text in the language of the person.

## Dark mode, phones, keyboard

There is nothing to do. a.cloud draws your page, so it follows the theme of the
person, fits small screens and works with the keyboard and a screen reader.

## What is not possible

- Your own styles, colors or HTML elements. `<div>` is refused.
- Anything that needs the browser window: `document`, `window`, `localStorage`.
- Requests to other servers. A page only talks to its own plugin.
- Drawing areas and editors.
- More than 5000 elements, 2000 cards, 20 columns or 500 choices.
- More than 20 sends in 10 seconds.

If a building block is missing, it is added to a.cloud for every plugin.
