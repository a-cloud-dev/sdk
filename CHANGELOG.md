# Changelog

## [Unreleased]

`onClosed` of a live room can also say `full`: there was no free seat. The type `LiveEnd` names all
reasons, and `guide/pages.md` says what to do with unsent work for each. Code that lists every
reason has to add this one. `SurfaceChoice`, one choice of `surface.menu`, is exported from
`@a-cloud/ui/surface`.

The kit is 0.145.0 at level 141, which comes with a.cloud 0.8.4. What is new since 0.141.0
follows.

`directory::positions(&["7"])` gives the job titles and departments of people, and
`profiles::change("7").title("Head of sales").save()` changes them while an administrator
uses the plugin. `profiles::changeable` says what single sign-on delivers and nobody may
change. In tests `stand_ins().set_position`, `deliver_position` and `position`. It needs
a.cloud 0.8.4.

`package_files = "data"` in `plugin.toml` packs a folder that the plugin reads itself:
`acloud::package::read("words/en.txt", 0, 100)`, or `package::file` for a file that never
mixes two versions. It needs a.cloud 0.8.4.

`Farewell::leave(&thing, "rosa@example.org", size)` keeps a thing of a person who is gone for
the administrators, and `farewell::leave_later` does it from a job for what nobody has. They
hand it over or have it deleted, which handlers of `platform::THING_HANDED_OVER` and
`platform::THING_DELETED` hear with a `farewell::Decided`. In tests `stand_ins().left()`,
`hand_over_left`, `delete_left` and `repeat_decision`. It needs a.cloud 0.8.4.

`[[begins]]` in `plugin.toml` says what can begin in the app: an event, a mail, an issue or a
kind of your own. `<Begin what="event" with={known} />` in another app opens its form filled,
`begin` does it in a `Menu` and in `surface.menu`, `cloud: 'begin'` in a `FileBar`. The form
gets the values with `useBegun('event')` and shows given files with `<BegunFiles>`. Nothing
is stored before the person saves, and `acloud-plugin dev` names a route that tries. See
[Begin something in another app](guide/beginning.md). It needs a cloud that knows kit level 139, which a.cloud 0.8.4 does.

A plugin can ask to read all of a person's files of some kinds, such as all PDFs or photos:
`[[reads_all]]` in `plugin.toml`, `ReadingRequest` on a page, then `files::mine`, `changes`,
`still`, `open_for` and `picture`, and the events `reads.changed` and `reading.ended`. See
`guide/reading.md`. In tests `stand_ins().allow_reading("1", &["application/pdf"], false)`.
`service::breathe()` lets the running part work longer than one event, and `FileActions`
can put a file into the trash. All need a cloud from a.cloud 0.8.4.

**Changed:** in tests `add_file` gives a file the media type of its ending for `pdf`, `jpg`,
`png` and `mp4`.

A handler of `platform::PERSON_REMOVED` can take a `farewell::Farewell`: whom the
administrator chose (`given_to`), what the person leaves (`things`), and `hand_over` or
`unregister` for each. `acloud::standing_of(&["7"])` tells a job or an event whether people
are `Active`, `Away`, `Gone` or `Unknown`. Both need a cloud that knows `farewells`, which is
a.cloud 0.8.3. In tests `stand_ins().remove_person("7", GivenTo::Nobody)` and
`send_away("8")`.

A column with a person is marked `#[person(goes)]` or `#[person(stays)]`.
`acloud-plugin check` warns about columns without a mark and still passes.

**Changed:** the name of a plugin stands only in `listing.toml`. The build puts it into the
page, so that the bar shows it in the language of the person. Delete `name` from
`page/page.json`; `build` and `check` say so while it is there. The kit and
`acloud-plugin` have to be updated together for this.

`search::newest("spring")` goes through all hits of the plugin's own search, the last changed
first: `.about(&folder).after(after).page(50)` gives a page and its `next`, and
`for hit in search::newest("spring")` turns the pages itself. It needs a cloud that knows
`search.newest`. In tests a page ends after it looked at 100 entries, as the server ends one
after a fixed amount of work.

