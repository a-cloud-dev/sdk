use acloud::blobs::{self, Upload};
use acloud::http::Response;

use crate::entry::Entry;
use crate::name::names;
use crate::plan::{Plan, Shape};
use crate::refusal::{Answer, XML};
use crate::server::Dav;
use crate::xml::{escape_into, text_element};

const FOUND: &str = "</d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat>";
const MISSING: &str = "</d:prop><d:status>HTTP/1.1 404 Not Found</d:status></d:propstat>";
/// The largest answer sent at once. A larger one goes into a blob, piece by
/// piece.
const AT_ONCE: usize = 7 * 1024 * 1024;
const PIECE: usize = 1024 * 1024;

pub(crate) fn opening(dav: &Dav) -> String {
    let mut out = String::from(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<d:multistatus xmlns:d=\"DAV:\" xmlns:s=\"http://sabredav.org/ns\" xmlns:oc=\"http://owncloud.org/ns\" xmlns:cs=\"http://calendarserver.org/ns/\"",
    );
    for (prefix, namespace) in &dav.namespaces {
        out.push_str(" xmlns:");
        out.push_str(prefix);
        out.push_str("=\"");
        escape_into(&mut out, namespace);
        out.push('"');
    }
    out.push('>');
    out
}

/// An answer of many addresses, written as it grows; a large one goes into a
/// blob.
pub(crate) struct Multistatus {
    out: String,
    sent: Option<Upload>,
}

impl Multistatus {
    pub fn new(dav: &Dav) -> Self {
        Self {
            out: opening(dav),
            sent: None,
        }
    }

    pub fn flush(&mut self) -> Answer<()> {
        let most = if self.sent.is_some() { PIECE } else { AT_ONCE };
        if self.out.len() <= most {
            return Ok(());
        }
        let upload = match &mut self.sent {
            Some(upload) => upload,
            None => self
                .sent
                .insert(blobs::create("answer.xml", "application/xml")?),
        };
        for piece in self.out.as_bytes().chunks(PIECE) {
            upload.write(piece)?;
        }
        self.out.clear();
        Ok(())
    }

    pub fn push(&mut self, plan: &Plan, href: &str, entry: &Entry) {
        self.out.push_str("<d:response><d:href>");
        escape_into(&mut self.out, href);
        self.out.push_str("</d:href>");
        let missing = self.found(plan, entry);
        let is_quiet = plan.is_minimal || plan.shape != Shape::Chosen;
        if !missing.is_empty() && !is_quiet {
            self.out.push_str("<d:propstat><d:prop>");
            missing.iter().for_each(|prop| self.out.push_str(prop));
            self.out.push_str(MISSING);
        }
        self.out.push_str("</d:response>");
    }

    fn found<'a>(&mut self, plan: &'a Plan, entry: &Entry) -> Vec<&'a str> {
        let start = self.out.len();
        self.out.push_str("<d:propstat><d:prop>");
        let body = self.out.len();
        let mut missing = Vec::new();
        for prop in &plan.props {
            let held = prop
                .name
                .and_then(|name| entry.props.iter().find(|(one, _)| *one == name));
            let is_empty_type = !entry.is_folder && prop.name == Some(names::RESOURCE_TYPE);
            match held {
                Some(_) if plan.shape == Shape::Names => self.out.push_str(&prop.empty),
                Some((name, value)) => value.write(*name, &mut self.out),
                None if is_empty_type => self.out.push_str(&prop.empty),
                None => missing.push(prop.empty.as_str()),
            }
        }
        if self.out.len() == body {
            self.out.truncate(start);
        } else {
            self.out.push_str(FOUND);
        }
        missing
    }

    pub fn status(&mut self, href: &str, status: &str, reason: &str) {
        self.out.push_str("<d:response><d:href>");
        escape_into(&mut self.out, href);
        self.out.push_str("</d:href><d:status>HTTP/1.1 ");
        self.out.push_str(status);
        self.out.push_str("</d:status>");
        self.out.push_str(reason);
        self.out.push_str("</d:response>");
    }

    pub fn missing(&mut self, href: &str) {
        self.status(href, "404 Not Found", "");
    }

    pub fn cut_short(&mut self, href: &str) {
        let reason = "<d:error><d:number-of-matches-within-limits/></d:error>";
        self.status(href, "507 Insufficient Storage", reason);
    }

    pub fn token(&mut self, token: &str) {
        text_element(&mut self.out, "d:sync-token", token);
    }

    pub fn finish(mut self, plan: &Plan) -> Answer<Response> {
        self.out.push_str("</d:multistatus>");
        let mut response = match self.sent {
            Some(mut upload) => {
                for piece in self.out.as_bytes().chunks(PIECE) {
                    upload.write(piece)?;
                }
                let blob = upload.finish()?;
                Response {
                    status: 207,
                    ..Response::blob(blob.id, XML)
                }
            }
            None => Response::new(207, XML, self.out),
        };
        if plan.is_minimal && plan.shape != Shape::Names {
            let applied = ("preference-applied".to_owned(), "return=minimal".to_owned());
            response.headers.push(applied);
        }
        Ok(response)
    }
}
