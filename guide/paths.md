# Answer programs under a path

A phone or another program knows nothing of your pages. It asks one address with
its own methods and an app password. Name that address in `plugin.toml`, mark one
function with `#[acloud::serve]`, and every request below it is yours. The
administrator approves each path before it counts.

## One path

```toml
[[serves]]
path = "/hello"
name = { en = "Greetings for programs", de = "Grüße für Programme" }
```

```rust
use acloud::prelude::*;
use acloud::serve::Served;

#[acloud::serve]
fn hello(request: Served) -> Result<Response> {
    if request.method != "GET" {
        return Ok(Response::empty(405));
    }
    let text = format!("Hello {}\n", me()?.name);
    Ok(Response::new(200, "text/plain; charset=utf-8", text))
}

fn main() {}
```

With your app installed and the path approved:

```text
curl --user anna https://cloud.example.org/hello
```

curl asks for the password. It is an app password, never the one of the account.

- You may name paths below `/<id of your app>`, `/remote.php/dav/<word>` and
  `/.well-known/<word>`, 16 at most, in small letters, digits and `. _ -`. Words
  the cloud uses itself, such as `files`, are taken.
- A plugin has one function marked `serve`. It gets all its paths, so look at
  `request.path`. It comes decoded, without `..` and empty parts.
  `request.below("/hello")` gives the parts after the path.
- `me()` is the person the app password belongs to. Check on every request what
  they may see. For a thing of somebody else answer `Error::not_found()`: a 403
  would tell that it exists.
- An `Err` undoes all changes of the request and becomes 404, 403, 422, 409, 429,
  503 or 500 by its kind. An `Ok` keeps them, whatever its status is. So check
  first and change afterwards.

A path can also only lead to another one. The server answers it, without asking
who is there:

```toml
[[serves]]
path = "/.well-known/notes"
name = { en = "Finding the notes", de = "Finden der Notizen" }
redirect = "/remote.php/dav/"
```

`redirect` is `/remote.php/dav/` or another path of your app.

## Files that stay in step

Programs that sync need two things from you. An **ETag** names one state of one
file, so nobody overwrites what they have not seen. A **sync token** names one
state of the whole folder, so a program asks only for what changed since.

One number per person gives both. It goes up with every change, and each note
keeps the number of its last change. A deleted note stays as a mark, because a
program that was away has to learn of it.

```toml
[[serves]]
path = "/remote.php/dav/notes"
name = { en = "Notes in other programs", de = "Notizen in anderen Programmen" }
```

