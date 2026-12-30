# Begin something in another app

A mail names a meeting. One press on "Create event" opens Calendar with a filled
form: the title, the people, the link back to the mail. Nothing is stored before
the person saves there.

Neither app knows the other. One says what can begin in it, the other says what
it knows, and a.cloud draws the button. Where no app takes it, there is no button.

## Let something begin in your app

Say in `plugin.toml` what can begin, where the form is and which fields it knows:

```toml
[[begins]]
what = "event"
icon = "calendar"
path = "/?new=1"
names = { en = "Create event", de = "Termin erstellen" }
takes = { title = "line", text = "text", from = "moment", to = "moment", people = "people", about = "link", files = "files" }
```

`path` is a page of yours that shows the form at once. On it, `useBegun` gives
what the other app knew, or `null` when the page was opened as usual:

```tsx file=event.tsx
import { Begin, BegunFiles, Button, definePlugin, Form, Page, TextField, useBegun, useForm, useState } from '@a-cloud/ui'

function NewEvent() {
  const begun = useBegun('event')
  const [files, setFiles] = useState(begun?.files ?? [])
  const form = useForm({ title: begun?.title ?? '', files: files.map((file) => file.id) })
  const remove = (id: string) => {
    const left = files.filter((file) => file.id !== id)
    setFiles(left)
    form.setData({ files: left.map((file) => file.id) })
  }

  return (
    <Page title="New event">
      <Form onSubmit={() => form.post('/events')}>
        <TextField label="Title" {...form.field('title')} />
        <BegunFiles files={files} onRemove={remove} />
        <Button type="submit">Save</Button>
      </Form>
      <Begin what="mail" with={{ title: form.data.title }} />
    </Page>
  )
}

definePlugin({ views: { NewEvent } })
```

The values are there as long as the line above the form is: a form that is drawn anew
before the person did anything gets them again. After that, after a reload or in a second
form there are none. They are what another app wrote: put them into fields, and check
on your server what the form sends, as always.

- **People** are ids of people here or mail addresses, never names. Look them up.
  Whoever is not here is a stranger: show the address.
- **A time** is `{ at: '2027-01-14T14:00', zone: 'Europe/Berlin' }` or
  `{ day: '2027-01-14' }`. If none was given, leave the field empty, or show
  clearly that the time is your proposal. The text beside it may name another.
- **`about`** is a title and an address in the app that gave it. Keep both to show
  the way back: `<Button to={about.to}>{about.title}</Button>` leads into that app.
- **Save nothing by yourself.** Until the person presses a button in your form or
  types in it, a.cloud refuses everything your app sends but `get`, on every page of
  yours, and a `get` runs `read_only`. Scrolling, arrow keys, a value a password manager
  fills in and the first half second do not count. From the first press or key on it is
  your duty: a draft may be kept, but nothing is sent, invited or shared before the
  person saves.
- **Loading a page never writes.** Mark the route of the form, and of every page, `read_only`.
  One that writes, to count a visit or to tidy up, fails while the form is only begun. The
  person sees your page with its ordinary error, no more. The console of the browser names
  the page. The output of `acloud-plugin dev`, or with `--server` the log of that a.cloud,
  names only the route of a form you declared, since the address of another page may tell
  something about the person. Marked `read_only`, it also names the line that writes, and
  your tests show it.
- **Stay on the page.** Do not lead on to another page when the form loads. That page
  gets the values too as long as nobody touched the form, but the refusing stays.
- **Another page of yours ends it.** If the person has done nothing in the form and presses
  something that leads to another path of your app, the form is gone: a.cloud drops values
  and files, starts your page anew and opens the path as always. It does not matter what was
  pressed, a button, a tab or a search, nor whether you ask your server or the person first.
  What the form wanted to share live or to keep on the device until then is dropped as well.
  It goes on once the person types, once your app sends something for a press, or once your
  app has handled a press without a question, a `get` or another page. Time alone frees
  nothing. A form of several steps stays on one path. If a window of yours was already open
  before the form began, your page is not started anew, so that nothing in that window is
  lost; the form then stays, and a press that leads on does not lift the refusing. When the
  person leaves your app, the window of the form gets `close`, and the older one stays.
- **Never write values into addresses.** If a value of the untouched form stands in the query
  of an address of yours, a.cloud opens it without the query, on the same path too. That is a
  net, not a promise: a.cloud finds only texts of four characters and more that stand there
  unchanged, and none in a path.
- **Keep the values in the form.** Do not put them into `useRemember`: before the first
  press or key a.cloud keeps nothing of it. Put them into `useShared` only if the form
  itself lives there, as a window that stays over all pages. The head of that window says
  "From" with the name of the other app until the person saves.

An ordinary link of another app into yours, `/apps/yours/...`, opens as always if the
address has no query. With a query, which may fill a form, the same line stands above the
page, and nothing but `get` is let through before the person presses or types something.
That holds for every way to your address: a link in a text, one with the whole address of
this a.cloud, one a surface opens, one in a file or in an answer of the assistant.
One way is a limit: a link in an answer of the assistant that is opened in a new tab by the
menu of the browser is only held in the form you declared if the answer did not stand over
Files or another page of a.cloud itself.
A `get` runs as always there.

`needs = ["people"]` offers it only where people are given, as for a call.

### Files

Say what you want with a file:

| `takes` | After saving your server gets |
| --- | --- |
| `files = "files"` | the id of the file, for [`acloud::files`](files.md). The file stays one file in Files, and your app may read it. The person finds it under Files in apps and can take it back |
| `files = "copies"` | a copy, like a file of a `FileField`. For what leaves the house, such as a mail |

