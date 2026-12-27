use acloud::http::Response;
use acloud::serve::Served;

use crate::name::{Name, names};
use crate::object;
use crate::refusal::{Answer, Refusal};
use crate::tree::Tree;
use crate::xml::{self, Element};
use crate::{path, propfind, report};

const LARGEST_BODY: usize = 1024 * 1024;
const METHODS: &str =
    "OPTIONS, GET, HEAD, DELETE, PROPFIND, PUT, PROPPATCH, COPY, MOVE, REPORT, MKCOL";

/// One DAV server of a plugin: the address it lives at and what its protocol
/// adds to WebDAV.
#[derive(Clone, Debug)]
pub struct Dav {
    pub(crate) root: &'static str,
    pub(crate) namespaces: Vec<(&'static str, &'static str)>,
    pub(crate) names: Vec<Name>,
    pub(crate) unasked: Vec<Name>,
    pub(crate) multiget: Option<Name>,
    pub(crate) largest: usize,
    pub(crate) methods: &'static str,
}

impl Dav {
    /// `root` ends with a slash. The home of a person is `root` followed by
    /// their account.
    pub fn new(root: &'static str) -> Self {
        Self {
            root,
            namespaces: Vec::new(),
            names: names::STANDARD.to_vec(),
            unasked: names::UNASKED.to_vec(),
            multiget: None,
            largest: LARGEST_BODY,
            methods: METHODS,
        }
    }

    pub fn namespace(mut self, prefix: &'static str, namespace: &'static str) -> Self {
        self.namespaces.push((prefix, namespace));
        self
    }

    /// The properties of the protocol; `true` for those told to a program that
    /// does not say what it wants.
    pub fn props(mut self, props: &[(Name, bool)]) -> Self {
        for (name, unasked) in props {
            self.names.push(*name);
            if *unasked {
                self.unasked.push(*name);
            }
        }
        self
    }

    /// The report that reads many named files at once.
    pub fn multiget(mut self, name: Name) -> Self {
        self.multiget = Some(name);
        self
    }

    /// The largest body of a `PUT` or a question; 1 MiB if not said.
    pub fn largest(mut self, bytes: usize) -> Self {
        self.largest = bytes;
        self
    }

    /// The methods `OPTIONS` names.
    pub fn methods(mut self, methods: &'static str) -> Self {
        self.methods = methods;
        self
    }

    pub fn answer(&self, request: Served, tree: &impl Tree) -> Response {
        let answered = Call::new(self, request).and_then(|call| handle(&call, tree));
        answered.unwrap_or_else(|refusal| self.refuse(refusal))
    }

    /// The answer that carries a refusal, for what is turned away before a
    /// [`Tree`] is asked.
    pub fn refuse(&self, refusal: Refusal) -> Response {
        refusal.response(&self.namespaces, self.methods)
    }
}

/// One request of a signed-in person, below their home.
#[derive(Debug)]
pub struct Call<'a> {
    pub(crate) dav: &'a Dav,
    request: Served,
    account: String,
    parts: Vec<String>,
}

impl<'a> Call<'a> {
    fn new(dav: &'a Dav, mut request: Served) -> Answer<Self> {
        let account = acloud::me()?.account.ok_or_else(Refusal::not_found)?;
        let mut parts = path::parts(dav.root, &request.path).ok_or_else(Refusal::not_found)?;
        if parts.is_empty() || !parts[0].eq_ignore_ascii_case(&account) {
            return Err(Refusal::not_found());
        }
        parts.remove(0);
        if let Some(upload) = request.upload.take() {
            if upload.size > dav.largest as u64 {
                return Err(Refusal::too_large(dav.largest));
            }
            request.body = upload.bytes()?;
        }
        Ok(Self {
            dav,
            request,
            account,
            parts,
        })
    }

    pub fn method(&self) -> &str {
        &self.request.method
    }

    pub fn account(&self) -> &str {
        &self.account
    }

    pub fn header(&self, name: &str) -> Option<&str> {
        self.request.header(name)
    }

    pub fn path(&self) -> Vec<&str> {
        self.parts.iter().map(String::as_str).collect()
    }

    pub fn body(&self) -> Answer<&[u8]> {
        if self.request.body.len() > self.dav.largest {
            return Err(Refusal::too_large(self.dav.largest));
        }
        Ok(&self.request.body)
    }

    pub fn text(&self) -> Answer<&str> {
        std::str::from_utf8(self.body()?)
            .map_err(|_| Refusal::bad_request("The request body is not UTF-8"))
    }

    pub(crate) fn question(&self) -> Answer<Option<Element>> {
        xml::parse(self.text()?)
    }

    pub(crate) fn wants_minimal(&self) -> bool {
        let is_brief = self
            .header("brief")
            .is_some_and(|value| value.trim().eq_ignore_ascii_case("t"));
        let mut wishes = self.request.headers.iter();
        is_brief
            || wishes.any(|(name, value)| {
                name.eq_ignore_ascii_case("prefer")
                    && value
                        .split(',')
                        .any(|wish| wish.trim().eq_ignore_ascii_case("return=minimal"))
            })
    }

    /// The address of the folder at `path`, ending with a slash.
    pub(crate) fn address(&self, parts: &[&str]) -> String {
        let mut href = self.dav.root.to_owned();
        for part in std::iter::once(&self.account.as_str()).chain(parts) {
            path::encode(&mut href, part);
            href.push('/');
        }
        href
    }

    /// The path an address in a body stands for.
    pub(crate) fn below_home(&self, href: &str) -> Option<Vec<String>> {
        self.in_home(path::parts_of_href(self.dav.root, href)?)
    }

    pub(crate) fn destination_below_home(&self, value: &str) -> Option<Vec<String>> {
        self.in_home(path::parts_of_destination(self.dav.root, value)?)
    }

    fn in_home(&self, mut parts: Vec<String>) -> Option<Vec<String>> {
        if parts.is_empty() || !parts[0].eq_ignore_ascii_case(&self.account) {
            return None;
        }
        parts.remove(0);
        Some(parts)
    }
}

pub(crate) fn plain(status: u16, headers: &[(&str, &str)]) -> Response {
    let mut response = Response::new(status, "text/plain; charset=utf-8", Vec::new());
    let headers = headers
        .iter()
        .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()));
    response.headers.extend(headers);
    response
}

fn handle(call: &Call<'_>, tree: &impl Tree) -> Answer<Response> {
    match call.method() {
        "OPTIONS" => Ok(plain(200, &[("allow", call.dav.methods)])),
        "PROPFIND" => propfind::handle(call, tree),
        "PROPPATCH" => propfind::change(call, tree),
        "REPORT" => report::handle(call, tree),
        "GET" => object::get(call, tree, false),
        "HEAD" => object::get(call, tree, true),
        "PUT" => object::put(call, tree),
        "DELETE" => object::delete(call, tree),
        "COPY" => object::transfer(call, tree, false),
        "MOVE" => object::transfer(call, tree, true),
        "MKCOL" | "MKCALENDAR" => object::make(call, tree),
        "POST" => tree.post(&call.path(), call),
        other => Err(Refusal::not_allowed(format!(
            "The {other} method is not allowed here"
        ))),
    }
}