```rust
use acloud::db;
use acloud::prelude::*;
use acloud::serve::Served;

const HOME: &str = "/remote.php/dav/notes";
const TOKEN: &str = "urn:notes:";
const LARGEST_NOTE: usize = 64 * 1024;
const PAGE: usize = 1000;

#[derive(Table)]
#[table(unique(owner, name), index(owner, seq))]
pub struct Note {
    pub id: Id,
    pub owner: String,
    pub name: String,
    pub text: String,
    pub seq: i64,
    pub gone: bool,
}

#[derive(Table)]
pub struct Folder {
    pub id: Id,
    #[unique]
    pub owner: String,
    pub seq: i64,
}

fn etag(seq: i64) -> String {
    format!("\"{seq}\"")
}

/// The next number. Two writers of one person wait for each other here.
fn advance(owner: &str) -> Result<i64> {
    let next = db::statement(
        r#"INSERT INTO "folder" ("owner", "seq") VALUES ($1, 1)
           ON CONFLICT ("owner") DO UPDATE SET "seq" = "folder"."seq" + 1
           RETURNING "seq""#,
    );
    let next = next.bind(owner.to_owned()).one::<(i64,)>()?;
    next.map(|(seq,)| seq).ok_or_else(Error::not_found)
}

fn find(owner: &str, name: &str) -> Result<Option<Note>> {
    Note::query()
        .filter(Note::OWNER.eq(owner))
        .filter(Note::NAME.eq(name))
        .first()
}

/// Whether the program saw the state it is about to change.
fn is_expected(request: &Served, now: Option<&Note>) -> bool {
    let now = now.map(|note| etag(note.seq));
    let is_new = request.header("if-none-match") != Some("*") || now.is_none();
    let is_same = match request.header("if-match") {
        None => true,
        Some("*") => now.is_some(),
        Some(seen) => now.as_deref() == Some(seen),
    };
    is_new && is_same
}

fn with_etag(mut response: Response, seq: i64) -> Response {
    response.headers.push(("etag".to_owned(), etag(seq)));
    response
}

fn read(owner: &str, name: &str) -> Result<Response> {
    let note = find(owner, name)?.filter(|note| !note.gone);
    let note = note.ok_or_else(Error::not_found)?;
    let response = Response::new(200, "text/plain; charset=utf-8", note.text);
    Ok(with_etag(response, note.seq))
}

fn write(owner: &str, name: &str, request: &Served) -> Result<Response> {
    if request.upload.is_some() || request.body.len() > LARGEST_NOTE {
        return Ok(Response::empty(413));
    }
    let text = String::from_utf8(request.body.clone())
        .map_err(|_| Error::invalid("a note is text in UTF-8"))?;
    let seq = advance(owner)?;
    let found = find(owner, name)?;
    let there = found.as_ref().filter(|note| !note.gone);
    if !is_expected(request, there) {
        return Ok(Response::empty(412));
    }
    let status = if there.is_some() { 204 } else { 201 };
    match found {
        Some(note) => {
            let gone = false;
            Note {
                text,
                seq,
                gone,
                ..note
            }
            .update()?;
        }
        None => {
            Note::insert(NewNote {
                owner: owner.to_owned(),
                name: name.to_owned(),
                text,
                seq,
                gone: false,
            })?;
        }
    }
    Ok(with_etag(Response::empty(status), seq))
}

fn remove(owner: &str, name: &str, request: &Served) -> Result<Response> {
    let seq = advance(owner)?;
    let note = find(owner, name)?.filter(|note| !note.gone);
    let note = note.ok_or_else(Error::not_found)?;
    if !is_expected(request, Some(&note)) {
        return Ok(Response::empty(412));
    }
    let (text, gone) = (String::new(), true);
    Note {
        text,
        seq,
        gone,
        ..note
    }
    .update()?;
    Ok(Response::empty(204))
}

/// The number in the token the program sent, 0 if it has none yet.
fn since(body: &str) -> Option<i64> {
    let Some((_, rest)) = body.split_once(TOKEN) else {
        return Some(0);
    };
    let (number, _) = rest.split_once('<')?;
    number.trim().parse().ok().filter(|seq| *seq >= 0)
}

fn encoded(text: &str) -> String {
    text.bytes()
        .map(|byte| match byte {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                char::from(byte).to_string()
            }
            other => format!("%{other:02X}"),
        })
        .collect()
}

fn line(folder: &str, (name, seq, gone): &(String, i64, bool)) -> String {
    let href = format!("<d:href>{folder}{}</d:href>", encoded(name));
    let state = if *gone {
        "<d:status>HTTP/1.1 404 Not Found</d:status>".to_owned()
    } else {
        let etag = format!("<d:prop><d:getetag>{}</d:getetag></d:prop>", etag(*seq));
        format!("<d:propstat>{etag}<d:status>HTTP/1.1 200 OK</d:status></d:propstat>")
    };
    format!("<d:response>{href}{state}</d:response>")
}

fn xml(status: u16, body: String) -> Response {
    Response::new(status, "application/xml; charset=utf-8", body)
}

fn changes(owner: &str, account: &str, request: &Served) -> Result<Response> {
    let body = std::str::from_utf8(&request.body).unwrap_or_default();
    let folder = Folder::query().filter(Folder::OWNER.eq(owner)).first()?;
    let newest = folder.map_or(0, |folder| folder.seq);
    let Some(since) = since(body).filter(|since| *since <= newest) else {
        let refusal = r#"<d:error xmlns:d="DAV:"><d:valid-sync-token/></d:error>"#;
        return Ok(xml(403, refusal.to_owned()));
    };
    let rows = db::statement(
        r#"SELECT "name", "seq", "gone" FROM "note"
           WHERE "owner" = $1 AND "seq" > $2 AND ($2 > 0 OR NOT "gone")
           ORDER BY "seq" LIMIT 1000"#,
    );
    let rows = rows.bind(owner.to_owned()).bind(since);
    let rows = rows.rows::<(String, i64, bool)>()?;
    let folder = format!("{HOME}/{}/", encoded(account));
    let mut lines: String = rows.iter().map(|row| line(&folder, row)).collect();
    let mut token = newest;
    if let Some((_, last, _)) = rows.last().filter(|_| rows.len() == PAGE) {
        token = *last;
        let more = "<d:status>HTTP/1.1 507 Insufficient Storage</d:status>";
        lines.push_str(&format!(
            "<d:response><d:href>{folder}</d:href>{more}</d:response>"
        ));
    }
    let token = format!("<d:sync-token>{TOKEN}{token}</d:sync-token>");
    let answer = format!(r#"<d:multistatus xmlns:d="DAV:">{lines}{token}</d:multistatus>"#);
    Ok(xml(207, answer))
}

#[acloud::serve]
fn notes(request: Served) -> Result<Response> {
    let me = me()?;
    let account = me.account.ok_or_else(Error::not_found)?;
    let place = request.below(HOME).unwrap_or_default();
    let (owner, rest) = place.split_first().ok_or_else(Error::not_found)?;
    if !owner.eq_ignore_ascii_case(&account) {
        return Err(Error::not_found());
    }
    match (request.method.as_str(), rest) {
        ("GET", [name]) => read(&me.id, name),
        ("PUT", [name]) => write(&me.id, name, &request),
        ("DELETE", [name]) => remove(&me.id, name, &request),
        ("REPORT", []) => changes(&me.id, &account, &request),
        _ => Ok(Response::empty(405)),
    }
}

fn main() {}
```