`search::sift("spring", &ids)` tells of up to 100 entries which match and which do not, for a
list the app makes itself. What is in neither is not known yet, or not for this person. It
needs a cloud that knows `search.sift`.

**Changed:** in tests `search::find` reads `-word` and `"two words"` as the server does.

`acloud::cloud_address()` gives the public address of the cloud as it is set now, for links
you give away. It needs a cloud that knows `config.address`. In tests
`app.set_cloud_address("https://cloud.example.com")` sets one.

`directory::time_zones(&["7", "9"])` gives the time zones of people by their ids, also in a
job, for people who own or were given something of the plugin. It needs a cloud that knows
`time-zones`. In tests `stand_ins().set_time_zone("7", "Europe/Berlin")` sets one, and
`me()?.time_zone` gives it too.

`acloud-plugin dev` starts a.cloud 0.8.4, the version its packages need. Until now it started
0.8.1, which refused them.

`acloud-plugin dev` installs changes also long after its start. a.cloud 0.8.4 asks its
administrator to confirm the password after five minutes; `dev` now does that itself, only for
the a.cloud it started. With `--server` nothing changes.

`acloud-plugin dev` stops at once with Ctrl-C, also while it builds or your a.cloud is still installing.

`acloud-plugin dev` takes another free port when the one of its last run is in use, so any number
of plugins can be developed at the same time. `ACLOUD_DEV_PORT` still names a fixed one.

The first build of a page is faster: npm installs its packages while the code is compiled,
and a missing Node is told at once instead of after the compiler.

`acloud-plugin sign <file>.acpkg` signs a package that is already built, without its plugin.

`acloud-plugin package`, `publish` and `dev` stop at once when a file that `licences/list.toml`
names is missing. Until now an app was packed without its engine. A `[[built]]` takes `also`,
the files the same build made. **Changed:** every `.js` and `.mjs` in `surface/assets/` has to be
named in the list, as every `.wasm` already had to.

`package`, `publish` and `check` stop when a file of the package holds the path of your home
folder, and name the file. The plugin itself is now compiled without that path.

In the kit:

- `<Begin>`, `<BegunFiles>`, `begin` in a `Menu` and `cloud: 'begin'` in a `FileBar`, see above.
- `<ReadingRequest />` asks a person whether your plugin may read their files of the kinds in the manifest.
- `FileActions` takes `trash`.

- `<NavItem stays />` keeps the side bar of a phone open after a press, for an entry that changes the
  side bar itself. One with `pressed` does so without it.
- In a surface, a row, its box and the bar of `selectionBar` are 44 pixels high for a finger. Give the class
  `ac-touch` to your own buttons that should be, too.
- `<Dialog cancel="Keep it">` is the word of the second button, or of the only one without `confirm`.
- A `Tree` takes 10,000 nodes instead of 2,000, and looking through a page of 5,000 before it is sent takes about 35 ms, not 125.
- `MultiSelectField` has `compact`, `open` with `onClose`, and `some` with `onTurn` for the labels of several
  things at once.
- `visit('get', path, data, { asks: true })` asks the person first while the page is `unsaved`. Without it nothing changes.
- `reasonOf(errors, locale, t)` gives the words `useAct` says, for your own `useVisit` and `useCall`.
- `<ListItem indent />` stands one step in, for a subtask, and `onIndent` lets people move it in and out: with Shift
  and the right or left arrow on the row, or in its menu.
- `<ListItem onRename />` types the title where it stands.
- `<ListItem node="7" version={version} />` is a file of Files: its sign or a small picture, a press opens it, "Open in Files"
  and with `onRemove` "Remove" are in its menu. A file of `Attachments` takes `node` and `version`, too.
- `MultiSelectField` and `DateField` have `autoFocus`.
- An entry of a `Calendar` takes an `icon` before its title. Where there is little room the title stays and the icon goes.
- A suggestion of a `PeopleField` with `blocked: 'Has 104 people, at most 99'` is shown with this reason and cannot be chosen.
- An entry of a `Menu` with `to` leads to an address, as a link does: the middle button opens it in a new tab.
  An entry of `surface.menu` takes `to` as well; the answer is `null` then.
