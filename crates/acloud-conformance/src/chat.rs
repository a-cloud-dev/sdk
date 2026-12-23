//! Chat and calls are not part of what the runtime is checked against: every
//! call answers that it is not there.

use crate::host::Journal;
use crate::host::bindings::acloud::platform::{calls, chat, types};

type Answer<T> = Result<T, types::Error>;

impl chat::Host for Journal {
    fn rooms(&mut self, _: Option<String>, _: u32) -> Answer<chat::RoomPage> {
        Err(types::Error::Unavailable)
    }

    fn summaries(&mut self, _: Vec<String>) -> Answer<Vec<chat::Room>> {
        Err(types::Error::Unavailable)
    }

    fn open(&mut self, _: String) -> Answer<chat::Details> {
        Err(types::Error::Unavailable)
    }

    fn read(
        &mut self,
        _: String,
        _: Option<String>,
        _: chat::Position,
        _: u32,
    ) -> Answer<chat::Timeline> {
        Err(types::Error::Unavailable)
    }

    fn events(&mut self, _: Vec<String>) -> Answer<Vec<chat::Event>> {
        Err(types::Error::Unavailable)
    }

    fn find(
        &mut self,
        _: Option<String>,
        _: String,
        _: Option<String>,
        _: u32,
    ) -> Answer<chat::Timeline> {
        Err(types::Error::Unavailable)
    }

    fn changes_since(&mut self, _: Option<String>) -> Answer<chat::Changes> {
        Err(types::Error::Unavailable)
    }

    fn who_types(&mut self, _: String) -> Answer<Vec<String>> {
        Err(types::Error::Unavailable)
    }

    fn create(&mut self, _: chat::NewRoom) -> Answer<String> {
        Err(types::Error::Unavailable)
    }

    fn send(&mut self, _: Vec<chat::Message>) -> Answer<Vec<String>> {
        Err(types::Error::Unavailable)
    }

    fn edit(&mut self, _: String, _: String, _: String, _: String) -> Answer<String> {
        Err(types::Error::Unavailable)
    }

    fn react(&mut self, _: String, _: String, _: String, _: String) -> Answer<String> {
        Err(types::Error::Unavailable)
    }

    fn redact(&mut self, _: String, _: String, _: String) -> Answer<()> {
        Err(types::Error::Unavailable)
    }

    fn mark_read(&mut self, _: Vec<chat::Mark>) -> Answer<()> {
        Err(types::Error::Unavailable)
    }

    fn set_typing(&mut self, _: String, _: bool) -> Answer<()> {
        Err(types::Error::Unavailable)
    }

    fn join(&mut self, _: String) -> Answer<()> {
        Err(types::Error::Unavailable)
    }

    fn leave(&mut self, _: String) -> Answer<()> {
        Err(types::Error::Unavailable)
    }

    fn change_membership(&mut self, _: String, _: String, _: chat::MembershipChange) -> Answer<()> {
        Err(types::Error::Unavailable)
    }

    fn set_role(&mut self, _: String, _: String, _: chat::Role) -> Answer<()> {
        Err(types::Error::Unavailable)
    }

    fn set_room(&mut self, _: String, _: chat::Settings) -> Answer<()> {
        Err(types::Error::Unavailable)
    }

    fn set_notify(&mut self, _: String, _: chat::Notify) -> Answer<()> {
        Err(types::Error::Unavailable)
    }

    fn open_media(&mut self, _: String) -> Answer<types::Blob> {
        Err(types::Error::Unavailable)
    }
}

impl calls::Host for Journal {
    fn available(&mut self) -> Answer<bool> {
        Err(types::Error::Unavailable)
    }

    fn active(&mut self, _: Vec<String>) -> Answer<Vec<calls::Call>> {
        Err(types::Error::Unavailable)
    }

    fn join(&mut self, _: String) -> Answer<calls::Ticket> {
        Err(types::Error::Unavailable)
    }

    fn leave(&mut self, _: String) -> Answer<()> {
        Err(types::Error::Unavailable)
    }
}