- `advance` comes before the look at the note. The second of two writers waits
  there and then sees what the first one wrote. A refused write leaves a gap in
  the numbers, which harms nobody.
- With 1,000 changes or more, the token is the one of the last line, and the
  status 507 for the folder says that there is more. The program asks again.
- A token you cannot serve gets 403 with `valid-sync-token`. The program then
  starts anew. You need this once you forget old marks: keep the number up to
  which you forgot and refuse older tokens.
- Finding the token by its beginning is enough here. As soon as you read more of
  a question, use an XML parser, and refuse a question that is too large.
- Real clients also ask `PROPFIND`, for the folder and for each file.

### What clients learn before they ask

Under `/remote.php/dav` the server answers `OPTIONS` itself, for everybody. Your
words are added to its `DAV` header, and your addresses to the person's entry
under `/remote.php/dav/principals`:

```toml
[dav]
compliance = ["calendar-access"]

[[dav.principal]]
namespace = "urn:ietf:params:xml:ns:caldav"
name = "calendar-home-set"
href = ["/remote.php/dav/calendars/{user}/"]
```

- Name only what your app really does. Clients rely on it.
- `{user}` is the account name. The only other address is `mailto:{email}`, the
  confirmed address of the person, and is left out if there is none.
- The addresses lie in your own paths, and names of the namespace `DAV:` stay with
  the server.

## What the server does before and after you

| The program sees | When |
| --- | --- |
| 401 with `WWW-Authenticate: Basic` | no password, a wrong one, or the password of the account in place of an app password |
| 429 with `Retry-After: 60` | too many wrong passwords |
| as if your app were not there, mostly 404 | the administrator has not approved the path |
| 403 without a text | this person may not use the app, or a website of somebody else asked |
| 403 without a text | `Destination` leads out of the path that was asked |
| 413 | more than 256 MiB |
| 408 | the body comes too slowly, or takes longer than 10 minutes |
| 503 | too many requests at once: 8 of one person, 32 in all |
| 502 | your status is below 200 or above 599 |

In none of these cases but the last is your function called.

- Up to 4 MiB of text and 64 KiB of other bytes arrive in `body`. Anything larger
  is in `upload`, and `body` is empty. Always look at both.
- You get these headers: `Accept`, `Accept-Language`, `Brief`, `Content-Language`,
  `Content-Type`, `Depth`, `Destination`, `If`, `If-Match`, `If-None-Match`,
  `If-Schedule-Tag-Match`, `Lock-Token`, `Overwrite`, `Prefer`, `Schedule-Reply`,
  `Timeout` and `User-Agent`. Never a password or a cookie. `Destination` is a
  decoded path.
- You can answer with `Allow`, `Content-Disposition`, `Content-Language`,
  `Content-Type`, `DAV`, `ETag`, `Last-Modified`, `MS-Author-Via`,
  `Preference-Applied`, `Retry-After`, `Schedule-Tag` and `Sync-Token`, and with a
  `Location` in your own paths. Others are dropped.
- An answer is never run as a page: scripts and styles are sent as plain bytes.
- The limits of a request count here as well, see [Limits](README.md#limits). Send
  something large with `Response::blob`.

## Test it

`served` hands a request to your function. The person is already signed in.

```rust,ignore
use acloud::Result;
use acloud::http::Response;
use acloud::serve::Served;
use acloud::testing::TestApp;
use notes as _;

fn put(app: &mut TestApp, header: (&str, &str), text: &str) -> Result<Response> {
    app.served(Served::handed(
        "PUT".to_owned(),
        "/remote.php/dav/notes/anna/milk.txt".to_owned(),
        String::new(),
        vec![(header.0.to_owned(), header.1.to_owned())],
        (text.as_bytes().to_vec(), None),
    ))
}

#[test]
fn nobody_overwrites_what_they_have_not_seen() -> Result<()> {
    let mut app = TestApp::start(env!("CARGO_MANIFEST_DIR"))?;
    app.sign_in("7", "Anna");
    app.stand_ins().name_account("7", "anna");

    let first = put(&mut app, ("if-none-match", "*"), "Milk")?;
    let again = put(&mut app, ("if-none-match", "*"), "Bread")?;
    let changed = put(&mut app, ("if-match", "\"1\""), "Milk and bread")?;
    let late = put(&mut app, ("if-match", "\"1\""), "Eggs")?;

    let status = [first, again, changed, late].map(|answer| answer.status);
    assert_eq!(status, [201, 412, 204, 412]);
    Ok(())
}
```

Passwords, approvals and the headers above belong to the server, so a local test
does not see them. Try those with `acloud-plugin dev`: make an app password in the
settings of the account, and ask with `curl`.