- `<FileActions node={id} only="share" />` is a button to share a file instead of a menu with one entry.
- `<TextField secret />` is a field for a password.
- `surface.preview(name, { size })` gives a small picture of one of `files`, as Files shows it.
- `usePlace()` brings a `Section`, `Stack`, `ListItem` or `Comment` into sight: give it as `place` and call `show()`.

Since 0.140.0 at level 136 use `ListItem wrap` to let a title and its marks break across lines and `Select fit` for a field as wide as its text in a row.

`NavAction` takes `items` and tells `onChoose`, as `Menu` does:
one button for an app that makes several kinds of things.

`files::replace_end` and `files::autosave_end` save only the end of a file: its start stays
and is not sent again. They need a cloud that knows `replace-end`.

A live room of a surface has `last(more)`: what should still go out if the page ends now.

`acloud-plugin dev` starts a.cloud 0.7.1. Until now it asked for 0.6.0, and it refused
the image of a release for the `v` in front of its version.

Since 0.100.0 a surface asks the cloud for a menu and a dialog:
`surface.menu(entries, { at, label })` and `surface.dialog({ title, confirm, fields })`,
drawn as the page elements `Menu` and `Dialog`, with typed answers.

Since 0.141.0 at level 137 a surface can keep bytes on the device of the person with `surface.store`:
`get`, `keys`, `change`, `lock` and `clear`, sealed, apart for each person and app, and emptied when they sign out.
Say so in `plugin.toml` with `[device]` and `keeps = true`: the administrator reads "Keep data on the devices of people"
and permits it, and `acloud-plugin check` names a script that uses the store without it. `beforeSignOut(sentence)` gives
one line that a.cloud shows before the person signs out while the store holds something.

Since 0.139.0 at level 135 a `List` has `page` and `onPage`, as a `Table` has. Take out the pager you
built below a list.

Since 0.138.0 at level 134 `<Surface height="content" most={600}>` is as high as what it draws. Stop
measuring in the surface and sending the height to the page.

Since 0.137.0 at level 133 there is `MomentPicker`, for a moment that is still to come: named ones,
then day and time. It is a button, or a dialog your page opens with `open`.

Since 0.136.0 at level 132 `MultiSelectField` takes `onCreate`: a field finds among the options, and a
name that is not there is offered as a new one.

Since 0.135.0 at level 131 a `chip`, `tag` or `avatar` of a `ListItem` may have `signOnNarrow`: with little
room only its sign stays, and its name is the tip.

Since 0.134.0 at level 130 a `Section` with `onFold` opens and closes with its whole title row; `open` says
which it is and `short` stands beside the title while it is closed. A `Surface` may be 20 px high, it was 80.
A surface has `--foot-room`, the height the round button of a phone covers at its lower edge.
`Attachments` takes `open`, the `id` of the picture that is open large, and tells `onClose`.

Since 0.132.0 at level 128 `Comment` shows what somebody wrote: author, time, "edited", marks,
actions, a quoted passage, any content, and answers as `Comment`s inside it. `avatarLook`
takes initials from letters and digits alone; what stands in brackets does not count.

Since 0.131.0 at level 127 `Attachments` shows the files of a message, a page or a task as tiles
or rows, with picture or kind, name and size, opens a picture large and has Download, Remove and
your own entries.

Since 0.130.0 at level 126 `<Row stays>` keeps a row of actions at the top while what is below it scrolls, and puts what
finds no room into one menu. `<AppHeader tabs="beside">` makes the head of a page one line: pictures of people, title,
`Tabs` and the tools. `<RichText variant="field" tools="marked">` is the field for a comment or a message, with tools
only over marked text or after a press on "Aa". `<RichText readOnly contents="beside">` lists the headings of a text
beside it or, without room, behind a closed "Contents".

