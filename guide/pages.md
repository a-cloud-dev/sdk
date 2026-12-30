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
`visit('get', '/', undefined, { only: ['notes'] })`. The handler still runs as a
whole, and what was not named is thrown away. Ask before you read what takes
long: `if pages::wants("labels") { known_labels()? } else { Vec::new() }`. The
same goes for the properties of `watch`. In a test, `app.visit_only("/", &["notes"])`.

You need Node 22.18 or newer. Until `@a-cloud/ui` is published, run
`pnpm install` once in the `ui` folder of the SDK; `acloud-plugin build` tells you if
you have not.

## Your first page

While `acloud-plugin dev` runs, the page of the plugin `notes` is at `/apps/notes` of
the address it printed. Saving a file in `page` builds the page again; reload to
see it.

`acloud-plugin new notes` creates these files.

| File | What it is |
| --- | --- |
| `page/index.tsx` | your page |
| `page/page.json` | icon and navigation |
| `page/generated.ts` | the addresses and rows of your plugin, written by `acloud-plugin build` |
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
acloud-plugin build
npm test
```

`acloud-plugin build` writes `page/generated.ts` and puts the finished page in
`target/acloud`. `npm test` checks the types and runs your tests. A page may be
250 KB when compressed. React and these building blocks take about 45 KB of it.

In a test, `page.visits` holds everything the page asked, in order, reads too. A read
that waits for a pause, such as a search while somebody types, can arrive at any moment on
a busy computer, also after a Save. Ask for the visit you mean, not for the last one:
`page.visits.findLast((one) => one.method === 'post' && one.path === '/notes')`.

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

`post` marks an address of your plugin. `acloud-plugin build` reads the addresses of
your page handlers, so `npm test` finds a typing mistake in them.

When the content starts with its own title, in a `TitleField`, say `heading="content"`:
the title is then drawn once, where your `TitleField` stands, and moves into the bar
when it has scrolled away. Links to what lies above it go in `Crumbs` in the `AppHeader`.

```tsx file=heading.tsx
import { AppHeader, Banner, Button, Crumbs, definePlugin, Page, Text, TitleField } from '@a-cloud/ui'

function Berth({ name = 'Berth 4' }: { name?: string }) {
  return (
    <Page title={name} heading="content">
      <AppHeader title={name} actions={<Button to="/berths/4/edit">Edit</Button>}>
        <Crumbs label="Above" items={[{ label: 'Harbour', to: '/' }]} />
      </AppHeader>
      <Banner colour="#4f5bd5" />
      <TitleField label="Name" value={name} readOnly />
      <Text>Ships up to ninety metres.</Text>
    </Page>
  )
}

definePlugin({ views: { Berth } })
```

Say with `unsaved` that a page holds words nobody has kept yet. a.cloud then asks
before the person follows a link, goes back, reloads or closes the tab, also in the
moment before your page heard of the last letter. Give `unsaved={false}` when there
is nothing to lose. Without `unsaved` nothing is asked. Your own `useVisit` and
`form.post` do not ask: most stay on the page, and what is written stays with them. For one that
leads away say `visit('get', '/letters', undefined, { asks: true })`. a.cloud then asks while the page is
`unsaved`, as a link does, and answers `{ visit: 'stayed' }` when the person stays. Take out a question of
your own. In a test, `openPage({ view: 'Answer', leaves: () => false })` is a person who stays.

```tsx file=unsaved.tsx
import { Button, definePlugin, Page, TextField, useState, useVisit } from '@a-cloud/ui'
import { post } from './generated.ts'

function Answer({ id = 0 }: { id?: number }) {
  const [text, setText] = useState('')
  const visit = useVisit()
  const send = async () => {
    const errors = await visit('post', post(`/letters/${id}/answer`), { text })
    if (Object.keys(errors).length === 0) setText('')
  }
  return (
    <Page title="Answer" unsaved={text !== ''}>
      <TextField label="Your answer" multiline value={text} onChange={setText} />
      <Button variant="filled" onPress={() => void send()}>Send</Button>
    </Page>
  )
}

definePlugin({ views: { Answer } })
```

To ask before something is removed, use a dialog, or in a list the `below` of its `ListItem`.
Say only what `confirm` does: a.cloud draws that button and Cancel beside it, and
Enter in a field of the dialog confirms. Where Cancel could be misread, as beside "Cancel the
event", give your own word: `cancel="Keep it"`.

```tsx file=dialog.tsx
import { Button, definePlugin, Dialog, Page, Toast, useAct, useFormat, useState } from '@a-cloud/ui'
import { remove } from './generated.ts'

function Note({ id = 0, bytes = 0 }: { id?: number; bytes?: number }) {
  const [asking, setAsking] = useState(false)
  const { run, busy, message } = useAct()
  const { fill, size } = useFormat()
  const erase = async () => {
    if (await run('delete', remove(`/notes/${id}`), undefined, { done: 'Deleted.' })) setAsking(false)
  }
  return (
    <Page title="Note">
      <Button variant="danger" onPress={() => setAsking(true)}>Delete</Button>
      <Dialog
        title="Delete this note?"
        description={fill('This frees {size}.', { size: size(bytes) })}
        open={asking}
        confirm={{ label: 'Delete for good', danger: true, disabled: busy }}
        onConfirm={() => void erase()}
        onClose={() => setAsking(false)}
      />
      {message ? <Toast message={message} /> : null}
    </Page>
  )
}