Until then the form has only `id`, `name`, `size` and `type`. `<BegunFiles>` shows
them, and a.cloud writes beside them what happens when the person sends or saves. Give it exactly
the files `useBegun` gave you: a.cloud draws name and size from its own record, and leaves
out what it did not hand to you.

Files go only with saving:

- They go once with a press that saves, with the request that names them. What else your app
  asks or stores in between does not matter, so you may wait for a draft first. The request
  may take thirty seconds to begin, and the next press ends it.
- Two requests at once with the same file: the second waits for the first.
- A press that saves is a `Form` that is submitted, also by its `Button` with `type="submit"`
  or the key `mod+enter` in it, or the button of a `Dialog`. One whose button is `danger`
  hands over nothing.
- Any other `Button` or `IconButton`, and `mod+enter` outside of a `Form`, hands over as well,
  until the person types something. A button with `pressed` or `expanded` and one in a
  `Ribbon`, a `FileBar` or a `SelectionBar` never does, not even with `type="submit"`.
- A `MomentPicker` hands over only as the "send later" of a button: in one `Row` with a
  `Button` that is `filled` or submits the form. Anywhere else it is a date.
- A timer, a change of a field or closing a window hands over nothing, and the request is
  refused with an error for `files`.
- `<BegunFiles>` has to show them at that moment. One that was removed is not handed over.
- All go or none. If your server refuses or fails, a.cloud takes them back, and the next
  press on save hands them over again.

For `"files"`, put the `id` anywhere in the data you send, as above: your server
gets the id of the file in its place. Leave files out of a draft until the person
saves. For `"copies"`, name them as uploads:

```tsx file=mail.tsx
import { BegunFiles, Button, definePlugin, Form, Page, TextField, useBegun, useForm } from '@a-cloud/ui'

function NewMail() {
  const begun = useBegun('mail')
  const files = begun?.files ?? []
  const form = useForm({ subject: begun?.title ?? '', to: begun?.people ?? [] })

  return (
    <Page title="New mail">
      <Form onSubmit={() => form.post('/mails', { files: files.map((file) => file.id) })}>
        <TextField label="Subject" {...form.field('subject')} />
        <BegunFiles files={files} />
        <Button type="submit">Send</Button>
      </Form>
    </Page>
  )
}

definePlugin({ views: { NewMail } })
```

## Begin something from your app

```tsx file=letter.tsx
import { Begin, definePlugin, Menu, Page, Row } from '@a-cloud/ui'

function Letter({ id, subject, sender }: { id: string; subject: string; sender: string }) {
  const known = { title: subject, people: [sender], about: { title: subject, to: `/letters/${id}` } }

  return (
    <Page title={subject}>
      <Row>
        <Begin what="event" with={known} />
        <Begin label="Begin with this mail" with={known} variant="text" />
        <Menu label="More" items={[{ id: 'reply', label: 'Reply' }, { id: 'begin', begin: { with: known } }]} />
      </Row>
    </Page>
  )
}

definePlugin({ views: { Letter } })
```

- With `what` it is one button, named by the app that opens. With `label` it is a
  menu of all that fits what you give.
- In a `Menu`, and in `surface.menu`, an entry has `begin` in place of a label.
- In a `FileBar`, `cloud: 'begin'` does it with the open file.
- Give what you know and nothing you guess. `from` is for a time you really have:
  a field of an invitation, not a word in a text.
- A file is `files: [{ node: 42 }]`, the id of a file of Files that your app was given.

If the person has written something on your page or has a file open, the form opens
in a new tab and the way back closes it. Otherwise it opens in place, with a line
above it that leads back.

You are not told what happens: not whether there is an app for it, which one was
chosen or whether the person saved. One thing can be found out, and you should know
it: a [surface](pages.md#surfaces) beside the button can measure whether it is there.

Agents and the assistant begin nothing. Only a press of the person does.

## Words and fields

| `what` | For |
| --- | --- |
| `event` | an appointment |
| `task` | something to do |
| `message` | a message in a chat |
| `mail` | a mail |
| `issue` | an issue of a project |
| `page` | a page of a wiki |
| `contact` | a person to keep |
| `call` | a call |

These words share their fields: `title`, `place` and `phone` are a `line`, `text` is a
`text`, `people` are `people`, `from`, `to` and `due` are a `moment`, `about` is a
`link`, and `files` are `files` or `copies`.

In a `contact`, `title` is the name of the person. If it is the same as the title in
`about`, it names the thing it came from: leave the name empty then.

A kind of your own begins with the id of the app it belongs to, `what = "cases:case"`,
and has any fields. Give `useBegun` their types:
`useBegun<{ number?: string }>('cases:case')`.

| Type | At most |
| --- | --- |
| `line` | 300 characters |
| `text` | 20,000 characters |
| `people` | 50 |
| `link` | a title of 300 and an address of 2,000 characters |
| `files`, `copies` | 20 |

One opening carries 12 fields and 64 KiB. A longer text ends in "…". With too many
people or files nothing opens, and a.cloud says why.

## Try it

```ts file=event.test.ts
import { openPage } from '@a-cloud/ui/testing'

export const begun = () => openPage({ view: 'NewEvent', begun: { what: 'event', values: { title: 'Offer', people: ['lena@example.com'] } } })
```

Look at `page.visits` before the first press: it has to be empty.