Since 0.129.0 at level 125 a mark in `trailing` of a `ListItem` can be chosen or typed where it stands, as a cell of a
`Table`: `{ key, value }` with choices, `{ key, day }` and `{ key, text, edit: true }`, told as `onEdit({ item, key, text })`
of the `List`, whose `choices` name them and hold what is offered. `copy: { text }` of a menu entry, of an `IconButton`
and of `surface.menu` copies any words, up to 100,000 characters.

Since 0.128.0 at level 124 `PeopleField` takes `most`: with `most={1}` it holds one person, a new choice takes the
place of the old one, and it offers people on the press, before anything is typed, asked for with an empty query.
`<KeyHelp open onClose>` opens the window of keys of a.cloud. A `ListItem` in a list of tiles may show its
description in two lines with `lines={2}`. `surface.dialog` may leave out `confirm`: it then only says something and
has one button, Close. A surface bundles the React of the plugin alone, also with a linked kit.

Since 0.127.0 at level 123 an entry of `surface.menu` takes `copy`: the menu puts the text or the link on the
clipboard in the press itself. `ListItem` and `Checkbox` take `checked="some"`, the third state. A `ListItem`
takes `expanded`, for a row that opens something `below`. A mark of a card may have `end: true` and stands at the
right of its line. A `Row` takes `cross="end"`, for a button beside a field with a label. There are the icons `smile`, for adding a reaction,
and `muted`, a bell with a line through it.
A cell of a `Table` may be chosen in place: `{ value, choices }` opens the choices, `{ day }` the day picker, and
`onEdit` tells what was chosen. The column may carry the `choices` for all its rows.

Since 0.126.0 at level 122 `SelectionBar` takes `resting`, what stands in its place while nothing is chosen: the
list below no longer moves when the first row is chosen. With `resting={null}` it lies over the top bar. Without
`resting` it is as before. `ListItem` tells `onHold` for a long press of a finger, to start choosing.

Since 0.125.0 at level 121 content over a limit no longer stops a page of a person. A text that is only shown is
cut with "…", a link that is too long is left out and its text stays, a list shows its first ones and says how many
there are. What a person types and what names something (values of fields, `id`, `key`) is refused as before.
`openPage` of the tests and `acloud-plugin check` refuse all of it as before, and in development the console
names the part, the property, the length and the limit. `to` of a `ListItem` takes 2,000 characters. A field tells
at most one change per frame, always with the newest value.

Since 0.124.0 at level 120 a `RichText` takes `tools="below"`: its tools stand under the text, and in a
`DockWindow` at the foot, right over the last `Row`. Without a change in an app, the last `Row` of a `DockWindow`
stands at its foot whatever is in it, the `RichText` before it fills the window, a `FileField` in that row is a paper
clip, and the tools of every `RichText` are one row.

Since 0.123.0 at level 119 a column of a `Table` may have `grow: 'small'`: it takes the room as `grow` does
and needs 160 pixels instead of 256. `Access` has `autoFocus`, and `first`, the role a new person starts with.

Since 0.122.0 at level 118 `surface.dialog` has `password`, `fact` (a name and a value to read), an
`example` in empty fields, an `error` for the whole dialog, and `between` for a `number` whose arrows
go by `step` while any number may be typed.

Since 0.121.0 at level 117 `{ kind: 'place', file }` in the `trailing` of a `ListItem` shows where a
file of the person lies. Your plugin does not learn it.

Since 0.120.0 at level 116 a `ListItem` takes two more kinds of `leading` that stand large on a
tile: a `picture` from `surface/assets/` and a `sign`, an icon with a colour. `tiles="row"` draws
one line that scrolls sideways, and `pick` with `onPick` opens the file chooser from a row.

Since 0.119.0 at level 115 a surface hears with `surface.onStay(run)` that somebody was asked
whether to leave the page with something unsaved, and stayed.

Since 0.118.0 at level 114 a row can show the picture of a file, `{ kind: 'preview', file, version }`
in the `leading` of a `ListItem`, and `<List tiles>` draws its rows as tiles with that picture on top.
a.cloud draws it with the session of the person; the app never gets the bytes.
An entry of a `Menu` or `NavAction` with `file: { accept, multiple }` opens the file chooser of the device,
and `onFile({ id, files })` gets the uploads. New icons: `combine` and `recognise`.