definePlugin({ views: { Note } })
```

`useAct` is the usual way to change something. `run` visits like `useVisit` and says
whether it was done, `ask` is `useCall` with the answer itself, `busy` is true meanwhile.
`message` is what to show: your `done`, what your handler answered, or for no
connection, no permission, gone and a fault the words of a.cloud. The same change
pressed twice is sent once. It holds one message: of two changes at once it shows that
of the later one, so a page with several lists takes one `useAct` for each. With `useVisit` or
`useCall`, `reasonOf(errors, locale, t)` gives the same words, from `useLocale()` and `useT()`, and
`undefined` when there is nothing to say.

`useFormat` writes in the language of the person. `key` is a key of your `messages`.

| | |
| --- | --- |
| `fill(key, values)` | the text with its `{name}` filled in |
| `count(n)` | `1,200` or `1.200` |
| `many(key, n, values?)` | `key` with `{n}`, or `key.one` for exactly one |
| `when(value, show?)` | a day or time as `DateText` shows it, `relative` when `show` is left out |
| `size(bytes)` | the size of a file, as Files shows it |

`useFound(ask)` is for a field that searches while the person types: `<PeopleField {...} found={found} onSearch={onSearch} />`.
Only the answer to the newest question arrives in `found`, however late an older one comes.
The fields wait for a pause in typing themselves.

`useCall` asks a route and hands the answer to your code without loading the page again.
It resolves to `{ data, errors }`. A refusal has the reason your handler gave in
`errors`: under the field it names, or under `call` when it names none, as
`Error::conflict` does. Where the server keeps the reason to itself, `errors.call` says
only `failed` and the status.

## Files

`acloud-plugin new papers --files` begins with a plugin that attaches a file to each
document. These are the parts.

- **Pick.** `<FileField label="File" {...form.files} />`. The person's files are
  sent ahead, and `form.post(..)` names them. With `multiple`, `onChange` comes
  once, when all picked files are there, so a page can send them right away. `form.files.error` is what you
  answer under the field `files`. Once the form was taken, or `form.reset()`
  was called, the field is empty again.
- **Take.** In the handler, `acloud::pages::files()` gives them, each with
  `id`, `name`, `media_type` and `size`.
- **Keep.** `file.keep()?` makes a file stay; save its `id` in a row. What you do
  not keep is gone after an hour. `acloud::blobs::release(&id)` lets one go.
- **Show.** `page.file(&id, &blob, Presentation::Download)` gives it to the page,
  and `<FileLink file={id} />` or `<Image file={id} />` uses it. The address is
  for this person only and works for an hour.
- **Save at once.** `await visit('get', '/export', undefined, { download: 'export' })`
  saves the file `export` of the page that answers, and the address stays. It needs
  a click or a key press on one of your elements, serves one file for each, and waits
  30 seconds, while the person sees that the file is being made. If it was not saved, the errors have `download`: `late` when the
  file is there, so show a `FileLink` for it; anything else when there is none.

A large file, such as a table of some megabytes to import, is read in pieces.
`file.reader()` is a `std::io::BufRead` that never holds more than 256 KiB of it,
and `insert_all` saves many rows with a few statements:

```rust,ignore
#[post("/import")]
fn import() -> Result<Answer> {
    let sent = files();
    let file = sent.first().ok_or_else(|| Error::invalid("choose a file"))?;
    let mut rows = Vec::new();
    for line in file.reader().lines().skip(1) {
        rows.push(NewNote {
            title: line?,
            done: false,
        });
        if rows.len() == 1000 {
            Note::insert_all(std::mem::take(&mut rows))?;
        }
    }
    Note::insert_all(rows)?;
    Ok(done())
}
```

`lines` comes from `use std::io::BufRead`. A crate that reads from `std::io::Read`,
such as `csv`, takes the reader as it is. Inserting row by row instead would meet
the limit of 10000 calls to the server in one request.

A file has at most 64 MiB, a request brings at most 20, and a person has at most
40 files and 256 MiB waiting to be used. Only a request that sends something
brings files. In a test, `app.stand_ins().attach(..)` is the file of the next one.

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

## Building blocks

| Element | What it draws |
| --- | --- |
| `Page` | the page, with its title and a lead line; `width="readable"` keeps a column of text in the middle; `tabTitle` names the browser tab and what a screen reader announces where the heading alone does not say enough; `fill` is for a page that is its content, a calendar or a viewer: no title bar, no lead, no padding, and a `Surface` directly in it takes the room that is left. `nav="strip"` draws the side bar narrow on a wide screen (icon with a word below) and puts the `NavItem`s in the bottom bar of a phone, five of them and the rest under "More"; `nav="none"` has no side column. A `fill` page without navigation has none either. `search` puts the search of your page into the bar of a.cloud, see [Search](#search) |
| `AppHeader` | the head of a page: title, the square of a thing in its `colour`, tabs and buttons. The title is the heading of the content and scrolls away with it. Buttons, icon buttons and menus stand in the bar of a.cloud, always in reach; on a wide screen those before a `Spacer` stay in the row of the title, such as the arrows beside a month, and in a page with `fill` they stand at the left of the bar, between the name of the app and the title; on a phone the first `filled` button stays and the rest goes under More. In a page with `fill` the title stands in the bar too. `onBack` is for a page that draws its own list beside or before what is open: on a phone the bar shows an arrow in place of the menu, and the back button of the browser does the same; `back` is the name of the list, read as "Back to Chats". On a wide screen neither shows. Without a list of your own use `ListColumn`. `tabs="beside"` makes it one line on a wide screen, also in a page with `fill`: the `Avatar`s in it, the title, its `Tabs`, and the tools at the right in the bar. Below 768 pixels the `Tabs` have a line of their own, and in a page with `fill` the `Avatar`s are left out there |
| `Tabs` | tabs that are links with `to`, or say which one was chosen |
| `NavSection` | a part of the side bar, with a `+` when it has an `action` |
| `NavItem` | an entry in a `NavSection`: a link with `to`, to a page of the plugin or outside (`https:` opens a tab of its own, `mailto:`, `tel:`, `sms:`), or something that acts with `onPress`, such as a filter or a calendar shown and hidden (`pressed` says it is on); on a phone a press closes the side bar, so that the page is seen, but not one of an entry with `pressed`, nor with `stays`, for one that changes the side bar itself, such as "More labels"; `count` puts a number on it (any whole number, shown short when it is large), `strong` says there is something new (without a number a dot); with `signal` it is a tick in that colour, on while `pressed`; `menu` puts a menu at its end and `onChoose` tells the choice; `problem` (`text`, `action`) puts a warning sign beside the name that tells the text on a press, with a button that tells `onProblem` |
| `MonthPicker` | a small month to press a day in, for the side bar, also in a `NavSection`: `value` is the day marked, `weekStart` and `weekNumbers` as in `Calendar`; `onChange` gets the day pressed; walking with the arrow keys tells nothing until Enter or Space |
| `NavAction` | the main action of your app: the button above the side bar, on a phone the round button at the lower right. With `items` (as of a `Menu`) it opens them and `onChoose` tells the choice, for an app that makes several kinds of things; an entry with `file` opens the file chooser, as in a `Menu`. Nothing to do for that; lists keep room below their last row |
| `ListColumn` | a list between the side bar and the content, directly in the page, as wide as the person drags it: `label`, `actions` (as of a `Section`, told with `onAction`), any elements as children, mostly `List`s of rows. On a phone only one of the two is shown: the column, or with `open` the content with a way back (`onBack`). A `Surface height="fill"` as its only child takes the whole column, and `label` is then said to screen readers only |
| `SidePanel` | a panel beside the page, as wide as the person drags it. On a phone it covers the page: it opens when the person asks for it, and one that is there when the page is opened is closed (`onClose`) unless `linked`, which says that the address asked for it; its `label` is its title, so do not begin its content with a heading of the same words; `actions` (as of a `Section`) are buttons in its head, told with `onAction`; one of them may be `primary`, such as "Save"; `menu` (entries as of a `Menu`) holds the rest, told with `onChoose`. A panel that a person opens by a press takes the keyboard, unless a field in it wants it, and gives it back when it closes; one that opens by itself, with the page, or while somebody types leaves the keyboard where it is |
| `Ribbon` | the ribbon of an editor, directly in the page: `label`, `tabs` (data: tabs, groups, controls; see below), `file` (word of a first tab), and apart from the structure `values` (by command id: `pressed`, `value`, `mixed`, `disabled`, `hidden`, `label`, `off`: entries of its menu that are greyed), `shown` (ids of tabs for a chosen thing), `tab`. `onCommand({ id, value })`, `onPreview({ id, value })` while a choice is under the pointer (`null` on leaving), `onFile`, `onTab`. Call `focus()` of your surface in `onCommand`. A group shrinks by its `shrink` (lowest first) down to one button. The structure is sent once, values as they change. A `menu` or `split` holds `menu` entries (with `icon`, a text `sample`, a `swatch`, under `group` headings, `grid` for cells), `colours` and a `squares` field for a table (value `3x4`). A `select` with `free` takes a typed value, a `stepper` has a `unit` and fractional `step`. A full example: `ui/test/wordHome.ts` |
| `FileBar` | the one bar of an open file, directly in the page, see [The bar of an open file](#the-bar-of-an-open-file) |
| `FileBarState` | written by the SDK inside `FileBar`; carries `title`, `status` and what is disabled, pressed or counted |
| `RibbonState` | written by the SDK inside `Ribbon`; carries `values`, `shown` and `tab` |
| `DockWindow` | a window for writing at the lower edge (a mail, a message): `title`, `size` (`small`, `normal`, `large`), `unsaved`; `onClose` asks to close it, `onSize` tells the size. Several stand side by side; on a phone one fills the screen. Its last `Row`, whatever is in it, stands at its foot and stays there while the rest scrolls; a `Text`, a `Hotkey` or a `Dialog` may follow it. The last `RichText` before it fills the height that is left. Tab goes from the first field to the next one below, from the text to the first button of its foot; the buttons between are reached with Shift+Tab, tools with the arrows. It lives in the windows of the app, not in a view. `unsaved` makes the shell ask before the person leaves the app. `keep={{ to: '/timer' }}` keeps it running while the person is in another app: it shrinks to a pill with its title that leads back to `to` and ends it. Then it calls with `call`, a `visit` answers `{ visit: 'away' }` |
| `Windows` | written by the SDK around the `windows` of `definePlugin`: they stay while views change, with what was typed. `useNarrow()` says whether the window is as narrow as a phone. `useShared(key, initial)` is state that views and windows both see, to open a window from a view. `useVisit` and `useCall` work in them; `useRemember` does not keep anything |
| `IconButton` | a button that is only an icon, with a label; `count` puts a number on it, as on comments; `copy` copies the address of this page of the plugin when pressed, or with `{ text }` any words |
| `Section` | a titled part of a page, with buttons in its head line as `actions` and short `facts` (marks: avatars, chips, texts) beside them. With `onFold` the whole title row opens and closes it: keep `open` as you are told, and say in `short` what a closed one holds, such as `Sprint 3 · Payments and refunds` |
| `List` | a list, with a text for when it is empty; `loading` shows the shape of its rows while there are none; `aligned` puts the `trailing` marks of all rows into columns, so give every row the same number of marks, an empty text where there is none. Its rows are one stop of Tab: the arrows, Home and End lead through them and Enter opens one, while the buttons inside a row stay stops of their own. `choices` names the marks of its rows that are changed in place, see [Marks chosen in place](#marks-chosen-in-place). `page={{ from, to, total }}` says below the list which rows these are, as on a `Table`, and `onPage` gets `previous` or `next`; send the rows of that page then. Leave `page` out while everything fits on one |
| `ListItem` | one row: title, description, marks before and after it, a link or a press, row actions, one of which may have a `text`: it is then a button that always stands in the row and the others go into its menu; with `file` it downloads a file of the page; `copy` puts a button on the row that copies this text; `marked` is a list of words (of a search) set off in `title` and `description` wherever one of them begins a word; `checked` puts a box to tick before the row, told with `onCheck(checked)`; send the new value back; `checked="some"` says that only a part of what the row stands for has it, and a press makes it `true`; `strong` says there is something new; `below` stands under the row and belongs to it, such as a question before deleting; for a row whose press opens and closes `below`, `expanded` (`true` or `false`) tells a screen reader which it is; `indent`, `onIndent` and `onRename` are for [Subtasks and titles typed in place](#subtasks-and-titles-typed-in-place), `node` and `onRemove` for [A row that is a file](#a-row-that-is-a-file); in a list of tiles `lines={2}` gives the description two lines |
| `List` with `group`, `id` | rows with an `id` are dragged within and between the lists of one group, also several checked ones (`selectable`); `onMove` says `items`, `list`, `before`; `onAdd` gets the words of a new line |
| `Print` | what goes on paper: while it is there, the shell opens the print dialog and prints its children under its `title` instead of the page, always light; `onClose` comes afterwards, then take it away. A `Calendar` in it is drawn for paper: a table of a week or a month, a list for a day, the year |
| `Calendar` | a day, a week, a month, a year or a list of entries: dragged, stretched and drawn by pointer and keys. `entries` have `id`, `title`, `start`, `end` (all day: dates, the end is the day after the last), `signal`, `editable`; an entry is filled with its `signal`, quieter once it is over, an outline while it is `unanswered`, hatched while it is `tentative`; `icon` stands before the title, for a kind of entry such as a leave, and goes where there is too little room, so the title has to say it as well; `also` names further signals of the same entry, for one meeting in several calendars, and `check` (`open`, `done`) draws a tick that tells `onCheck`. A time is an instant with a zone (`2026-06-17T08:00:00Z`, `+02:00`), between 1900 and 2200; `end` is not before `start`, and `timeZone` is a zone the person's device knows. Anything else stops the page with a message that names the entry. `onCreate` gets the span drawn or the day pressed, `onChange` `{ id, start, end, allDay, kind, copy }`; the entry stays where it was dropped until you send the entries again. `onDate` moves to another day, `onDay` asks to show one day; `timeZone` and `weekStart` (1 is Monday) default to the person's device and Monday. Its children are a card the shell shows beside the entry opened or the span drawn; `onClose` says it was put away, then draw no children: it comes back only after the person did something. On a phone it covers the page, so one that is there when the page is opened is closed unless `linked`, which says that the address asked for it. The card stands beside the `draft` while there is one and beside `selected` where nothing was pressed, on the side with more room. `days` is the number of days of a `day` view, at most 7, or of a `list`; `onEnd` tells that the end of the list comes into view, then give more `days`. `clock` is `12`, `24` or `auto`, `workHours` may be a list with hours per weekday. On a phone a week shows three days with arrows of its own, `phoneDays` shows more, and `pager={false}` leaves the arrows to your header; a swipe goes on in either. `hourHeight` (24 to 120 pixels, 48 without it) is the height of an hour in a day and a week; with `onZoom`, which gets the new height, the wheel changes it while ctrl or cmd is held, and so does a pinch on a touch pad. The wheel over a month turns to the next or the one before, once for each movement and only when nothing there can scroll that way. A `year` shows twelve small months; `counts` (`{ '2026-06-17': 3 }`) marks the days that have something, `onDay` and `onMonth` get the day or the month pressed. With `sideBySide` a `day` view has a column for each of its `lanes`, under its `name` and a short `note`, with the entries whose `lanes` name it and the rest of its busy times. `menu` is the menu of the `selected` entry, opened with a right click, which selects first; `onChoose` gets `{ id, item }`. `onEdit` is a double click on an entry |
| `Table` | rows and columns with marks in the cells: sorting, choosing rows, row actions, paging; a cell `{ text, below }` has a quiet second line, `current` marks the open row, shift chooses a range, the `grow` column takes the room and needs 256 pixels, one with `grow: 'small'` takes it too and needs 160, `hideOnNarrow` leaves one out while the table has no room; `adding` is the words of an entry line below the rows, and `onAdd` gets what was typed; a cell `{ text, edit: true }` is a field in place, and `onEdit` gets `{ row, column, text }` when Enter is pressed or the field is left; it shows what you send, so send the new value back. Status, priority, a person or a day are chosen in place the same way, see [Cells that are chosen in place](#cells-that-are-chosen-in-place) |
| `TitleField` | the large title of a document: typed in place, Enter goes on to the text; `readOnly` shows the same title; `mark` shows an emoji beside it, and `onMark` asks for another |
| `Tree` | pages in pages: one mark each, arrows to open, keys to move; `open`, `move`, `add` and `load` events; a node may have `actions` for its menu, told with `action`. Up to 10,000 nodes, 2,000 on a cloud before level 138; only the rows in sight are drawn, so give them all and leave out `load`. `current` is opened to and stands in the middle when the page opens |
| `Callout` | a note that stands out: information, success, a warning or a danger |
| `Banner` | the cover of a page: a `colour`, or a picture of the page by its `file` key with `alt`, shown at `position` (0 is its top, 100 its bottom). With `onChoose` the person picks a picture from their device (you get its upload, as from a `FileField`), with `onMove` they drag it up or down and you keep the new `position`, with `onRemove` they take it away |
| `DropArea` | files dropped anywhere on the page are sent ahead, with progress and errors shown; `onDrop` hands you the uploads, as a `FileField` does. `label` says what dropping does, `accept` what is taken. Files from the clipboard are taken the same way, see [Pasted files](#pasted-files). Keep a `FileField` or a button beside it for people who do not drag |
| `Crumbs` | where a page is, for the `AppHeader`: links that fold into a menu when there is no room |
| `Diff` | two texts, `before` and `after`, as one with the added and removed words marked |
| `PeopleField` | people, addresses or members, one chip each. `value` are the chosen `{ id, title, description, file }` (`file` is a picture of the page), `onChange` gets the new list. While the person types, `onSearch` gets the words; answer with `found={{ query, people }}`. Arrows walk the suggestions, Enter and Tab take one, a comma takes what was typed. A whole address typed by hand, such as `lea@example.org`, is taken as it stands instead, unless the arrows chose a suggestion or one is exactly it; of `lea@cloud`, without a dot, Tab and the comma take the address and Enter the suggestion. Several can be pasted at once. A typed entry comes with `typed: true`; send it back with `invalid: true` and it stays marked, or with a title and description and it shows them. With `suggestedOnly` typed entries are marked invalid by the field. `most={1}` is a field for one person, such as an assignee: a new choice takes the place of the old one, and a press asks with an empty query, so answer it with the people to offer first, you yourself on top. A suggestion with `blocked: 'Has 104 people, at most 99'` is shown with this reason and read out, but neither a press nor Enter takes it. In a `Property` it has no label and no box |
| `Begin` | begins something in another app with what is known here: an event, a mail, an issue. a.cloud names it and leaves it out where no app takes it, see [Begin something in another app](beginning.md) |
| `BegunFiles` | the files another app gave for this form, with what happens to them when the person saves |
| `NameField` | a name typed in place, saved with Enter and left with Escape |
| `ReadingRequest` | the question whether your plugin may read all of the person's files of the kinds in its manifest, asked by the cloud while `open`; events `answer` with `{ given }` and `close`; [guide/reading.md](reading.md) |
| `FileActions` | what a person does with a file of theirs, drawn by the cloud: `node` is the id of the file as text, `actions` a list of at least one of `share`, `versions`, `rename`, `download`, `trash`; `trash` asks the person by the name of the file and moves it to their trash, only where they may delete it, never for good, and your code has no call that does it; it sends no events. `only="share"` instead of `actions` is a plain button to share the file; it is gone for whoever may not |
| `Stack` | children below each other, in up to three columns or with the last one aside |
| `Row` | children beside each other; `cross="end"` puts them on the lower edge, as a button beside a field with a label. `stays` keeps it at the top while what is below it in the same `Page`, `Stack` or `ListColumn` scrolls, for the actions of an open letter: the first ones stay in sight, and what finds no room goes from the end into a menu with the three dots, together with the entries of your own `Menu` with `icon="more"` |
| `Text` | a line of text: muted, subtle, danger, small, large, struck |
| `DateText` | a day, a time or a timestamp in the person's language: `value` is `YYYY-MM-DD`, `HH:MM`, an RFC 3339 timestamp or seconds since 1970; `show` is `date`, `time`, `datetime` or `relative`. In a `Table` cell, a list row or `facts` the same is the mark `{ kind: 'date', value, show }`. Never format a date by hand |
| `Icon` | a named icon with a label, in one of the signal colours |
| `Avatar` | a person or, with `square`, a thing; `colour` takes `#rrggbb`; `file` draws a picture of yours in place of the initials, `size` is `small` (20 px), `medium` (32) or `large` (64) |
| `StatusChip` | a status with its dot; `tinted` gives it a ground of its colour in place of the dot |
| `Tag` | a short label, with a dot or an icon; `filled` colours the whole chip in its `signal` |
| `ProgressBar` | how far something is, from 0 to 1 |
| `TextField` | a text input; with `onCommit` it saves on Enter or when left, and Escape takes the edit back. `variant="line"` is a line without a box, for the head of a letter: one under the other, `TextField` and `PeopleField` with it have a thin rule between them. `secret` hides what is typed, for a password or a key, with a button to look at it; the browser neither fills it nor offers to save it. Do not send it back in the data of your page, and keep it with `acloud::secrets` |
| `Select` | a choice out of options, each with an optional `signal` or mark; `search` to type, `compact` for a toolbar |
| `MultiSelectField` | several choices out of options, such as labels; with `onCreate` a field above them finds one, and a name that is not there yet is offered as a new one: make it, then give it back in `options` and in `values`. `compact` is one button as wide as its words, for a row of tools. With `open` your page opens it, such as from a menu or a `Hotkey`: `open={false}` draws nothing, `onClose` asks to close it. `autoFocus` puts the person into it when it appears. For several things at once, see [Labels of several things](#labels-of-several-things) |
| `DateField` | a day, as `YYYY-MM-DD` or empty. It is at least 144 pixels wide, 160 for a finger, so that its date is never cut. `autoFocus` puts the person into it when it appears |
| `TimeField` | a time of day, as `HH:MM` or empty; shown as the person's language does, or as `clock` says (`12`, `24`, `auto`, as in `Calendar`). Typed as `16:00`, `1600` or `4 pm`. `compact` keeps the label for screen readers, for a row that says it already |
| `MomentPicker` | when something shall happen: to send later, to come back, to be reminded. A button (with `icon`, or its words) opens the named moments of `choices`, each with its day and time beside it, and "Day and time" for any other. A choice is `{ label, at }` with a moment as `toISOString()` writes it, or `{ label, in: 20 }` for so many minutes after the press; what has passed is not shown. With `open` there is no button: your page opens it as a dialog, from a key or a menu, and `onClose` tells that it was closed. `onChoose` gets the moment, always one still to come, and closes it by itself. `clock` as in `TimeField` |
| `Properties` | rows of a thing, each with its label beside the value |
| `Property` | one row of `Properties`; a field inside it is edited in place; `to` makes the value a link, `copy` puts a button beside it that copies this text |
| `SearchField` | a field to search, with `onSubmit` for Enter; `wide` takes the whole line for long queries |
| `ToggleChip` | a filter that is on or off; `mark` shows a face, an icon or a tag in place of the words, which then name it, as for people to filter by |
| `Spacer` | pushes what follows to the end of a `Row` |
| `Menu` | a button with entries; an entry with `copy` copies the link to an address of the plugin; an item with `copy` puts that on the clipboard: a path of yours as the whole link, any other text as it is; `copy: { text }` never takes the words for an address and holds up to 100,000 characters. `signal` puts a dot of that colour before an entry, with `signalLabel` for its name where the entry does not say it, and `items` makes an entry open further ones, one level deep. An entry with `to` leads to an address, a path of yours or one outside (`https:`, `mailto:`, `tel:`): it is a link, so the middle button or Ctrl opens it in a new tab, and `onChoose` is not told. `keys` shows the key that does the same, written as for `Hotkey`, which listens for it; `onChoose` gets the `id` of the entry that was pressed. An entry with `file` (`accept`, `multiple`, both may be left out) opens the file chooser of the device instead: a.cloud uploads what was picked and shows how far it is, then `onFile({ id, files })` gets the uploads as `onChange` of a `FileField` does. Send their ids with `visit('post', path, { files: files.map((file) => file.id) })` |
| `Switch` | on or off, taking effect at once |
| `Empty` | says that there is nothing yet, with an icon, a line and buttons |
| `RichText` | formatted text to read, to edit and save, or to edit live; `autoFocus` opens it ready to type, `readOnly` with `onCheck` lets a reader tick checklist items and hands you the new text, `passages` and `onComment` let a reader comment on selected words; `variant="field"` with `onChange` is a field of a form, with its label above and a small toolbar, for a description or a note: keep the document you were told, as with every field. Its tools are one row: what finds no room is behind a button, and on a phone all of them are. `tools="below"` puts them under the text, and in a `DockWindow` at its foot, right over the last `Row`. `tools="marked"` with `variant="field"` is for something short, a comment or a message: one line that grows, tools only over marked text or after a press on "Aa", and with a `placeholder` its label is for screen readers only. People after "@" come through `onSearch` and `found`, as in every `RichText`. `contents="beside"` with `readOnly` lists the headings of a text that has at least three: beside it where there is room, with the one that is being read marked, else behind a closed "Contents" above it |
| `Toast` | a short confirmation, said each time it appears or its `message` changes; `action` puts a button beside it, such as Undo, told with `onAction`, and `second` a quieter one, such as Show, told with `onSecond`. Alt+T brings the keyboard to its buttons, also while a `SidePanel`, a `Dialog` or a `DockWindow` is open |
| `Notice` | something from outside that asks for an answer (a call, a reminder): a card at the top right above everything, read out, moving nothing. `title`, `text`, `avatar` (as the mark), `actions` (up to four: `id`, `label`, `icon`, `tone` `primary` or `danger`, `to` for an address that opens, as the way into a video call); `onAction` gets the `id`. With `onClose` it has a cross. It stays while you draw it, so stop drawing it once answered |
| `KeyHelp` | the window with all keys of the page and of a.cloud, the one that `?` opens: set `open` from an entry of a menu or a `Hotkey`, and to `false` in `onClose` |
| `CommandPicker` | a window to type a command and pick it |
| `Surface` | an area the plugin draws itself, see [Surfaces](#surfaces) |
| `Checkbox` | yes or no, or `checked="some"` when only a part of what it stands for has it: a press makes it `true`, the next one `false` |
| `Button` | a button; as wide as its words unless `stretch`; `variant="quiet"` for an action that must not stand out in a form, such as "Add a time zone"; `expanded` says of a button that shows and hides something below it whether that is shown |
| `Form` | fields that are sent together |
| `Dialog` | a window above the page; with `confirm` (`label`, `danger`, `disabled`) and `onConfirm` it has that button and Cancel at its foot. One without `confirm` has a button Close there. `cancel` is another word for that second button, such as "Keep it" beside "Cancel the event", or "Done" where everything is saved at once; it tells `onClose` as before |
| `FileField` | picking files, uploaded before they are sent; in a `Row` with a `Button`, an `IconButton` or a `Menu` it is a paper clip with its `label` as the tooltip, and the files stand below the row; in the last `Row` of a `DockWindow` they stand above the foot. It takes [pasted files](#pasted-files) too |
| `Image` | a file of the page shown as a picture |
| `FileLink` | a link that downloads a file of the page, or with `node` and `name` opens a file in Files; `variant="filled"` where it is what the window is for |
| `FilePicker` | the person picks one of their files or folders (`kind`); `write` asks to change it, the person decides; with `write="needed"` the person answers "Open and allow changes" or "Only read", and `onChoose` says `write` too; `accept` lists media types; `onChoose` says its `id` |
| `WhenVisible` | says when it comes into view |
| `Hotkey` | a key that does something: a letter (a capital one is Shift and the letter), a sign such as `?`, `#`, `!`, `*`, `[`, `]`, `+` or `_` on whatever keyboard layout, two keys like `g b`, `escape`, `enter`, or `mod+enter` and `mod+shift+enter` to send, which also work while typing and inside a `RichText` (which otherwise breaks the page on `mod+enter`), `mod+z` and `mod+shift+z` to undo and redo, which a text field keeps for itself, and `mod+p` to print. Two keys with one label share a row in the list behind `?`, and `group` puts keys under a heading there. Without `onPress` the key is only told in that list, for one that a `Surface` hears itself; it may then be any, such as `alt+n`, `mod+shift+x`, `f2` or `arrows` |
| `Popover` | a small panel at its button |
| `Comment` | what somebody wrote, with its answers, see [Comments](#comments) |
| `Attachments` | the files that belong to something, see [Attached files](#attached-files) |
| `Reactions` | what people answered with a sign, see [Reactions](#reactions) |
| `Access` | who may do what with a thing, see [Who has access](#who-has-access) |
| `SelectionBar` | what can be done with the chosen rows, see [Chosen rows](#chosen-rows) |
| `Board` | cards in columns and lanes: marks (one with `end: true` stands at the right end of the line, for the face of a person), a `signal` colour, work limits, a `+` or with `onQuickadd` an entry line per column, opening and moving |
| `Timeline` | a roadmap: rows that fold, bars with progress over weeks, months or quarters, today, releases and dependencies; bars are moved, resized and drawn, and rows reordered, by dragging or with the keys |
| `Graph` | a workflow: states as boxes and transitions as arrows, with pan and zoom; states are moved, linked and unlinked by dragging or with the keys |
| `ColourField` | a choice from the named colours |
| `Chart` | lines, bars, areas or single points over days or words, stacked, with a target and an average; `curve: 'step'` keeps a line or area level until the next value; `kind: 'ring'` draws the first series as the parts of a whole, one for each word of `x` (in the colour `x.signals` names for it), with the number (or the word of `x.notes`) and share beside it and `whole` (`label` and `text`) in the middle instead of the sum, and `onPress` gets the part as `at`; a legend that switches series, exact values on hover and with the keyboard |

A `to` is a path of your plugin, or `mailto:`, `tel:` or `https://`, which the shell opens itself (on `ListItem`, `Property`, `Button`, `IconButton` and marks, so in table cells too). A `Tag` or `StatusChip` element with such an address is drawn as text. Every other address stops the page.

A row that gets too narrow puts its marks on a second line under the title, and all
rows of the list keep the same height. With `oneLine` a row stays on one line and
the title is cut off instead. A mark with `hideOnNarrow` goes away while the list is
narrow, however wide the window is. A `chip`, `tag` or `avatar` with `signOnNarrow` keeps its
sign there, its icon, dot or face, and shows its name as the tip. The width of the list decides,
so all its rows do the same.

```tsx file=narrow.tsx
import { Button, definePlugin, IconButton, List, ListItem, Page, Row } from '@a-cloud/ui'

function Backlog() {
  return (
    <Page title="Backlog">
      <List label="Issues">
        <ListItem
          title="Order the ropes for the north quay"
          oneLine
          leading={[{ kind: 'icon', icon: 'bug', label: 'Bug' }]}
          trailing={[
            { kind: 'tag', label: 'ports', signal: 'blue', hideOnNarrow: true },
            { kind: 'text', text: 'HAR-4', tone: 'muted' },
          ]}
        />
      </List>
      <Row gap={2}>
        <IconButton icon="phone" label="Call the harbour master" to="tel:+43660000000" />
        <Button to="mailto:harbour@example.org">Write a mail</Button>
      </Row>
    </Page>
  )
}

definePlugin({ views: { Backlog } })
```

Lists, cards and tables take marks: small typed values such as
`{ kind: 'tag', label: 'ports', signal: 'blue' }`. The kinds are `text`,
`icon`, `avatar`, `chip`, `tag` and `progress`, at most 12 in one place.

A `dots` mark shows how long something has been resting: `{ kind: 'dots', count, label }`
draws one dot per unit, ten at most, and says `label` on hover and to screen readers.

```tsx file=marks.tsx
import { Avatar, definePlugin, List, ListItem, Page, ProgressBar, Row, Stack, StatusChip, Tag, Text } from '@a-cloud/ui'

function Release() {
  return (
    <Page title="Release">
      <Stack gap={3}>
        <Row gap={2}>
          <Avatar name="Harbour app" square colour="#4f5bd5" />
          <Text size="large">Harbour app</Text>
          <StatusChip label="Active" signal="amber" />
          <Tag label="ports" signal="blue" />
        </Row>
        <ProgressBar value={0.4} label="2 of 5 done" />
        <List>
          <ListItem
            title="Print the list of arrivals"
            leading={[{ kind: 'icon', icon: 'bookmark', label: 'Story', signal: 'green' }]}
            trailing={[{ kind: 'avatar', name: 'Pia Nord' }]}
          />
        </List>
      </Stack>
    </Page>
  )
}

definePlugin({ views: { Release } })
```

`AppHeader`, `SidePanel`, `NavSection` and `NavAction` stand directly in
`Page`. `settings` on `Page` is where the gear of the app leads.

### Pictures of files

A row shows the picture of a file of the person with a `preview` in its `leading`. `file` is the
id of the file and `version` its version, both as `files` gives them. With `tiles` a `List` draws
its rows as tiles, the picture large on top, as on a start page.

```tsx file=start.tsx
import { definePlugin, List, ListItem, Page } from '@a-cloud/ui'

type Recent = { file: string; version: string; name: string; seen: string }

function Start({ recent }: { recent: Recent[] }) {
  return (
    <Page title="Documents">
      <List label="Recent" tiles empty="Nothing opened yet">
        {recent.map(({ file, version, name, seen }) => (
          <ListItem key={file} title={name} to={`/edit/${file}`} leading={[{ kind: 'preview', file, version }]} trailing={[{ kind: 'place', file }, { kind: 'date', value: seen, show: 'relative' }]} />
        ))}
      </List>
    </Page>
  )
}

definePlugin({ views: { Start } })
```

a.cloud loads the picture itself, with the session of the person and once it comes into sight.
Your plugin never gets its bytes and does not hear whether there is one. Whoever may not see the
file, or when there is no picture, gets the icon of its type, taken from the ending of `name`, or of
the `title` without it. Give `name` when your title leaves the ending out. A tile draws title,
`description`, `leading`, `trailing`, `actions` as a menu, and its link or press; it is not dragged
or ticked.

`{ kind: 'place', file }` in `trailing` says where the file lies, as "Projects / 2026", in rows and on
tiles. a.cloud asks for it with the session of the person: your plugin does not learn the names of
the folders, nor that there is no answer. Whoever may not see the file sees nothing there.

Two more kinds stand large on a tile. `picture` names a picture of your package below
`surface/assets/`, for a template; it fills the tile from its top, with `whole` all of it shows.
`sign` is an icon with a colour, for a way to begin. `tiles="row"` draws one line that scrolls
sideways, `tiles` alone fills the width and goes on below. Arrow keys, Home and End walk through
both, and Tab leaves them.

A row with `pick` opens the file chooser of the device, and `onPick` gets what was uploaded.

```tsx file=begin.tsx
import { definePlugin, List, ListItem, Page, Section, useState, useVisit } from '@a-cloud/ui'

const TEMPLATES = [{ id: 'letter', name: 'Letter' }, { id: 'pitch', name: 'Pitch', whole: true }]

function Begin() {
  const visit = useVisit()
  const [all, setAll] = useState(false)
  const create = (template: string) => void visit('post', '/new', { template })
  return (
    <Page title="Documents">
      <Section title="New" actions={[{ id: 'all', label: all ? 'Fewer templates' : 'All templates' }]} onAction={() => setAll(!all)}>
        <List label="New" tiles={all ? true : 'row'}>
          <ListItem title="Blank" leading={[{ kind: 'sign', icon: 'document' }]} onPress={() => create('blank')} />
          <ListItem title="From this device" leading={[{ kind: 'sign', icon: 'upload', signal: 'blue' }]} pick={{ accept: '.docx' }} onPick={(files) => void visit('post', '/bring', {}, { files: files.map(({ id }) => id) })} />
          {TEMPLATES.map(({ id, name, whole }) => (
            <ListItem key={id} title={name} leading={[{ kind: 'picture', asset: `${id}.webp`, whole }]} onPress={() => create(id)} />
          ))}
        </List>
      </Section>
    </Page>
  )
}

definePlugin({ views: { Begin } })
```

### Chosen rows

`SelectionBar` stands over a list or table as long as rows are chosen, and stays in sight
while the page scrolls. It draws the cross, the number and, with `total` and `onAll`,
"Select all 1,200"; `count={0}` draws nothing. The actions are its children, the most
important first: `IconButton`, `Button` and `Menu`. What finds no room, as on a phone, moves
from the end into the menu with the three dots, together with the entries of your own
`Menu` with `icon="more"`, where rare actions and deleting belong. Anything else inside,
such as a `Popover`, always stays.

`resting` is what stands there while nothing is chosen: your filters, `Tabs`, a `Row` of chips.
Bar and filters keep one height, so the rows below do not move by a pixel and the next click
meets the row it was meant for. Where nothing stands in that place, give `resting={null}`: the
bar then lies over the top bar of a.cloud, on the desk and on a phone, until nothing is chosen.

`onHold` of a `ListItem` is a long press of a finger, with which people start choosing on a
phone; the row is not opened by it. In a list whose rows can be dragged a long press drags.
There is no such thing with a keyboard, so keep the box to tick or an entry of a menu.

```tsx file=chosen.tsx
import { AppHeader, definePlugin, IconButton, List, ListItem, Menu, Page, SearchField, SelectionBar, useState, useVisit } from '@a-cloud/ui'

type Letter = { id: string; subject: string }

function Letters({ rows, ids }: { rows: Letter[]; ids: string[] }) {
  const visit = useVisit()
  const [chosen, setChosen] = useState<string[]>([])
  const [words, setWords] = useState('')
  const act = (action: string) => void visit('post', '/letters', { action, ids: chosen })
  return (
    <Page title="Letters">
      <AppHeader title="Letters" />
      <SelectionBar
        count={chosen.length}
        total={ids.length}
        onAll={() => setChosen(ids)}
        onClear={() => setChosen([])}
        resting={<SearchField label="Find a letter" value={words} onChange={setWords} />}
      >
        <IconButton icon="archive" label="Archive" onPress={() => act('archive')} />
        <IconButton icon="star" label="Star" onPress={() => act('star')} />
        <Menu label="More" icon="more" items={[{ id: 'delete', label: 'Delete', icon: 'trash', danger: true }]} onChoose={act} />
      </SelectionBar>
      <List label="Letters" selectable selected={chosen} onSelect={setChosen}>
        {rows.map((row) => (
          <ListItem key={row.id} id={row.id} title={row.subject} onHold={() => setChosen([...chosen, row.id])} />
        ))}
      </List>
    </Page>
  )
}

definePlugin({ views: { Letters } })
```

### Cells that are chosen in place

A cell `{ value }` is chosen from the `choices` of its column, or from `choices` of its own when
it may take fewer. It looks like its choice: the `mark`, or the `signal` with the `label`. With
`marks` it looks as you say. A cell `{ day }` holds a day as `2027-01-09`, or `null`.

```tsx file=chosenInPlace.tsx
import { definePlugin, Page, Table, useVisit, type Mark } from '@a-cloud/ui'

const STATES: { value: string; label: string; mark: Mark }[] = [
  { value: 'open', label: 'Open', mark: { kind: 'chip', label: 'Open', signal: 'blue' } },
  { value: 'done', label: 'Done', mark: { kind: 'chip', label: 'Done', signal: 'green' } },
]

type Task = { id: string; title: string; state: string; due: string | null }

export function Tasks({ tasks }: { tasks: Task[] }) {
  const visit = useVisit()
  return (
    <Page title="Tasks">
      <Table
        label="Tasks"
        columns={[{ key: 'title', title: 'Task', grow: true }, { key: 'state', title: 'Status', choices: STATES }, { key: 'due', title: 'Due' }]}
        rows={tasks.map(({ id, title, state, due }) => ({ id, to: `/tasks/${id}`, cells: [title, { value: state }, { day: due }] }))}
        onEdit={({ row, column, text }) => void visit('post', `/tasks/${row}`, { [column]: text })}
      />
    </Page>
  )
}

definePlugin({ views: { Tasks } })
```

`onEdit` gets `{ row, column, text }` as from a cell that is typed into: `text` is the `value`,
or the day, or `''` when the day was taken away. The table shows the choice at once and what you
send after it. A press on such a cell never opens the row. From ten choices on the list has a
search. Without `onEdit` the cells are only read.


### Marks chosen in place

A row of a `List`, such as one of a backlog, changes its marks the same way: a mark in `trailing`
with a `key` instead of a `kind` is a button that opens what can be chosen, or a field. The `List`
names them in `choices` and holds what all rows offer, and its `onEdit` gets `{ item, key, text }`:
the `id` of the row, the key and the new value, an empty `text` for a day that was taken away.
Send the new value back.

```tsx file=backlog.tsx
import { definePlugin, List, ListItem, Page, useState } from '@a-cloud/ui'

const PEOPLE = [
  { value: '', label: 'Nobody' },
  { value: 'lea', label: 'Lea Berg', mark: { kind: 'avatar', name: 'Lea Berg' } },
  { value: 'pia', label: 'Pia Nord', mark: { kind: 'avatar', name: 'Pia Nord' } },
] as const

const FIRST = [
  { id: '1', title: 'Repair the crane', points: '3', due: '2026-07-01', who: 'lea' },
  { id: '2', title: 'Paint the pier', points: '', due: null, who: '' },
]

function Backlog() {
  const [issues, setIssues] = useState(FIRST)
  const change = ({ item, key, text }: { item: string; key: string; text: string }) => setIssues(issues.map((issue) => (issue.id === item ? { ...issue, [key]: key === 'due' && text === '' ? null : text } : issue)))
  return (
    <Page title="Backlog">
      <List
        id="backlog"
        label="Backlog"
        aligned
        choices={[{ key: 'points', title: 'Points' }, { key: 'due', title: 'Due' }, { key: 'who', title: 'Assignee', choices: [...PEOPLE] }]}
        onEdit={change}
      >
        {issues.map(({ id, title, points, due, who }) => (
          <ListItem key={id} id={id} title={title} oneLine to={`/issues/${id}`} trailing={[{ key: 'points', text: points, edit: true }, { key: 'due', day: due, hideOnNarrow: true }, { key: 'who', value: who }]} />
        ))}
      </List>
    </Page>
  )
}

definePlugin({ views: { Backlog } })
```

`marks` on such a mark says what is drawn while the value is as you sent it, and `choices` on it
replaces those of the `List` for this row. A press on it neither opens nor drags the row, and the
arrows lead to the same mark of the next one. Without `onEdit`, and in a list of `tiles`, it is only shown.
The title is typed in place with `onRename`, see below.

### Subtasks and titles typed in place

`onRename` gets the new title of a `ListItem`, never an empty one. A press on the title makes it a
field; Enter or leaving it keeps what was typed, Escape does not. A row that is opened with `to` or
`onPress` keeps its press: there F2 and Rename in its menu begin the typing. The row shows the new
title at once, so send it back.

`indent` puts a row one step in, below the one it belongs to, without a sign. With `onIndent` people
move it: Shift and the right arrow on the row move it in, Shift and the left arrow out, as in a
`Tree`, and its menu has both for a finger. `onIndent` gets `true` for in and `false` for out. Leave
it out for a row that cannot move, such as the first one.

```tsx file=subtasks.tsx
import { definePlugin, List, ListItem, Page, useState } from '@a-cloud/ui'

const FIRST = [
  { id: '1', title: 'Repair the crane', below: false },
  { id: '2', title: 'Order the rope', below: true },
]

function Subtasks() {
  const [tasks, setTasks] = useState(FIRST)
  const change = (id: string, next: object) => setTasks(tasks.map((task) => (task.id === id ? { ...task, ...next } : task)))
  return (
    <Page title="Tasks">
      <List label="Tasks">
        {tasks.map(({ id, title, below }, at) => (
          <ListItem key={id} id={id} title={title} indent={below} onRename={(words) => change(id, { title: words })} onIndent={at === 0 ? undefined : (into) => change(id, { below: into })} />
        ))}
      </List>
    </Page>
  )
}

definePlugin({ views: { Subtasks } })
```

### A row that is a file

A `ListItem` with `node`, the id from `FilePicker` as a text, is a file of Files. Its `title` is the
name, and the sign of its kind stands before it. With the `version` of the file a photo or a film
shows a small picture instead. A press opens the file, unless you take `onPress`. Its menu has
"Open in Files", and "Remove" with `onRemove`; nobody is asked, so offer Undo. This is for rows, not
for a list of `tiles`.

```tsx file=rowfiles.tsx
import { definePlugin, List, ListItem, Page, useAct } from '@a-cloud/ui'

type File = { node: string; name: string; version: string }

function Files({ files }: { files: File[] }) {
  const act = useAct()
  return (
    <Page title="Berth plan">
      <List label="Files">
        {files.map(({ node, name, version }) => (
          <ListItem key={node} title={name} node={node} version={version} onRemove={() => void act.run('delete', `/files/${node}`)} />
        ))}
      </List>
    </Page>
  )
}

definePlugin({ views: { Files } })
```

### Comments

`Comment` is what somebody wrote: the `author`, `at` as for `DateText`, `edited`, and as its
children the text and what belongs to it, such as `Reactions` or `Attachments`. Answers are
`Comment`s inside it. They stand below it and one step to the right; an answer to an answer
goes no further, so there is room for it on a phone.

- **`avatar`** is the picture of the author as for `Avatar`; without it the initials stand there.
- **`marks`** stand behind the time, such as a `Tag` that says who may read it.
- **`quote`** is the passage it is about, `current` the one a link led to.
- **`actions`** are those of a list row, told with `onAction`. They show under the pointer and with
  the keyboard; one that is `pressed` stays, and on a phone several fold into a menu.

To write one use `<RichText variant="field" tools="marked">`: one line until somebody writes.

```tsx file=comments.tsx
import { Button, Comment, definePlugin, Page, RichText, Stack, useAct, useState, type Doc } from '@a-cloud/ui'

type Remark = { id: string; author: string; at: string; edited: boolean; mine: boolean; text: Doc; answers: Remark[] }

function One({ remark, onDelete }: { remark: Remark; onDelete: (id: string) => void }) {
  return (
    <Comment author={remark.author} at={remark.at} edited={remark.edited} actions={remark.mine ? [{ id: 'delete', icon: 'trash', label: 'Delete', danger: true }] : []} onAction={() => onDelete(remark.id)}>
      <RichText readOnly label="Comment" value={remark.text} />
      {remark.answers.map((answer) => (
        <One key={answer.id} remark={answer} onDelete={onDelete} />
      ))}
    </Comment>
  )
}

function Remarks({ remarks }: { remarks: Remark[] }) {
  const act = useAct()
  const [text, setText] = useState<Doc | null>(null)
  return (
    <Page title="Comments">
      <Stack gap={4}>
        {remarks.map((remark) => (
          <One key={remark.id} remark={remark} onDelete={(id) => void act.run('delete', `/comments/${id}`)} />
        ))}
      </Stack>
      <RichText variant="field" tools="marked" label="Your comment" placeholder="Write a comment" value={text} onChange={setText} />
      <Button variant="filled" disabled={text === null} onPress={() => void act.run('post', '/comments', { text })}>Send</Button>
    </Page>
  )
}

definePlugin({ views: { Remarks } })
```

### Attached files

`Attachments` shows the files that belong to a message, a page or a task: tiles, or with
`as="rows"` lines. Each has its `name`, and `size`, `type` and a short `note` where you have
them; without a `picture` it stands there with the sign of its kind.

- **`picture`** is a file of the page, as for `Image`. It is the small picture and opens large
  on a press, with the other pictures one key further. While the page does not have the file yet
  the sign of a picture stands there; `onOpen` is told of the press, so fetch it then, and it
  appears in the open window.
- **`file`** is the file of the page to download. With it the menu of the file has Download, and
  a press on one that is no picture downloads it, unless you take `onOpen`.
- **`node`** is the id of a file of Files instead, with its `version` for the small picture. A press
  opens it there, and its menu has "Open in Files".
- **`onOpen`** says the `id` of every pressed file, also of a picture. Open a window of your own
  only for those without a `picture`.
- **`open`** is the `id` of a file whose picture is open large, for one that is named somewhere else
  on the page. Clear it in `onClose`, or the same one will not open again. The person can go on
  to the next picture there and `onOpen` says which. A file without a `picture` does not open.
- **`onRemove`** says which one to take away. Nobody is asked; ask with a `Dialog` where it is
  gone for good, or offer Undo in a `Toast`.
- **`menu`** are entries for every file, as in `Menu`, and `onChoose` says `{ id, file }`.

The first 200 files are shown. With no files nothing is drawn.

```tsx file=attached.tsx
import { Attachments, definePlugin, Page, Text, useAct } from '@a-cloud/ui'

type File = { id: string; name: string; size: number; picture?: string }

function Letter({ files, may }: { files: File[]; may: boolean }) {
  const act = useAct()
  return (
    <Page title="Berth plan">
      <Text>The plan for April is attached.</Text>
      <Attachments
        label="Attached files"
        files={files.map((file) => ({ ...file, file: file.id }))}
        menu={[{ id: 'keep', label: 'Save to Files', icon: 'folder' }]}
        onChoose={({ file }) => void act.run('post', `/files/${file}/keep`)}
        onRemove={may ? (id) => void act.run('delete', `/files/${id}`) : undefined}
      />
    </Page>
  )
}

definePlugin({ views: { Letter } })
```

### Reactions

`Reactions` shows what people answered with a sign, each with its number, and a button that
opens the emoji picker of a.cloud with its search. `onReact` says `{ sign, given }`: whether
this person now gives that sign or takes it back. The number changes with your new `given`.
`people` are names for the tooltip. Without `onReact` it is only to read. Any sign may come,
so let your app take any short text and not only a few of its own.

```tsx file=reactions.tsx
import { definePlugin, Page, Reactions, Stack, Text, useAct } from '@a-cloud/ui'

type Given = { sign: string; count: number; mine: boolean; people: string[] }

function Notice({ given, may }: { given: Given[]; may: boolean }) {
  const act = useAct()
  return (
    <Page title="Notice">
      <Stack>
        <Text>The north quay is closed until Friday.</Text>
        <Reactions given={given} onReact={may ? (reaction) => void act.run('put', '/reaction', reaction) : undefined} />
      </Stack>
    </Page>
  )
}

definePlugin({ views: { Notice } })
```

In a surface the same picker is `await surface.emoji({ at: event })`; it answers the sign or `null`.

### Who has access

`Access` is the list Files shares with, to stand in a `Dialog` or on a page: a field that
finds people and groups, then everybody who has access, with their role and the way to take
it away. `onSearch` and `found` work as those of `PeopleField`, so `useFound` fits; whoever is
in the list already is not offered. `onAdd` says `{ id, role }`, `onRole` the same for a
change, `onRemove` the id. A change shows when your new `entries` arrive, never before.

Without `roles` there is only in or out. An entry without a `role` can be removed but not
changed. `owner` stands first and stays. `label` is the heading in place of "People with
access", for a page with more than one such list, and `empty` says who has access while
nobody is named. `autoFocus` puts the keyboard into the field, and `first` is the role a new
person starts with, so that the roles can stand from least to most; without it that is the
first of them. The first 200 entries are shown and the number of the others below them, so put
first whom people look for; with `total` you say the number yourself and need not send them all.
Somebody not among those shown can be found and added again, and your app then changes the role.
A person takes `title`, `description` and `file` as in `PeopleField`,
and `group: true` when it is several.

```tsx file=access.tsx
import { Access, Callout, definePlugin, Dialog, Page, useAct, useCall, useFound, useState } from '@a-cloud/ui'

type Who = { id: string; title: string; group?: boolean }
type Entry = Who & { role: string }

const ROLES = [
  { value: 'read', label: 'Can read' },
  { value: 'write', label: 'Can change' },
]

function Harbour({ owner, entries }: { owner: Who; entries: Entry[] }) {
  const call = useCall()
  const act = useAct()
  const [isOpen, setOpen] = useState(true)
  const { found, onSearch } = useFound(async (query: string) => {
    const { data } = await call('get', `/people?q=${encodeURIComponent(query)}`)
    return { query, people: (data as Who[] | undefined) ?? [] }
  })
  return (
    <Page title="Harbour">
      <Dialog title="Share the harbour" open={isOpen} onClose={() => setOpen(false)}>
        {act.message ? <Callout tone="danger">{act.message}</Callout> : null}
        <Access
          roles={ROLES}
          owner={owner}
          entries={entries}
          found={found}
          disabled={act.busy}
          onSearch={onSearch}
          onAdd={({ id, role }) => void act.run('post', '/access', { id, role })}
          onRole={({ id, role }) => void act.run('put', '/access', { id, role })}
          onRemove={(id) => void act.run('delete', '/access', { id })}
        />
      </Dialog>
    </Page>
  )
}

definePlugin({ views: { Harbour } })
```

### Stay on the page

A link in the side bar opens its page anew: state is gone, and a `Surface`
starts again. Give the entry an `onPress` to stay where you are. `useVisit`
to an address of the same view brings its new data and keeps everything else.
With `to` as well the entry can still be opened in a new tab. `onSettings`
does the same for the gear, to open a `Dialog` over the page.

```tsx file=stay.tsx
import { definePlugin, Dialog, NavItem, NavSection, Page, Surface, Text, useState, useVisit } from '@a-cloud/ui'

function Year({ year }: { year: number }) {
  const visit = useVisit()
  const [tides, setTides] = useState(true)
  const [asking, setAsking] = useState(false)
  return (
    <Page title="Tides" fill settings="/settings" onSettings={() => setAsking(true)}>
      <NavSection title="Years">
        <NavItem label="2027" icon="calendar" to="/2027" active={year === 2027} onPress={() => void visit('get', '/2027')} />
      </NavSection>
      <NavSection title="Shown">
        <NavItem label="Tides" colour="#4f5bd5" pressed={tides} onPress={() => setTides(!tides)} />
      </NavSection>
      <Surface name="year" label="Year" height="fill" data={{ year, tides }} />
      <Dialog title="Settings" open={asking} onClose={() => setAsking(false)}>
        <Text>Times are those of the harbour.</Text>
      </Dialog>
    </Page>
  )
}

definePlugin({ views: { Year } })
```

### The way back on a phone

A page that draws its own list, for example in a `Surface`, gives the header of
what is open a way back. Leave the `onBack` out while the list itself is shown.

```tsx file=wayback.tsx
import { AppHeader, definePlugin, IconButton, Page, Surface, useNarrow, useVisit } from '@a-cloud/ui'

function Talk({ name = null }: { name?: string | null }) {
  const visit = useVisit()
  const narrow = useNarrow()
  return (
    <Page title={name ?? 'Chats'} fill>
      {narrow && name !== null ? (
        <AppHeader title={name} back="Chats" onBack={() => void visit('get', '/')}>
          <IconButton icon="phone" label="Call" onPress={() => void visit('post', '/calls', { name })} />
        </AppHeader>
      ) : null}
      <Surface name="talk" label="Talk" height="fill" data={{ name, narrow }} />
    </Page>
  )
}

definePlugin({ views: { Talk } })
```

### Side bar, header and side panel

```tsx file=shell.tsx
import { AppHeader, definePlugin, IconButton, NavAction, NavItem, NavSection, Page, SidePanel, Tabs, Text, useState } from '@a-cloud/ui'

function Project() {
  const [starred, setStarred] = useState(false)
  const [open, setOpen] = useState(true)
  return (
    <Page title="Harbour app" settings="/settings">
      <NavAction label="Create issue" icon="plus" onPress={() => setOpen(true)} />
      <NavSection title="Projects">
        <NavItem label="Harbour app" to="/har" colour="#4f5bd5" active />
      </NavSection>
      <AppHeader title="Harbour app" colour="#4f5bd5">
        <IconButton icon="star" label="Star" pressed={starred} onPress={() => setStarred(!starred)} />
        <Tabs label="Harbour app" active="board" items={[{ id: 'board', label: 'Board', to: '/har/board' }]} />
      </AppHeader>
      {open ? (
        <SidePanel label="HAR-4" onClose={() => setOpen(false)}>
          <Text>Print the list of arrivals</Text>
        </SidePanel>
      ) : null}
    </Page>
  )
}

definePlugin({ views: { Project } })
```

### Signs for kinds of files

Files are drawn as in Files: `icon` takes `document`, `spreadsheet`, `presentation` and
`pdf`, in a list (`{ kind: 'icon', icon: 'spreadsheet', label: 'Spreadsheet' }`), a menu
and a `NavItem`.

### A board of cards

A `Board` is data. A card says its marks above (`leading`, `trailing`) and
below (`marks`) its title; a move says the column, the lane and the place.

```tsx file=sprint.tsx
import { Board, definePlugin, Page, useState } from '@a-cloud/ui'

function Sprint() {
  const [selected, setSelected] = useState('')
  const [cards, setCards] = useState([
    {
      id: 'HAR-4',
      column: 'todo',
      lane: 'pia',
      title: 'Print the list of arrivals',
      leading: [{ kind: 'text' as const, text: 'HAR-4', tone: 'muted' as const }],
      marks: [{ kind: 'tag' as const, label: 'ports', signal: 'blue' as const }],
    },
  ])
  return (
    <Page title="Sprint">
      <Board
        label="Sprint"
        selected={selected}
        columns={[
          { id: 'todo', title: 'To Do', signal: 'gray', add: 'Add to To Do' },
          { id: 'doing', title: 'In Progress', signal: 'amber', limit: 2 },
        ]}
        lanes={[{ id: 'pia', title: 'Pia Nord', marks: [{ kind: 'avatar', name: 'Pia Nord' }] }]}
        cards={cards}
        onOpen={setSelected}
        onAdd={(column) => setSelected(column)}
        onMove={(move) => setCards(cards.map((card) => (card.id === move.card ? { ...card, column: move.column, lane: move.lane ?? card.lane } : card)))}
      />
    </Page>
  )
}

definePlugin({ views: { Sprint } })
```

### Charts

A `Chart` is numbers. `x` holds the days or words, each series has one number
per entry, and `null` leaves a gap. `target` is a second line to reach, such as
the ideal of a burndown; `average` is a level line; `notes` in `x` name single
points. `kind: 'points'` draws a control chart, `stacked` puts bars or areas on
top of each other. A series without a `signal` gets one that stays apart for
people who see colours differently. `onPress` says which bar or point was
chosen, as `series` and `at`, the place in `x`.

```tsx file=burndown.tsx
import { Chart, definePlugin, Page, Section } from '@a-cloud/ui'

function Report() {
  return (
    <Page title="Sprint report">
      <Section title="Burndown">
        <Chart
          label="Burndown of sprint 4"
          kind="line"
          x={{ kind: 'days', label: 'Day', values: ['2026-03-02', '2026-03-03', '2026-03-04'] }}
          series={[{ id: 'left', label: 'Story points left', signal: 'blue', values: [21, 13, null] }]}
          target={{ label: 'Ideal', values: [21, 10.5, 0] }}
          empty="The sprint has not started"
        />
      </Section>
    </Page>
  )
}

definePlugin({ views: { Report } })
```

### A timeline

A `Timeline` is rows. A row with `parent` stands under it and folds with it.
Days are `YYYY-MM-DD`; a row without them can be given a bar by drawing one.
`onMove` says the new days, `onOpen` the row, `onLink` that one row has to come
before another, `onUnlink` that it no longer has to. `onReorder` says that the
row `id` now stands under `parent` (`null` for the top) before the row `before`
(`null` for the end). With `onScale` the timeline has a switch for weeks, months
and quarters; give the chosen one back as `scale`. Without one of these the person
cannot do that.

```tsx file=roadmap.tsx
import { ColourField, definePlugin, Page, Section, Timeline, useState, type Signal } from '@a-cloud/ui'

function Roadmap() {
  const [colour, setColour] = useState<Signal>('violet')
  const [rows, setRows] = useState([
    { id: 'HAR-1', title: 'Harbour app', start: '2026-03-02', end: '2026-04-10', signal: colour, progress: 0.4 },
    { id: 'HAR-4', parent: 'HAR-1', title: 'Print the list of arrivals', start: '2026-03-09', end: '2026-03-20' },
    { id: 'HAR-7', parent: 'HAR-1', title: 'Berth plan' },
  ])
  return (
    <Page title="Roadmap">
      <Section title="Plan" actions={[{ id: 'add', label: 'Add epic' }]} onAction={() => setRows(rows)}>
        <Timeline
          label="Roadmap"
          column="Issue"
          scale="month"
          rows={rows}
          links={[{ source: 'HAR-4', target: 'HAR-7' }]}
          markers={[{ date: '2026-04-01', label: '1.0' }]}
          onMove={({ id, start, end }) => setRows(rows.map((row) => (row.id === id ? { ...row, start, end } : row)))}
        />
      </Section>
      <ColourField label="Colour" value={colour} options={[{ value: 'violet', label: 'Violet' }, { value: 'teal', label: 'Teal' }]} onChange={setColour} />
    </Page>
  )
}

definePlugin({ views: { Roadmap } })
```

### A graph

A `Graph` is `nodes` and `edges` from `source` to `target`. A node without `x`
and `y` is placed by a.cloud. `onMove` says a new place, `onConnect` and
`onDisconnect` a transition to make or remove, `onOpen` a node and `onAdd` where a
new one was asked for. Without any of them the graph is only read.

```tsx file=workflow.tsx
import { definePlugin, Graph, Page, useState } from '@a-cloud/ui'

function Workflow() {
  const [nodes, setNodes] = useState([
    { id: 'todo', label: 'To do', signal: 'gray' as const, x: 0, y: 0 },
    { id: 'doing', label: 'In progress', signal: 'blue' as const, x: 240, y: 0 },
  ])
  const [edges, setEdges] = useState([{ source: 'todo', target: 'doing', label: 'Start' }])
  return (
    <Page title="Workflow">
      <Graph
        label="Workflow of the issues"
        nodes={nodes}
        edges={edges}
        onMove={({ id, x, y }) => setNodes(nodes.map((node) => (node.id === id ? { ...node, x, y } : node)))}
        onConnect={({ from, to }) => setEdges([...edges, { source: from, target: to, label: 'Move' }])}
        onDisconnect={({ from, to }) => setEdges(edges.filter((edge) => edge.source !== from || edge.target !== to))}
      />
    </Page>
  )
}

definePlugin({ views: { Workflow } })
```

### Properties and toolbars

A field inside a `Property` shows as plain text until it is clicked. A toolbar
is one `Row`.

```tsx file=details.tsx
import { DateField, definePlugin, MultiSelectField, Page, Properties, Property, Row, SearchField, Select, Spacer, TextField, ToggleChip, useState } from '@a-cloud/ui'

function Details() {
  const [query, setQuery] = useState('')
  const [mine, setMine] = useState(false)
  const [status, setStatus] = useState('todo')
  const [labels, setLabels] = useState(['ports'])
  const [due, setDue] = useState('')
  const [points, setPoints] = useState('3')
  return (
    <Page title="HAR-4">
      <Row gap={2}>
        <SearchField label="Filter issues" value={query} onChange={setQuery} />
        <ToggleChip label="My issues" pressed={mine} onChange={setMine} />
        <Spacer />
        <Select label="Grouping" compact value="none" options={[{ value: 'none', label: 'No grouping' }]} />
      </Row>
      <Properties>
        <Property label="Status">
          <Select label="Status" search value={status} onChange={setStatus} options={[{ value: 'todo', label: 'To Do', signal: 'gray' }]} />
        </Property>
        <Property label="Labels">
          <MultiSelectField label="Labels" values={labels} onChange={setLabels} options={[{ value: 'ports', label: 'ports' }]} />
        </Property>
        <Property label="Due">
          <DateField label="Due" value={due} onChange={setDue} />
        </Property>
        <Property label="Points">
          <TextField label="Points" value={points} onCommit={setPoints} />
        </Property>
      </Properties>
    </Page>
  )
}

definePlugin({ views: { Details } })
```

### Bring a place into sight

`usePlace` holds a place of the page. Give it to a `Section`, `Stack`, `ListItem` or `Comment` as
`place`; `show()` scrolls it into sight, also when the same press has only just put it there. Use it
after a press of the person, such as the newest answer or the first field that is missing, and leave the
page alone otherwise. It needs level 138; before it nothing moves. In a test, `page.shown` holds the `id` of
each element that was shown.

```tsx file=place.tsx
import { Button, definePlugin, Page, Section, Text, usePlace, useState } from '@a-cloud/ui'

function Voyage() {
  const crew = usePlace()
  const [open, setOpen] = useState(false)
  const look = () => {
    setOpen(true)
    crew.show()
  }
  return (
    <Page title="Voyage">
      <Button onPress={look}>Crew</Button>
      <Section title="Cargo"><Text>Forty crates of tea</Text></Section>
      {open ? <Section title="Crew" place={crew}><Text>Mira and Pia</Text></Section> : null}
    </Page>
  )
}

definePlugin({ views: { Voyage } })
```

### Labels of several things

When several letters are chosen, some labels belong to all of them (`values`) and some only to a part
(`some`, shown with a dash). `onTurn` tells each press by itself, so you change only what was pressed. A press on one of
`some` turns it on for all.

```tsx file=several.tsx
import { definePlugin, Hotkey, MultiSelectField, Page, useAct, useState } from '@a-cloud/ui'

type Letter = { id: string; labels: string[] }

function Labels({ chosen = [], labels = [] }: { chosen?: Letter[]; labels?: string[] }) {
  const { run } = useAct()
  const [open, setOpen] = useState(false)
  const holders = (label: string) => chosen.filter((letter) => letter.labels.includes(label)).length
  return (
    <Page title="Letters">
      <Hotkey keys="l" label="Label" onPress={() => setOpen(true)} />
      <MultiSelectField
        label="Labels"
        open={open}
        onClose={() => setOpen(false)}
        values={labels.filter((label) => holders(label) === chosen.length)}
        some={labels.filter((label) => holders(label) > 0 && holders(label) < chosen.length)}
        options={labels.map((label) => ({ value: label, label }))}
        onTurn={({ value, on }) => void run('post', '/labels', { ids: chosen.map((letter) => letter.id), label: value, on })}
      />
    </Page>
  )
}

definePlugin({ views: { Labels } })
```

### Choose a file

The person picks the file, so the plugin learns of no other one.

```tsx file=attach.tsx
import { Button, definePlugin, FileLink, FilePicker, Page, useState } from '@a-cloud/ui'

function Attachments() {
  const [picking, setPicking] = useState(false)
  const [file, setFile] = useState(0)
  return (
    <Page title="Attachments">
      <Button onPress={() => setPicking(true)}>Attach a file</Button>
      <FilePicker label="Attach a file" open={picking} onClose={() => setPicking(false)} onChoose={({ id }) => setFile(id)} />
      {file > 0 ? <FileLink label="Open" node={file} name="manifest.pdf" /> : null}
    </Page>
  )
}

definePlugin({ views: { Attachments } })
```

### Buttons in rows, menus and messages

Rows of a `List` carry their own buttons as `actions`, and `onAction` says
which one. `autoFocus` puts the cursor into a `TextField` or `SearchField`, and
`hint` explains a `TextField`.

```tsx file=actions.tsx
import { Button, definePlugin, Empty, List, ListItem, Menu, Page, Switch, TextField, Toast, useState } from '@a-cloud/ui'

function Releases() {
  const [starred, setStarred] = useState(false)
  const [archived, setArchived] = useState(false)
  const [name, setName] = useState('')
  const [done, setDone] = useState('')
  return (
    <Page title="Releases">
      {done === '' ? null : <Toast message={done} />}
      <Menu label="More" icon="more" onChoose={setDone} items={[{ id: 'copy', label: 'Copy link', icon: 'link', copy: '/releases' }, { id: 'delete', label: 'Delete', icon: 'trash', danger: true, separator: true }]} />
      <Switch label="Show archived" checked={archived} onChange={setArchived} />
      <TextField label="Name" value={name} onChange={setName} hint="Shown to everyone" autoFocus />
      <List>
        <ListItem title="1.0" actions={[{ id: 'star', icon: 'star', label: 'Star', pressed: starred }]} onAction={() => setStarred(!starred)} />
      </List>
      <Empty icon="rocket" title="No sprint" body="Plan one to see it here.">
        <Button onPress={() => setDone('Sprint created')}>Create sprint</Button>
      </Empty>
    </Page>
  )
}

definePlugin({ views: { Releases } })
```

### Keys and commands

Keys work while the person is not typing. `enter` leaves a focused button or
link alone, and `escape` closes an open window before it reaches you.

```tsx file=commands.tsx
import { CommandPicker, definePlugin, Dialog, Hotkey, Page, useState } from '@a-cloud/ui'

function Commands() {
  const [open, setOpen] = useState(false)
  const [confirming, setConfirming] = useState(false)
  return (
    <Page title="Commands">
      <Hotkey keys="." label="Commands" onPress={() => setOpen(true)} />
      <Hotkey keys="escape" label="Close" onPress={() => setOpen(false)} />
      <CommandPicker label="Commands" open={open} onClose={() => setOpen(false)} onChoose={() => setConfirming(true)} options={[{ id: 'delete', label: 'Delete the sprint' }]} />
      <Hotkey keys="mod+shift+x" label="Strike through" group="Writing" />
      <Dialog title="Delete the sprint?" open={confirming} confirm={{ label: 'Delete', danger: true }} onConfirm={() => setConfirming(false)} onClose={() => setConfirming(false)} />
    </Page>
  )
}

definePlugin({ views: { Commands } })
```

### Rich text

A `RichText` holds a document as data. With `onSave` the person clicks to edit
and saves with a button; `/` offers blocks, and `@` and `#` ask with
`onSearch`, which you answer in `found`. With `onChange` it is edited live and
`onUpload` says which pictures were added, chosen or [pasted](#pasted-files). With neither it
is only read.

### Pasted files

`FileField`, `DropArea` and a `RichText` with `onUpload` take files from the clipboard, such as a
picture of the screen. There is nothing to do for it. One paste goes to one of them: the one the
person is in, else a `FileField` of the same `Form`, else the `DropArea`, else the first
`FileField`. In a `Dialog` or a window only what is in it takes something, never the page behind.
Words that are pasted into a field stay words.

### Write together

For several people typing at once, add `session={{ kind, id }}`, a live room of
your plugin. `value` then only fills a room that is still empty, and `onChange`
fires from the page of exactly one person, whom the host picks, so the text is
saved once. Somebody who types and leaves within a second loses nothing: the
words are in the room, and if your page was gone before it heard of them, the
next person who opens the text and may write brings one `onChange`. For that the
host compares `value` with the room, so give the text you kept last, not an
older or published one.

A document holds 230 KiB of its JSON, about 170,000 characters in paragraphs of
usual length. The editor says so shortly before, and refuses what would go
beyond it. A longer text that a room already holds still opens, says how much is
too much and is saved once it is short enough; until then `onChange` stays silent and `flush`
answers `stored: false`. In your plugin compare with
`acloud::pages::DOCUMENT_BYTES` and not with a number of your own.

`useEditor` saves the text now, for a button such as "Publish". `flush` answers
when everything typed is stored, with the text to use. `stored` is `false`
without a connection, and on an a.cloud before level 87.

```tsx file=together.tsx
import { Button, Callout, definePlugin, Page, RichText, useEditor, useState, useVisit, type Doc } from '@a-cloud/ui'
import { post } from './generated.ts'

function Draft({ id = 0, text = null }: { id?: number; text?: Doc | null }) {
  const visit = useVisit()
  const editor = useEditor()
  const [failed, setFailed] = useState(false)
  const publish = async () => {
    const { stored, value } = await editor.flush()
    if (stored) await visit('post', post(`/drafts/${id}/publish`), { text: value })
    setFailed(!stored)
  }
  return (
    <Page title="Draft">
      <RichText
        editor={editor}
        label="Text"
        value={text}
        session={{ kind: 'draft', id: String(id) }}
        onChange={(next) => void visit('post', post(`/drafts/${id}`), { text: next })}
      />
      <Button variant="filled" onPress={() => void publish()}>Publish</Button>
      {failed ? <Callout tone="danger" title="Not published. Check your connection." /> : null}
    </Page>
  )
}

definePlugin({ views: { Draft } })
```

In a test, `openPage({ view: 'Draft', saves: () => false })` answers as without a connection.

### Links, comments and blocks in a text

With `pages`, typing `[[` searches your pages: `onPagesearch` gives the words,
and you answer in `pages` as `{ query, hits: [{ title, to }] }`, where `to` is
the page's path, such as `/pages/3`. The link opens in the same tab, and `/pages/3#who-lies-where` goes to the
heading "Who lies where".

A reader can comment on selected words. `onComment` says the `quote` and the
`block` it stands in; keep both with your comment and hand them back in
`passages`, and the words stay marked. A press on them calls `onPassage` with
the `id`; set `active` on the one whose thread is open.

Blocks of your own stand in the slash menu of a text that is edited live, under
their `label`. The text keeps only the `key`; what a block shows comes from
`blocks` each time: a `title`, `links` into your plugin, or a `doc` that is
included for reading. Put what a block is about into its key
(`include:42`), and set `offered={false}` to draw one that a text already has
without offering it again. A key without an entry shows as the key itself.

```tsx file=blocks.tsx
import { definePlugin, Page, RichText, useState, type Doc } from '@a-cloud/ui'

function Blocks() {
  const [value, setValue] = useState<Doc | null>(null)
  return (
    <Page title="Handbook">
      <RichText
        label="Text"
        value={value}
        onChange={setValue}
        blocks={[{ key: 'children', label: 'List of child pages', links: [{ title: 'Winter', to: '/pages/2' }], empty: 'No pages below this one' }]}
      />
    </Page>
  )
}

definePlugin({ views: { Blocks } })
```

```tsx file=passages.tsx
import { definePlugin, Page, RichText, SidePanel, Text, useState, type Doc } from '@a-cloud/ui'

const text: Doc = { type: 'doc', content: [{ type: 'paragraph', content: [{ type: 'text', text: 'Boats stay at pier B until April.' }] }] }

function Passages() {
  const [threads, setThreads] = useState<{ id: number; quote: string; block: string | null }[]>([])
  const [open, setOpen] = useState<number | null>(null)
  return (
    <Page title="Berth plan">
      <RichText
        label="Text"
        value={text}
        readOnly
        passages={threads.map(({ id, quote, block }) => ({ id, quote, block: block ?? undefined, active: id === open }))}
        onComment={({ quote, block }) => {
          const id = threads.length + 1
          setThreads([...threads, { id, quote, block }])
          setOpen(id)
        }}
        onPassage={setOpen}
      />
      {open === null ? null : (
        <SidePanel label="Comments" onClose={() => setOpen(null)}>
          <Text>{threads.find((thread) => thread.id === open)?.quote ?? ''}</Text>
        </SidePanel>
      )}
    </Page>
  )
}

definePlugin({ views: { Passages } })
```

### Pictures in a text

In your code a text with pictures is a `FormattedText`. It keeps the new
pictures, lets go of the ones that left the text and shows them again:

- A blob is shown with `page.file(key, &blob, presentation)`, or, when you only
  noted its id, with `page.kept_file(key, &id, presentation)`. Keep it first with
  `blobs::keep`: the browser asks for it later and gets 404 otherwise.
  `page.drive_file(key, entry_id, presentation)` does the same with a Drive file the person
  chose for your plugin, in its newest version.
- Send the text and, as `files`, the ids `onUpload` gave you.
- In the handler, `note.text = Json(note.text.edited(input.text)?)`.
- In the view, a field `text: note.text.shown()` of the type
  `acloud::pages::Shown`.
- In the page, `<RichText label="Text" {...view.text} />`.

Before you delete a note, `note.text.edited(Value::Null)` lets go of its pictures.

```tsx file=writing.tsx
import { definePlugin, Page, RichText, useState, type Doc } from '@a-cloud/ui'

function Writing() {
  const [description, setDescription] = useState<Doc | null>(null)
  const [found, setFound] = useState({ kind: 'mention' as 'mention' | 'issue', query: '', hits: [{ id: 1, label: 'Pia Nord (@pia)', text: '@pia' }] })
  return (
    <Page title="Writing">
      <RichText label="Description" value={description} found={found} onSave={setDescription} onSearch={({ kind, query }) => setFound({ ...found, kind, query })} />
    </Page>
  )
}

definePlugin({ views: { Writing } })
```

## Surfaces

An editor, a canvas, a viewer or a map draws itself. Write a script in
`surface/` and show it with `Surface` under the name of its file:

```tsx file=surface.tsx
import { definePlugin, Page, Surface, Text, useState, useSurface } from '@a-cloud/ui'

function Sketch() {
  const canvas = useSurface()
  const [dots, setDots] = useState(0)
  return (
    <Page title="Sketch">
      <Text>{dots} dots</Text>
      <Surface name="canvas" label="Canvas" surface={canvas} data={{ size: 12 }} onMessage={({ type, data }) => type === 'dots' && setDots(Number(data))} />
    </Page>
  )
}

definePlugin({ views: { Sketch } })
```

```ts file=surface/canvas.ts
import type { SurfaceArea } from '@a-cloud/ui/surface'

const dot = (x: number, y: number, size: number): HTMLElement => {
  const made = document.createElement('i')
  made.style.cssText = `position:fixed;left:${x - size / 2}px;top:${y - size / 2}px;width:${size}px;height:${size}px;border-radius:50%;background:var(--primary)`
  return made
}

export default function draw(surface: SurfaceArea<{ size: number }>): void {
  let dots = 0
  addEventListener('pointerdown', (event) => {
    document.body.append(dot(event.clientX, event.clientY, surface.data.size))
    dots += 1
    surface.send('dots', dots)
  })
}
```

That is all. `acloud-plugin build` bundles every script directly inside
`surface/`, puts it into the package and asks for the right to draw;
`acloud-plugin dev` rebuilds it when it changes and `acloud-plugin check` checks
its types.

- A script has a default export that gets the surface. It may import styles
  (`import './canvas.css'`), packages of `package.json`, and code from folders
  inside `surface/`. With React, install `react-dom` and write `canvas.tsx`.
- Files that are loaded later, such as fonts, wasm and pictures, belong into
  `surface/assets/`. Styles name them with `url('assets/hand.woff2')`, scripts
  with `new URL('engine.wasm', surface.assets)`.
- Fetch the script of a worker and start it from a `blob:` address, and load a
  wasm engine with `WebAssembly.instantiateStreaming(fetch(address))`.
- Your own `surface/tsconfig.json` is used if there is one.
- Names under `paths` in `page/tsconfig.json`, such as `"@/*": ["../shared/*"]`,
  also lead the build of the page.

The surface runs in a sandboxed frame. It has a DOM of its own, so selection, input methods, the clipboard and screen readers work as on any page. It has no network besides the assets of this version, no storage besides [`surface.store`](#keeping-something-on-the-device), no cookies and no way into the a.cloud page. The colours of a.cloud are CSS variables such as `var(--background)`, the font `Inter` is already loaded, `document.documentElement` carries `class="dark"` and `lang`. On a phone the round button of the shell lies on the lower edge of a surface with `height="fill"`: put `padding-bottom: var(--foot-room, 0px)` on what scrolls, and its last row can be scrolled above the button. The variable is `0px` where nothing is covered and changes without a word to your code. `height` in pixels starts at 20. With `height="content"` the frame is as high as what the surface draws and follows it, up to `most` (4,000 px if you say nothing); what is higher scrolls inside. It counts the `body` with its padding, so let nothing in it be as high as the frame (`100vh`, `height: 100%`) or lie outside the flow (`position: absolute`). `avatarLook(name, square)` of `@a-cloud/ui/surface` gives `initials`, `background`, `color` and `radius` to draw a person or a thing as the pages do.

| On `surface` | What it does |
| --- | --- |
| `data`, `onData(fn)` | the `data` property of the element |
| `send(type, data)`, `onMessage(fn)` | talks with the page code, `canvas.send` on the other side |
| `files`, `onFiles(fn)`, `read(name)` | the files named by the element; `read` gives an `ArrayBuffer` |
| `preview(name, { size })` | a small picture of one of `files`, a `Blob` at most `size` pixels wide and high (16 to 1,024), or `null` where Files has none; for a list of many, in place of `read`. Not on a cloud below level 138, where it is `undefined` |
| `upload(name, blob)` | keeps a file for the next visit of the page, gives its id |
| `theme`, `onTheme(fn)` | dark or light and the language |
| `assets` | the address of what lies in `surface/assets/` |
| `print()` | prints what the surface shows |
| `open(address)` | opens a `https:`, `mailto:` or `tel:` address; only right after a click or a key press in the surface |
| `download(name, blob?)` | saves one of `files` to the device of the person, or with `blob` what the surface made itself, under `name`; only right after a click or a key press in the surface |
| `onFocus(fn)` | the page put the keyboard here: focus your own field then |
| `onStay(fn)` | somebody was asked whether to leave with something unsaved, by the browser or by a.cloud, and stayed: save at once. Told once for each question, about half a second after the browser asked. After "leave" it is not told, unless the next page takes longer than that to answer, so only save in it |
| `menu(entries, { at, label })` | opens a menu of a.cloud at `at`, see [Menus and dialogs](#menus-and-dialogs-of-a-surface) |
| `onHold(element, fn)` | a finger or pen held on `element` for half a second and lifted, see [Menus and dialogs](#menus-and-dialogs-of-a-surface) |
| `dialog({ title, confirm, fields })`, or `tabs` | asks with a dialog of a.cloud, see [Menus and dialogs](#menus-and-dialogs-of-a-surface) |
| `live.join(kind, id, handlers)` | a channel several people work in at once, see [Live rooms](#live-rooms) |
| `surface.store` | keeps bytes on this device, see [Keeping something on the device](#keeping-something-on-the-device) |

### The look of a surface

`import '@a-cloud/ui/surface.css'` at the top of the script gives a surface the
look of a page: letters, links, the ring of the keyboard, scroll bars, and a class
for each part that pages have too. All of it follows the person into dark mode.

```ts file=look.ts
import '@a-cloud/ui/surface.css'
import { icon, type SurfaceArea } from '@a-cloud/ui/surface'

export default ({ send }: SurfaceArea) => {
  const star = document.createElement('button')
  star.className = 'ac-icon-button'
  star.setAttribute('aria-label', 'Star')
  star.append(icon('star'))
  star.onclick = () => send('star')
  document.body.append(star)
}
```

| Class | Is drawn as | With it |
| --- | --- | --- |
| `ac-button` | `Button` | `ac-filled`, `ac-danger`, `ac-text` or `ac-quiet` for the variant, `ac-compact` for a lower one, `aria-pressed`, `aria-expanded`, `disabled` |
| `ac-icon-button` | `IconButton` | `ac-large` for 32 pixels as in the bar of a.cloud, `aria-pressed`, `disabled` |
| `ac-chip` | `Tag` | on a `button` it can be pressed; `aria-pressed="true"` marks a chosen one. `ac-tinted` with `--tone: var(--signal-green)` colours it as a tinted `StatusChip` |
| `ac-checkbox` | `Checkbox` | on `<input type="checkbox">`, also `indeterminate` |
| `ac-row` | `ListItem` | `aria-selected="true"` or `aria-current="true"` for a chosen one; a line stands between two that follow each other |
| `ac-field` | `TextField` | on `input` and `textarea`, `aria-invalid="true"`, `disabled` |
| `ac-opens` | the arrow of a button that opens a menu | with `ac-button` |
| `ac-touch` | | on a button, a chip or a field: at least 44 pixels high and wide for a finger, unchanged for a mouse. An `ac-row`, the box in it and the bar of `selectionBar` are that high by themselves |
| `ac-warn` | the red letters of an action that deletes | with `ac-button ac-text` |
| `ac-scroll` | | a narrow scroll bar for a part that scrolls by itself |

- For your own parts take the values of a.cloud and no numbers:
  `--spacing-control`, `--spacing-dense` and `--spacing-row` for heights,
  `--spacing` for one step of 4 pixels, `--text-xs` to `--text-xl` with
  `--text-sm--line-height`, `--radius-sm`, `--radius-md` and `--radius-lg`,
  `--shadow-xs` and `--shadow-md`, `--font-sans` and `--font-mono`, and the
  colours such as `--muted-foreground`, `--border` and `--selected`.
- One class of your own is enough to change a part, when its style sheet is imported
  after this one.
- `icon(name, { size, filled })` draws the icon that a page has under that name.
  A surface with React takes `<Icon name="star" />` from `@a-cloud/ui/surface-react`.
  The icons add about 8 KB, sent once for each version.

### Chosen things in a surface

`selectionBar(surface, element, bar)` draws the bar that pages have as `SelectionBar`, with
the words of a.cloud, in an empty element above your list. It stays at the edge while the
list scrolls, and actions without room fold into the three dots, from the last one on.
`update(bar)` says what is chosen now; with `count: 0` the bar is gone.

```ts file=chosen.ts
import '@a-cloud/ui/surface.css'
import { selectionBar, type SurfaceArea, type SurfaceBar } from '@a-cloud/ui/surface'

export default (surface: SurfaceArea) => {
  const chosen = new Set<string>(['1', '2'])
  const all = ['1', '2', '3']
  const place = document.createElement('div')
  document.body.append(place)

  const now = (): SurfaceBar => ({
    count: chosen.size,
    total: all.length,
    actions: [
      { id: 'star', label: 'Star', icon: 'star' },
      { id: 'move', label: 'Move', items: [{ id: 'harbour', label: 'Harbour' }, { id: 'ropes', label: 'Ropes' }] },
      { id: 'delete', label: 'Delete', danger: true },
    ],
    onPress: (id) => surface.send(id, [...chosen]),
    onAll: () => choose(all),
    onClear: () => choose([]),
  })
  const bar = selectionBar(surface, place, now())

  function choose(ids: string[]) {
    chosen.clear()
    for (const id of ids) chosen.add(id)
    bar.update(now())
  }
}
```

An action has `id` and `label`, and like on a page `icon`, `danger`, `pressed`, `disabled`,
`keys` and `items` for a menu of its own. `more` always stands behind the three dots.
`onPress` hears the id of an action and of an entry alike. With React:
`<SelectionBar surface={surface} count={2} actions={actions} onPress={press} />` from
`@a-cloud/ui/surface-react`.

### Menus and dialogs of a surface

Ask a.cloud instead of drawing your own: the menu and the dialog look and work
like those of the pages, and on a phone as they do there. The answer has the
type of what you asked. A menu with cut, copy or paste, or with a toolbar or a
submenu, stays your own: only the surface has the click that the clipboard
needs, not after a choice in a menu of a.cloud.

```ts file=surface/ask.ts
import { checkbox, colour, number, section, select, text, type SurfaceArea } from '@a-cloud/ui/surface'

export default function draw(surface: SurfaceArea): void {
  document.body.addEventListener('contextmenu', (event) => {
    event.preventDefault()
    void choose(event)
  })
  surface.onHold(document.body, (event) => void choose(event))

  async function choose(event: MouseEvent): Promise<void> {
    const picked = await surface.menu(
      [{ id: 'new', label: 'New appointment', keys: 'n' }, { id: 'today', label: 'Today' }],
      { at: event, label: 'Calendar' },
    )
    if (picked !== 'new') return
    const made = await surface.dialog({
      title: 'New appointment',
      confirm: 'Save',
      fields: { title: text('Title', { required: true }), allDay: checkbox('All day'), colour: select('Colour', { green: 'Green', red: 'Red' }) },
    })
    if (made) surface.send('new', made.values)
  }
}

export async function format(surface: SurfaceArea, selected: { font: string | null; indent: number | null; fill: string }): Promise<void> {
  const answer = await surface.dialog({
    title: 'Paragraph',
    confirm: 'Apply',
    columns: 2,
    tabs: [
      { title: 'Text', fields: { font: text('Font', { value: selected.font, suggestions: ['Carlito', 'Inter'] }), fill: colour('Fill', { value: selected.fill, none: 'No fill' }) } },
      { title: 'Spacing', fields: { sides: section('Sides', { indent: number('Indent', { unit: 'mm', least: 0, most: 200, step: 0.5, value: selected.indent }) }) } },
    ],
  })
  if (answer?.changed.includes('indent')) surface.send('indent', answer.values.indent)
}
```

A dialog that only says something, such as a word count made of `fact` lines, leaves `confirm`
out: it has one button, Close, and the answer is `null`.

An entry of a menu with `copy: { text }` puts these words on the clipboard, up to 100,000
characters, and with an address of your plugin such as `/letters/7` the whole link, and a.cloud says so. Do not copy yourself after the
answer: by then the press is over and the browser refuses.

An entry with `to` leads to an address, a path of your plugin such as `/letters/7` or one outside, as an entry of
a `Menu` does. a.cloud goes there in the press, or opens a tab for the middle button and Ctrl; the answer is `null`.

A field that counts only for one choice stands behind `when`:

```ts file=surface/split.ts
import { number, select, when, type SurfaceArea } from '@a-cloud/ui/surface'

export default async (surface: SurfaceArea) => {
  const answer = await surface.dialog({
    title: 'Split the document',
    confirm: 'Split',
    fields: {
      how: select('Split', { count: 'After a number of pages', size: 'By size' }),
      pages: when({ field: 'how', is: 'count' }, number('Pages per file', { least: 1, value: 1, required: true })),
      megabytes: when({ field: 'how', is: 'size' }, number('Largest size', { least: 1, unit: 'MB', required: true })),
    },
  })
  if (answer) surface.send('split', answer.values)
}
```

While it is hidden it is not checked, and it is missing in `values` and `changed`, as its type
says. `is` is one value or a list of them, also `true` for a checkbox. A whole `section` can
stand behind `when` too, and a hidden field hides what depends on it.

`at` is the event of the click or key, the element it belongs to, or a point.
An entry has `id`, `label` and like on `Menu` `icon`, `checked`, `disabled`,
`danger` and `separator`, and `keys` for the key beside it, written as for `Hotkey`:
you listen for that key yourself.

On a phone a menu belongs to a long press. A browser counts that as the act of a
person only once the finger is lifted, so `onHold(element, fn)` calls `fn` then.
From half a second on the element has `data-held`; style it, so that the person sees
that it took. A finger that moves on scrolls instead, and no click follows a hold.

A dialog answers `{ values, changed }`: `values` has every field, `changed` names
those the person touched. A field stands in `fields`, in a `section(title, fields)`
or on one of the `tabs`; the answers stand in one object all the same, so a key
used twice is an error. `columns: 2` puts two fields side by side where there is room.

| Field | Answers | |
| --- | --- | --- |
| `text(label)` | text | `suggestions` are offered, any other text is as good |
| `textarea(label)` | text | |
| `password(label)` | text | never named in `changed`; the browser fills nothing in. Never ask for the password of a.cloud |
| `number(label)` | a number, or `null` when empty and not `required` | `least`, `most`, `step`, `between`, `unit` |
| `select(label, choices)` | the key of the choice | the first is chosen without `value` |
| `checkbox(label)` | `true` or `false` | |
| `date(label)`, `time(label)` | `2026-12-27`, `14:30`, or empty | |
| `colour(label)` | `#1a73e8`, or empty | `none` is the word for no colour and offers it |
| `fact(label, value)` | nothing | a name and its value, only to read |

- `value: null` says that what is selected differs. The field says so, and answers
  `null` until it is touched: change only what stands in `changed`.
- The `value` and the answer of a `number` are in its `unit`. With `mm`, `cm`, `in`
  or `pt` a person may type any of the four, and a comma or a point as in their
  language. Another `unit`, such as `%`, is only shown.
- `step` is how far an arrow key goes, 1 when left out. Without a unit of length a
  number between two steps is refused, so allow halves with `step: 0.5`, or any number
  with `between: true`: then `step` is only for the arrow keys.
- `example` shows in an empty `text`, `textarea`, `password` or `number` what an answer
  looks like. It is no answer.
- a.cloud checks `required`, `maxLength`, `least` and `most` and brings the first
  wrong field to the front, also from another tab. For more, ask again with `value`
  in the fields and `errors`, or with `error` for what is wrong with the whole dialog.
  A password starts empty again.

What this section says of `password`, `fact`, `example`, `error` and `between` needs level 118.
A cloud below it refuses such a dialog.

Check what a person confirmed, then ask again with their values and `errors`:

```ts file=surface/rename.ts
import { text, type SurfaceArea } from '@a-cloud/ui/surface'

export async function rename(surface: SurfaceArea, taken: string[], name = '', reason?: string): Promise<string | null> {
  const answer = await surface.dialog({
    title: 'Rename',
    confirm: 'Rename',
    fields: { name: text('Name', { value: name, required: true }) },
    ...(reason ? { errors: { name: reason } } : {}),
  })
  if (!answer) return null
  const wanted = answer.values.name
  return taken.includes(wanted) ? rename(surface, taken, wanted, 'This name is taken') : wanted
}
```

Both answer `null` when left without a choice. They open right after a click or
key press in the surface, one at a time: a second answers the first with `null`.
While a dialog of a.cloud is open they answer `null` at once. Whoever confirms a
menu, an emoji or a dialog may be asked once more within five seconds, however long
they took; whoever leaves it may not. The same holds when the person presses
something of your page and its handler sends the surface a message: send it in the
handler itself, not after a visit or a timer. Anything else is refused with an error.
`open` and `download` always need a click or key press in the surface.

| Limit | |
| --- | --- |
| surfaces of one plugin | 8 |
| tabs of a dialog | 8 |
| fields of a dialog without tabs, or of one tab | 24 |
| one asset | 32 MiB |
| all assets together | 128 MiB |

The element decides how high the surface is and whether it starts with the keyboard:

- `height="fill"` gives it the whole room under the bar of a.cloud, without an edge, when it is all a page shows.
  A number is a height in pixels.
- `autoFocus` puts the keyboard into it once it has drawn, and `canvas.focus()` does so later, such as after a dialog.
  Both only move the keyboard while the page is in front.
- The first press into it has the focus already, also when you call `preventDefault` on `mousedown`, so it may open a menu or a dialog.
- The keys of a.cloud work in it as on the page: Ctrl+K or ⌘K, `?` for the list of keys, `g f` and the like, unless somebody is writing. A field, a `contenteditable` and whatever has the role of a textbox, a list box or a menu count as writing by themselves; give a drawing where typing begins at once, such as a cell of a sheet, `data-typing-area`. A key you handle yourself with `preventDefault` stays yours. So you need no window for keys of your own: tell them with `Hotkey` without `onPress`.

### Keeping something on the device

`surface.store` keeps bytes on the device of the person: keys that must never reach the
server, or a draft for a place without a network. It belongs to one person and your plugin.
Nobody names either, so no plugin can ask for what another keeps. It needs level 137.

Say in `plugin.toml` that you keep something: a line `[device]` and below it `keeps = true`.
Whoever installs the plugin then reads "Keep data on the devices of people" and permits it.
Without the entry or the permission every call answers `unavailable`; `acloud-plugin check`
tells you when the entry is missing or no longer needed.

```ts file=surface/drafts.ts
import type { SurfaceArea } from '@a-cloud/ui/surface'

const DRAFT = 'draft/today'
const reasonOf = (cause: unknown): unknown => (typeof cause === 'object' && cause !== null && 'code' in cause ? cause.code : undefined)

export default async function draw(surface: SurfaceArea): Promise<void> {
  const field = document.createElement('textarea')
  document.body.append(field)

  const load = async (): Promise<void> => {
    const [kept] = await surface.store.get([DRAFT])
    field.value = new TextDecoder().decode(kept)
  }
  try {
    await load()
  } catch (cause) {
    if (reasonOf(cause) !== 'emptied') return surface.send('not-kept', String(reasonOf(cause)))
    surface.send('lost')
    await surface.store.clear()
  }

  field.addEventListener('change', () => {
    surface.store
      .change({ put: { [DRAFT]: new TextEncoder().encode(field.value) } })
      .then(() => surface.send('kept'))
      .catch((cause) => surface.send('not-kept', String(reasonOf(cause))))
  })
}
```

- `get(names)` answers in the order of the names, `undefined` for what is not there.
  `keys(prefix)` lists names. Ask for everything at once instead of one after the other.
- `change({ put, delete })` happens as a whole or not at all, also when the tab is closed
  in the middle. Once it is answered, it is on the disk.
- Two tabs are one device and share what is kept. Read and change inside
  `surface.store.lock('name', async () => { … })` when the new value depends on the old one.
  Do not take the same name again inside: it would wait for itself.
- At most about 80 calls in a second are sent; more wait. One change can hold many values.
- `clear()` runs at most once in five seconds, a second one waits. After a refusal every call
  gets the same answer for five seconds without asking the server, so trying in a loop is no use.

An error has a `code`:

| `code` | What happened | What to do |
| --- | --- | --- |
| `invalid`, `too-large` | the name, the value or the message is not allowed | fix the call |
| `full` | the limit of your plugin, or no room on the device. Nothing was changed | delete something, or say so |
| `emptied` | something was kept, and the browser threw it away | tell the person, get the data back, then `clear()` |
| `unavailable` | private window, no network at the first use, session ran out, app switched off, not permitted | say so and try later. Do not begin anew |
| `ended` | the person signed out, or another one came, or the app was removed | stop |
| `damaged` | a value was changed by something else than your plugin | take it as lost |

| Limit | |
| --- | --- |
| a name | 200 characters |
| a value | 1 MiB |
| one change | 16 MiB |
| everything of one person in your plugin | 64 MiB and 50,000 values |
| locks held or waited for in a surface | 32 |

**Your plugin must always be able to live with nothing kept.** What was kept can be gone
at any start, and nobody asks you first:

| What happens | What is kept |
| --- | --- |
| the person signs out in this browser | is emptied before the sign-in page is shown |
| the person ends this sign-in, or all others, on their account page | is emptied as soon as a page of a.cloud opens here again |
| your plugin is removed | the same |
| the account is deleted for good | the same |
| the browser needs room, or the person clears its data | is gone |
| the session ran out, the password changed, an administrator ended the sign-ins or disabled the account | stays, closed until the same person signs in again |
| your plugin is switched off | stays, closed until it is switched on |
| the permission to keep data is taken away, or a version without it is active | stays, closed until it is permitted again |
| your plugin is updated | stays: old data meets new code, so write a version into it |

Never keep the only copy of something here without telling the person how to get it back.
When a browser throws its cookies away as well, `emptied` cannot be told
from never having kept anything.

Is something lost with it that the person can still save? Then say so before they
sign out:

```ts file=surface/recovery.ts
import type { SurfaceArea } from '@a-cloud/ui/surface'

export const askBeforeSignOut = (surface: SurfaceArea, hasRecoveryKey: boolean): Promise<void> =>
  surface.store.beforeSignOut(hasRecoveryKey ? null : 'Without your recovery key old messages are lost.')
```

a.cloud keeps the sentence and shows it with the name of your plugin, in one question for all
plugins, also when no page of yours is open. It is one line of plain text with at most 200
characters, in the language of the person; `null` takes it back. It is not shown while the
plugin keeps nothing, nor when the sign-in is ended from elsewhere. The person can always sign
out anyway, so it is a hint and no protection. It is not encrypted: write nothing secret into it.

Values are encrypted with a key that no script can read out, and bound to their name and
place. That helps against somebody who finds a copied value or swaps two of them. It does not help against
whoever controls the unlocked browser, nor against the server that delivers the page.
Names are not encrypted: write nothing secret into them.

### The bar of an open file

While a page shows one file, put a `FileBar` into it. The bar of a.cloud then
holds your file in place of the name of your app: back, the type of the file,
your buttons, the name and whether it is saved. Draw no title bar of your own.

```tsx file=filebar.tsx
import { definePlugin, FileBar, Page, Surface, useState, useSurface, useVisit } from '@a-cloud/ui'

type State = { dirty: boolean; canUndo: boolean; canRedo: boolean }

function Letter({ id = '7', name = 'Letter.docx' }: { id?: string; name?: string }) {
  const editor = useSurface()
  const visit = useVisit()
  const [state, setState] = useState<State>({ dirty: false, canUndo: false, canRedo: false })
  return (
    <Page title={name} fill>
      <FileBar
        title={name}
        icon="document"
        node={id}
        back={{ label: 'All documents' }}
        status={state.dirty ? { text: 'Saving', icon: 'refresh' } : { text: 'Saved', icon: 'accept' }}
        start={[
          { id: 'undo', label: 'Undo', icon: 'undo', keys: 'mod+z', disabled: !state.canUndo },
          { id: 'redo', label: 'Redo', icon: 'redo', keys: 'mod+shift+z', disabled: !state.canRedo },
        ]}
        end={[{ id: 'print', label: 'Print', icon: 'print', keys: 'mod+p' }, { id: 'share', label: 'Share', icon: 'share', cloud: 'share', main: true }]}
        search={{ placeholder: 'Search in this file and everywhere', commands: [{ id: 'table', label: 'Insert a table', icon: 'table' }] }}
        onAction={(action) => editor.send('run', action)}
        onSearch={(text) => editor.send('find', text)}
        onRename={(next) => visit('patch', `/letters/${id}`, { name: next })}
        onBack={() => (state.dirty ? editor.send('saveAndLeave') : visit('get', '/'))}
      />
      <Surface name="editor" label="Letter" surface={editor} height="fill" autoFocus onMessage={({ type, data }) => (type === 'state' ? setState(data as State) : type === 'left' && visit('get', '/'))} />
    </Page>
  )
}

definePlugin({ views: { Letter } })
```

| Property | |
| --- | --- |
| `title` | the name of the file, the heading of the page. With `onRename` a press on it lets the person type a new one; with `onTitle` it only tells you |
| `icon` | `document`, `spreadsheet`, `presentation`, `pdf`, `picture` or `file`, drawn as in Files, or `{ asset: 'drawing.svg' }`, a picture in `surface/assets/` |
| `back` | `label` and either `to`, a path of your plugin, or `onBack`, which you answer once everything is saved |
| `status` | `text`, `icon` and `signal`; read out politely when it changes. Where there is little room only the icon is left |
| `start`, `end` | buttons before the name (up to 6) and at the right (up to 12): `id`, `label`, `icon`, `keys`, `disabled`, `pressed`, `count`. With `items` a button opens a menu of `id`, `label`, `icon`, `keys`, `checked`, `disabled`, `danger`, `separator`. One of `end` may be the `main` one, as Share often is: a filled button with its word, an icon where there is little room. On a phone the other buttons go under More; the `main` one stays in the bar when it has an `icon` |
| `search` | `placeholder` for the search field of a.cloud and `commands` it finds besides your buttons. With `onSearch` its first entry is "Find … in this file" |
| `node` | the id of the file as text, if it is a file of the person. A button or entry with `cloud` set to `share`, `versions`, `rename` or `download` is then done by a.cloud itself and shown only where the person may do it |

`onAction` gets the `id` of a button, an entry or a command, so use each `id`
once. After a press the keyboard goes back to your surface. `keys` are shown and
read out; your surface answers them itself.

Write what changes with every key press (`disabled`, `pressed`, `checked`,
`count`, `status`) next to the rest: only that is sent again, and neither the
page nor the surface is drawn anew. Let the surface tell it only when it
changes.

A press in the bar is no press in the surface, so `surface.download` refuses
there. For the file itself use `cloud: 'download'`.

In a test, `page.fileBar()` has `title()`, `status()`, `action(id)` and
`press(id)`.

### Live rooms

`surface.live.join(kind, id, handlers)` lets several people work on one subject at once. The kind `file` with the id
of a file the person gave your plugin needs nothing else. A kind of your own
says who reads and who writes:

```rust,ignore
#[acloud::resource("view", "edit", live(read = "view", write = "edit"))]
struct Board;
```

Its code keeps the room in step with what you keep there:

```rust,ignore
/// The board was changed outside of the room: open pages start again.
#[post("/boards/{id}/reset")]
fn reset(id: u64) -> Result<()> {
    Board::item(id).live().clear()
}
```

`live()` has `read()` for the stored state, `seed(state)` to fill an empty room, `revert()` to take back the last state
a page stored, and `clear()`. In tests `app.stand_ins().page_stored(..)` stands in for an open page.

A state is up to 8 MiB. `read` and `seed` move a large one in pieces by
themselves; `seed` still fills the room as a whole or not at all, and above
8 MiB it is refused.

A room whose rights come from other things, such as a wiki page that its space
and its restrictions govern, is declared `live(guarded)`, see
[Rights that come from other things](README.md#rights-that-come-from-other-things).
A `RichText` enters such a room with `session={{ kind: 'draft', id: String(page) }}`.

The handlers are `onSnapshot`, `onOps`, `onPresence`,
`onSignal`, `onRights` and `onClosed`; the room that comes back has `send(ops, { after, batch })`,
`last(more)`, `presence(state)`, `signal(data)`, `snapshot(version, data)` and `leave()`. Operations and snapshots are strings.

`after` is the last version you have applied. `send` answers `behind` when others wrote first: apply what `onOps`
brings and send again. It answers `full` when the room needs a `snapshot` before it takes more.

Name each batch yourself and keep the name until it is answered. Without a name, equal unanswered operations share
one, so two different but equal ones would count once: whoever does not name a batch has to repeat the unanswered one
until it is answered before sending the next. `onOps` names the batch of each operation, so you know your own.

A closing tab gives your code no time. Hold what is written but not sent yet with `last(more)`: the cloud sends it when
the page ends, behind the bundle under way. Each call replaces the one before, `last([])` or the next `send` takes it
back. This works up to about 60 KB; with more than that the browser asks the person before it closes.

After a long time away `onSnapshot` brings the whole state instead of the operations you missed. You cannot know then
whether an unanswered batch of yours is in it, so do not send it again blindly: merge it in a way where merging twice
has no effect, or ask the person.

`onClosed(reason)` says that the room is over. Nothing you still hold goes out through it, so keep unsent work whatever
the reason is:

| Reason | What happened | What to do |
|---|---|---|
| `updated` | the page is older than the cloud expects, mostly because your plugin was updated | keep unsent work, for example in `surface.store`, set `unsaved` on the `Page` until it is kept, and ask the person to load the page again; after the next `join` merge it in |
| `reverted` | your code took the room back or emptied it | join again and start from the new state; ask the person before you put unsent work on top |
| `revoked` | the person may no longer read it, or the plugin is off | stop writing and say so; let the person copy what was not sent |
| `full` | there is no free seat, also not after a second try | say so, keep unsent work, and offer to join again |

`updated` can come long after the update: somebody who worked without a connection hears it when they are back. A
`RichText` handles every reason by itself.

## Navigation

The entries in the side bar are in `page/page.json`. They are shown before your
code runs. Icons are `app`, `note`, `board`, `list`, `check`, `inbox`,
`calendar`, `people`, `folder`, `chart`, `tag` and `settings`.

Write `nav="strip"` or `nav="none"` on your `Page` as it stands, and the build
notes it in the package, so the side bar has its width before your page has
drawn. Where the value is computed, or your pages differ, the column shows until
the page is there.

```json file=page.json
{
  "icon": "note",
  "nav": [
    { "label": "All notes", "icon": "note", "path": "/" },
    { "label": "Tasks", "icon": "board", "path": "/tasks" }
  ]
}
```

The bar shows the name of your plugin as `listing.toml` has it under `[names]`, in the
language of the person. It stands only there: `page.json` has no `name`.

A `label` is one text, or `{ "en": "All notes", "de": "Alle Notizen" }` in two languages, English required; the person sees theirs, the one `useLocale` names.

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

`useT` gives the text in the language of the person, and `useLocale` the language itself, for dates and names of languages.

## Search

There is one search field, in the bar of a.cloud. A page that can be searched
tells it what to say; draw no field of your own for that.

```tsx file=search.tsx
import { definePlugin, Dialog, List, ListItem, Page, Text, useState, useVisit } from '@a-cloud/ui'

type Letter = { id: number; subject: string }

function Inbox({ query = '', letters = [] }: { query?: string; letters?: Letter[] }) {
  const visit = useVisit()
  const [filtering, setFiltering] = useState(false)
  return (
    <Page
      title={query ? `Found for ${query}` : 'Inbox'}
      search={{ placeholder: 'Search mail', value: query, filter: 'Filter mail', commands: [{ id: 'write', label: 'Write', icon: 'edit' }] }}
      onSearch={(text) => visit('get', '/', text ? { q: text } : {})}
      onFilter={() => setFiltering(true)}
      onCommand={() => visit('get', '/write')}
    >
      <List label="Letters">
        {letters.map(({ id, subject }) => (
          <ListItem key={id} title={subject} to={`/letters/${id}`} />
        ))}
      </List>
      <Dialog title="Filter mail" open={filtering} onClose={() => setFiltering(false)}>
        <Text>From, to and date</Text>
      </Dialog>
    </Page>
  )
}

definePlugin({ views: { Inbox } })
```

| | |
| --- | --- |
| `search.placeholder` | what the field says while it is empty, such as "Search mail" |
| `search.value` | what is searched for now. Take it from the address (`?q=`), and back, forward and reload show the right words |
| `search.commands` | `id`, `label`, `icon` and `keys` of what the field finds besides, by the words of the `label`; `onCommand` gets the `id` |
| `search.hits` | what your page found for the words, shown first and exactly as you give it, also when the words are not in the `label`: `id`, `label`, `note`, `icon`, `signal`. `onCommand` gets the `id`. Six are shown |
| `search.filter` | the name of a button at the right end of the field; `onFilter` answers it |
| `onSearch` | Enter, or the button that empties the field: visit your page with the words |
| `onSearchChange` | while typing, after a short pause, for results that follow the words |

⌘K and `/` lead into the field (`/` not if your page has a `Hotkey` for it), and
⌘K once more to the search of everything. Under what is typed the person finds
"Search everywhere for …", also with Shift and Enter. While a `FileBar` stands in
the page, its `search` counts.

## Dark mode, phones, keyboard

There is nothing to do. a.cloud draws your page, so it follows the theme of the
person, fits small screens and works with the keyboard and a screen reader.

## What is not possible

- Your own styles, colors or HTML elements. `<div>` is refused.
- Anything that needs the browser window: `document`, `window`, `localStorage`.
- Requests to other servers. A page only talks to its own plugin.
- Drawing areas and editors.
- More than 5000 elements, 2000 cards, 20 columns or 500 choices. Content from outside does not stop a page:
  a text that is only shown is cut with "…", a link of more than 2,000 characters is left out and its text
  stays, a long list shows its first ones and says how many there are. What a person can type and what names
  something (`value`, `id`, `key`) is not cut: there the page stops. `openPage` in your tests refuses
  everything over a limit, and `acloud-plugin dev` names it in the console of the browser.
- More than 20 sends in 10 seconds.

If a building block is missing, it is added to a.cloud for every plugin.