Since 0.117.0 at level 113 a field or section of `surface.dialog` can belong to a choice:
`when({ field: 'how', is: 'count' }, number('Pages per file'))`. While hidden it is not checked
and not in `values`. A long word in a dialog breaks and no longer runs over its edge.

Since 0.115.0 at level 112: `<Reactions>` on pages, what people answered with a sign, and
`surface.emoji({ at })` in a surface. Both open the one emoji picker of the cloud.

Since 0.114.1 at level 111: `selectionBar(surface, element, bar)` draws the bar for chosen things
in a surface, `<SelectionBar>` of `@a-cloud/ui/surface-react` the same for React. `Access` shows the
first 200 `entries` and says how many more there are, in place of a page that is refused.

Since 0.113.0 at level 110, for pages: `<Access>`, who may do what with a thing: people and
groups with their roles, as in the dialog Files shares with.

Since 0.112.0 at level 109, for pages: `<SelectionBar count total onAll onClear>` with the actions for
chosen rows inside, the bar Files has.

Since 0.110.0 a surface looks like a page: `import '@a-cloud/ui/surface.css'` brings classes
for buttons, chips, check boxes, rows and fields, `icon('star')` the icons of the pages, and
the frame knows the sizes of a.cloud besides its colours, such as `--spacing-row`.

Since 0.108.0 at level 107, for pages: `confirm` with `onConfirm` on a `Dialog`,
where a.cloud draws both buttons; `useAct` for a change with its `busy` and `message`;
`useFormat` for texts, numbers, times and sizes; `useFound` for a search while typing; a
`Hotkey` without `onPress`, which is only told behind `?`, and its `group`; `keys` on an
entry of a `Menu`, as of `surface.menu`. The `error` of `useForm` also says that the form
could not be sent. New for surfaces: `surface.onHold` for a long press.

Since 0.107.0 at level 106 **changed:** `surface.dialog` answers `{ values, changed }`
in place of the values alone; `changed` names what the person touched. New in it: `tabs`,
`section(title, fields)` and `columns: 2`, a `number` with `unit`, `least`, `most` and `step`,
a `text` with `suggestions`, `colour`, and `value: null` for a mixed selection. A `number`
without `step` still takes whole numbers only.

Since 0.106.0 an entry of a menu may have a `signal`, a dot in that
colour, and `items`, further entries one level deep. `search.hits` of a `Page` shows what
the page found without filtering it again. The rows of a `List` are one stop of Tab with
arrow keys between them, and a `SidePanel` that a person opens takes the keyboard.

Since 0.105.0 an action of a `Notice` may have `to`: pressing it
opens that address, and `onAction` is told as before. The entry of a `Calendar` that
gets the keyboard is told with `onSelect`, also when somebody came to it with Tab.

Since 0.104.0 `useVisit` takes `download`, the key of a file in the
answer: one click of the person saves one file, without a link in between.

Since 0.103.0 a `Calendar` tells `onEnd` when the end of its `list`
comes into view, and a `MonthPicker` may stand in a `NavSection`,
and a `FileLink` may be `filled`.

Since 0.102.0 `Print` puts its children on paper. A `Calendar`
has the view `year` with `counts`, people `sideBySide` in a day, a `menu` for the
selected entry and `onEdit` for a double click. An action of a row with `text` is a
button that always stands there, the others go into the menu of the row, and a `List`
that is `loading` shows the shape of its rows. A `Toast` may have a `second` button.

Since 0.101.0 `Calendar` fills its entries with their signal and
draws what is over more quietly. New: `also`, `check` with `onCheck` and the state
`unanswered` of an entry, `days`, `phoneDays`, `pager`, `clock`, and hours per weekday.
`MonthPicker` is a small month for the side bar, and a `NavItem` may be a tick with a
`signal`, have a `menu` and carry a `problem`. `hourHeight` of a `Calendar` makes its
hours taller, and `linked` says that the address asked for its card: a card that
nobody asked for does not cover the page of a phone. `TimeField` has the `clock` of a
`Calendar` and shows its times in the language of the person. `RichText` with `variant="field"` is
a formatted text inside a form, and one of the `actions` of a `SidePanel`, `Section`
or `ListColumn` may be `primary`; a `SidePanel` has a `menu` in its head, and a
`Button` with `variant="quiet"` is an action that does not stand out, with
`expanded` one that shows and hides something. A `Hotkey` may be `+`, `mod+p`,
`mod+z` or `mod+shift+z`; undo in a text field stays with the field. `TimeField` may be
`compact`, and a `Chart` that is a ring shows the words of `x.notes` and the `whole` it is told. The build follows `paths` of
`page/tsconfig.json`, also with comments and trailing commas.

`acloud::testing` refuses changes of the platform while `app.agenda()` runs, as the
server does for the lines of the home page. A test may now fail where the server
already refused the call.

`acloud-plugin package` and `publish` add `THIRD-PARTY-LICENCES.txt` to the package,
the licence texts of every crate and npm package in it, and your own `LICENSE` and
`NOTICE` if the plugin has them. A package without a text stops them; see
`guide/licences.md`. The kit now carries its `LICENSE`.

`acloud-plugin dev` can be started again with a.cloud 0.7.1: it goes on with the
development source it added before, on the same port. A second `dev` of the same
plugin, a taken port and a source with another key are refused at the start.

`acloud-plugin dev` shows a change sooner: code is compiled without any link time
optimisation, the program that bundles the page stays between two builds, and the
plugin is offered and installed once per change. With an a.cloud that tells its pages
of new editions, the open page shows the change by itself.

`build`, `check`, `test` and `migrate` compile like `dev`. Only `package` and `publish`
use the release profile. A plugin that is over 8 MiB in the quick build is compiled
again with the release profile, and that size decides.

### Breaking

A kind of thing needs an action that means seeing it: `view`, or another of its
actions named with `to_see`. A kind without either does not build:

```rust,ignore
// before
#[acloud::resource("edit", "share")]
// now
#[acloud::resource("edit", "share", to_see = "edit")]
```

Whoever may not do it holds no action on the thing at all, the owner too:
`check`, `my_actions`, `accessible`, `allowed`, `people`, the search,
notifications, live rooms and sharing answer as if there were no share.
`allowed` answers `not-found`, no longer `denied`, to a person who holds
nothing. So does `who_may` when the caller holds nothing on the thing: code
that catches only `ErrorKind::Denied` there must catch `NotFound` too.
The stand-ins of the tests decide the same way.

`licences/list.toml` may name other lists with `include = [...]`, such as the
one of a kit in the same repository, and `files` may hold `*` in a file name.

`secrets::set` takes two arguments and is only for keys under `[signing]`. A key
for a server is kept with `set_for`, which takes the server itself or a host:

```rust,ignore
// before
secrets::set("token", value, &server.host)?;
// now
secrets::set_for("token", value, &server)?;
```

A key set for a server on a port other than 443 goes to that port only. Written
as text, such a server is `host:port`.

A webhook report your type cannot read is logged and dropped, not tried again.
Reports still waiting are dropped when you close, reopen or re-secret a webhook.

`secrets::sign_jwt` signs only with a key under `[signing]`. A request to your
own server takes `bearer_signed("token", &claims)` with either kind of key.

Calendars and address books left the platform; both are plugins of their own that
keep their data and answer sync programs with `[[serves]]`.
`acloud::collections`, `#[acloud::on_alarm]` and `platform::COLLECTION_CHANGED` are
gone. A subject of the kind `calendar` or `address-book` is one your plugin
declares itself.

Chat and calls left the platform: `acloud::chat`, `acloud::calls`, the element
`CallRoom`, `platform::CHAT_CHANGED` and `stand_ins().chat` are gone.

Mail is only sent. `acloud::mail` keeps `identities`, `Draft`, `Sending`,
`cancel` and `submissions`. Everything that reads or sorts mail is gone, with
rules, the absence reply, the signature, saved drafts, `quoting`, `in_reply_to`,
`forward`, `Sending::replaces`, the element `MailBody` and `platform::MAIL_CHANGED`.
In a test, `stand_ins().mail.sent()` has the drafts that left.

In a page test, `openPage` takes `saves` where it took `stores`.

The description of a plugin names what an event is about in every language:
`text` of an event is a table, `{ en = "..." }`, also in `events.toml` and in the
index of a catalog. Code stays as it is. Build a plugin that publishes events again.

### Added

- `acloud-dav`, a crate beside `acloud` for WebDAV, CalDAV and CardDAV servers,
  with the line format of iCalendar and vCard. See `guide/dav.md`.
- `TestApp::platform_calls`: the statements, files and notifications of the last
  request.

- `secrets::sign` signs bytes with a key a.cloud makes and never shows, and
  `secrets::public_key` makes it and gives the half others check signatures with.
  Name the key under `[signing]` with `kind = "rsa-sha256"`.
- `#[event(de = "...")]` says what happened in another language.
- `#[acloud::service]`, a part of your plugin that keeps running, with
  `#[port(7500, secure)]` for connections and `#[step]` for everything with data.
  See the guide "A part that keeps running". `TestApp::connect(port)` tests it
  without a network.
- `acloud-plugin dev --binary` makes a certificate for the encrypted ports of your
  plugin and opens them on this computer only.
- `tell(name, text)` of that part reaches its connections on every server, once
  the transaction is kept. `TestApp::news_were_missed()` tests a lost message.
- `#[worker(8)]` in that part runs without a connection, eight at a time on each
  server, and begins again after an error. `app.run_workers()` runs it in a test.
- `connect` and `connect_secure` in that part open connections to other servers, and
  `service::dns` looks up `mx`, `addresses`, `txt`, `ptr` and `tlsa`. Name them under
  `[connects.<name>]` and `[lookups]` in `plugin.toml`. `TestApp::server` plays the
  other server in a test.
- `directory::members`: the people in a group, and `platform::GROUP_CHANGED` when someone
  joins or leaves. In a test, `stand_ins().set_members("4", &["7"])` and
  `make_administrator("1")`.
- `Notification::new("mentioned", &entry, path)`: a notification about a file, for the
  people named who may open it.
- `pages::wants("labels")`: whether a visit with `only` asks for a property, so that a
  handler does not read what is thrown away. In a test, `app.visit_only`.
- `peer::is_installed("contacts")`: whether another plugin is there, without calling it.
- `to` of `NavItem` also leads outside: `https:`, `mailto:`, `tel:` and `sms:`.
- `Subject::person(id)`: `live::changed` about a person asks only that person's
  pages for your number again.
- `acloud::caller()` says which plugin calls an exported function, so a plugin can
  keep something per calling plugin without trusting a name it is told.
  `app.called_by("calendar")` sets it in a test.
- `onBack` and `back` of `AppHeader`: the way back to a list a page draws itself.
- `onPress` and `pressed` of `NavItem`, and `onSettings` of `Page`.
- `files::set_preview`: the picture Files shows of a file.
- `people("edit")` and `people_and_actions()` of a thing: everyone who may use it, also
  in a job.
- `post = true` under `[[serves]]` names `POST` in the `Allow` header.
- `live::changed_all`: many things are said changed in one call.
- `pages::DOCUMENT_BYTES`: what one saved document of a `RichText` holds. A longer
  text still opens and can be shortened.
- `directory::accounts`, `directory::by_address` and `account` of `me()`: the names
  people sign in with, and whom an address belongs to.
- `[settings.<name>]` in `plugin.toml`: name, hint, example and choices of a setting, and
  whether it is required. The administrator enters it on the page of your plugin.
- `[signing.<name>]` in `plugin.toml`, keys that sign tokens and are never sent.
- `bearer_signed` on a request.

### Fixed

`acloud-plugin migrate` counts the files in `migrations/` as well as
`schema.json`, so a migration written by hand keeps its number. `check` refuses
a number that is there twice.

An exported type named `Guest` is refused by name; it passed `cargo test` and
failed in the server build.

`#[event("A note was added.")]` takes the sentence in the attribute, so code
without comments can declare events.
